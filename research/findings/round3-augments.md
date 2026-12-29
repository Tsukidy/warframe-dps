Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: augments and weapon-specific mods

## 1. Scope and method

**How to use this file.** Search for the name of a mod. Section 2 has one row for every augment and every mod that fits only one weapon, warframe, weapon class or companion, "none" included. Section 3 lists what the spec has wrong or lacks,
section 4 the tests for what no source settles.

**What I read.** `Module:Mods/data` (cached 2026-12-28, 1,583 mods), parsed with a script; the wiki text of 622 of the 626 mods in the tables, fetched on 2026-12-29 with revision ids (four exalted stances have no page
of their own), plus `W:Doom`, `W:Grave_Spirit`, `W:Hall_of_Mirrors`, `W:Syndicate_Radial_Effects`, `W:Simulor`, `W:Secura_Penta`, `W:Battacor`, `W:Sea_Snares` and the pages of the Incarnon adapters. I read by hand the notes of all PvE weapon augments, of all PvE single-weapon mods, and of about 100
ability augments; the notes of the other ability augments were searched for words about weapons, status, armor, crit, vulnerability, multishot, fire rate and Strength, and the hits read. A few very long pages were read only in part (Rakhali's Charge, Redline Barrage, the compatibility list of Manifold Bond). Of the companion mods I opened about 25 pages, those whose text mentions a buff, a status or a strip. Stances, the other companion mods and the Conclave mods were classified by their text and type only; the verifier read those pages too (see "Verification"). Attack numbers come from
`Module:Weapons/data`. In our documents: 04 §4.1, §5.1 to §5.7, §5.11 to §5.13, §6.2, §9; 06 §4.3, §6.6, §6.7, §8.1, §9.3, §9.4; 02 §4.2, §4.6, §4.7; 03 §9; 01 §4.8; the register rows that name one of these mods. The game was not started.

**The groups.**

| Group | Mods | with an effect on weapon damage or the target | none | Table |
|---|---|---|---|---|
| Weapon augments (`IsWeaponAugment = true`) | 74 | 61 | 13 | 2.1 |
| Ability augments (`IsAbilityAugment = true`) | 227 | 93 | 134 | 2.2 |
| Other mods whose `Type` names one weapon, warframe, weapon class or companion | 325 | 97 | 228 | 2.3 (36 for one weapon or warframe, 55 for a weapon class, 145 for companions, 89 stances) |

"Family" in the third group is read widely: the module cannot tell a family of variants from a class such as bows, so classes, companions and stances are listed too. Not listed: mods of the broad types (Rifle, Shotgun, Pistol, Melee, Primary, Warframe, Aura, Archgun, Necramech, Companion,
Parazon, Railjack and Plexus, K-Drive, Archwing, Archmelee, Antique = operator and amp artifacts, transmute cores). The counts are those after the cross-check.

**Signs in the tables.**

- Where the place in the formula comes from: **(S)** the page states it; **(R)** the general rule of the spec (04 §5.1, 01 §4.8) for a plain stat line; **(A)** my inference. No page gives a measured test (T) for these mods; a finding says "with numbers" or "worked example" where the page has some. One tested reading stands in a community sheet: Napalm Grenades (R3-AU-01, added by verifier).
- (c) after a trigger: an external trigger, class (c) of 04 §4.1. "× Str": scales with Ability Strength. "points": added after mods.
- "Data line": an unconditional stat line that the importer takes from the module, so it needs no row of its own. "T-43": enters today only as an external status typed in by the user.
- A, E[..], F, G, G_F, V, V_sd, ΣCC_rel and so on: 00 §2.4 and the table of buckets in 04 §5.
- Source: page and revision id; the text column is the module's `Description`. In quotes "[Str]" stands for the page's Ability Strength icon.

**Not covered.** Ability damage as such; Conclave values; the full content of stances (only bonuses that their pages name beside the combo table, R3-AU-36); companion AI damage; mods of the broad types; semlar.com and forum threads that pages cite. Kitguns, zaws and robotic weapons belong to RES-2 and RES-3. Six findings overlap with `round3-flat-and-excluded-bonuses.md`, written on the same day by another agent; they are marked.

## 2. Records

### 2.1 Weapon augments

| Mod | Weapon | Text at maximum rank | Effect on weapon damage | Trigger, duration | Place in the formula | Attacks it reaches | In our spec | Source |
|---|---|---|---|---|---|---|---|---|
| Electromagnetic Shielding | Ack & Brunt | While blocking, redirect 50% of damage taken by allies within 12m to yourself. | none: defence or healing | – | – | – | – | `W:Electromagnetic_Shielding` 2827351 |
| Toxic Sequence | Acrid | +200% Status Duration +1 'Sequence' | Status Duration +200 %; plus the Sequence radial effect | always | SD (S) | all procs of the weapon | data line, 04 §5.1; radial effect missing: R3-AU-24 | `W:Toxic_Sequence` 2655100 |
| Damzav-Vati | Akbronco Prime | +240% Viral | Viral +240 %, does not combine | always | E[VIR] (S) | all | 01 §4.10.3 | `W:Damzav-Vati` 2587496 |
| Range Advantage | Akjagara | +300% damage if no enemies are within 10m. | Damage +300 % | while no enemy is within 10 m | A (S) | all | 04 §5.3 | `W:Range_Advantage` 2729951 |
| Zazvat-Kar | Akstiletto Prime | +75% Ammo Efficiency while Airborne | Ammo Efficiency +75 %: longer magazine | while airborne (c) | AE (A) | primary fire | missing: R3-AU-25 | `W:Zazvat-Kar` 2821076 |
| Amanata Pressure | Amanata | When Combo Multiplier reaches 8x, Heavy attacks apply a random Status Effect to enemies hit. +330% Melee Damage | Melee Damage +330 %; one random proc per enemy hit by a heavy | always; combo ≥ 8x for the proc | A (R); forced proc (S) | proc: heavy attacks and heavy slams | 04 §5.3, 02 §4.7.2; type list and heavy slam: R3-AU-27 | `W:Amanata_Pressure` 2822659 |
| Amalgam Argonak Metal Auger | Argonak | +3 Punch Through Damage from Daggers reduces Armor by 6.Enemies are revealed by Punch Through. | Punch through; 6 base armor per dagger damage instance | dagger hits, permanent | flat armor points (S) | target armor | 04 §5.13, 05 §9.4 | `W:Amalgam_Argonak_Metal_Auger` 2832205 |
| Pain Points | Athodai | On Weak Point hits with Primary Fire: +60% Weak Point Damage for 5s. Stacks up to 10x. | Weak Point Damage +60 % per stack, 10 stacks | weak-point hit with primary fire, 5 s, all stacks end together | ΣWP, with Pistol Acuity (S) | weak-point hits | 04 §5.3; timer AC-168; partner bucket now stated: R3-AU-27 | `W:Pain_Points` 2836912 |
| Entropy Spike | Bolto | +20% Chance to Explode (Use with Caution) +1 'Entropy' | 20 % chance per projectile of a 250 Blast explosion in 10 m | every projectile that lands | own instance: 250 × (1 + F), no other bonus, no crit, no proc (S) | extra radial hit | missing: R3-AU-03; radial effect: R3-AU-24 | `W:Entropy_Spike` 2787639 |
| Dizzying Rounds | Bronco | Shots from less than 8m stun enemies and open them to finishers. +200% Status Chance | Status Chance +200 %; opens enemies under 8 m to finishers | always | ΣSC_rel (R) | all; the stun also on the Incarnon ricochet (S) | 04 §5.3 | `W:Dizzying_Rounds` 2729954 |
| Gilded Truth | Burston Prime | +80% Fire Rate +1 'Truth' | Fire Rate +80 %; Truth effect | always | ΣFR (R) | all; Incarnon form: no source | data line, 04 §5.1; radial effect: R3-AU-24 | `W:Gilded_Truth` 2654942 |
| Efficient Beams | Convectrix | Only consume ammo when dealing damage. +150% Status Chance | Status Chance +150 %; no ammo used when the beam hits nothing | always | ΣSC_rel (S); no ammo change on a target that is hit (A) | all | data line, 04 §5.1; not named | `W:Efficient_Beams` 2729958 |
| Amalgam Daikyu Target Acquired | Daikyu | +75% to Headshot Multiplier +3% Life Steal on Nikanas60% chance to pickup used arrows. | headshot multiplier +75 %; Nikana life steal | headshots | ΣHS (S) | headshots | 02 §4.5 | `W:Amalgam_Daikyu_Target_Acquired` 2800299 |
| Spring-Loaded Broadhead | Daikyu | Increase damage by +40% if the target is over 15m away. | ×1.40 | target more than 15 m away | G, once, not in DoT a second time (S) | all direct hits | 04 §3.2, §5.3; register §2 | `W:Spring-Loaded_Broadhead` 2682022 |
| Gleaming Blight | Dark Dagger | +100% Status Chance +1 'Blight' | Status Chance +100 %; Blight effect | always | ΣSC_rel (R) | all | data line, 04 §5.1; radial effect: R3-AU-24 | `W:Gleaming_Blight` 2655233 |
| Thermagnetic Shells | Detron | Enemies explode on death, dealing 80 Magnetic Damage (+40% Enemy Max Health) in a 6m radius. | none: explosion of a killed enemy | on kill | 80 Magnetic + 40 % of the victim's health as Blast (S) | other enemies | 04 §5.3 (excluded: multi-target) | `W:Thermagnetic_Shells` 2822076 |
| Fomorian Accelerant | Drakgoon | Flak now bounces up to 4x and travels 60% faster. | Projectile Speed +60 %, 4 bounces | always | ΣPS: flight time only (R) | flak projectiles | data line, 04 §5.1 | `W:Fomorian_Accelerant` 2658640 |
| Unseen Dread | Dread | Become invisible for 5 seconds when you strike 3 or more enemies with a single projectile. Deal 175% more Critical Damage with Dread while invisible. | Critical Damage +175 % | while invisible from any source (c) | ΣCD_rel, with Vital Sense (S) | all; Incarnon form: no source | 04 §5.3, AC-168 | `W:Unseen_Dread` 2775663 |
| Justice Blades | Dual Cleavers | +100% Melee Damage +1 'Justice' | Melee Damage +100 %; Justice effect | always | A (R) | all | 01 §4.8; radial effect: R3-AU-24 | `W:Justice_Blades` 2658728 |
| Eroding Blight | Embolist | +200% Magazine Capacity +1 'Blight' | Magazine +200 % (33 → 99); Blight effect | always | ΣMag (S) | primary fire | data line, 04 §5.1; radial effect: R3-AU-24 | `W:Eroding_Blight` 2655234 |
| Vile Discharge | Embolist | Damage is accumulated up to 30,000. Use Alt-fire to launch an explosive vile sac dealing and resetting the accumulated damage. | stores the damage of the primary fire and its DoTs 1:1, up to 30,000, and releases it as a Toxin explosion | alternate fire, at will | own instance outside all buckets (S) | new alternate-fire attack | only its 10 Impact contact and CO row (AC-68, AC-198); the explosion is missing: R3-AU-02 | `W:Vile_Discharge` 2804981 |
| Flux Overdrive | Flux Rifle | Status Chance fluctuates between +150% and +250% over 5s while the beam is fired. | Status Chance +150 %, and a factor that swings between 1 and 2.008 | always; factor while firing, 5 s cycle | ΣSC_rel and a separate factor M_sc (S) | beam | 04 §5.3 wrong, corrected by AC-38 | `W:Flux_Overdrive` 2632125 |
| Amalgam Furax Body Count | Furax | +15s Combo Duration +45% Fire Rate for Secondary WeaponsMelee kills apply Blast Status Effect and stagger enemies in 15m | combo duration +15 s; Fire Rate +45 % of the **secondary**; about 6 Blast and Impact procs on others per melee kill | always; kill | combo timer (S); ΣFR of the other slot (S) | secondary weapon, exalted secondaries except Dex Pixia | 07 §6.4 (duration); fire rate missing: R3-AU-26 | `W:Amalgam_Furax_Body_Count` 2831726 |
| Winds of Purity | Furis | +20% Life Steal +1 'Purity' | none: life steal; Purity effect | – | – | – | radial effect: R3-AU-24 | `W:Winds_of_Purity` 2710496 |
| Brain Storm | Grakata | On Headshot: 40% chance for Infinite Ammo for 2s | 40 % chance of infinite ammo for 2 s | on headshot | ammo, no reload (R) | primary fire | 06 §5.9 | `W:Brain_Storm` 2821826 |
| Wild Frenzy | Grakata | Secondary Fire will shoot with +400% Fire Rate until the magazine is empty. Killing 2 or more enemies will refund 100% of the ammo. | alternate fire empties the magazine at a **fixed** 80 rounds/s | alternate fire | fire rate replaced; no fire-rate bonus acts; no aiming (S) | new alternate-fire attack | 04 §5.3 wrong: R3-AU-04 | `W:Wild_Frenzy` 2821827 |
| Deadly Sequence | Grinlok | +200% Critical Chance +1 'Sequence' | Critical Chance +200 %; Sequence effect | always | ΣCC_rel (S) | all | 02 §4.2; radial effect: R3-AU-24 | `W:Deadly_Sequence` 2658957 |
| Exposing Harpoon | Harpak | Pulling an enemy will give +300% Critical Chance for 15s. | Critical Chance +300 % for 15 s, refreshable | any **hit** of the alternate fire, no pull needed | ΣCC_rel, with Point Strike (S) | primary fire | 04 §5.3; trigger and bucket: R3-AU-27 | `W:Exposing_Harpoon` 2729959 |
| Burning Hate | Hate | When Hate damages enemies inflicted with Heat Status, they become vulnerable to 120% more Status Damage. | Status Damage vulnerability +120 % | Hate damages a target with Heat; stays | V_sd (S) | later procs of every source | 04 §5.3, 03 §9.4 | `W:Burning_Hate` 2774281 |
| Scattered Justice | Hek | +200% Multishot +1 'Justice' | Multishot +200 %; Justice effect | always | ΣMS (S) | all pellets | data line, 04 §5.1; 09 §16; radial effect: R3-AU-24 | `W:Scattered_Justice` 2698708 |
| Higasa Serration | Higasa | Alternate Fire applies a random Status Effect to enemies hit. +450% Damage | Damage +450 %; one random proc per alternate-fire hit | always | A (R); forced proc (S) | proc: alternate fire | 04 §5.3, 02 §4.7.2 | `W:Higasa_Serration` 2814697 |
| Vulcan Blitz | Jat Kittag | Enemies explode on death, dealing 300 Blast Damage (+60% Enemy Max Health) in a 6m radius. | none: explosion of a killed enemy | on kill | 300 Blast + 60 % of health, × (1 + F) (S) | other enemies | 04 §5.3 (excluded) | `W:Vulcan_Blitz` 2822073 |
| Amalgam Javlok Magazine Warp | Javlok | +45% Magazine Capacity +100% Combo Count Chance while Blocking with a Shield | Magazine +45 % (6 → 9); double combo gain while blocking with a shield | always | ΣMag; the thrown explosion grows by 0.20 per round (AC-83) | primary fire and spear throw | missing by name; works through AC-83; combo line: R3-AU-26 | `W:Amalgam_Javlok_Magazine_Warp` 2587277 |
| Blade of Truth | Jaw Sword | +100% Melee Damage +1 'Truth' | Melee Damage +100 %; Truth effect | always | A (R) | all | 01 §4.8; radial effect: R3-AU-24 | `W:Blade_of_Truth` 2658590 |
| Entropy Flight | Kestrel | +140% Projectile Speed +1 'Entropy' | Projectile Speed +140 %; Entropy effect | always | ΣPS: flight time only (R) | throws | data line, 04 §5.1; radial effect: R3-AU-24 | `W:Entropy_Flight` 2655026 |
| Stockpiled Blight | Kunai | +200% Magazine Capacity +1 'Blight' | Magazine +200 % (10 → 30); Blight effect | always | ΣMag (S) | normal form only; **not** the Incarnon form (DE, S) | data line, 06 §6.6; radial effect: R3-AU-24 | `W:Stockpiled_Blight` 2676611 |
| Voltage Sequence | Lanka | Killing a flying enemy creates a lightning trap from their remains, lasting 8s +1 'Sequence' | none: trap from killed flying enemies; 6 to 7 damage per tick | – | – | – | Sequence effect: R3-AU-24 | `W:Voltage_Sequence` 2655102 |
| Double Tap | Latron | ON HIT: 20% Bonus Damage on next Shot for 2s. Stacks up to 20x outside of Conclave. | +20 % per hit, 20 stacks | on hit, 2 s, reset on a miss | G (S) | normal form; in the Incarnon form only the explosion (S) | 04 §3.2, §5.3; R2-IN-06 | `W:Double_Tap` 2800533 |
| Deadly Maneuvers | Magnus | On Dodge, gain 400% Headshot Critical Chance for your next 2 shots. | headshot crit chance × 5 by the card and the rank table; the page's own example (108.14 % → 648.84 %) gives × 6 | 2 shots after a dodge | factor on modded crit chance (S) | headshots | 04 §5.3, OQ-438 | `W:Deadly_Maneuvers` 2811815 |
| Shrapnel Rounds | Marelok | +200% Multishot -66% Damage | Multishot +200 %, Damage −66 % | always | ΣMS; A (R) | all | register §2 (PvE mod); data line | `W:Shrapnel_Rounds` 2673622 |
| Toxic Blight | Mire | +100% Toxin +1 'Blight' | Toxin +100 %; Blight effect | always | combining Toxin (R), added to the other Toxin mods (S) | all | data line, 01 §4.10; radial effect: R3-AU-24 | `W:Toxic_Blight` 2679968 |
| Neutralizing Justice | Miter | Each Miter blade has a +90% chance to immediately destroy a Nullifier field. +1 'Justice' | none: destroys Nullifier bubbles | – | – | – | Justice effect: R3-AU-24 | `W:Neutralizing_Justice` 2824364 |
| Bursting Mass | Mutalist Quanta | The infested mass accumulates 200% of the damage that goes through it and deals it in 15m radius when it expires. Secondary fire will manually detonate an existing mass. | the orb collects the damage shot through it and explodes with 200 % of it at the centre, falling linearly to 0 at 15 m | shots through the orb; own detonation | own instance; collected damage × 0.66 with field Electricity, no crit part (S) | new explosion attack | only as "no extra hit" (04 §6.2); damage missing: R3-AU-11 | `W:Bursting_Mass` 2729960 |
| Entropy Detonation | Obex | Lethal ground attacks cause enemies to explode dealing +1,000 (+20% Enemy Max Health) Blast Damage in a 10m radius. +1 'Entropy' | none: explosion of an enemy killed by a ground finisher | – | – | – | 04 §5.3 (excluded); Entropy effect: R3-AU-24 | `W:Entropy_Detonation` 2822077 |
| Nightwatch Napalm | Ogris | Rockets disperse napalm, inflicting 30% damage over 6s across 90% of the explosion area. | blaze of 150 Heat per tick, 6 ticks, one per rocket | every explosion | own record: A, F, valence only (S) | new lingering child | 06 §9.4, 03 §5, D-074 | `W:Nightwatch_Napalm` 2824941 |
| Disarming Purity | Panthera | Secondary Fire mode has a 40% chance to disarm enemies. +1 'Purity' | none: disarm chance | – | – | – | Purity effect: R3-AU-24 | `W:Disarming_Purity` 2676556 |
| Bhisaj-Bal | Paris Prime | Restore 300 Health for every 3 Status effects. +90% Status Chance | Status Chance +90 %; healing | always | ΣSC_rel (R) | all; Incarnon form: no source | data line, 04 §5.1; not named | `W:Bhisaj-Bal` 2657472 |
| Napalm Grenades | Penta | Grenades leave a burning patch on impact. +30 Final Status Chance | all damage becomes Heat and rises by about 73 %; Status Chance +30 points; explodes on contact, manual detonation in the air stays possible; extra 100 Heat proc on a direct hit; Heat patch | always | base damage and type replaced (S); ΣSC_abs (S) | impact, explosion, new patch child | 04 §5.3 wrong ("no single-target value"); 02 §4.6 lacks it: R3-AU-01 | `W:Napalm_Grenades` 2789386 |
| Tether Grenades | Penta | Grenades tether up to 5 enemies from 9m away. | no contact damage; ×1.2 if detonated in the air; Secura falloff 50 % | always | attack record (S) | impact and explosion | missing: R3-AU-22 | `W:Tether_Grenades` 2673609 |
| Static Discharge | Prova | Heavy Attacks electrify nearby enemies for Electricity Damage equal to 80% of weapon damage. | Electricity ticks and one large hit around the player during heavy attacks | heavy attack | own instances, share of weapon damage (S) | new child of heavy attacks | 09 §5.3 (rank only); damage missing: R3-AU-06 | `W:Static_Discharge` 2688723 |
| Amalgam Ripkas True Steel | Ripkas | +187% Critical Chance (x2 for Heavy Attacks) +20% Reload Speed on Shotguns+100% Gore Chance | Critical Chance +187 % (×2 on heavies); Reload Speed +20 % of a **shotgun** | always | ΣCC_rel (R); ΣRL of the other slot (R) | Ripkas; shotgun in the primary slot | 07 §7.5; reload line missing: R3-AU-26 | `W:Amalgam_Ripkas_True_Steel` 2729885 |
| Hunter's Bonesaw | Ripkas | Increase Finisher Damage by 120% against prone enemies. | Finisher Damage +120 % | against prone enemies | finisher factor (S) | ground finishers | 04 §5.3 | `W:Hunter's_Bonesaw` 2659424 |
| Medi-Ray | Robotic | Sentinel will occasionally heal its owner, restoring 12% Health over 4s. | none: defence or healing | – | – | – | – | `W:Medi-Ray` 2768426 |
| Ambush Optics | Rubico | -50% Zoom | none: zoom or accuracy | – | – | – | – | `W:Ambush_Optics` 2800512 |
| Avenging Truth | Silva & Aegis | Blocking absorbs 50% of incoming damage, stored as Extra Damage for the next charge attack. +1 'Truth' | half of the blocked damage is added to the next heavy attack; Truth effect | after blocking, one heavy | flat after A, before elements and combo (S) | next heavy attack | missing: R3-AU-09; radial effect: R3-AU-24 | `W:Avenging_Truth` 2654944 |
| Spontaneous Singularity | Simulor | Orbs that strike targets will explode immediately with 90% Bonus Damage and a 18% chance of Singularity that pulls in more targets. Orbs do not bounce or combine. | orbs explode on contact with 90 % more damage; 18 % become a singularity instead; no merging | every orb | bucket of the 90 % not stated | orb attacks replaced | missing: R3-AU-12 | `W:Spontaneous_Singularity` 2729669 |
| Bright Purity | Skana | +100% Melee Damage +1 'Purity' | Melee Damage +100 %; Purity effect | always | A (R) | all; Incarnon form: no source | 01 §4.8; radial effect: R3-AU-24 | `W:Bright_Purity` 2676557 |
| Harkonar Scope | Sniper | +12s Combo Duration | sniper combo duration +12 s | always; outside aiming too since Update 38 (patch note). An older note on the page asks for a scoped player at the moment a stack runs out | combo timer (S) | sniper combo multiplier | 06 §7.2 | `W:Harkonar_Scope` 2647362 |
| Acid Shells | Sobek | Enemies explode on death, dealing 450 Corrosive Damage (+45% Enemy Max Health) in a 10m radius. | none: explosion of a killed enemy | on kill | 450 Corrosive + 45 % of health as Blast (18 % on Steel Path), × (1 + F) (S) | other enemies | 04 §6.2 (excluded) | `W:Acid_Shells` 2822071 |
| Shattering Justice | Sobek | +90% Status Chance +1 'Justice' | Status Chance +90 %; Justice effect | always | ΣSC_rel (S) | all | data line, 04 §5.1; radial effect: R3-AU-24 | `W:Shattering_Justice` 2702755 |
| Hata-Satya | Soma Prime | Each hit increases Critical Chance by 1.2%. Resets upon reloading or holstering. | Critical Chance +1.2 % per hit, cap +500 % (417 hits) | on hit; lost on reload, holster, form change | ΣCC_rel (S) | both forms; a form change resets it (S) | 04 §5.3 wrong, corrected by AC-40 | `W:Hata-Satya` 2657473 |
| Sequence Burn | Spectra | +20m Beam Range +1 'Sequence' | Beam length +20 m; Sequence effect | always | range limit only (S) | beam | data line, 06 §8.4; radial effect: R3-AU-24 | `W:Sequence_Burn` 2656926 |
| Directed Convergence | Supra | +100% Accuracy when Aiming | none: zoom or accuracy | – | – | – | – | `W:Directed_Convergence` 2800529 |
| Entropy Burst | Supra | +20 Final Status Chance +1 'Entropy' | Status Chance +20 points; Entropy effect | always | ΣSC_abs (S) | all | 02 §4.6; radial effect: R3-AU-24 | `W:Entropy_Burst` 2655028 |
| Focused Acceleration | Tetra | When Aiming: +80% Projectile Speed | Projectile Speed +80 % | while aiming | ΣPS: flight time only (R) | projectiles | missing (conditional line); no damage effect | `W:Focused_Acceleration` 2673620 |
| Kinetic Ricochet | Tetra | Shots now bounce up to 6x and travel 30% further. | 6 bounces, a projectile can hit one enemy again; range limit 100 m | always | extra hits (S), user count | primary fire | missing: R3-AU-30 | `W:Kinetic_Ricochet` 2673621 |
| Critical Precision | Tiberon | Burst Fire Only: Headshots increase Critical Chance by 10% up to 500%. Missing with all shots in a burst removes up to 100% of this bonus Critical Chance. | Critical Chance +10 % per headshot, cap +500 %; −100 points for a burst that misses | burst mode; lost when the mode changes | ΣCC_rel, per projectile (S) | burst fire | 04 §5.3; bucket now stated: R3-AU-27 | `W:Critical_Precision` 2805104 |
| Combat Reload | Tigris | If 5 pellets are headshots, increase reload speed by +120% for 3s. | Reload Speed +120 % for 3 s | 5 pellet headshots | ΣRL (R) | reload | 04 §5.3 | `W:Combat_Reload` 2729950 |
| Precision Strike | Tonkor | Hitting an enemy directly with the grenade increases Reload Speed by 150% for 5s. | Reload Speed +150 % for 5 s, refreshable | direct grenade hit | ΣRL (S) | reload | 04 §5.3 | `W:Precision_Strike` 2821309 |
| Rift Strike | Twin Basolk | Heavy attacks now step through the rift to attack enemies up to 25m away | none: movement only | – | – | – | – | `W:Rift_Strike` 2682581 |
| Skull Shots | Viper | On Headshot: 40% chance for Infinite Ammo for 2s | 40 % chance of infinite ammo for 2 s | on headshot | ammo (R) | primary fire | 06 §5.9 | `W:Skull_Shots` 2822088 |
| Stinging Truth | Viper | +40 Magazine Capacity +1 'Truth' | Magazine +40 rounds, flat; Truth effect | always | added after ΣMag (S) | primary fire | 06 §5.5; radial effect: R3-AU-24 | `W:Stinging_Truth` 2654945 |
| Lasting Purity | Vulkar | +60% Damage when Aiming +1 'Purity' | ×1.60 | while aiming | G (S) | all | 04 §3.2; radial effect: R3-AU-24 | `W:Lasting_Purity` 2728264 |
| Meticulous Aim | Vulkar | +105% Headshot Damage -45% Bodyshot Damage | headshot multiplier +105 %; other hits ×0.55, twice on Slash, Heat, Toxin and Blast procs | always | ΣHS; ΣBP (S) | direct hits and DoT | 02 §4.5; the DoT half is missing in 03: R3-AU-13 | `W:Meticulous_Aim` 2803276 |

### 2.2 Ability augments

| Mod | Ability of | Text at maximum rank | Effect on weapon damage | Trigger, duration | Place in the formula | Attacks it reaches | In our spec | Source |
|---|---|---|---|---|---|---|---|---|
| Fatal Teleport | Ash | Teleport Augment: Teleport will perform a Finisher on the target, dealing 200% Extra Damage. 50% of Energy cost is refunded on a kill. | none: replaced, not obtainable. succeeded by Teleport Rush in 38.5 (S) | – | – | – | – | `W:Fatal_Teleport` 2821663 |
| Rising Storm | Ash | Blade Storm Augment: Blade Storm attacks increase your Ability Combo Counter by 4. Passive: +10s Combo Duration | combo duration +10 s, not scaled; Blade Storm hits give 4 × Str more combo | always; Blade Storm | combo timer and combo count (S) | melee combo | 07 §6.4 | `W:Rising_Storm` 2821645 |
| Seeking Shuriken | Ash | Shuriken Augment: Hits expose weaknesses on enemies, reducing their Armor by 70% for 8s. | armor −70 % × Str for 8 s; several Shuriken add up | Shuriken hit | armor strip (S) | target armor | 04 §5.7, 05 §9.3; stacking: R3-AU-23 | `W:Seeking_Shuriken` 2821637 |
| Smoke Shadow | Ash | Smoke Screen Augment: Conceals allies within 15m and grants 150% Critical Chance while invisible. | Critical Chance +150 %, not Str-scaled | while cloaked by Smoke Screen | ΣCC_rel (S) | all weapons, archguns and exalted too | 04 §5.6 | `W:Smoke_Shadow` 2729728 |
| Tear Gas | Ash | Smoke Screen Augment: Blinds enemies within 4m for 3s. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Tear_Gas` 2588343 |
| Teleport Rush | Ash | Teleport Augment: Using Teleport increases Parkour Velocity by 30% for 12s. Executing a target with Teleport extends Smoke Screen's duration by 5s. Teleport Mercy Kills fully refresh the duration. | none: movement; a finisher or Mercy lengthens Smoke Screen, and with it the crit chance of Smoke Shadow | – | – | – | – | `W:Teleport_Rush` 2827712 |
| Ore Gaze | Atlas | Petrify Augment: Petrified enemies are scanned into the Codex and have a 25% chance to drop additional loot when killed. | none: loot or ammo | – | – | – | – | `W:Ore_Gaze` 2821660 |
| Path of Statues | Atlas | Landslide Augment: Leave a trail for 12s that petrifies enemies for 6s. | petrifies: +50 % damage taken, by the Petrify rule | enemies on the trail, 6 s | V, additive group (A) | target | as Petrify, 04 §5.7 | `W:Path_of_Statues` 2792010 |
| Rubble Heap | Atlas | Passive Augment: When above 1400 Rubble, Landslide costs no Energy, deals 2x Damage, and travels 2x faster. | Landslide deals +100 %, added to Strength; no weapon effect | above 1,400 Rubble | Strength term of Landslide (S) | Landslide only | missing; needed only if Landslide is modelled (01 §4.3) | `W:Rubble_Heap` 2809731 |
| Rumbled | Atlas | Rumblers Augment: Atlas becomes a Rumbler with Rock Armor that grants Overguard and absorbs up to 300% of damage to Max Health. | new attack: thrown boulders, 100 Impact and 75 Impact radial (3 m), × Str, modded by Landslide Fists, 35 % crit chance at 1.0x, 15 % status; the slam takes no mods | while Atlas is a Rumbler, other weapons unequipped | own attack record (S) | Landslide Fists | missing: R3-AU-38 | `W:Rumbled` 2837379 |
| Tectonic Fracture | Atlas | Tectonics Augment: Create up to 3 walls with 100% Health. Walls can no longer be turned into boulders. | none: ability damage only | – | – | – | – | `W:Tectonic_Fracture` 2680744 |
| Titanic Rumbler | Atlas | Rumblers Augment: Create a single rumbler with 300% Health and 400% Damage. Reactivating will cause him to slam the floor and knockdown enemies in 15m. | none: archwing or summons | – | – | – | – | `W:Titanic_Rumbler` 2793427 |
| Gaseous Quake | Banshee | Sound Quake Augment: Channel Gas Damage and Status Effect leaks with a 2.75x Damage Multiplier that increases every second on enemies in your sight. | 1 to 5 Gas statuses per pulse by distance, up to 10 | while channelled, no shooting | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Gaseous_Quake` 2834403 |
| Resonance | Banshee | Sonar Augment: Killing an enemy by shooting their Sonar's weak point will trigger another Sonar for 100% of its duration. | new Sonar spots on a weak-point kill | kill of a Sonar spot | none beyond Sonar (S) | as Sonar | as Sonar, 04 §5.6 | `W:Resonance` 2813420 |
| Resonating Quake | Banshee | Sound Quake Augment: Forgoes channeling to create a shockwave that deals 20x Damage at the epicenter, gradually weakening as it expands out. | none: replaced, not obtainable. succeeded by Gaseous Quake in 44 (S) | – | – | – | – | `W:Resonating_Quake` 2813254 |
| Savage Silence | Banshee | Silence Augment: Silence staggers enemies and Finisher damage is increased by 300% | finisher vulnerability +300 % × Str | silenced enemy | V on finishers, × Finishing Touch (S) | finishers | 04 §5.7, AC-49 | `W:Savage_Silence` 2821632 |
| Sonic Siphon | Banshee | Sonic Boom Augment: Gain armor for each enemy hit by Sonic Boom for 20s. | none: defence or healing | – | – | – | – | `W:Sonic_Siphon` 2814998 |
| Elusive Retribution | Baruuk | Elude Augment: Every attack Baruuk Eludes increases his Melee Attack Speed and Melee Critical Damage by 5% up to 6 stacks. Stacks last 6s. | Attack Speed and melee Critical Damage +5 % × Str per stack, 6 stacks | per dodged attack, 6 s | ΣAS, ΣCD_rel (A) | melee | AC-44 | `W:Elusive_Retribution` 2720494 |
| Endless Lullaby | Baruuk | Lull Augment: Performing a finisher on or killing a sleeping enemy will retrigger Lull for 100% of the remaining duration. Passive: +50% Lull Duration. | none: duration or reach. finisher vulnerability of Lull lasts longer (AC-49) | – | – | – | – | `W:Endless_Lullaby` 2676559 |
| Reactive Storm | Baruuk | Serene Storm Augment: Desert Wind is granted +250% Status Chance and changes its damage type to match enemy weaknesses. | Status Chance +250 % × Str; element by target | always on Desert Wind | ΣSC_rel; conversion (S) | Desert Wind | 01 §4.4, §4.10, AC-04 (element); the status chance is missing: R3-AU-35 | `W:Reactive_Storm` 2834872 |
| Razor Mortar | Caliban | Razor Gyre Augment: Groups enemies together, while Lethal Progeny's Ortholysts focus fire on those enemies with +70% Electricity Damage and Fire Rate for 6s. | none: archwing or summons | – | – | – | – | `W:Razor_Mortar` 2817713 |
| Afterburn | Chroma | Spectral Scream Augment: Upon deactivation, Chroma will launch an elemental projectile dealing 100 Damage for each second the ability was active, to a maximum of 500 Damage. | none: ability damage only | – | – | – | – | `W:Afterburn` 2823859 |
| Everlasting Ward | Chroma | Elemental Ward Augment: Allies that leave the radius will retain the effect for 100% of the remaining duration. | none: other players only | – | – | – | – | `W:Everlasting_Ward` 2655110 |
| Guardian Armor | Chroma | Vex Armor Augment: Chroma reduces the damage his squadmates within Affinity Range take by 75%. Squad kills restore 5% of his Health over 3s and increases Vex Armor duration by 1s. | none: other players only. extends Vex Armor by 1 s per kill | – | – | – | – | `W:Guardian_Armor` 2793497 |
| Guided Effigy | Chroma | Effigy Augment: Cast and hold to make Effigy move to your aim point. Deals 4000 Damage/s and restores 5 Energy for each enemy in its path. Roars on arrival, stunning nearby enemies. | none: archwing or summons | – | – | – | – | `W:Guided_Effigy` 2821671 |
| Vexing Retaliation | Chroma | Vex Armor Augment: Taking 150 Damage will trigger a 9m burst. Shield damage will cause a Puncture Status effect while Health damage will cause a Blast Status effect. | Puncture or Blast status around Chroma | after 150 damage taken | external status (T-43) | target within 9 m | T-43; PvE mod although flagged Conclave | `W:Vexing_Retaliation` 2832116 |
| Prismatic Companion | Citrine | Prismatic Gem Augment: The gem now attaches to your free-moving companion. Passive : +50% Prismatic Gem Duration. | none: duration or reach. Prismatic Gem duration × 1.5 | – | – | – | – | `W:Prismatic_Companion` 2815768 |
| Recrystalize | Citrine | Crystallize Augment: Enemies killed by crystalline growths stagger and spread the crystals to enemies within 16m. | spreads the crystals of Crystallize | kill of a crystallised enemy | as Crystallize (S) | as Crystallize | as Crystallize, 04 §5.6 | `W:Recrystalize` 2720498 |
| Rakhali's Charge | Dagath | Rakhali's Cavalry Augment: Dagath mounts her warhorse Rakhali. Trampling foes or Secondary kills while mounted increase Max Health by 15% and add 0.5% Life Steal for Dagath and her allies for 30s. | none: defence or healing. raises maximum health, an input of Dreadful Killshot and Necrophagic Vigor | – | – | – | – | `W:Rakhali's_Charge` 2839240 |
| Spectral Spirit | Dagath | Grave Spirit Augment: Immediately assume Spectral Form. 100% chance for weapons and abilities to apply Doom. Kills outside of Spectral Form decrease its cooldown by 1s. | every weapon hit applies Doom; the Critical Damage of Grave Spirit only in spectral form; no doubling of Phantom Wrath | only in the spectral form: 10 s × Dur, then 25 s cooldown, −1 s per kill; Doom itself stays 15 s × Dur | Doom: stores 35 % × Str of each hit, dealt as True damage (S) | all weapons | Doom missing: R3-AU-10 | `W:Spectral_Spirit` 2790188 |
| Noctua Swarm | Dante | Noctua Augment: Alternate Fire releases Paragrimms that swarm 8m around the point of aim for 15s, silencing enemies and stealing their Energy for allies. | zone: 500 × Str Slash per second with a forced Slash; weapon mods do not act | alternate fire of Noctua on a surface, 15 s | ability damage; external status (T-43) (S) | target in the zone | T-43 has no preset: R3-AU-34 | `W:Noctua_Swarm` 2822462 |
| Afterburner | Elytron | Core Vent Augment: Blast Damage ignites exhaust fumes for 12s. Enemies passing through the flames take 500 Heat Damage. | none: archwing or summons | – | – | – | – | `W:Afterburner` 2685295 |
| Exothermic | Ember | Inferno Augment: Enemies killed while under the effect of Inferno have a 15% chance to drop an energy orb. | none: energy economy | – | – | – | – | `W:Exothermic` 2676620 |
| Fireball Frenzy | Ember | Fireball Augment: Hold to cast will grant all allies within 15m an additional 100% Heat Damage to their attacks for 40s. | Heat +100 % × Str, does not combine | held cast, 40 s | E[HEA] (S) | weapons, not exalted | 04 §5.6 | `W:Fireball_Frenzy` 2821625 |
| Healing Flame | Ember | Fire Blast Augment: Each enemy hit heals by 25 to 50 depending on current Immolation level. With Ember, over healing grants you Overguard. | none: defence or healing | – | – | – | – | `W:Healing_Flame` 2824585 |
| Immolated Radiance | Ember | Immolation Augment: Allies within Affinity range will receive 50% of Immolation's Damage Reduction. | none: other players only | – | – | – | – | `W:Immolated_Radiance` 2729732 |
| Purifying Flames | Ember | Fire Blast Augment: Allies hit by the expanding ring of fire are cured of Status Effects and granted 4s of Status Immunity. | none: defence or healing | – | – | – | – | `W:Purifying_Flames` 2807834 |
| Calm & Frenzy | Equinox | Rest & Rage Augment: Killing an affected enemy causes the effect to spread to enemies within 5m for 100% of the remaining duration. | none: duration or reach. spreads Rage's vulnerability to others | – | – | – | – | `W:Calm_&_Frenzy` 2821661 |
| Duality | Equinox | Metamorphosis Augment: Equinox's other half breaks free for 10s, dealing 300% Damage. | a specter fights with your weapon at ×3 | 10 s | separate actor (S) | specter | 04 §3.1, AC-130 | `W:Duality` 2836876 |
| Energy Transfer | Equinox | Mend & Maim Augment: 100% of charge is conserved when switching between forms. | none: ability damage only | – | – | – | – | `W:Energy_Transfer` 2676564 |
| Peaceful Provocation | Equinox | Pacify & Provoke Augment: Pacify converts damage done to allies into an aura that slows enemies by 40%. Provoke converts damage done to enemies into 15% extra Ability Strength. | Ability Strength up to +15 % × Str, cap 30 % | Provoke active | Str (S) | all Str-scaled buffs | AC-42 | `W:Peaceful_Provocation` 2821658 |
| Push & Pull | Equinox | Metamorphosis Augment: Switching to Day-form staggers enemies within 6m and knocks them down when switching to Night-form. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Push_&_Pull` 2588087 |
| Chromatic Blade | Excalibur | Exalted Blade Augment: Exalted Blade's Damage Type changes depending on Excalibur's Emissive Color, and Status Chance is increased by 300%. | Exalted Blade changes element (not its slams); Status Chance +300 % × Str | always | conversion; ΣSC_rel (S) | Exalted Blade | 01 §4.4 (element); the status chance is missing: R3-AU-35 | `W:Chromatic_Blade` 2823003 |
| Furious Javelin | Excalibur | Radial Javelin Augment: Each enemy hit will increase Excalibur's Melee Damage by 15% for 16s. | melee × (1 + 0.15 × Str per enemy hit) | 16 s | G_F (S) | melee | 04 §3.1, AC-130 | `W:Furious_Javelin` 2821626 |
| Purging Slash | Excalibur | Slash Dash Augment: Allies in the path of Slash Dash have 4 debuffs removed and 70% Shields restored. | none: defence or healing | – | – | – | – | `W:Purging_Slash` 2825528 |
| Radiant Finish | Excalibur | Radial Blind Augment: Blinded enemies take 300% more Finisher Damage. | finisher vulnerability +300 % × Str | blinded enemy | V on finishers (S) | finishers | 04 §5.7, AC-49 | `W:Radiant_Finish` 2821653 |
| Signal Flare | Excalibur | Radial Blind Augment: Blinded enemies are marked on the Minimap for 12s. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Signal_Flare` 2588241 |
| Surging Dash | Excalibur | Slash Dash Augment: Each enemy hit during Slash Dash further increases your Melee Counter by 8. | +8 × Str combo per enemy hit by Slash Dash | cast | combo count (S) | melee combo | missing; combo input of 07 covers it | `W:Surging_Dash` 2821638 |
| Warrior's Rest | Excalibur Umbra | Passive Augment: Umbra's Ability Strength increases by +15% but he no longer fights independently alongside his Operator. | Ability Strength +15 % | always | Str (S) | Str-scaled buffs | AC-42 | `W:Warrior's_Rest` 2737605 |
| Biting Frost | Frost | Frost gains +200% Critical Chance and +200% Critical Damage against frozen enemies. | Critical Chance and Damage +200 % | target frozen by 10 Cold | ΣCC_rel, ΣCD_rel | all weapons | 04 §5.11, AC-140 | `W:Biting_Frost` 2729803 |
| Chilling Globe | Frost | Snow Globe Augment: Enemies that enter have a 50% chance to become frozen solid for 10s. | 10 Cold statuses, frozen for 10 s, 50 % chance | enemy crosses the globe | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Chilling_Globe` 2821649 |
| Cold Front | Frost | Snow Globe Augment: Snow Globe is now attached to Frost with a smaller radius while increasing your mobility. Kills on frozen enemies increase the Globe health by 4% per kill. | none: defence or healing | – | – | – | – | `W:Cold_Front` 2819937 |
| Freeze Force | Frost | Freeze Augment: Hold to cast will grant all allies within 15m an additional 100% Cold Damage to their attacks for 40s. | Cold +100 % × Str, does not combine | held cast, 40 s | E[COL] (S) | weapons, not exalted | 04 §5.6 | `W:Freeze_Force` 2821627 |
| Ice Wave Impedance | Frost | Ice Wave Augment: Create a frozen trail for 12 seconds. Enemies that touch it are inflicted with Cold Status every second. | 1 Cold status per second, at most 6 from the trail, none on Overguard | enemy on the trail, 12 s | external status (T-43) (S) | target | T-43; PvE mod although flagged Conclave | `W:Ice_Wave_Impedance` 2720511 |
| Icy Avalanche | Frost | Avalanche Augment: Allies within Affinity Range are coated in ice that grants 60 Overguard per enemy hit. Overguard increases by 20% of your Armor once per enemy. | none: defence or healing | – | – | – | – | `W:Icy_Avalanche` 2820338 |
| Mending Splinters | Gara | Splinter Storm Augment: For each target affected, Splinter Storm heals 15 Health/s. | none: defence or healing | – | – | – | – | `W:Mending_Splinters` 2821680 |
| Shattered Storm | Gara | Shattered Lash Augment: When Gara breaks her Mass Vitrify ring with Shattered Lash, enemies struck by the glass suffer Splinter Storm at 100% Strength. | puts Splinter Storm on enemies hit by the broken Mass Vitrify, at 100 % of the Strength | glass explosion | V +35 % × Str (S) | target | as Splinter Storm, 04 §5.7 | `W:Shattered_Storm` 2822122 |
| Spectrosiphon | Gara | Spectrorage Augment: Enemies that die within Spectrorage have a 50% chance to drop an Energy Orb. | none: energy economy | – | – | – | – | `W:Spectrosiphon` 2676566 |
| Blending Talons | Garuda | Seeking Talons Augment: Tap to perform a 9m AoE around Garuda. Garuda's Talons gain 100% additional Combo Count Chance when hitting targets affected by Slash Status. | Garuda Talons gain +100 % combo count chance | target with a Slash status | combo gain (S) | Garuda Talons | register §6 (weapon index) | `W:Blending_Talons` 2784639 |
| Blood Forge | Garuda | Bloodletting Augment: Garuda's equipped weapon is reloaded up to 100%. | reloads the held weapon at once | cast of Bloodletting | schedule: skips a reload; not a reload for reload-triggered effects (S) | held gun | 06 §13 (EC-06-34), out of continuous fire | `W:Blood_Forge` 2823694 |
| Dread Ward | Garuda | Dread Mirror Augment: Become unkillable for 8s when Dread Mirror kills a target by ripping its life force. | none: defence or healing | – | – | – | – | `W:Dread_Ward` 2821685 |
| Mach Crash | Gauss | Mach Rush Augment: Impact shockwave leaves behind a vacuum that sucks in enemies within 8m. | none: crowd control only | – | – | – | – | `W:Mach_Crash` 2720517 |
| Thermal Transfer | Gauss | Thermal Sunder Augment: Allies in range gain 75% bonus Elemental Damage for 30s. | Heat or Cold +75 % × Str; both together Blast +150 % × Str | 30 s in range | E[HEA], E[COL] or E[BLA] (S) | weapons, not exalted | 04 §5.6 | `W:Thermal_Transfer` 2820215 |
| Catapult | Grendel | Pulverize Augment: to launch Grendel in your aim direction. Costs 5. Crouch to slow down. | none: movement only | – | – | – | – | `W:Catapult` 2827588 |
| Gastro | Grendel | Regurgitate Augment: Regurgitated enemies bounce up to 3 times, creating gas clouds that last 8s and inflict nearby enemies with Gas Status Effect. | armor −75 % × Str per bounce, 3 bounces; 2 Gas statuses per bounce, Gas cloud | Regurgitate | armor strip (S); external status (T-43) | target | missing: R3-AU-23 | `W:Gastro` 2787199 |
| Gastroparesis | Grendel | Passive Augment: Each enemy consumed adds 15% Extra Gas Damage to Primary and Secondary Weapons | extra hit of Gas, 15 % per enemy eaten | enemies in the stomach | extra hit (S) | primary and secondary | 04 §5.6, §6.1 | `W:Gastroparesis` 2824873 |
| Gourmand | Grendel | Feast Augment: Instead of Energy, consumes 200 Health on cast. Glutton grants an additional 150 Armor per enemy. | none: energy economy | – | – | – | – | `W:Gourmand` 2729734 |
| Hearty Nourishment | Grendel | Nourish Augment: Clear Status Effects and gain 5s of Status Immunity for each victim in Grendel's stomach. | none: defence or healing | – | – | – | – | `W:Hearty_Nourishment` 2729735 |
| Cathode Current | Gyre | Cathode Grace Augment: Eliminating an enemy while Cathode Grace is active will release an additional discharge from Rotorswell with 200% Damage and extend its duration by the same amount. | none: duration or reach. its kills extend Cathode Grace (AC-44) | – | – | – | – | `W:Cathode_Current` 2796704 |
| Coil Recharge | Gyre | Coil Horizon Augment: Gyratory Sphere can be recalled. Enemies in its radius suffer 500 Electricity Damage and chain other enemies. Enemies pulled into detonation suffer additional discharges. | none: ability damage only | – | – | – | – | `W:Coil_Recharge` 2822168 |
| Conductive Sphere | Gyre | Arcsphere Augment: Projectiles that pass through Arcsphere have guaranteed Electricity Status Effect and +75% Electricity Damage. | Electricity +75 % × Str per field; Electricity status damage +75 % × Str once; 1 forced proc per field | shot through the field | E[ELE], A_sd,ELE, forced proc (S) | shots through the field; some explosive weapons get the Electricity but not the forced status | 04 §5.6, 02 §4.7.2; checked, see §5 | `W:Conductive_Sphere` 2826531 |
| Reverse Rotorswell | Gyre | Rotorswell Augment: 35% of damage received is redirected toward the instigator as Electricity Damage. | none: ability damage only | – | – | – | – | `W:Reverse_Rotorswell` 2811816 |
| Lasting Covenant | Harrow | Covenant Augment: Weak Point kills increase Critical Chance bonus duration by 3s. | none: duration or reach. Covenant lasts 3 s × Dur longer per weak-point kill, up to three times its duration | – | – | – | – | `W:Lasting_Covenant` 2813508 |
| Tribunal | Harrow | Condemn Augment: Other players will trigger 100% of the effects of Penance and Thurible when attacking chained enemies. | none: other players only | – | – | – | – | `W:Tribunal` 2731697 |
| Warding Thurible | Harrow | Thurible Augment: Allies in range take 50% less Damage while channeling Thurible and grant 1.0 additional Energy charge whenever damaged. | none: defence or healing | – | – | – | – | `W:Warding_Thurible` 2821679 |
| Aegis Gale | Hildryn | Aegis Storm Augment: Balefire has an Alternate Fire during Aegis Storm. The blast deals 15% of Hildryn's Max Shield as additional damage. | alternate fire of Balefire: volley of 4 shots of 500 × Str + 15 % × Str of maximum shields | during Aegis Storm | base damage before mods (S) | new Balefire attack | missing: R3-AU-16 | `W:Aegis_Gale` 2788462 |
| Balefire Surge | Hildryn | Balefire Augment: Fully charged direct hits restore 250 Shield to Hildryn. Impact with Nullifier Shields will destroy them and restore 750 Shield. | none: defence or healing | – | – | – | – | `W:Balefire_Surge` 2773684 |
| Blazing Pillage | Hildryn | Pillage Augment: Enemies affected by Haven will be set ablaze for 200 Heat Damage and restore 50 additional Shields to Hildryn. | 1 Heat status and 200 Heat damage | Pillage hits an enemy with Haven | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Blazing_Pillage` 2729740 |
| Corroding Barrage | Hydroid | Tempest Barrage Augment: Each projectile has a 100% chance of inflicting a Corrosive Status Effect. Tempest Barrage gains 100% Ability Strength. | none: replaced, not obtainable. succeeded by Viral Tempest in 34 (S) | – | – | – | – | `W:Corroding_Barrage` 2609962 |
| Curative Undertow | Hydroid | Undertow Augment: Allies can stand in the pool to regain 30% Health every 1.5s. Hydroid will restore 10% Health. | none: defence or healing | – | – | – | – | `W:Curative_Undertow` 2821633 |
| Pilfering Swarm | Hydroid | Tentacle Swarm Augment: Enemies held by tentacles have a 100% chance at additional drops. | none: loot or ammo | – | – | – | – | `W:Pilfering_Swarm` 2676570 |
| Tidal Impunity | Hydroid | Tidal Surge Augment: Clears Status Effects and grants 12s of Status Immunity for yourself and allies that come in contact with it. Reduces Tidal Surge's Energy cost to 15. | none: defence or healing | – | – | – | – | `W:Tidal_Impunity` 2821639 |
| Desiccation's Curse | Inaros | Desiccation Augment: Killing a blinded enemy with a Finisher has a 100% chance to summon a Swarm Kavat that will spread Scarab Swarm. Maximum Swarm Kavats +2. | none: archwing or summons | – | – | – | – | `W:Desiccation's_Curse` 2791305 |
| Elemental Sandstorm | Inaros | Sandstorm Augment: Sandstorm gains 50% Ability Range and has a 100% chance of inflicting Status Effects based on the Damage Types on the equipped Melee Weapon. | statuses of the held melee weapon's damage types, 1 per 100 % × Str, one type per trigger | enemies that Sandstorm can lift | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Elemental_Sandstorm` 2802052 |
| Negation Armor | Inaros | Scarab Shell Augment: When Inaros takes fatal damage, he consumes Scarab Shell to heal with a brief invulnerability that ends with a deadly Slash Status Effect. Cooldown 30s. | none: defence or healing | – | – | – | – | `W:Negation_Armor` 2825915 |
| Negation Swarm | Inaros | Scarab Swarm Augment: Scarab Armor protects Inaros from Status Effects, consuming 3% Bonus Armor for each effect resisted. | none: replaced, not obtainable. succeeded by Negation Armor in 35.5 (S) | – | – | – | – | `W:Negation_Swarm` 2655117 |
| Cold Snap | Itzal | Cosmic Crush Augment: The black hole saps the area of heat, freezing enemies in range. Enemies near the black hole are completely frozen for 5s. | none: archwing or summons | – | – | – | – | `W:Cold_Snap` 2680936 |
| Concentrated Arrow | Ivara | Artemis Bow Augment: Fires a single arrow with +25% Base Critical Chance on full charge, additional +50% Chance and explodes in a 7m radius on Weak Points. Removes Punch Through. | Artemis Bow: 1 arrow; +25 % base crit chance when charged; +50 points and a 500 × Str Blast explosion on a weak point | always | attack record; CC0; ΣCC_abs (S) | Artemis Bow | 02 §4.2, 04 §2.14; AC-68 | `W:Concentrated_Arrow` 2821676 |
| Empowered Quiver | Ivara | Quiver Augment: Dashwire grants allies 100% Critical Damage. Cloak arrow has a 100% chance to prevent Status Effects. | Critical Damage +100 % × Str, Strength read at the cast | standing on the Dashwire | ΣCD_rel, with Vital Sense (S) | all weapons | 04 §5.11; bucket now stated: R3-AU-27 | `W:Empowered_Quiver` 2837996 |
| Infiltrate | Ivara | Prowl Augment: Ivara is able to bypass laser barriers and gains 25% Movement Speed. | none: movement only | – | – | – | – | `W:Infiltrate` 2821666 |
| Piercing Navigator | Ivara | Navigator Augment: Each hit increases the projectile's Critical Chance by 50% up to a max of 250%. +3 Projectile Punch Through. | +50 points of crit chance per hit, cap +250 | projectile steered by Navigator | ΣCC_abs (S) | that projectile | 04 §5.3, 02 §4.2 | `W:Piercing_Navigator` 2805151 |
| Power of Three | Ivara | Quiver Augment: Quiver fires three arrows and consumes 20 more Energy. | none: duration or reach. three Quiver arrows | – | – | – | – | `W:Power_of_Three` 2806510 |
| Jade's Judgment | Jade | Light's Judgment Augment: Enemies damaged by the well have a 5% chance per hit to spawn a Jade Light above them, damaging them for 3s. | 1 Heat status per beam hit, every 0.5 s | 5 % × Str chance per tick of Light's Judgment, 3 s | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Jade's_Judgment` 2823392 |
| Accumulating Whipclaw | Khora | Whipclaw Augment: Hitting 3 enemies will grant a 35% stacking Damage Bonus to subsequent Whipclaws. Bonus will decay after 10s. | Whipclaw +35 % per cast that hits 3 enemies, cap +350 %, added to Strength | 10 s, then −2.5 % per second | Strength term of Whipclaw (S) | Whipclaw | 01 §4.3 | `W:Accumulating_Whipclaw` 2821681 |
| Pilfering Strangledome | Khora | Strangledome Augment: Enemies held in Strangledome have a 65% chance of dropping additional loot. | none: loot or ammo | – | – | – | – | `W:Pilfering_Strangledome` 2687913 |
| Venari Bodyguard | Khora | Venari Augment: Venari dies in Khora's place. Recovery timer increased to 150s. Killing enemies decreases the timer by 4s. | none: defence or healing | – | – | – | – | `W:Venari_Bodyguard` 2827375 |
| Kumihimo Loading | Koumei | Kumihimo Augment: 6 kills with weapons affected by Koumei's Passive give a loaded die that always rolls 6. Hold to cast empowered Kumihimo and consume all dice. | none: ability damage only | – | – | – | – | `W:Kumihimo_Loading` 2792165 |
| Omikuji's Fortune | Koumei | Omikuji Augment: Reduce Omikuji's Cooldown by 4s when you kill an enemy with the weapon affected by Koumei's Passive. | none: duration or reach. shorter cooldown of Omikuji | – | – | – | – | `W:Omikuji's_Fortune` 2673300 |
| Volatile Recompense | Kullervo | Recompense Augment: Daggers whirl in a ring around Kullervo for 25s, slashing nearby foes and dealing Blast Damage and Status Effect before returning to the ring. | 1 Blast status per dagger hit; combo per hit | 25 s | external status (T-43); combo (S) | target, melee combo | T-43 has no preset: R3-AU-34 | `W:Volatile_Recompense` 2801691 |
| Wrath of Ukko | Kullervo | Storm of Ukko Augment: Wrathful Advance moves the storm of daggers to the teleportation location and increases its duration by 6s. | none: ability damage only | – | – | – | – | `W:Wrath_of_Ukko` 2720486 |
| Lingering Transmutation | Lavos | Transmutation Probe Augment: Probe returns to cast position after reaching max range, and remains nearby for 15s. Recall Probe by recasting. Recast again to end. | none: ability damage only | – | – | – | – | `W:Lingering_Transmutation` 2730131 |
| Swift Bite | Lavos | Ophidian Bite Augment: Reduce Ability Cooldowns by 4s when at least 4 enemies are hit. Ophidian Bite is granted 30% additional Ability Range. | none: duration or reach. shorter cooldowns | – | – | – | – | `W:Swift_Bite` 2729750 |
| Valence Formation | Lavos | Passive Augment: Casting an Ability imbued with extra Elemental Damage applies that Element as a 200% bonus to your weapons with guaranteed Status for 20s. | Element +200 %, does not combine; **every hit has one guaranteed status of it** | 20 s × Dur after an imbued cast | E[elem]; forced proc (S) | all weapons, every pellet; not the tether of Ferrox, not the explosion of Concealed Explosives | 04 §5.6; the forced proc is missing: R3-AU-19 | `W:Valence_Formation` 2837893 |
| Cataclysmic Continuum | Limbo | Cataclysm Augment: Duration increased by 1s for each enemy killed. | none: duration or reach | – | – | – | – | `W:Cataclysmic_Continuum` 2655061 |
| Rift Haven | Limbo | Banish Augment: Allies banished to the rift will have 25% of their Maximum Health restored every second. | none: defence or healing | – | – | – | – | `W:Rift_Haven` 2815937 |
| Rift Torrent | Limbo | Rift Surge Augment: Limbo deals 30% Extra Damage for each enemy affected by Rift Surge while in the rift. | Damage +30 % × Str per enemy in Rift Surge | Limbo in the Rift | A (S) | all weapons | 04 §5.6 | `W:Rift_Torrent` 2838951 |
| Damage Decoy | Loki | Decoy Augment: Decoy can be cast on enemies. Enemies who attack that decoy receive 5 random Status Effects, and the reflected damage is increased by 350%. | 5 random statuses on enemies that attack the decoy | enemy attacks | external status (T-43) (S) | others, rarely the target | T-43 has no preset: R3-AU-34 | `W:Damage_Decoy` 2729753 |
| Deceptive Bond | Loki | Decoy Augment: 50% of damage Loki takes is transferred to Decoy, and vice versa. | none: defence or healing | – | – | – | – | `W:Deceptive_Bond` 2769827 |
| Hushed Invisibility | Loki | Invisibility Augment: Weapon noise is reduced by 100% while invisible. | none: noise only | – | – | – | – | `W:Hushed_Invisibility` 2659245 |
| Irradiating Disarm | Loki | Radial Disarm Augment: Enemies will be affected by Radiation Status for 9s | none: the enemies are confused, without a Radiation status (S) | – | – | – | – | `W:Irradiating_Disarm` 2773230 |
| Safeguard Switch | Loki | Switch Teleport Augment: Switch with an enemy for 3s invulnerability. Switch with an ally to give ally 6s invulnerability. Switch also removes negative status effects on Loki and allies. | none: defence or healing | – | – | – | – | `W:Safeguard_Switch` 2821629 |
| Savior Decoy | Loki | Decoy Augment: If Loki takes fatal damage, Decoy absorbs the damage and swaps locations. Also increases Casting Speed of Decoy by 50% | none: defence or healing | – | – | – | – | `W:Savior_Decoy` 2695137 |
| Counter Pulse | Mag | Polarize Augment: Enemy weapons are jammed and robotics are disabled for 4s when hit by Polarize. | none: robots sleep, open to stealth and finisher hits | – | – | – | – | `W:Counter_Pulse` 2821675 |
| Fracturing Crush | Mag | Crush Augment: Crush gains +50% casting speed. The armor of surviving enemies decreases by 75% and they are unable to move for 7s. | armor −75 % × Str, permanent | Crush hit | armor strip (S) | target armor | 04 §5.7 | `W:Fracturing_Crush` 2824323 |
| Greedy Pull | Mag | Pull Augment: Adds 100% chance to pull pickups towards Mag. | none: loot or ammo | – | – | – | – | `W:Greedy_Pull` 2829259 |
| Magnetized Discharge | Mag | Magnetize Augment: Recast on the target to detonate. Enemies hit have a 50% chance to be disarmed. Passive: +45% Magnetize Range. | none: ends Magnetize by hand | – | – | – | – | `W:Magnetized_Discharge` 2821673 |
| Sapping Reach | Mag | Pull Augment: Steals up to 25 Energy from the target. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Sapping_Reach` 2610094 |
| Shield Overload | Mag | Polarize Augment: Increases the time for the target's Shields to regenerate by 9s. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Shield_Overload` 2610095 |
| Shield Transference | Mag | Shield Polarize Augment - Mag gains 50% overshields from depleted enemy shields. | none: replaced, not obtainable. succeeded by Counter Pulse in 22.12 (S) | – | – | – | – | `W:Shield_Transference` 2657868 |
| Ballistic Bullseye | Mesa | Ballistic Battery Augment: The shot gains a +50% Final Critical Chance bonus, based on the amount charged. | up to +50 points × Str of crit chance | the charged shot, all its projectiles | ΣCC_abs (S); on beams × multishot | guns and most melee | 04 §5.6; beams and melee: R3-AU-21 | `W:Ballistic_Bullseye` 2782434 |
| Mesa's Waltz | Mesa | Peacemaker Augment: Mesa can move at 50% Speed while using Peacemaker. | none: movement only | – | – | – | – | `W:Mesa's_Waltz` 2820684 |
| Muzzle Flash | Mesa | Shooting Gallery Augment: After 6 kill assists by a player with Shooting Gallery, Mesa's next shot will blind enemies within 12m for 6s. | none: crowd control only | – | – | – | – | `W:Muzzle_Flash` 2821640 |
| Staggering Shield | Mesa | Shatter Shield Augment: Reflected bullets have a chance to stagger enemies. The base 50% chance increases with power strength. | 1 Impact status | reflected bullet, 50 % × Str chance | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Staggering_Shield` 2729765 |
| Explosive Legerdemain | Mirage | Sleight of Hand Augment: Ammo and Orbs pickups are turned into proximity mines that deal 1000 Damage with a 100% Status Chance. | 1 Cold, Toxin, Electricity or Heat status by the kind of pickup | mine, 100 % status chance | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Explosive_Legerdemain` 2822320 |
| Hall of Malevolence | Mirage | Hall of Mirrors Augment: The damage of your doppelgangers is increased by 5% every time you kill an enemy. | holograms deal ×1.5 at 10 kills | kills, until Hall of Mirrors ends | factor on the holograms (S) | copies of your attacks | missing: R3-AU-17 | `W:Hall_of_Malevolence` 2659191 |
| Prism Guard | Mirage | Prism Augment: Prism follows above Mirage. Duration changed to 4s. | none: duration or reach | – | – | – | – | `W:Prism_Guard` 2799700 |
| Total Eclipse | Mirage | Eclipse Augment: While active, allies within 15m benefit from Eclipse. | Solar Eclipse also for allies, companions and holograms | in 15 m | G_F of the receiver (S) | allies, holograms | 04 §5.6; holograms: R3-AU-17 | `W:Total_Eclipse` 2729767 |
| Creeping Terrify | Nekros | Terrify Augment: Affected enemies have 60% reduced Movement Speed. | none: crowd control only. the armor strip is Terrify's own | – | – | – | – | `W:Creeping_Terrify` 2821665 |
| Despoil | Nekros | Desecrate Augment: No longer consumes Energy, but consumes 10 Health per corpse instead. | none: energy economy | – | – | – | – | `W:Despoil` 2676656 |
| Discharge Strike | Nekros | Soul Punch Augment: Depletes up to 25 Energy from the target. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Discharge_Strike` 2610088 |
| Shield of Shadows | Nekros | Shadows of the Dead Augment: Each Shadow within 50m take 6% of the Damage done to Nekros in his stead. | none: defence or healing | – | – | – | – | `W:Shield_of_Shadows` 2821655 |
| Soul Survivor | Nekros | Soul Punch Augment: Use on a downed ally to revive them with 30% Health. | none: defence or healing | – | – | – | – | `W:Soul_Survivor` 2821634 |
| Divine Retribution | Nezha | Divine Spears Augment: Status Effects spread to all speared enemies. Spear explosions scale by 1.5x of remaining Slash, Toxin and Heat Status Effects. Base Radius is 14m. | spreads statuses between speared enemies; the pull-out deals the rest of Slash, Toxin and Heat × 1.5 | Divine Spears | DoT rule (S) | speared target | 03 §9.7 | `W:Divine_Retribution` 2824860 |
| Pyroclastic Flow | Nezha | Fire Walker Augment: Accumulate 250% of the damage Fire Walker deals, unleashing it in a trail of fire that lasts 10s. | 1 guaranteed Heat status | trail of fire, 10 s | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Pyroclastic_Flow` 2821670 |
| Reaping Chakram | Nezha | Blazing Chakram Augment: Each enemy hit increases the ring's Damage by 2x and the chance for enemies to drop Health Orbs on death by +0.25x. | none: ability damage only. the vulnerability is Blazing Chakram's own | – | – | – | – | `W:Reaping_Chakram` 2658351 |
| Safeguard | Nezha | Warding Halo Augment: Can now be cast on allies with 50% effectiveness. | none: other players only | – | – | – | – | `W:Safeguard` 2655067 |
| Ward Recovery | Nezha | Warding Halo Augment: 50% of the casting cost returned based on how much protection is left. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Ward_Recovery` 2610097 |
| Abundant Mutation | Nidus | Passive Augment: Nidus gains an additional 300 max stacks of Mutation. Undying has a 30s cooldown. | none: defence or healing | – | – | – | – | `W:Abundant_Mutation` 2823870 |
| Insatiable | Nidus | Ravenous Augment: Nidus has a chance for additional Mutation stacks while in the infestation. The base 60% chance increases with power strength, and multiple stacks are possible above 100%. | none: duration or reach. faster Mutation stacks | – | – | – | – | `W:Insatiable` 2729774 |
| Larva Burst | Nidus | Larva Augment: Reactivate Larva to detonate and deal 600 Toxin Damage in a 8m radius. This damage and Status Effect stacks for every enemy grabbed by the Larva. | 1 Toxin status per enemy that Larva held | detonation | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Larva_Burst` 2821674 |
| Parasitic Vitality | Nidus | Parasitic Link Augment: Nidus and any ally he's bound to gain 4% Max Health per Mutation during Parasitic Link. | none: defence or healing | – | – | – | – | `W:Parasitic_Vitality` 2823874 |
| Teeming Virulence | Nidus | Virulence Augment: Hitting 4 enemies with Virulence grants 200% Primary Weapon Critical Chance for 15s. | Critical Chance +200 % × Str | 4 enemies hit by Virulence, 15 s | ΣCC_rel (S) | primary, not archguns | AC-44 | `W:Teeming_Virulence` 2821684 |
| Reroot Rampage | Nokko | Reroot Augment: Collecting Reroot orbs summons additional Sprodlings inflicting 250 Toxin Damage with increased Critical Chance each hit. | none: ability damage only | – | – | – | – | `W:Reroot_Rampage` 2817978 |
| Antimatter Absorb | Nova | Antimatter Drop Augment: Absorbs enemy bullets within 5m, increasing the power of the explosion from Nova's particle of antimatter. | none: ability damage only | – | – | – | – | `W:Antimatter_Absorb` 2831809 |
| Antimatter Mine | Nova | Antimatter Drop Augment: Creates a fully charged stationary orb that explodes after 6s or within enemy proximity. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Antimatter_Mine` 2609797 |
| Escape Velocity | Nova | Worm Hole Augment: Allies that travel through wormhole gain a 50% Speed bonus for 7s. | none: movement only | – | – | – | – | `W:Escape_Velocity` 2807809 |
| Molecular Fission | Nova | Molecular Prime Augment: Enemies hit by Null Stars are primed. When killed, primed enemies will restore a Null Star charge and have a 100% chance of restoring two. | Null Star particles apply Molecular Prime | particle hit | V +100 % (S) | target | as Molecular Prime, 04 §5.7 | `W:Molecular_Fission` 2824806 |
| Neutron Star | Nova | Null Star Augment: Particles deal 240 Heat Damage with guaranteed Status effect in 8m. On recast, remaining particles seek out enemies with doubled search radius. | 1 guaranteed Heat status per particle, and a Blast status (possibly a bug) | Null Star particle hit | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Neutron_Star` 2835653 |
| Assimilate | Nyx | Absorb Augment: Nyx can use weapons during Absorb and its duration is infinite, but it consumes 6.5 Energy/s and its area of effect is halved. | ally shots through the sphere deal ×2 Critical Damage, not on top of Electric Shield; Nyx may shoot, without the bonus | while channelled | field crit multiplier (S) | shots of **allies** | 04 §5.6, 02 §4.3 | `W:Assimilate` 2817707 |
| Chaos Sphere | Nyx | Chaos Augment: Enemies entering the Effect Range will be inflicted with Chaos. Effect Range lasts for 50% of the ability duration and shrinks over time. | 10 Radiation statuses | enemy enters the sphere | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Chaos_Sphere` 2676580 |
| Mind Freak | Nyx | Mind Control Augment: Controlled target inflicts +1000% Damage and gains +25% Movement and Attack Speed. | none: archwing or summons | – | – | – | – | `W:Mind_Freak` 2795409 |
| Pacifying Bolts | Nyx | Psychic Bolts Augment: Throw an additional 3 force bolts with guaranteed Radiation Status Effect. Enemies struck are confused for 10s. | 1 Radiation status per bolt, also on Overguard | Psychic Bolts, 10 s | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Pacifying_Bolts` 2821630 |
| Singularity | Nyx | Absorb Augment: Create a ring every 3s that drags in enemies at 15m/s. | none: crowd control only | – | – | – | – | `W:Singularity` 2651829 |
| Defiled Reckoning | Oberon | Reckoning Augment: Health Orbs become unusable by enemies for 10s. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Defiled_Reckoning` 2610087 |
| Hallowed Eruption | Oberon | Hallowed Ground Augment: Reactivate to deal all Remaining Damage and Radiation Status. Passive: +200% Hallowed Ground Duration. | 1 Radiation status | detonation | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Hallowed_Eruption` 2825443 |
| Hallowed Reckoning | Oberon | Reckoning Augment: Reckoning gains +40% range. A 3m radius around each affected enemy grants bonus armor to allies and deals 300 damage per second to enemies. | 1 Radiation status per second in the zone | zone | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Hallowed_Reckoning` 2790948 |
| Phoenix Renewal | Oberon | Renewal Augment: Taking fatal damage while under the effects of Renewal will instead Heal you or allies to 50% Health. This effect triggers only once for each ally every 60s. | none: defence or healing | – | – | – | – | `W:Phoenix_Renewal` 2817128 |
| Smite Infusion | Oberon | Smite Augment: Hold to cast will grant all allies within 15m an additional 100% Radiation Damage to their attacks for 40s. | Radiation +100 % × Str, does not combine | held cast, 40 s | E[RAD] (S) | weapons, not exalted | 04 §5.6 | `W:Smite_Infusion` 2817135 |
| Conductor | Octavia | Resonator Augment: Reactivate the ability to command Resonator to move to your aim point at 150% Speed. | none: duration or reach. moves the Resonator | – | – | – | – | `W:Conductor` 2729781 |
| Partitioned Mallet | Octavia | Mallet Augment: Create an additional Mallet with 20% reduced range. | none: ability damage only | – | – | – | – | `W:Partitioned_Mallet` 2676585 |
| Energy Field | Odonata | Energy Shell Augment: Energy Shell applies to allies within 140m. | Energy Shell also for allies in 140 m | in range | as Energy Shell | allies | as Energy Shell, 04 §5.6 | `W:Energy_Field` 2807311 |
| Brood's Oversurge | Oraxia | Widow's Brood Augment: Scuttlers are galvanized with Electricity. Hold to direct all Scuttlers at the aimed target, inflicting 2000 Electricity Damage and Status Effect in a radius. | 1 Electricity status | directed Scuttlers | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Brood's_Oversurge` 2822172 |
| Repair Dispensary | Protea | Dispensary Augment: Dispensary also creates pick ups that heal companions for 20% of their maximum health and reduce their incapacitation timer by 12 sec. | none: defence or healing | – | – | – | – | `W:Repair_Dispensary` 2817448 |
| Temporal Artillery | Protea | Blaze Artillery Augment : When Temporal Anchor is activated, one existing Artillery unit will attach to Protea, halting its duration countdown. Max combo count is 20x. | none: ability damage only | – | – | – | – | `W:Temporal_Artillery` 2772631 |
| Temporal Erosion | Protea | Temporal Anchor Augment: While Temporal Anchor is active, each strike of Grenade Fan and Blaze Artillery strips 10% Armor from enemies. | armor −10 % × Str per hit of Grenade Fan and Blaze Artillery | Temporal Anchor active | armor strip (S) | target armor | 04 §5.7 | `W:Temporal_Erosion` 2729782 |
| Fused Crucible | Qorvex | Crucible Blast Augment: Becomes a channeled ability consuming 20 Energy/s that ramps up. While active Chyrinka Pillars trigger chain reactions and their duration is frozen. Mobility is greatly reduced. | none: ability damage only | – | – | – | – | `W:Fused_Crucible` 2804300 |
| Wrecking Wall | Qorvex | Containment Wall Augment: Strip 50% of armor and shields from struck enemies. Hitting 5 or more enemies will restart the duration of any Chyrinka Pillars and empower them. | armor and shields −50 % × Str | both walls hit | armor strip; shield strip (S) | target | AC-135 | `W:Wrecking_Wall` 2794819 |
| Blinding Reave | Revenant | Reave Augment: Reave gains +40% range and enemies are blinded by its fog for 10s. | none: crowd control only | – | – | – | – | `W:Blinding_Reave` 2821683 |
| Mesmer Shield | Revenant | Mesmer Skin Augment: Revenant receives +50% Mesmer Skin Strength and allies within Affinity Range are granted a maximum of 5 charges. | none: defence or healing | – | – | – | – | `W:Mesmer_Shield` 2676665 |
| Thrall Pact | Revenant | Enthrall Augment: Gain +25% Primary Weapon Damage for each active Thrall. | Damage +25 % × Str per thrall | user count | A (S) | primary | AC-44 | `W:Thrall_Pact` 2729784 |
| Iron Shrapnel | Rhino | Iron Skin Augment: Recasting Iron Skin will cause it to detonate, dealing 100% of its remaining Health as Puncture Damage, and knocking down enemies. | none: ability damage only. with a Puncture blast | – | – | – | – | `W:Iron_Shrapnel` 2807952 |
| Ironclad Charge | Rhino | Rhino Charge Augment: Each enemy hit increases Rhino's Armor Rating by 50% for 10s. | none: defence or healing | – | – | – | – | `W:Ironclad_Charge` 2729786 |
| Piercing Roar | Rhino | Roar Augment: Roar gains +40% range. Enemies within 25m are knocked down and suffer 5 stacks of Puncture Status. | 5 Puncture statuses: +25 points of crit chance | Roar cast, enemies in 25 m | external status (T-43) (S) | target; not radial hits | T-43, AC-139 | `W:Piercing_Roar` 2790952 |
| Reinforcing Stomp | Rhino | Rhino Stomp Augment: Iron Skin Health is replenished by 4% for each enemy affected. | none: defence or healing | – | – | – | – | `W:Reinforcing_Stomp` 2658892 |
| Contagion Cloud | Saryn | Toxic Lash Augment: Create 5m toxic clouds, dealing 300 Toxin Damage/s for 12s with every kill. Damage is twice as strong for Melee kills. | none: ability damage only | – | – | – | – | `W:Contagion_Cloud` 2821657 |
| Regenerative Molt | Saryn | Molt Augment: After casting Molt, Saryn regenerates 50 Health/s for 10s. | none: defence or healing | – | – | – | – | `W:Regenerative_Molt` 2821641 |
| Revealing Spores | Saryn | Spores Augment: Infected enemies within 40m appear on the minimap. +40 Enemy Radar. | none: codex or scanning | – | – | – | – | `W:Revealing_Spores` 2804811 |
| Venom Dose | Saryn | Spores Augment: Hold to cast will grant all allies within 15m an additional 100% Corrosive Damage to their attacks for 40s. | Corrosive +100 % × Str, does not combine | held cast, 40 s | E[COR] (S) | weapons, not exalted | 04 §5.6 | `W:Venom_Dose` 2821628 |
| Dark Propagation | Sevagoth | Sow Augment: Enemies killed while inflicted with Sow spread its effect in a 15m radius. Shadow's Death Harvest also inflicts Sow. | none: ability damage only | – | – | – | – | `W:Dark_Propagation` 2775515 |
| Shadow Haze | Sevagoth | Reap Augment: Increase Critical Chance by 50% on enemies inflicted with Death Harvest. A new Shadow emerges from those enemies when they perish. Limit of 3 Shadows. | +50 points × Str of crit chance | target under Reap or Death's Harvest | ΣCC_abs (S) | direct hits only, **not radial attacks**; amps too | 04 §5.6; radial exclusion missing: R3-AU-20 | `W:Shadow_Haze` 2816291 |
| Axios Javelineers | Styanax | Axios Javelin Augment: A pair of Styanax Specters spawn to throw javelins, creating vortexes on impact. Impale an enemy to increase vortex duration by 5s. | none: crowd control only | – | – | – | – | `W:Axios_Javelineers` 2729799 |
| Intrepid Stand | Styanax | Final Stand Augment: Each javelin that damages an enemy grants 60 Overguard to Styanax and 30 Overguard to his allies within Affinity Range. | none: defence or healing | – | – | – | – | `W:Intrepid_Stand` 2792227 |
| Tharros Lethality | Styanax | Tharros Strike Augment: Increases Critical Damage by 100% on enemies you hit. Critical Damage bonus is doubled for Spearguns. | Critical Damage +100 % × Str, ×2 for spearguns | enemy hit by Tharros Strike, 10 s | ΣCD_rel (S) | all weapons | AC-44 | `W:Tharros_Lethality` 2815090 |
| Rhythm Guard | Temple | Passive Augment: Gain 100 Overguard when using an Ability on the Backbeat. Amount doubles up to 1600 per Beat, but resets if the Beat is missed. | none: defence or healing | – | – | – | – | `W:Rhythm_Guard` 2812275 |
| Beguiling Lantern | Titania | Lantern Augment: Attracted enemies take 100% more Weapon Damage. | weapon damage vulnerability +100 % × Str; not on DoT except Blast; not on Overguard (bug) | enemy drawn to the Lantern | V (S) | weapon hits | 04 §5.7, AC-49, 10 §3.3 | `W:Beguiling_Lantern` 2822252 |
| Razorwing Blitz | Titania | Razorwing Augment: Flight Speed increased by 25% and Fire Rate increased by 25% for 8s when using abilities. Stacks up to 4x. | Fire Rate and Attack Speed +25 % × Str per cast, 4 stacks | 8 s per cast in Razorwing | ΣFR, ΣAS (S) | Dex Pixia, Diwata | AC-44 | `W:Razorwing_Blitz` 2821572 |
| Spellbound Harvest | Titania | Spellbind Augment: Hitting at least 4 enemies with Spellbind grants Titania 50. The next cast has +40% Ability Range. | none: energy economy | – | – | – | – | `W:Spellbound_Harvest` 2773261 |
| Abating Link | Trinity | Link Augment: Reduces Armor Rating by 60% on enemies targeted by Link. | armor −60 % × Str, only while linked | Link | armor strip (S) | linked target | 04 §5.7, 05 §9.3; ends with the link: R3-AU-23 | `W:Abating_Link` 2821642 |
| Champion's Blessing | Trinity | Blessing Augment: Gain Primary and Secondary Critical Chance for 30s for each percent you heal on allies up to 350%. | Critical Chance up to +350 % | 30 s after healing allies | ΣCC_rel (S) | primary and secondary | 04 §5.6 | `W:Champion's_Blessing` 2838906 |
| Pool of Life | Trinity | Well of Life Augment: On death, marked enemies will drop 4 Health Orbs with a 100% chance of dropping an Energy Orb. | none: energy economy | – | – | – | – | `W:Pool_of_Life` 2821635 |
| Vampire Leech | Trinity | Energy Vampire Augment: Excess Energy replenishes Shields by 225%. | none: defence or healing. shields raise Styanax-type inputs only | – | – | – | – | `W:Vampire_Leech` 2699058 |
| Infernum | Uriel | Infernalis Augment: Release Fireballs for 1500 Heat Damage with larger volleys when grabbing Vythelas' Runes during flight. Hits from Fireballs slowly charge Brimstone. | 1 Heat status per fireball, 4 (12) fireballs per second | flight of Infernalis | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Infernum` 2828819 |
| Enraged | Valkyr | Hysteria Augment: Damage increased by 350%, Critical Chance increased by 350%. Hysteria lasts for 15s, and receives a matching cooldown. | Damage and Critical Chance +350 % | Hysteria, 15 s, equal cooldown | A, ΣCC_rel (S) | Valkyr Talons | 04 §5.6 | `W:Enraged` 2729819 |
| Eternal War | Valkyr | Warcry Augment: While active, Warcry's duration is increased by 2s for each Melee Kill. | none: duration or reach. Warcry +2 s × Dur per melee kill, up to twice its duration | – | – | – | – | `W:Eternal_War` 2821650 |
| Hysterical Assault | Valkyr | Hysteria Augment: Attack with Valkyr's Talons to leap onto targeted enemies up to 50m away. Gain +50% Parkour Velocity and +50% Sprint Speed for 5s. | none for damage: the leap deals one Talon hit that cannot crit | – | – | – | – | `W:Hysterical_Assault` 2821667 |
| Prolonged Paralysis | Valkyr | Paralysis Augment: Affected enemies are pulled towards Valkyr and the stun duration is increased by 5s. | none: duration or reach. Paralysis lasts 5 s longer; ground finishers | – | – | – | – | `W:Prolonged_Paralysis` 2821636 |
| Swing Line | Valkyr | Rip Line Augment: Rip Lines has no Energy cost while Airborne. +20% Parkour Velocity | none: movement only | – | – | – | – | `W:Swing_Line` 2701053 |
| Enduring Bastille | Vauban | Bastille Augment: Killing an enemy in Bastille extends the duration by 2s. Vortex's duration is increased by 70% of its Maximum Duration for each additional Vortex thrown into it. | none: duration or reach. Bastille's strip runs longer | – | – | – | – | `W:Enduring_Bastille` 2830103 |
| Photon Repeater | Vauban | Photon Strike Augment: If Photon Strike hits at least 5 enemies, the next cast will cost no Energy and fire two additional strikes. | none: ability damage only | – | – | – | – | `W:Photon_Repeater` 2729965 |
| Tesla Bank | Vauban | Tesla Nervos Augment: Enemy health when a Nervos is first attached is converted into a 8m burst of Electricity when killed. | none: ability damage only | – | – | – | – | `W:Tesla_Bank` 2745578 |
| Capacitance | Volt | Discharge Augment: Converts 3% of Damage dealt into Shields split between Volt and Squadmates. | none: defence or healing | – | – | – | – | `W:Capacitance` 2729826 |
| Kinetic Collision | Volt | Speed Augment: Running into an opponent increases the duration of Speed by 4s. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Kinetic_Collision` 2610090 |
| Recharge Barrier | Volt | Electric Shield Augment: Allies that pass through have 35% Shields restored. | none: defence or healing | – | – | – | – | `W:Recharge_Barrier` 2729824 |
| Shock Trooper | Volt | Shock Augment: Hold to cast will grant all allies within 15m an additional 100% Electricity Damage to their attacks for 40s. | Electricity +100 % × Str, does not combine | held cast, 40 s | E[ELE] (S) | weapons, not exalted, **not archguns** | 04 §5.6; archgun exclusion missing: R3-AU-27 | `W:Shock_Trooper` 2832360 |
| Shocking Speed | Volt | Speed Augment: While moving under the effects of Speed, enemies within 3m will take 300 Electricity Damage with guaranteed Status effect. | 1 Electricity status and 300 × Str damage per second | enemy within 3 m while Volt moves | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Shocking_Speed` 2821644 |
| Transistor Shield | Volt | Electric Shield Augment: Allies can pick up Electric Shield. 300% of damage absorbed will be added to Volt's Static Discharge. | charges Volt's passive (up to 1,000 flat Electricity on the next attack) | damage absorbed by the shield | flat after A (01 OQ-120) | next attack | passive out of scope today (00 §1.3); see R3-AU-09 | `W:Transistor_Shield` 2729825 |
| Prey of Dynar | Voruna | Shroud of Dynar Augment: Increase an enemy's Damage Vulnerability by 50%. Using Fang of Raksh on that enemy increases its spread radius by 150%. | vulnerability +50 % × Str | one marked enemy in Shroud of Dynar | V, additive group | target | 04 §5.7, AC-49 | `W:Prey_of_Dynar` 2788085 |
| Ulfrun's Endurance | Voruna | Ulfrun's Descent Augment: During Ulfrun's attack, enemies that die from Slash Status within 20m restore Voruna's charges. | none: ability damage only | – | – | – | – | `W:Ulfrun's_Endurance` 2729828 |
| Hysterical Fixation | Warframe | Hysteria Augment: While Hysteria is active, each kill restores 20% Maximum Shields. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Hysterical_Fixation` 2610089 |
| Cataclysmic Gate | Wisp | Sol Gate Augment : Wisp and 2 spectral images cast a single blast of Sol Gate, leaving an area with 500 Heat Damage / Second with guaranteed Heat and Radiation Status Effects for 10s. | forced Heat and Radiation statuses twice per second | area, 10 s | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Cataclysmic_Gate` 2775524 |
| Critical Surge | Wisp | Breach Surge Augment: Teleporting to a Reservoir costs 50% Energy and grants 10% Critical Chance to Primary Weapons per meter traveled for 9s. Maximum 250% Critical Chance. | Critical Chance +10 % × Str per metre, cap +250 % | 9 s after a teleport | ΣCC_rel (S) | primary | AC-44 | `W:Critical_Surge` 2729829 |
| Fused Reservoir | Wisp | Reservoirs Augment: Adds a fourth reservoir that gives the effects of all three. Costs 200% more Energy. | none: duration or reach. all three motes at once: Haste Mote, 04 §5.6 | – | – | – | – | `W:Fused_Reservoir` 2825446 |
| Celestial Stomp | Wukong | Celestial Twin Augment: Hold to command the twin to perform a slam attack suspending enemies in the air within 20m for 25 Energy. | none: crowd control only | – | – | – | – | `W:Celestial_Stomp` 2825475 |
| Enveloping Cloud | Wukong | Cloud Walker Augment: Allies within 4m of the cloud become invisible to enemies for 14s. | none: other players only | – | – | – | – | `W:Enveloping_Cloud` 2821682 |
| Iron Vault | Wukong | Iron Jab Augment: Aiming Iron Jab at the ground launches Wukong into the air. Executing a slam attack increases range by 15m and applies 300% extra damage. | none: replaced, not obtainable. succeeded by Celestial Stomp in 25.2 (S) | – | – | – | – | `W:Iron_Vault` 2658986 |
| Primal Rage | Wukong | Primal Fury Augment: Killing an enemy increases Critical Chance by 15%. The increase decays by 1%/s | Critical Chance +15 % × Str per kill, cap +150 % | decays 1 % per second after 5 s | ΣCC_rel (S) | Iron Staff | 04 §5.6 | `W:Primal_Rage` 2821664 |
| The Relentless Lost | Xaku | The Lost Augment: The Lost gains 35% Ability Strength and 15% Ability Efficiency when cast. The effect stacks up to 3x. Casting the same ability back-to-back resets the effect. | Strength +35 % per cast, 3 stacks, for The Lost only | different sub-ability each cast | Str of Gaze's armor and shield aura (S) | other enemies inside the aura, not the Gazed one | missing: R3-AU-23 | `W:The_Relentless_Lost` 2732059 |
| Untime Rift | Xaku | The Vast Untime Augment: Creates a Rift that connects to enemies suffering from Void Status Effect within 15m, doubling debuffs applied by The Vast Untime and maintaining Void Status. | second Void vulnerability: ×2.25 in total | target with a Void status in 15 m | V on Void (S) | Void damage | AC-44 | `W:Untime_Rift` 2824590 |
| Vampiric Grasp | Xaku | Grasp Of Lohk Augment: When a stolen weapon deals damage to an enemy affected by The Lost: Gaze or The Vast Untime, Xaku heals by 25. | none: defence or healing | – | – | – | – | `W:Vampiric_Grasp` 2774335 |
| Loyal Merulina | Yareli | Merulina Augment: Yareli no longer rides Merulina. Instead, Merulina follows her and casts Sea Snare on nearby enemies. 2s cooldown. | a second Sea Snares on the target: vulnerability × (1 + 1.00 × Str) again | Merulina's own snare | V, multiplicative (S) | target | missing: R3-AU-15 | `W:Loyal_Merulina` 2818130 |
| Merulina Guardian | Yareli | Merulina Augment: Enemies eliminated during Sea Snares heal 20% of Merulina's health. Upon healing, gain +200% Reload Speed and Fire Rate on Secondary weapons for 20s. | Reload Speed and Fire Rate +200 %, not Str-scaled | 20 s after a snared enemy is killed | ΣRL, ΣFR | secondary | 04 §5.6 | `W:Merulina_Guardian` 2821557 |
| Surging Blades | Yareli | Aquablades Augment: Activate Aquablades when the ability is in use or cooldown to throw one blade. Blades gain 10% damage when any Aquablade hits an enemy. No cost to throw with Merulina. | 1 Slash status per hit of the thrown blade | throw | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Surging_Blades` 2815200 |
| Airburst Rounds | Zephyr | Airburst Augment: Each enemy hit by Airburst increases secondary damage by 40% for 14s. | Damage +40 % × Str per enemy, cap +500 % | 14 s | A (S) | secondary | AC-44 | `W:Airburst_Rounds` 2838292 |
| Divebomb Vortex | Zephyr | Dive Bomb Augment - Enemies within 12 meters of the point of impact are dragged into it. | none: replaced, not obtainable. succeeded by Target Fixation in 22.12 (S) | – | – | – | – | `W:Divebomb_Vortex` 2737259 |
| Funnel Clouds | Zephyr | Tornado Augment: Creates 8 additional tornadoes. All tornadoes are 50% their original size and won't pick up enemies. | none: ability damage only | – | – | – | – | `W:Funnel_Clouds` 2676601 |
| Jet Stream | Zephyr | Turbulence Augment: Turbulence increases Movement Speed by 40% and Projectile Speed by 100% for Zephyr and her allies. | Projectile Speed +100 % × Str; moves falloff distances like the mods | in Turbulence, 3 s after | ΣPS (S) | projectiles, glaives, weapons with falloff | missing: R3-AU-18 | `W:Jet_Stream` 2811808 |
| Target Fixation | Zephyr | Tail Wind Augment: Casting Tail Wind resets Zephyr's bullet jump. Each enemy hit increases Tail Wind Damage by 100%. Damage resets upon being on the ground for 2s. | none: ability damage only | – | – | – | – | `W:Target_Fixation` 2777347 |

### 2.3 Other mods that fit a single weapon, warframe, class or companion

#### 2.3.1 One weapon or one warframe

| Mod | Fits | Text at maximum rank | Effect on weapon damage | Trigger, duration | Place in the formula | Attacks it reaches | In our spec | Source |
|---|---|---|---|---|---|---|---|---|
| Biotic Rounds | AX-52 | On Weak Point Kill: +150% Viral and Magnetic Damage and Status Chance for 15s | Viral, Magnetic and Status Chance +150 % each | weak-point **kill** (c), 15 s, refreshable | E[VIR], E[MAG], ΣSC_rel (S) | all | 04 §5.1 names it as an unconditional line, no row in §5.3: R3-AU-05 | `W:Biotic_Rounds` 2801914 |
| Dreadful Killshot | Basmu | Increased Damage and Status Chance by +20% for every 75 Warframe Health. Capped at 360% | Damage and Status Chance +20 % per 75 **current** health, whole steps, cap +360 % (1,350 health) | health (c) | A, ΣSC_rel (S) | all | 04 §5.3, AC-165 | `W:Dreadful_Killshot` 2825993 |
| Sentient Barrage | Battacor | Discharge from Alt-Fire now has infinite Body Punch Through but no longer explodes on contact. Each enemy hit will refill one charge, and reaching a full charge will increase the Critical Chance and Critical Damage of the next … | alternate fire: no explosion, passes through bodies; each enemy hit refills 1 of 3 charges; a refill of all three gives the next shot +300 % Critical Chance and Damage | alternate fire | attack record; ΣCC_rel, ΣCD_rel (A) | alternate fire | 04 §5.3 has only the last part: R3-AU-07 | `W:Sentient_Barrage` 2729947 |
| Triple Tap | Burston | On 2 Hits within 0.02s: +40% Damage for 0.2s | none: Conclave only (`00` §1.3) | – | – | – | named in 04 §5.3, §14; register | `W:Triple_Tap` 2588385 |
| Critical Mutation | Catabolyst | Each kill increases Critical Chance and Critical Damage by 30% up to 300%. Reduce by 30% when fewer than 3 enemies are struck by the grenade explosion. | Critical Chance and Damage +30 % per kill, cap +300 %; −30 % when a grenade hits fewer than 3 enemies | kill (c) | ΣCC_rel, ΣCD_rel, with Pistol Gambit and Target Cracker (S) | all | 04 §5.3; bucket now stated: R3-AU-27 | `W:Critical_Mutation` 2805108 |
| Draining Gloom | Despair | +100% chance of Energy Drain explosion -60% Magazine Capacity -60% Ammo Maximum | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Draining_Gloom` 2587526 |
| Overpressured Rounds | EFV-5 Jupiter | Rifle kills add 120% Falloff Distance and decrease Spread for next attack with Buckshot. Buckshot kills restore 50% of the current Magazine. | falloff distance of the Buckshot +120 %, less spread; half a magazine back per Buckshot kill | rifle kill (c), next Buckshot | falloff start and end (A) | Buckshot | missing: R3-AU-18 | `W:Overpressured_Rounds` 2814672 |
| Prototype Shock Coils | EFV-8 Mars | Adds +90% Electric damage, and shots have a 20% base chance to apply extra Electric status independent of modded damage types. | Electricity +90 %; 20 % base chance of one more Electricity status, raised by status chance bonuses | always; per hit | combining Electricity (R); forced proc (S) | all | 02 E-2.20 wrong (fixed 0.20): R3-AU-08 | `W:Prototype_Shock_Coils` 2814671 |
| Redline Barrage | Gauss | Redline Augment: Accumulate up to 35 energy bolts, 1/s and 2 per enemy run over. TAP to launch a quarter of bolts at enemies. HOLD to launch them all, ending Redline. | none: ability damage only | – | – | – | – | `W:Redline_Barrage` 2836698 |
| Photon Overcharge | Glaxion | +90% Critical Damage On Kill or Assist: Slain enemies have a 2% chance to drop an Energy Orb per Cold Status affecting them. | Critical Damage +90 %; energy orbs | always | ΣCD_rel (R) | beam | 04 §5.3 | `W:Photon_Overcharge` 2768636 |
| Gorgon Frenzy | Gorgon | On Kill: +30% Fire Rate for 3s | none: Conclave only (`00` §1.3) | – | – | – | named in 04 §5.3; 09 §5.3, §16 | `W:Gorgon_Frenzy` 2587708 |
| Metamorphic Magazine | Gorgon | +90% Magazine Capacity +90% Ammo Maximum Inflicting 20 cumulative attacks on an enemy will petrify them for 5s. | Magazine +90 %; petrifies for 5 s after 20 hits, without the effects of Petrify | always; 20 hits | ΣMag (R); no vulnerability (S) | normal form; not the Incarnon magazine (S) | data line, 06 §6.6; AC-144 | `W:Metamorphic_Magazine` 2804833 |
| Grinloked | Grinlok | +60% Accuracy when Aiming | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Grinloked` 2587712 |
| Necrophagic Vigor | Hema | Reloading drains up to half your Health based on ammo created, increasing Critical Chance and Critical Damage by +20% for every 20 Health drained. Capped at 360%. | Critical Chance and Damage +20 % per 20 health drained, cap +360 % | reload; lasts until the next one | ΣCC_rel, ΣCD_rel, with Point Strike and Vital Sense (S) | all | 04 §5.3; input formula: R3-AU-28 | `W:Necrophagic_Vigor` 2814695 |
| Final Tap | Hind | On 4 Hits within 0.05s: +100% Damage for 0.2s | none: Conclave only (`00` §1.3) | – | – | – | named in 04 §5.3, §14; register | `W:Final_Tap` 2587605 |
| Rousing Plunder | Hydroid | Plunder Augment: Plunder gains 50% max Corrosive Damage and Armor, and heals allies within Affinity range for 50 Health. | cap of Plunder +100 points, not Str-scaled | Plunder | E[COR] (S) | all weapons | AC-44 | `W:Rousing_Plunder` 2729743 |
| Viral Tempest | Hydroid | Tempest Barrage Augment: Each projectile has a 100% chance of inflicting a Viral Status Effect. | 1 or more Viral statuses per projectile | Tempest Barrage | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Viral_Tempest` 2816360 |
| Undying Rampage | Inaros | Passive Augment: on Melee Kill, Inaros sacrifices 2% Max Health to gain 20% Melee Damage. On Bleedout, the revive meter is refilled by the amount of Health sacrificed. | Melee Damage +20 % per melee kill, 40 stacks | kills | A (S) | melee | AC-44 | `W:Undying_Rampage` 2835011 |
| Blazing Glory | Jade | Glory On High Augment: Glory on High kills add 10% Melee Heat Damage for 25s after Glory ends, using Melee ends it immediately. While Blazing Glory is active Melee kills while buffed increase Glory's Fire Rate by 10%. | melee Heat +10 % × Str per Glory kill, cap +250 %, **with one forced Heat status per melee hit**; Fire Rate of Glory +10 % × Str per melee kill, cap +250 % | 25 s × Dur after Glory on High | E[HEA], forced proc; ΣFR (S) | melee; Glory | AC-44 | `W:Blazing_Glory` 2837404 |
| Thundermiter | Miter | +100% chance charged Projectiles explode -60% Magazine Capacity | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Thundermiter` 2663927 |
| Controlled Slide | Nezha | Disable Nezha's passive ability. Increase Ability Strength by 15%. | Ability Strength +15 % | always | Str (S) | Str-scaled buffs | AC-42 | `W:Controlled_Slide` 2655069 |
| Sentient Surge | Ocucor | Each target eliminated refills 20% of Ocucor's magazine. Status Chance and Critical Chance are increased by 60% for each Tendril active. | Status and Critical Chance +60 % per tendril, at most +240 %; 20 % of the magazine back per kill | tendrils, lost on reload | ΣSC_rel, ΣCC_rel (S) | beam | 04 §5.3, AC-168 | `W:Sentient_Surge` 2823545 |
| Kitgun Riven Mod | Rifle or Pistol | You will need to prove yourself before I reveal the beauty within this work. | riven stats | always | riven rules | kitgun | 04 §8 | `W:Riven_Mods` 2839074 |
| Clip Delegation | Sobek | On Reload: Next Magazine has Status Chance and Multishot increased by 15% per shot landed with current Magazine. Max 15 stacks. | Status Chance and Multishot +15 % per trigger pull that hit, 15 stacks | full reload; next magazine | ΣSC_rel, ΣMS (A) | all | 04 §5.3 | `W:Clip_Delegation` 2822247 |
| Volatile Variant | Sporothrix | Shots have +3 Punch Through and barbs explode instantly. Barbs that strike enemies directly have +4m radius and +50% Status Chance. | barbs explode at once and on every enemy hit; explosion of a direct hit: Status Chance +50 %, radius +4 m | always; direct hits | ΣSC_rel of the explosion (S); no child delay (S) | explosion | 04 §5.3 corrected by AC-39; delay: R3-AU-32 | `W:Volatile_Variant` 2823911 |
| Static Alacrity | Staticor | +50% Projectile Speed -50% Blast Radius | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Static_Alacrity` 2794398 |
| Sudden Justice | Sybaris | On 2 Hits within 0.2s: +30% Fire Rate for 2s | none: Conclave only (`00` §1.3) | – | – | – | named in 04 §5.3; register | `W:Sudden_Justice` 2588306 |
| Measured Burst | Tiberon | When Aiming: -60% Fire Rate +30% Damage | none: Conclave only (`00` §1.3) | – | – | – | named in 04 §5.3; register | `W:Measured_Burst` 2662813 |
| Ironclad Flight | Titania | Disable vacuum in Razorwing. Reduced Damage by 40% while Airborne. | none: defence or healing | – | – | – | – | `W:Ironclad_Flight` 2701048 |
| Precision Munition | Tonkor | +100% Accuracy +50% Projectile Speed | none: Conclave only (`00` §1.3) | – | – | – | named in 09 §4.1 | `W:Precision_Munition` 2588012 |
| Adhesive Blast | Unique | Grenades have 100% chance to stick to surfaces. | grenades stick and explode after 4 s; almost no effect on Penta | always | child delay (S) | 10 launchers | missing: R3-AU-32 | `W:Adhesive_Blast` 2721908 |
| Velox Conclusion | Velox | On hit, gain +0.6% Ability Strength up to 60% maximum. Consumed on your next Ability cast. | Ability Strength +0.6 % per hit, cap +60 % | next ability cast | Str (S) | next cast | AC-42 | `W:Velox_Conclusion` 2803298 |
| Sentient Incision | Venato | +120% additional damage matching the target's weakness. Does not combine with other damage types. | +120 % of the target's weakness element, no combination, no DoT scaling (bug), not on slams | always | E[t] (S) | all but slams | 01 §4.10.4, 03 §9.3 | `W:Sentient_Incision` 2831797 |
| Leaded Gas | Vesper 77 | On Weak Point Hit: +300% Gas Damage and Status Chance for 6s | Gas and Status Chance +300 % | weak-point hit, 6 s | E[GAS], ΣSC_rel (S) | all, and live Gas clouds | 04 §5.3, 03 §9.3; clouds follow the live buff: R3-AU-33 | `W:Leaded_Gas` 2825498 |
| Anchored Glide | Zephyr | Disable Zephyr's reduced airborne gravity. Increase Ability Strength by 15%. | Ability Strength +15 %; the airborne crit bonus stays | always | Str (S) | Str-scaled buffs | AC-42 | `W:Anchored_Glide` 2701031 |
| Eximus Advantage | Zylok | Headshots on Eximus enemies increase Secondary Damage by +600% for 10 secs. | Damage +600 % for 10 s, refreshable | weak-point hit on an Eximus | A, with Hornet Strike (S) | secondary, not exalted | 04 §5.3, AC-165 | `W:Eximus_Advantage` 2801605 |

#### 2.3.2 One weapon class

| Mod | Fits | Text at maximum rank | Effect on weapon damage | Trigger, duration | Place in the formula | Attacks it reaches | In our spec | Source |
|---|---|---|---|---|---|---|---|---|
| Deft Tempo | Assault Rifle | On Headshot: +10% Mobility for 4s | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Deft_Tempo` 2613496 |
| Guided Ordnance | Assault Rifle | On Hit: +30% Accuracy when Aiming for 9s | none: zoom or accuracy | – | – | – | – | `W:Guided_Ordnance` 2804794 |
| Gun Glide | Assault Rifle | -20% Weapon Recoil and +20% Accuracy when Sliding | none: zoom or accuracy | – | – | – | named in 09 §19 | `W:Gun_Glide` 2804793 |
| Hydraulic Gauge | Assault Rifle | -60% Weapon Recoil -10% Magazine Capacity | none: Conclave only (`00` §1.3) | – | – | – | named in 09 §4.1 | `W:Hydraulic_Gauge` 2679258 |
| Loose Hatch | Assault Rifle | +30% Reload Speed +50% Weapon Recoil | none: Conclave only (`00` §1.3) | – | – | – | named in 09 §4.1 | `W:Loose_Hatch` 2610542 |
| Maximum Capacity | Assault Rifle | +30% Magazine Capacity -15% Reload Speed | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Maximum_Capacity` 2610396 |
| Overview | Assault Rifle | -60% Zoom while Aim Gliding | none: zoom or accuracy | – | – | – | named in 01 §9; 02 §8.2 | `W:Overview` 2587965 |
| Primed Rifle Ammo Mutation | Assault Rifle | Converts Secondary ammo pickups to 92% of Ammo Pick Up. | none: loot or ammo | – | – | – | – | `W:Primed_Rifle_Ammo_Mutation` 2823983 |
| Recover | Assault Rifle | On Kill: +15 Heal Rate for 10s -25% from Health Orbs | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Recover` 2610546 |
| Rifle Ammo Mutation | Assault Rifle | Converts Secondary ammo pickups to 50% of Ammo Pick Up. | none: loot or ammo | – | – | – | named in 09 §18 | `W:Rifle_Ammo_Mutation` 2823980 |
| Spring-Loaded Chamber | Assault Rifle | On Reload: +75% Fire Rate when Aiming for 9s | Fire Rate +75 % | while aiming, 9 s after a reload | ΣFR | assault rifles | 04 §5.3, 06 §5.9 | `W:Spring-Loaded_Chamber` 2838074 |
| Tactical Reload | Assault Rifle | +20% Magazine Reloaded/s when Holstered | none: duration or reach. reloads while holstered | – | – | – | named in 06 §13 | `W:Tactical_Reload` 2797783 |
| Tainted Mag | Assault Rifle | +66% Magazine Capacity -33% Reload Speed | Magazine +66 %, Reload Speed −33 % | always | ΣMag, ΣRL (R) | assault rifles | data line, 06 §5.7 | `W:Tainted_Mag` 2731598 |
| Arrow Mutation | Bow | Converts Secondary ammo pickups to 50% of Ammo Pick Up. | none: loot or ammo | – | – | – | – | `W:Arrow_Mutation` 2823988 |
| Feathered Arrows | Bow | +60% Projectile Speed -20% Damage | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Feathered_Arrows` 2610564 |
| Plan B | Bow | On Hit: +20% Secondary Weapon Fire Rate for 3s | none: Conclave only (`00` §1.3) | – | – | – | named in 04 §5.3; register | `W:Plan_B` 2610562 |
| Soaring Strike | Bow | +50% Fire Rate when Airborne | none: Conclave only (`00` §1.3) | – | – | – | named in 04 §5.3; register | `W:Soaring_Strike` 2701051 |
| Split Flights | Bow | On Hit: +100% Multishot -180% Accuracy for 2s. Stacks up to 4x. (Non-AOE Bows) | Multishot +100 % per stack, 4 stacks | on hit, 2 s, all stacks end together | ΣMS | bows without explosion | 04 §5.3, AC-168 | `W:Split_Flights` 2823480 |
| Thunderbolt | Bow | +30% Chance to Explode (Use with Caution) | 30 % chance per arrow of a 250 Blast explosion in 10 m | every arrow that lands | own instance: 250 × (1 + F), no other bonus (S) | extra radial hit | missing: R3-AU-03 | `W:Thunderbolt` 2739044 |
| Heartseeker | Daggers | Lock onto targets within 1m, but reduces blocking effectiveness. -50% Damage Block | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Heartseeker` 2610578 |
| Amar's Contempt | Dual Daggers | +90% Melee Damage +60% Slash | Melee Damage +90 %, Slash +60 % | always | A; S^phys mod (R) | dual daggers | data line, 04 §5.1 | `W:Amar's_Contempt` 2828887 |
| Energizing Shot | Pistol (No AoE) | Shoot Energy Orbs to obtain them with +110% extra effect. | none: energy economy | – | – | – | named in 09 §3.2, §4.1 | `W:Energizing_Shot` 2694197 |
| Boreal's Contempt | Polearms | +90% Melee Damage +60% Status Damage | Melee Damage +90 %, Status Damage +60 % | always | A; A_sd, with Empowered Blades (S) | polearms | data line, 04 §5.1 | `W:Boreal's_Contempt` 2792140 |
| Mending Shot | Rifle (No AoE) | Shoot Health Orbs to obtain them with +110% extra effect. | none: defence or healing | – | – | – | – | `W:Mending_Shot` 2813205 |
| Aero Agility | Sniper | 100% Reload Speed while Aim Gliding | Reload Speed +100 % | while aim gliding (c) | ΣRL, with Fast Hands (S) | snipers | missing: R3-AU-25 | `W:Aero_Agility` 2721929 |
| Charged Chamber | Sniper | +40% Damage on first shot in Magazine | ×1.40 on the first shot, added to Primed Chamber | first shot of a magazine | G (S) | snipers | 04 §3.2 | `W:Charged_Chamber` 2823008 |
| Depleted Reload | Sniper | -60% Magazine Capacity +48% Reload Speed | Magazine −60 %, Reload Speed +48 % | always | ΣMag, ΣRL (S) | snipers | data line, 06 §5.5 | `W:Depleted_Reload` 2789279 |
| Emergent Aftermath | Sniper | On Kill: +50% Reload Speed for 3s | none: Conclave only (`00` §1.3) | – | – | – | named in 04 §5.3; register | `W:Emergent_Aftermath` 2610559 |
| Lie In Wait | Sniper | +20% Fire Rate when Crouching +100% Weapon Recoil | none: Conclave only (`00` §1.3) | – | – | – | named in 04 §5.3; register | `W:Lie_In_Wait` 2610560 |
| Primed Chamber | Sniper | +100% Damage on first shot in Magazine | ×2.00 on the first shot | first shot of a magazine | G | snipers; Vectis Incarnon form only its first shot | 04 §3.2 | `W:Primed_Chamber` 2823007 |
| Primed Sniper Ammo Mutation | Sniper | Converts Secondary ammo pickups to 92% of Ammo Pick Up. | none: loot or ammo | – | – | – | named in 09 §3.1, §16 | `W:Primed_Sniper_Ammo_Mutation` 2823986 |
| Sharpshooter | Sniper | On Weak Point Kill: +15 Energy | none: energy economy | – | – | – | – | `W:Sharpshooter` 2814100 |
| Sniper Ammo Mutation | Sniper | Converts Secondary ammo pickups to 50% of Ammo Pick Up. | none: loot or ammo | – | – | – | named in 09 §3.1, §3.2 | `W:Sniper_Ammo_Mutation` 2823987 |
| Target Acquired | Sniper | +60% to Headshot Multiplier | headshot multiplier +60 % | headshots | ΣHS, with zoom and Deadhead (S) | snipers | 02 §4.5 | `W:Target_Acquired` 2795434 |
| Concealed Explosives | Thrown | +80% Chance to Explode (Use with Caution) | 80 % chance per throw of a 250 Blast explosion; none when an enemy is hit directly (bug) | every throw that lands | own instance: 250 × (1 + F), no crit, no proc (S) | extra radial hit; off in the Kunai Incarnon form (S) | only as a trigger of extra hits (04 §6.2): R3-AU-03 | `W:Concealed_Explosives` 2819548 |
| Combo Fury | Thrown Melee | On Melee Kill: +100% Reload Speed +100% Magazine Capacity for 12s on Secondary Weapon | Reload Speed and Magazine +100 % of the secondary, 12 s, no refresh while active | melee kill (c) | ΣRL, ΣMag of the other slot | secondary | 04 §5.3 | `W:Combo_Fury` 2666058 |
| Combo Killer | Thrown Melee | +5s Combo Duration On Kill with Secondary Weapon: Reset Melee Combo Timer | combo duration +5 s | always | combo timer | thrown melee | 07 §6.4 | `W:Combo_Killer` 2666059 |
| Flawed Power Throw | Thrown Melee | +1.3 Punch Through On Consecutive throw (Max stacks 3): +66.7% Throw Damage | +66.7 % per consecutive throw | buffered throws | A_w (S) | throws | 04 §5.3 | `W:Power_Throw` 2787704 |
| Flawed Whirlwind | Thrown Melee | +120% Projectile Speed | none: duration or reach. flight speed only | – | – | – | named in 09 §16 | `W:Whirlwind` 2685956 |
| Mark of the Beast | Thrown Melee | On 6 Melee Kills within 6s: +120% Status and Critical Chance for Secondary Weapon for 24s | Critical and Status Chance +120 % of the secondary, 24 s | 6 melee kills in 6 s (c) | ΣCC_rel, ΣSC_rel, with Primed Pistol Gambit and Sure Shot (S) | secondary | 04 §5.3, 02 §4.2 | `W:Mark_of_the_Beast` 2652474 |
| Power Throw | Thrown Melee | +2 Punch Through On Consecutive throw (Max stacks 3): +100% Throw Damage | +100 % weapon damage per consecutive throw, 3 stacks | buffered throws | A_w (S) | throws | 04 §3.4, §5.3 | `W:Power_Throw` 2787704 |
| Quick Return | Thrown Melee | -4 Bounce | none: duration or reach. fewer bounces | – | – | – | – | `W:Quick_Return` 2695212 |
| Rebound | Thrown Melee | +4 Bounce | none: duration or reach. more bounces: hits on other enemies | – | – | – | – | `W:Rebound` 2666063 |
| Volatile Quick Return | Thrown Melee | -4 Bounce +3 Blast Radius +100% Chance to explode on Bounce (Disables Punch Through) | explosion on every bounce at 50 % of the heavy damage, without combo and forced procs | always | child attack (S) | throws | 07 §9.4 | `W:Volatile_Quick_Return` 2719572 |
| Volatile Rebound | Thrown Melee | +100% Chance to explode on Bounce (Disables Punch Through) | explosion on every bounce at 50 % of the heavy damage, without combo and forced procs | always | child attack (S) | throws | 07 §9.4 | `W:Volatile_Rebound` 2836746 |
| Whirlwind | Thrown Melee | +180% Projectile Speed | none: duration or reach. flight speed only | – | – | – | – | `W:Whirlwind` 2685956 |
| Fass Canticle | Tome | Killing enemies grants Allies in Affinity Range 40% Shield Recharge Rate and -28% Shield Recharge Delay for 15s. | none: defence or healing | – | – | – | – | `W:Fass_Canticle` 2792475 |
| Jahu Canticle | Tome | Killing enemies reduces the Armor and Shields of other enemies within Affinity Range by 5%. | armor and shields −5 % per kill of a marked enemy | kills (c) | strip (S) | other enemies in Affinity Range | missing: R3-AU-23 | `W:Jahu_Canticle` 2794669 |
| Khra Canticle | Tome | Enemies have a 12% chance to drop a Universal Orb on death. | none: energy economy | – | – | – | – | `W:Khra_Canticle` 2792480 |
| Lohk Canticle | Tome | Killing enemies grants Allies within Affinity Range +30% Fire Rate for 15s. | Fire Rate +30 % for 15 s | kill of a marked enemy (c) | ΣFR (A) | weapons of allies in range | AC-32 | `W:Lohk_Canticle` 2792474 |
| Netra Invocation | Tome | Alternate Fire increases Ability Efficiency by 4% for 20s for each enemy hit. Stacks up to 15 times. | none: energy economy | – | – | – | – | `W:Netra_Invocation` 2806560 |
| Ris Invocation | Tome | Alternate Fire increases Ability Duration by 4% for 20s for each enemy hit. Stacks up to 15 times. | none: duration or reach. Ability Duration +4 % per hit, cap +60 %: buffs last longer | – | – | – | – | `W:Ris_Invocation` 2823945 |
| Vome Invocation | Tome | Alternate Fire increases Ability Strength by 4% for 20s for each enemy hit. Stacks up to 15 times. | Ability Strength +4 % per hit, 15 stacks, 20 s | alternate-fire hits | Str (S) | Str-scaled buffs | AC-42 | `W:Vome_Invocation` 2792484 |
| Xata Invocation | Tome | Alternate Fire grants 1 Energy Regen/s for 20s for each enemy hit. Stacks up to 10 times. | none: energy economy | – | – | – | – | `W:Xata_Invocation` 2792481 |
| Nira's Contempt | Whips | +90% Melee Damage +60% Status Chance | Melee Damage +90 %, Status Chance +60 % | always | A; ΣSC_rel (R) | whips | data line, 04 §5.1; set bonus 04 §9 | `W:Nira's_Contempt` 2792139 |

#### 2.3.3 Companions

| Mod | Fits | Text at maximum rank | Effect on weapon damage | Trigger, duration | Place in the formula | Attacks it reaches | In our spec | Source |
|---|---|---|---|---|---|---|---|---|
| Cat's Eye | Adarza Kavat | Adarza Kavat grants 60% increased critical chance for 10s to allies within 25m every 20s. | +60 points of crit chance | 10 s of every 30 s | ΣCC_abs (S) | all weapons in 25 m | 04 §5.11 | `W:Cat's_Eye` 2793263 |
| Reflect | Adarza Kavat | Adarza Kavat has a 40% chance to reflect damage back to an enemy, amplifying it by 60%. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Reflect` 2696201 |
| Fetch | Beast | 13.5m Companion Gather-Link. Detects and collects items, including mods. | none: loot or ammo | – | – | – | – | `W:Fetch` 2837729 |
| Hastened Deflection | Beast | +90% Shield Recharge -45% Shield Recharge Delay | none: defence or healing | – | – | – | – | `W:Hastened_Deflection` 2696145 |
| Hunter Command | Beast | Applying a Slash Status to an enemy causes the Companion to attack them for 6s. | none: companion behaviour only | – | – | – | – | `W:Hunter_Command` 2722411 |
| Hunter Recovery | Beast | Warframe healed for +30% Companion Damage dealt | none: defence or healing | – | – | – | – | `W:Hunter_Recovery` 2837700 |
| Loyal Retriever | Beast | 13% chance to double Credit and Resource pickups | none: loot or ammo | – | – | – | – | `W:Loyal_Retriever` 2837362 |
| Prosperous Retriever | Beast | 18% chance to double Credit pickups | none: loot or ammo | – | – | – | – | `W:Prosperous_Retriever` 2795860 |
| Resourceful Retriever | Beast | 18% chance to double Resource pickups | none: loot or ammo | – | – | – | – | `W:Resourceful_Retriever` 2837363 |
| Scavenge | Beast | +90% chance for the pet to pry open a locked locker. | none: loot or ammo | – | – | – | – | `W:Scavenge` 2728531 |
| Shelter | Beast | Creates a shield with 1800 Health around the player when they are reviving fallen allies. | none: defence or healing | – | – | – | – | `W:Shelter` 2696146 |
| Tandem Bond | Beast | Companion melee hits increase your Combo by 6. Heavy Attacks increase Companion melee damage by 30% multiplied by your combo multiplier for 30s. | +6 combo per companion hit | companion melee | combo count (S) | melee combo | 07 §6.3 | `W:Tandem_Bond` 2784436 |
| Ammo Case | Carrier | Increases Ammo Capacity by 25% and converts Ammo Pickups into ammo for equipped weapons after 2s. | none: loot or ammo | – | – | – | – | `W:Ammo_Case` 2804576 |
| Looter | Carrier | Emits a pulse wave to break open Loot Crates within 22m. | none: loot or ammo | – | – | – | – | `W:Looter` 2696104 |
| Striker | Carrier | Carrier will attack the first visible enemy within 10m | none: replaced, not obtainable. succeeded by Assault Mode in 24.0 (S) | – | – | – | – | `W:Striker` 2556054 |
| Neutralize | Chesa Kubrow | The kubrow roars, causing enemies within 10m to stumble and drop their weapons. | none: crowd control only | – | – | – | named in 01 §4.3, §7; 06 §11.3 | `W:Neutralize_(Mod)` 2837411 |
| Retrieve | Chesa Kubrow | Kubrow has 45% chance to scavenge additional loot from a fallen enemy or containers within 30m, every 10s. | none: loot or ammo | – | – | – | – | `W:Retrieve` 2759434 |
| Assassin Posture | Claws | The companion will prioritize Eximus and other high-ranking enemies. +300% Overguard Damage | none: companion AI damage (`00` §1.3) | – | – | – | named in 05 §11 | `W:Assassin_Posture` 2801435 |
| Balanced Posture | Claws | The companion acts freely as they see fit. Staggers enemies within 2m while moving. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Balanced_Posture` 2696153 |
| Bell Ringer | Claws | Companion Melee attacks knock down enemies and apply +4 Impact Status Effects | 4 Impact statuses per claw hit | claw attack | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Bell_Ringer` 2696179 |
| Bite | Claws | +330% Critical Chance +220% Critical Damage | none: companion AI damage (`00` §1.3) | – | – | – | named in 09 §3.1, §19 | `W:Bite` 2765139 |
| Bloodthirst | Claws | 100 health stolen each hit per stack of Slash. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Bloodthirst` 2696159 |
| Brute Conditioning | Claws | +385% Melee Damage Convert all base Physical Damage to Impact Damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Brute_Conditioning` 2829488 |
| Burning Claws | Claws | +330% Heat +330% Status Chance Converts all elemental damage from these claws to Heat damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Burning_Claws` 2696161 |
| Caustic Bloodlust | Claws | +60% Corrosive +10% Attack Speed | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Caustic_Bloodlust` 2834608 |
| Chilling Claws | Claws | +330% Cold +330% Status Chance Converts all elemental damage from these claws to Cold damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Chilling_Claws` 2783097 |
| Cull the Weak | Claws | +60% Melee Damage per Status Type affecting the target Non-Critical hits deal +240% damage | none: companion AI damage (`00` §1.3) | – | – | – | named in register | `W:Cull_the_Weak` 2696163 |
| Disabling Conditioning | Claws | +385% Melee Damage Convert all base Physical Damage to Puncture Damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Disabling_Conditioning` 2829489 |
| Elusive Posture | Claws | The companion will avoid attacking. +50% Evasion | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Elusive_Posture` 2806007 |
| Flame Gland | Claws | +60% Heat +60% Status Chance | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Flame_Gland` 2696166 |
| Frenzied Posture | Claws | The companion prefers to change its target after each attack. +80% Status Duration | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Frenzied_Posture` 2696155 |
| Frost Jaw | Claws | +60% Cold +60% Status Chance | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Frost_Jaw` 2696167 |
| Hunter Synergy | Claws | +30% Primary Weapon Critical Chance added to Companion | none: companion AI damage (`00` §1.3) | – | – | – | named in 02 §4.2; 04 §5.11 | `W:Hunter_Synergy` 2837703 |
| Immunity Resistance | Claws | +50% Status Damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Immunity_Resistance` 2696169 |
| Magnetic Claws | Claws | +60% Magnetic +40% Status Duration | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Magnetic_Claws` 2696170 |
| Magnetic Strike | Claws | 100% Chance to apply a Magnetic status effect when inflicting an Impact status effect | 1 Magnetic status with each Impact status | claw attack | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Magnetic_Strike` 2696171 |
| Maul | Claws | +330% Melee Damage | none: companion AI damage (`00` §1.3) | – | – | – | named in 09 §3.1 | `W:Maul` 2696172 |
| Persistent Posture | Claws | The companion will pick a target and then attack it relentlessly. +40% Impact Damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Persistent_Posture` 2836727 |
| Precision Conditioning | Claws | +385% Melee Damage Convert all base Physical Damage to Slash Damage | none: companion AI damage (`00` §1.3) | – | – | – | named in 01 §4.4, §6 | `W:Precision_Conditioning` 2829487 |
| Protector Posture | Claws | The companion will prioritize attacking enemies within 15m of the Warframe. Attacks inflict +4 Puncture Status Effects | 4 Puncture statuses per claw hit | claw attack | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Protector_Posture` 2696157 |
| Radon Claws | Claws | +60% Radiation +80% Critical Damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Radon_Claws` 2696174 |
| Sensate Claws | Claws | +90% Tau Damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Sensate_Claws` 2835689 |
| Sepsis Claws | Claws | +330% Toxin +330% Status Chance Converts all elemental damage from these claws to Toxin damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Sepsis_Claws` 2696175 |
| Shock Collar | Claws | +60% Electricity +60% Status Chance | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Shock_Collar` 2696176 |
| Shocking Claws | Claws | +330% Electricity +330% Status Chance Converts all elemental damage from these claws to Electricity damage | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Shocking_Claws` 2729924 |
| Venom Teeth | Claws | +60% Toxin +60% Status Chance | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Venom_Teeth` 2696178 |
| Crescent Charge | Crescent Vulpaphyla | Charges an enemy within 25m dealing Puncture Damage and lifting them. While lifted, enemy is flung at nearby foes dealing an additional 20% of the thrown enemy's health and adding 5 Puncture Status to enemies within 5m. | 5 Puncture statuses near the thrown enemy; Lifted | precept | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Crescent_Charge` 2696218 |
| Crescent Devolution | Crescent Vulpaphyla | Devolves into its larval form when downed and charges at enemies, dealing 100 Puncture Damage. Regains true form after 30s. | 1 Impact status | only while the companion is down | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Crescent_Devolution` 2696219 |
| Energy Generator | Dethcube | Dethcube drops an Energy Orb after assisting in 10 kills. | none: energy economy | – | – | – | – | `W:Energy_Generator` 2696105 |
| Swift Deth | Dethcube | Sentinel will attack the first visible enemy within 30m. | none: replaced, not obtainable. succeeded by Assault Mode in 24.0 (S) | – | – | – | – | `W:Swift_Deth` 2269041 |
| Vaporize | Dethcube | Every 10s the sentinel will stun and inflict 600 damage to an enemy within 30m. Damage dealt affected by Sentinel Weapon Mods. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Vaporize` 2824302 |
| Arc Coil | Diriga | Sentinel will zap up to 7 enemies within 10m, dealing 100 Electricity Damage with a 10% Status Chance. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Arc_Coil` 2804620 |
| Calculated Shot | Diriga | Sentinel charges a powerful shot and fires at the first enemy within 70m. | none: companion behaviour only | – | – | – | – | `W:Calculated_Shot` 2696108 |
| Electro Pulse | Diriga | Every 5s, Sentinel will continually zap an enemy within 15m, trapping them in a stunned state. | 1 Electricity status | every 5 s | external status (T-43) (A) | target | T-43 has no preset: R3-AU-34 | `W:Electro_Pulse` 2804886 |
| Fatal Attraction | Djinn | Enemies within 20m are drawn to you. Once they are within 6m, they detonate for 250 Damage. Kill them before detonation to increase lure time and reduce cooldown. | 1 Corrosive status per second for 5 s | target within 6 m, needs 2 enemies | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Fatal_Attraction` 2816311 |
| Reawaken | Djinn | Energy Orbs reduce Sentinel Recovery timer by 6s. Djinn recovers with 300 Overshields per Energy Orb collected. Djinn's max Overshields increase by 900. | none: defence or healing | – | – | – | – | `W:Reawaken` 2696111 |
| Thumper | Djinn | Djinn will attack the first visible enemy within 60m. | none: companion behaviour only | – | – | – | named in 05 §4.4, §4.6; register | `W:Thumper` 2696112 |
| Detect Vulnerability | Helios | Upon completing research on an enemy, subsequent scans will reveal their weak points. | weak spots after scans | Helios, codex complete | M_son family | weak spots | 02 §4.5 | `W:Detect_Vulnerability` 2824190 |
| Investigator | Helios | Helios Sentinel will scan objects and enemies within 50m over 2.0s. This consumes Codex Scanner charges. | none: codex or scanning | – | – | – | – | `W:Investigator` 2782287 |
| Targeting Receptor | Helios | Causes the Helios Sentinel to attack targets within 10m with 3 glaives. | none: companion behaviour only | – | – | – | – | `W:Targeting_Receptor` 2826995 |
| Proboscis | Helminth Charger | Helminth Charger whips a proboscis out at an enemy within 30m, pulling them back and dealing 100 damage. | none: companion AI damage (`00` §1.3) | – | – | – | named in 04 §2.10, §2.14; 09 §16 | `W:Proboscis` 2821146 |
| Strain Eruption | Helminth Charger | Maggots explode on death, dealing 4% of an enemy's current Health as Corrosive Damage to any enemy within 8m. | 1 Corrosive status | a maggot explodes near the target | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Strain_Eruption` 2808051 |
| Strain Fever | Helminth Charger | Helminth Charger gains +40% Damage per Cyst. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Strain_Fever` 2722670 |
| Trample | Helminth Charger | The Helminth Charger rushes an enemy, dealing 160 Damage to all in its path. It gains +10% Melee Damage, Max Health and Armor for every enemy hit for 5s. | 1 Toxin status per hit | dash, about 8 s cooldown | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Trample` 2821529 |
| Aerial Prospectus | Hound | Launches a beacon at an enemy within 27m that calls down an Orbital Strike dealing 1200 Blast Damage in a 7m radius. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Aerial_Prospectus` 2721920 |
| Diversified Denial | Hound | Fabricate 3 Specters that fight for 30s. Each deals 85% of the Hound's damage and cannot use Abilities. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Diversified_Denial` 2696134 |
| Equilibrium Audit | Hound | Unleashes a series of shockwaves that knockdown enemies within 15m and deal 300 damage. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Equilibrium_Audit` 2696135 |
| Evasive Denial | Hound | Teleports a safe distance away and engages a displacement field gaining 75% chance to dodge enemy fire for 8s. | none: defence or healing | – | – | – | – | `W:Evasive_Denial` 2696136 |
| Focused Prospectus | Hound | Fires a beam of energy that deals 900 Heat Damage over 4.5s. | Heat status, 5 ticks per second at 100 % status chance for 4.5 s | beam, 15 s cooldown | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Focused_Prospectus` 2696137 |
| Null Audit | Hound | The Hound utilizes the same Aura and Abilities as an Eximus enemy for 60s, while stripping its Overguard by 50%. | Overguard of an Eximus −50 % | once per 60 s | Overguard strip (S) | Eximus target | 05 §11 | `W:Null_Audit` 2813240 |
| Reflex Denial | Hound | Generates a shield that reflects 90% Damage taken in pulses over 10s as Magnetic Damage in a 12m radius. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Reflex_Denial` 2696139 |
| Repo Audit | Hound | Emits a magnetic pulse that disarms enemies within 30m. | 1 Magnetic status | pulse, 20 s cooldown | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Repo_Audit` 2701335 |
| Synergized Prospectus | Hound | Fires a spark that seeks out the nearest enemy in 30m, dealing 300 Electricity Damage in a 10m radius. The spark ricochets up to 7x, seeking out the nearest enemy in 30m. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Synergized_Prospectus` 2813401 |
| Hunt | Huras Kubrow | The kubrow charges at a target, dragging them and dealing 120% damage to all in its path. | none: companion AI damage (`00` §1.3) | – | – | – | named in 04 §5.4; 05 §4.4, §5.1 | `W:Hunt` 2696187 |
| Stalk | Huras Kubrow | The kubrow cloaks itself and its master to stalk down its prey when they are within 24m. | makes Master and Kubrow invisible | enemies within 24 m | sets while_invisible | Unseen Dread and similar | input of 04 §4.1 | `W:Stalk` 2744672 |
| Fear Sense | Kavat | The Kavat senses the weaknesses of enemies within 25m. For 25s, its attacks deal +200% damage and stagger with a 30% chance of knockdown. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Fear_Sense` 2803121 |
| Pounce | Kavat | The Kavat pounces at an enemy, dealing 90% Damage and stunning them for a short duration. | none: companion AI damage (`00` §1.3); opens the target to a finisher for about 3.3 s | – | – | – | – | `W:Pounce` 2821144 |
| Sharpened Claws | Kavat | A vicious attack dealing 300% damage that sunders armor by 120% and rends flesh. | armor −120 %, once per target | precept | armor strip, with Corrosive Projection (S) | target armor | 04 §5.13, 05 §9.6 | `W:Sharpened_Claws` 2795302 |
| Tek Assault | Kavat | Kavat has 60% chance to ignore Lethal Damage and be immune for 4s. | none: defence or healing | – | – | – | – | `W:Tek_Assault` 2775837 |
| Tek Enhance | Kavat | +30% Kavat Ability Duration | Cat's Eye 13 s instead of 10 s (uptime 13 of 33 s), Charm 39 s instead of 30 s | always | duration of the buffs (S) | as those buffs | missing; a uptime input of 04 §5.11 covers it | `W:Tek_Enhance` 2775765 |
| Territorial Aggression | Kavat | The Kavat stakes their territory in a radius of 6m for 15s. Each second, enemies within this area have a 30% chance of being attacked by a shadow Kavat. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Territorial_Aggression` 2696200 |
| Swipe | Kavat Claws | Strikes 4 additional enemies and increases Attack Range by 2m. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Swipe` 2696203 |
| Mecha Recharge | Kubrow | +90% Shield Recharge | none: defence or healing | – | – | – | named in 09 §19 | `W:Mecha_Recharge` 2813306 |
| Mecha Overdrive | Kubrow Claws | +60% Primary Weapon Status Chance added to Companion +90% Status Duration | none: companion AI damage (`00` §1.3) | – | – | – | named in 09 §19 | `W:Mecha_Overdrive` 2813304 |
| Infectious Bite | Medjay Predasite | An attack that deals +200% Finisher Damage and infects the target with a Virus that grows 4 volatile pustules that react to damage and explode. | 1 Viral status on a survivor; the pustules store the damage of 3 s and burst with 100 % of it in 3 m | precept | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34; the store: R3-AU-37 | `W:Infectious_Bite` 2696210 |
| Paralytic Spores | Medjay Predasite | Charges at an enemy within 30m dealing 160 damage. This releases spores that affect enemies within 15m, opening them up to Melee Finishers, and slowing them by 50% for 10s. | none for damage; opens enemies within 15 m to melee finishers (finisher mode, 04 §7.2) | – | – | – | – | `W:Paralytic_Spores` 2699552 |
| Anti-Grav Grenade | MOA | A grenade that levitates enemies in a 6m. After 6s afflicted enemies come crashing down, causing Impact Damage equal to 80% of the damage taken while floating. | levitates; 80 % of the damage the target takes in 6 s is dealt again as Impact | grenade, about 20 s cooldown | store of dealt damage (module text) | targets within 6 m | missing: R3-AU-37 | `W:Anti-Grav_Grenade` 2696127 |
| Blast Shield | MOA | Overshields increased by +3000. Leap at an enemy within 10m dealing 30 Impact Damage and knocking down other enemies within 5m and resets Overshields. | none: defence or healing | – | – | – | – | `W:Blast_Shield` 2791534 |
| Hard Engage | MOA | Engages enemies within 10m with melee attacks, dealing 90 Impact Damage. Melee attacks are enhanced by Mods equipped in the Moa's weapon. | none: companion behaviour only | – | – | – | named in 02 §6 | `W:Hard_Engage` 2716747 |
| Security Override | MOA | Auto-hacks consoles over 2s. 30% chance to mind control basic robotic enemies and turrets in 30m for 14s after Hacking. | none: crowd control only | – | – | – | – | `W:Security_Override` 2821229 |
| Shockwave Actuators | MOA | Blasts a shockwave knocking down those within 12m. The shockwave recharges every 10s. | none: crowd control only | – | – | – | – | `W:Shockwave_Actuators` 2696129 |
| Stasis Field | MOA | Creates a stasis field for 30s. While inside the field, all enemy projectiles move 90% slower and deal 60% less Damage. | none: defence or healing | – | – | – | – | `W:Stasis_Field` 2698906 |
| Tractor Beam | MOA | +100% Aim Glide Duration -50% Gravity | none: movement only | – | – | – | – | `W:Tractor_Beam` 2696131 |
| Whiplash Mine | MOA | Deploys a tether mine snaring all enemies in a 20m. After 3s, all enemies still in range get pulled to the mine. | none: crowd control only | – | – | – | – | `W:Whiplash_Mine` 2824599 |
| Auto Omni | Nautilus | Nautilus has 100% chance to repair nearby Railjack hull damages and extinguishes fires on Railjack. Cooldown: 20s. | none: Railjack repair | – | – | – | – | `W:Auto_Omni` 2696116 |
| Cordon | Nautilus | Nautilus forces enemies within 30m of the target into clusters for easier targeting. Cooldown: 15s. | none: crowd control only | – | – | – | – | `W:Cordon` 2780745 |
| Botanist | Oxylus | Oxylus Sentinel will automatically pick any plants within 50m over 2.0s. | none: loot or ammo | – | – | – | – | `W:Botanist` 2700866 |
| Scan Aquatic Lifeforms | Oxylus | Reveals hotspots within 100m and applies Luminous Dye to fish within 40m. | none: codex or scanning | – | – | – | – | `W:Scan_Aquatic_Lifeforms` 2696119 |
| Scan Matter | Oxylus | Reveals resource containers and mineral deposits within 60m. Automatically breaks containers and collects resources every 3s. | none: loot or ammo | – | – | – | – | `W:Scan_Matter` 2817710 |
| Panzer Devolution | Panzer Vulpaphyla | Devolves into its larval form when downed and attacks enemies with quills, dealing 60 Viral Damage each. Regains true form after 30s. | Viral spores, 1 Viral status per second each | only while the companion is down | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Panzer_Devolution` 2730240 |
| Viral Quills | Panzer Vulpaphyla | Launches 6 quills at enemies within 20m, each dealing 60 Viral Damage with 40% Status Chance. If the target is affected by a Viral Status, a Spore is added. 4s cooldown. | up to 10 Viral spores that keep Viral statuses on the target | precept, 4 s cooldown | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Viral_Quills` 2779129 |
| Anabolic Pollination | Pharaoh Predasite | Release a cloud of spores that persists for 10s increasing Toxin Damage by +100% for 15s. | Toxin +100 % for 15 s, does not combine | spores lie for 10 s, each touch renews the 15 s; 16 s cooldown: can be permanent | E[TOX] (S) | all weapons, archguns, robotic weapons; not exalted (bug) | missing: R3-AU-14 | `W:Anabolic_Pollination` 2823858 |
| Endoparasitic Vector | Pharaoh Predasite | Transmit an endoparasite to an enemy within 30m. Tentacles spawn from it, clinging to enemies within 10m slowing them as they move further from the parasite, and dealing 20 Viral Damage/sec over 5s. | 1 Viral status per second for about 4 s | precept, about 11 s cooldown | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Endoparasitic_Vector` 2832510 |
| Volatile Parasite | Predasite | Every 15s spits out a maggot that latches onto the nearest enemy, drawing fire from those within 40m. On death, the maggot bursts, dealing 100% of accumulated damage Viral Damage (+40% damage if the enemy dies while latched) to… | none known: it bursts with "100% of accumulated damage", but no source says whose damage it stores (R3-AU-37) | – | – | – | – | `W:Volatile_Parasite` 2696209 |
| Howl | Raksa Kubrow | The kubrow cries out with a blood-curdling howl that strikes fear into 15 enemies within 24m for 16s. | none: crowd control only | – | – | – | named in 05 §15.4 | `W:Howl` 2835567 |
| Protect | Raksa Kubrow | The kubrow comes to the defense of its master, replenishing both of their shields by 30% of its maximum shields and adding its shield regeneration rate to its master's for 3s. | none: defence or healing | – | – | – | – | `W:Protect` 2835568 |
| Accelerated Deflection | Robotic | +90% Shield Recharge -45% Shield Recharge Delay | none: defence or healing | – | – | – | – | `W:Accelerated_Deflection` 2821780 |
| Anti-Grav Array | Robotic | Increase height of owner's jumps by +40%. | none: movement only | – | – | – | – | `W:Anti-Grav_Array` 2831472 |
| Coolant Leak | Robotic | Unleashes a 10m radial blast of Cold when multiple enemies are nearby. Add 3 stacks. 10s cooldown. | 3 Cold statuses, 10 s cooldown, needs 2 enemies within 10 m | aura pulse | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Coolant_Leak` 2804634 |
| Guardian | Robotic | Boosts owner's shield by 100% when it runs out. | none: defence or healing | – | – | – | named in 00 §6.1; 05 §4.1, §4.4 | `W:Guardian` 2768427 |
| Manifold Bond | Robotic | Companion Precept Mods apply Status Effects from Companion weapons. Killing enemies with 3 or more unique Status Effects reduces Companion Ability cooldowns by 3s. | precepts put one status of every damage type of the companion weapon on the target, 1 damage per tick | precept hit | external status (T-43) (S) | target; can own the Heat pool | T-43 has no preset: R3-AU-34 | `W:Manifold_Bond` 2832616 |
| Odomedic | Robotic | Every 3m traversed by Wall Running regenerates +40 Health over 4s. This effect can stack up to 3x. | none: defence or healing | – | – | – | – | `W:Odomedic` 2821779 |
| Sanctuary | Robotic | Creates a shield with 1800 Health around the player when they are reviving fallen allies. | none: defence or healing | – | – | – | – | `W:Sanctuary_(Mod)` 2827329 |
| Shield Charger | Robotic | Increase Warframe Max Shields and Shield Regeneration by 60% for 10s. | none: defence or healing | – | – | – | – | `W:Shield_Charger` 2706166 |
| Spare Parts | Robotic | Companion marks a target every 15s for 15s. The target becomes 200% more likely to drop an item when killed. | none: loot or ammo | – | – | – | – | `W:Spare_Parts` 2832619 |
| Vacuum | Robotic | 13.5m Companion Gather-Link. Detects and collects items, including mods. | none: loot or ammo | – | – | – | – | `W:Vacuum` 2837728 |
| Companion Weapon Riven Mod | Robotic Weapon | You will need to prove yourself before I reveal the beauty within this work. | riven stats | always | riven rules | robotic weapon | 04 §8 | `W:Riven_Mods` 2839074 |
| Dig | Sahasa Kubrow | The kubrow sniffs out buried objects and digs them up. +270% Success Chance | none: loot or ammo | – | – | – | – | `W:Dig` 2794093 |
| Ferocity | Sahasa Kubrow | Kubrow attacks an enemy open to finishers with +300% crit chance. If the enemy dies during the attack, enemies within 6m have a 30% chance to be knocked down and opened to finishers. | none: companion AI damage (`00` §1.3) | – | – | – | named in 10 §4.1; register | `W:Ferocity` 2696192 |
| Assault Mode | Sentinel | Sentinel will attack the first visible enemy within 30m. | none: companion behaviour only | – | – | – | – | `W:Assault_Mode` 2696098 |
| Fired Up | Sentinel | 5% Heat Damage on weapon per hit. Stacks up to 100%. Resets after 5s with no hits. | Heat +5 % per hit, 20 stacks, combines | robotic weapon hits, 5 s | combining Heat (S) | robotic weapon | AC-32 | `W:Fired_Up` 2813480 |
| Primed Regen | Sentinel | Sentinel recovery time reduced by 35s. Revives with 10s of invulnerability. | none: defence or healing | – | – | – | – | `W:Primed_Regen` 2696100 |
| Regen | Sentinel | Sentinel recovery time reduced by 20s. Revives with 10s of invulnerability. | none: defence or healing | – | – | – | – | `W:Regen` 2696099 |
| Repair Kit | Sentinel | +18 Companion Health Regen/s | none: defence or healing | – | – | – | – | `W:Repair_Kit` 2696097 |
| Sacrifice | Sentinel | Sentinel incapacitates itself to revive its downed owner to 100% health and shields in 4s. Sentinel Recovery timer increases by 15s. +15s Companion Recovery Time | none: defence or healing | – | – | – | – | `W:Sacrifice` 2696102 |
| Self Destruct | Sentinel | Explodes when incapacitated, dealing 600 Blast Damage in a 18m radius and knocking down nearby enemies. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Self_Destruct` 2804651 |
| Ambush | Shade | When Ghost invisibility is broken, Shade's owner is granted +240% Weapon Damage for 3s. | Damage +240 % for 3 s | Ghost invisibility breaks (c) | A, with Serration (S) | equipped weapon | AC-32 | `W:Ambush` 2837683 |
| Ghost | Shade | Cloaks owner when enemies are within 24m. The cloak is disrupted if owner attacks. | makes the owner invisible until he attacks | enemies within 24 m | sets while_invisible | stealth, Ambush | input of 04 §4.1 | `W:Ghost` 2835218 |
| Revenge | Shade | Sentinel will not attack an enemy unless that enemy has attacked the Sentinel's master within 10m. | none: companion behaviour only | – | – | – | – | `W:Revenge` 2696123 |
| Sly Devolution | Sly Vulpaphyla | Devolves into its larval form when downed and regains its true form after 30s. Your kills reduce enemy accuracy against Warframes by 20% for 8s. | none: defence or healing | – | – | – | – | `W:Sly_Devolution` 2805974 |
| Survival Instinct | Sly Vulpaphyla | On Bullet Jump: Enemies lose sight of you for 1.5s. 5s cooldown. | none: defence or healing | – | – | – | – | `W:Survival_Instinct` 2810500 |
| Charm | Smeeta Kavat | Smeeta Kavat has a 40% chance every 27s to bestow its owner with good fortune. | crit chance at least 200 % for 30 s | random | CC_min (S) | all weapons | 04 §5.11 | `W:Charm` 2837530 |
| Mischief | Smeeta Kavat | Smeeta Kavat becomes invisible for 9s every 7s while a decoy kavat draws fire. Decoy has a 15% chance to evade damage and blinds nearby enemies on death. | none: defence or healing | – | – | – | – | `W:Mischief` 2696205 |
| Savagery | Sunika Kubrow | The Kubrow rushes at 8 enemies within 10m, dealing damage and knocking them over. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Savagery` 2821223 |
| Unleashed | Sunika Kubrow | The kubrow hunts for Eximus units protected by Overguard within 60m and deals +300% Damage against Overguard. | none: companion AI damage (`00` §1.3) | – | – | – | named in 05 §11 | `W:Unleashed` 2821552 |
| Molecular Conversion | Taxon | Blast enemies within 10m, converting 200 Damage into Shields for the Warframe. | none: defence or healing | – | – | – | – | `W:Molecular_Conversion` 2804774 |
| Retarget | Taxon | Sentinel will attack first visible enemy within 30m | none: replaced, not obtainable. succeeded by Assault Mode in 24.0 (S) | – | – | – | – | `W:Retarget` 2728921 |
| Draining Bite | Vasca Kavat | Vasca Kavat inflicts 5 stacks of Slash at 150% of its melee damage and restores 10% Health to itself. | 5 Slash statuses | precept, 20 s cooldown | external status (T-43) (S) | target | T-43 has no preset: R3-AU-34 | `W:Draining_Bite` 2772210 |
| Transfusion | Vasca Kavat | When its Master is bleeding out, the Vasca Kavat sacrifices 20% of its Health to raise them. | none: defence or healing | – | – | – | – | `W:Transfusion` 2827420 |
| Acidic Spittle | Vizier Predasite | Every 5s spit acidic tar at an enemy within 30m, blinding them for 12s and dealing 120 Corrosive Damage. | none: companion AI damage (`00` §1.3) | – | – | – | – | `W:Acidic_Spittle` 2721878 |
| Iatric Mycelium | Vizier Predasite | Release a trail of spores every 8s that heal the companion and its allies for 300 health over 5s. | none: defence or healing | – | – | – | – | `W:Iatric_Mycelium` 2728602 |
| Martyr Symbiosis | Vulpaphyla | Drains and stores 20 health from corpses within 25m up to 40% of your health. If your health falls below 10%, Companion downs itself to heal you. | none: defence or healing | – | – | – | – | `W:Martyr_Symbiosis` 2804104 |
| Crowd Dispersion | Wyrm | Unleashes a 10.0m radial knockdown when multiple enemies are nearby, dealing 10.0 Damage. | none: crowd control only | – | – | – | – | `W:Crowd_Dispersion` 2804622 |
| Negate | Wyrm | Sentinel prevents Status Effects from applying to its owner once every 5s. | none: defence or healing | – | – | – | – | `W:Negate` 2792207 |
| Warrior | Wyrm | Sentinel will attack the first visible enemy within 30m. | none: replaced, not obtainable. succeeded by Assault Mode in 24.0 (S) | – | – | – | – | `W:Warrior` 2259927 |

#### 2.3.4 Stances

A stance gives no bonus of its own; its multipliers and forced procs are read from the stance data (07).

| Mod | Fits | Text at maximum rank | Effect on weapon damage | Trigger, duration | Place in the formula | Attacks it reaches | In our spec | Source |
|---|---|---|---|---|---|---|---|---|
| Butcher's Revelry | Assault Saw | Stance: Rip and rend with this Assault Saw stance. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Butcher's_Revelry` 2818092 |
| Harrowing Spire | Bayonet | Relentless jabs and powerful sweeping lunges. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Harrowing_Spire` 2795015 |
| Defiled Snapdragon | Blade And Whip | Sudden lashes, lethal slashes. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Defiled_Snapdragon` 2719513 |
| Tainted Hydra | Blade And Whip | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Tainted_Hydra` 2588336 |
| Four Riders | Claws | Fast strikes, powerful slams. | status chance ×1.5 on attacks 1 and 2 of Three Lessons | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Four_Riders` 2719528 |
| Malicious Raptor | Claws | Puncturing strikes and quick slashes. | status chance ×1.5 on attacks 1 and 2 of Three Lessons | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Malicious_Raptor` 2719529 |
| Scarlet Hurricane | Claws | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Scarlet_Hurricane` 2588186 |
| Vermillion Storm | Claws | Kicks woven between spinning slashes. | status chance ×1.5 on attacks 1 and 2 of Three Lessons | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Vermillion_Storm` 2795350 |
| Homing Fang | Daggers | Fast strikes, many hits. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Homing_Fang` 2719523 |
| Piercing Fury | Daggers | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Piercing_Fury` 2587987 |
| Pointed Wind | Daggers | Spiral strikes, lifting combos. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Pointed_Wind` 2719512 |
| Stinging Thorn | Daggers | Vigorous slashes with forceful stabs. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Stinging_Thorn` 2719524 |
| Serene Storm | Desert Wind | Stance: With his Restraint eroded, Baruuk commands the Desert Wind to deliver powerful radial strikes with his fists and feet. Each moment commanding the storm restores his Restraint. | none: ability stance; multipliers are stance data (07) | – | – | – | named in 01 §4.3; 07 §4.2, §6.7 | `W:Serene_Storm_(Stance)` 2794657 |
| Razorwing | Diwata | Stance: Shrink down and take flight, while razorflies attack nearby enemies and amplify the damage they take. | none: ability stance; multipliers are stance data (07) | – | – | – | named in 01 §4.3; 04 §5.7 | `W:Razorwing` 2822521 |
| Biting Piranha | Dual Daggers | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Biting_Piranha` 2587355 |
| Gnashing Payara | Dual Daggers | Lunging punctures with impaling spirals. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Gnashing_Payara` 2719525 |
| Sinking Talon | Dual Daggers | Strong, focused attacks with multi-hit spins. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Sinking_Talon` 2719526 |
| Spinning Needle | Dual Daggers | Swift stabs, twisting slashes. | status chance ×2 on attacks 1 and 3 of True Kiss | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Spinning_Needle` 2719961 |
| Mountain's Edge | Dual Nikanas | Sharp movements with wide reach. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Mountain's_Edge` 2719514 |
| Carving Mantis | Dual Swords | Strong slashes and quick stabs that keeps momentum forward. | status chance ×1.25 on attack 2 of Northern Coil | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Carving_Mantis` 2659127 |
| Crossing Snakes | Dual Swords | Multi-angle strikes and deadly thrust attacks. | status chance ×1.25 on attack 2 of Northern Coil | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Crossing_Snakes` 2658717 |
| Dividing Blades | Dual Swords | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Dividing_Blades` 2587521 |
| Swirling Tiger | Dual Swords | Fanning, multi-hit strikes. | status chance ×1.25 on attack 2 of Northern Coil | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Swirling_Tiger` 2719508 |
| Exalted Blade | Exalted Blade | Stance: Summon a sword of pure light and immense power. | none: ability stance; multipliers are stance data (07) | – | – | – | named in 00 §2.4, §3.1a; 01 §4.3, §4.4 | `W:Exalted_Blade_(Stance)` 2658083 |
| Fracturing Wind | Fists | Fast, multi-hit strikes with powerful finishers. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Fracturing_Wind` 2719531 |
| Gaia's Tragedy | Fists | Slow, powerful strikes. | status chance ×2 on the last attack of Ocean's Contempt and on attacks 1 and 3 of Mountain's Rage | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Gaia's_Tragedy` 2719532 |
| Quaking Hand | Fists | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Quaking_Hand` 2588089 |
| Seismic Palm | Fists | Methodical strikes with reaching combos. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Seismic_Palm` 2719530 |
| Astral Twilight | Glaives | Orbiting slashes and lashing strikes. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Astral_Twilight` 2728742 |
| Celestial Nightfall | Glaives | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Celestial_Nightfall` 2587413 |
| Gleaming Talon | Glaives | Fast arcing strikes. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Gleaming_Talon` 2719543 |
| Bullet Dance | Gunblade | Sharpened blades dance with gunfire. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Bullet_Dance` 2788390 |
| High Noon | Gunblade | Bullets spray between wicked slash attacks. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:High_Noon` 2788394 |
| Crashing Havoc | Hammers | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Crashing_Havoc` 2587472 |
| Crushing Ruin | Hammers | Aerial attacks with Crowd Control combos. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Crushing_Ruin` 2777328 |
| Shattering Storm | Hammers | Methodical strikes and high impact combos. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Shattering_Storm` 2812572 |
| Cleaving Whirlwind | Heavy Blade | Arcing cuts with spinning finish. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Cleaving_Whirlwind` 2672369 |
| Noble Cadence | Heavy Blade | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Noble_Cadence` 2587951 |
| Rending Crane | Heavy Blade | Downward cuts with an impact combo. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Rending_Crane` 2719541 |
| Tempo Royale | Heavy Blade | Sweeping strikes and twisting slashes. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Tempo_Royale` 2766166 |
| Galeforce Dawn | Heavy Scythe | Wide slashes and heavy strikes. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Galeforce_Dawn` 2813574 |
| Primal Fury | Iron Staff | Stance: Summon the iron staff and unleash fury. | none: ability stance; multipliers are stance data (07) | – | – | – | named in 01 §4.3; 04 §5.6 | `W:Primal_Fury_(Stance)` 2658278 |
| Landslide | Landslide Fists | Stance: Bash enemies with an explosive sliding punch, repeat up to three times for a combo attack. Each hit in the three-punch combo increases the radius of the attack. Energy cost is reduced with each hit of Landslide. Install… | none: ability stance; multipliers are stance data (07) | – | – | – | named in 01 §4.3, §9; 07 §6.10, §7.4 | module (no page of its own) |
| Cyclone Kraken | Machetes | Brutal strikes with deft movement. | status chance ×1.5 on attacks 1 and 2 of Gale Triton and on attacks 2 and 3 of Thunder Hydra; ×1.1 on a fifth hit of Rolling Wave | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Cyclone_Kraken` 2719515 |
| Rending Wind | Machetes | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Rending_Wind` 2588134 |
| Sundering Weave | Machetes | Steady chopping strikes with focused damage. | status chance ×1.5 on attacks 1 and 2 of Rapid Current and on attack 2 of Flash Flood; ×1.1 on a fifth hit of Rolling Wave | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Sundering_Weave` 2719516 |
| Blind Justice | Nikanas | Reverse grip style emphasizing slashing and impaling strikes. | status chance ×2 on hit 3 of attack 3 of Zatōs Creed | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Blind_Justice` 2664954 |
| Decisive Judgement | Nikanas | Fierce, double-handed strikes. | status chance ×1.5 on the last attack of Swift Retribution; ×2 on hit 1 of attack 1 and on attack 2 of Consent Decree | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Decisive_Judgement` 2666022 |
| Fateful Truth | Nikanas | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Fateful_Truth` 2587597 |
| Tranquil Cleave | Nikanas | Powerful arcs with frenzied combo. | status chance Breathless Lunge: ×1.5 and ×1.25 on hits 2 and 3 of attack 1, ×2 on attack 3 | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Tranquil_Cleave` 2664952 |
| Atlantis Vulcan | Nunchaku | Rapid strikes, deceptive movements. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Atlantis_Vulcan` 2719544 |
| Mafic Rain | Nunchaku | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Mafic_Rain` 2587850 |
| Argent Scourge | Polearms | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Argent_Scourge` 2587311 |
| Bleeding Willow | Polearms | A blend of strong and rapid strikes with leaping combos. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Bleeding_Willow` 2719535 |
| Shimmering Blight | Polearms | Fast spinning attacks and staggering strikes. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Shimmering_Blight` 2658842 |
| Twirling Spire | Polearms | A mix of sweeping attacks with precise strikes. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Twirling_Spire` 2658134 |
| Cunning Aspect | Rapiers | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Cunning_Aspect` 2587491 |
| Vulpine Mask | Rapiers | Swift cuts, lancing strikes. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Vulpine_Mask` 2719517 |
| Reaping Spiral | Scythes | Far flung attacks and multi-hit combos. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Reaping_Spiral` 2814389 |
| Shadow Harvest | Scythes | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Shadow_Harvest` 2588208 |
| Stalking Fan | Scythes | Lunging spirals and shattering combos. | status chance ×2 on attack 3 of Shadow Wing | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Stalking_Fan` 2719537 |
| Ravenous Wraith | Shadow Claws | Stance: When the Death Well fills, Sevagoth's Shadow form is ready to be released. Tear the enemy asunder with a collection of melee-focused abilties. | none: ability stance; multipliers are stance data (07) | – | – | – | named in 07 §4.1, §4.2; 09 §2.3, §3.3 | `W:Ravenous_Wraith` 2610880 |
| Blade Storm | Shadow Clones | Stance: Project fierce Shadow Clones of Ash upon groups of distant enemies. Join the fray using Teleport. The Shadow Clones can be upgraded with mods. | none: ability stance; multipliers are stance data (07) | – | – | – | named in 01 §4.3; 07 §6.10, §7.4 | module (no page of its own) |
| Shattered Lash | Shattered Lash | Stance: Lash out with stream of shattered glass, or hold for an arcing strike. Stats are boosted by the equipped mods on Shattered Lash. | none: ability stance; multipliers are stance data (07) | – | – | – | named in 01 §4.3, §9; 07 §6.10, §7.4 | module (no page of its own) |
| Brutal Tide | Sparring | Round-house attacks and leaping fists. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Brutal_Tide` 2719534 |
| Grim Fury | Sparring | Lightning fast hit chains and hard-hitting combos. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Grim_Fury` 2719533 |
| Vicious Approach | Sparring | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Vicious_Approach` 2588411 |
| Clashing Forest | Staves | Arcing strikes and focused combos. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Clashing_Forest` 2659048 |
| Crashing Timber | Staves | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Crashing_Timber` 2587473 |
| Flailing Branch | Staves | Lifting strikes and whirlwind combos. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Flailing_Branch` 2719538 |
| Eleventh Storm | Sword And Shield | Rapid attacks using sword and shield. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Eleventh_Storm` 2698874 |
| Final Harbinger | Sword And Shield | Powerful slashes and shield attacks. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Final_Harbinger` 2658343 |
| Last Herald | Sword And Shield | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Last_Herald` 2587822 |
| Crimson Dervish | Swords | Strong whirlwind attacks. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Crimson_Dervish` 2698991 |
| Iron Phoenix | Swords | Fast cutting attacks with puncture finish. | status chance ×2 on attack 1 of Wings and Beak | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Iron_Phoenix` 2743660 |
| Rising Steel | Swords | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Rising_Steel` 2588161 |
| Swooping Falcon | Swords | Quick slashes with spinning lunges. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Swooping_Falcon` 2719520 |
| Vengeful Revenant | Swords | Hate... Dread... Despair... | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Vengeful_Revenant` 2719519 |
| Gemini Cross | Tonfas | A style exhibiting sweeping slash attacks and swift jabs. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Gemini_Cross` 2719545 |
| Sovereign Outcast | Tonfas | An outlandish style with sweeping attacks. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Sovereign_Outcast` 2719546 |
| Star Divide | Tonfas | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Star_Divide` 2588288 |
| Wise Razor | Two-Handed Nikana | Deftly executed sweeps and slashes. | status chance ×1.75 on attack 2 of Lover's Farewell | those attacks | M_sc,w (S) | as named | missing or ignored (OQ-714): R3-AU-36 | `W:Wise_Razor` 2702352 |
| Hysteria | Valkyr Talons | Stance: Valkyr is imbued with energy and becomes a ball of vicious rage, capable of unleashing a torrent of deadly claw attacks on unsuspecting foes. | none: ability stance; multipliers are stance data (07) | – | – | – | named in 01 §4.3, §4.8; 04 §2.12, §5.6 | `W:Hysteria_(Stance)` 2795064 |
| Slicing Feathers | Warfans | Twirling, acrobatic slashes with a refined touch. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Slicing_Feathers` 2719521 |
| Votive Onslaught | Warfans | Precise, focused arcs and cuts not hampered by pity. | none of its own: multipliers and forced procs are stance data (07) | – | – | – | – | `W:Votive_Onslaught` 2719522 |
| Whipclaw | Whipclaw | Stance: Send enemies reeling with a deafening whipcrack. Stats are boosted by the equipped mods on Whipclaw. | none: ability stance; multipliers are stance data (07) | – | – | – | named in 01 §4.3; 04 §5.7 | module (no page of its own) |
| Burning Wasp | Whips | Chaining combos. | Electricity and Toxin damage ×1.5 on attack 1 and ×1.25 on attack 2 of Sparking Torture (Impact ×1.1 on attack 2) | those attacks | factor per type (S) | as named | missing: R3-AU-36 | `W:Burning_Wasp` 2794983 |
| Coiling Viper | Whips | Powerful arcing strikes with energetic flips. | Electricity and Toxin damage ×1.25 on attacks 1 and 2 of Tumbling King (Impact ×1.25 on attack 1) | those attacks | factor per type (S) | as named | missing except the Impact part: R3-AU-36 | `W:Coiling_Viper` 2698972 |
| Lashing Coil | Whips | Fighting form devised for Conclave. | none: Conclave only (`00` §1.3) | – | – | – | – | `W:Lashing_Coil` 2587821 |

## 3. Findings

Order: by severity, then by topic. "Now" is what the spec or the register says today. Every page is quoted with its revision id. Effects are calculated with python3; unless another
value is named, at maximum rank and Ability Strength 1. None of these points is in the register, except where a line says so. R3-AU-35 to 38 were added by the verifier.

### R3-AU-01 Napalm Grenades changes the whole attack, not only the ground
- Severity: major
- Spec location: 04 §5.3 ("multi-target in effect; no single-target value here"); 02 §4.6 (of all mods ΣSC_abs lists only Entropy Burst)
- Evidence: (S, with numbers) `W:Napalm_Grenades` intro, rev 2789386: "The weapon also gains increased status chance, and its damage type is changed to purely Heat and overall damage increased by ~73%". §Notes: "an unmodified
  Secura Penta equipped with nothing but Napalm Grenades will deal 325 Heat area of effect damage, as well as 325 Heat direct impact damage"; "direct impacts will create a separate 100 Heat which procs";
  "Penta's grenades are changed to detonate on contact"; the patch "do not deal direct damage, but instead proc Heat status effect when enemies enter". §Patch History, U34: "Final Status Chance". Module: "+30 Final Status Chance". The page adds: grenades are
  "still maintaining the manual detonation function"; "The Heat status effect is not affected by status duration mods" (patch); "The fire patches generated by this mod last about 5 seconds". `W:Secura_Penta` §Patch History, 24.5.5: the napalm projectiles were changed "so that they better reflect the Penta's stats".
  (T, added by verifier) Prof_Blocks_007, "Galvanized Mods April 2023 retest", tab Calculator (Scratchpad), row 17: "Secura Penta w Aug, Napalm Grenades Impact", base 325 Heat, expected 1727, observed 1727 (= 325 × 4.25 × 1.25; the 1.25 is the Heat weakness of the test target, my reading). WFCD list, CO sheet, rows 178 to 180: for Penta, Carmine Penta and Secura Penta with napalm the contact hit adds
  at 100 % and is 50 % of the total (18 % and 20 % without), so impact and explosion are equal on all three.
- Effect: Secura Penta 75 Impact + 300 Blast = 375 becomes 325 + 325 = 650, ×1.733. The type changes from Blast to Heat, so Heat now combines as the innate element and the Heat procs strip armor. Status chance 26 % → 56 % (plain Penta 10 % → 40 %); read as a relative
  bonus it would be 34 %.
- Proposed correction: a mod-made attack record for the three Pentas: impact and explosion of equal size, each 325 Heat (Secura), Galvanized status bonus additive on the impact, trigger "explodes on contact" (manual detonation in the air stays possible), one extra instance of 100 Heat with a forced Heat proc on a direct hit, status chance through
  ΣSC_abs +0.30. The patch is a Heat status source, not damage. Exclusive with Tether Grenades.
- Confidence: high for Secura Penta (tested reading), type and status chance; high that both parts are equal on Penta and Carmine Penta, but their size (75 + 350 without the mod) is in no source: test R3-T1.
- Verification: corrected (2026-12-29): page, module and spec opened, 650 / 375 = 1.733 recomputed. The grenades can still be detonated by hand; patch duration, the status duration rule and two sheet sources added; the draft had no test, the sheet has one for the impact of Secura Penta. That Heat combines "as the innate element" is an inference; the page only says that direct hits and patches stay Heat when the grenade is modded to Gas or Radiation.

### R3-AU-02 Vile Discharge deals the Embolist's damage a second time
- Severity: major
- Spec location: 04 §5.3, 06 §6.7; register AC-68 and AC-198 (b) cover only the CO behaviour and the 10 Impact of the contact hit
- Evidence: (S) `W:Vile_Discharge` §Notes, rev 2804981: "Discharge damage is charged by Embolist's main attack, any DoTs inflicted by it. Discharge damage itself (including any forced procs) does not charge a new Discharge"; "Charge amount is normally 1:1 of output
  damage. For example, it ignores enemy health types, enemy armor, and debuff amps such as Viral, but is affected by player damage buffs"; "Overkill damage does not count"; "Discharge explosion is 100% Toxin"; "The explosion is not directly affected by any mods except Fulmination"; "cannot deal critical damage or
  Status Effects"; "base fire rate of ~2.5 that is affected by fire rate mods, meaning it cannot perform other actions for 0.4 seconds". Cap 30,000 at every rank (module and stats table).
- Effect: one discharge per magazine: cycle 33 / 0.5 / 8 + 1.3 = 9.55 s, damage × 2 in 9.95 s, factor 1.92 (page: "can almost double the total damage output"). The cap is reached at 3,141 weapon-side DPS; above that the player must discharge more often.
- Proposed correction: a new attack type "reservoir": charge = Σ weapon-side damage of the primary hits and of the DoT ticks they caused (before the enemy side), capped at 30,000; on release one Toxin instance of that size (6 m, "~80%" falloff), no crit, no status except a forced one from Valence Formation, no A, E, F of its own,
  enemy side as usual (Toxin passes shields). Input: discharges per magazine (default 1, at the end). Contact hit 10 Impact with A, E, F, without multishot. Cascadia Empowered and the Slash ticks of Seeking Talons also charge it (page).
- Confidence: high for the rule; medium for the enemy side of the explosion (inferred from the charge rule).
- Verification: confirmed (2026-12-29): quotes match; module 33 rounds, cost 0.5, 8 per second, 1.3 s: 9.55 s, factor 1.92 and 3,141 DPS recomputed. "Tested" is not claimed by the page. Falloff, the missing multishot and two more ways to charge added.

### R3-AU-03 Three mods with a "chance to explode" add an instance of a fixed 250 Blast
- Severity: major. Also in `round3-flat-and-excluded-bonuses.md`, R3-FL-09 (found independently, same values)
- Spec location: 04 §5.3 has no row; 04 §6.2 names Concealed Explosives only as a trigger of extra hits. Entropy Spike and Thunderbolt are in no document.
- Evidence: (S) `W:Entropy_Spike` rev 2787639: "dealing 250 Blast in a 10 meter radius"; "Explosion damage can be increased by Faction Damage Mods"; "Base damage mods, status damage mods, elemental mods and universal damage bonuses do not increase explosion damage"; "Explosions cannot apply blast
  status effect and cannot crit"; "Explosions trigger an Extra Hit". `W:Thunderbolt` rev 2739044: "deals 250 Blast damage"; "cannot be increased with base damage, such as Serration, and elemental mods …, but it will be increased by Bane mods"; "zero falloff". `W:Concealed_Explosives` rev 2819548: "250 Blast damage"; "cannot proc Status Effects or crit";
  §Bugs: "will not cause explosions when an enemy is directly hit with a thrown projectile". `W:Kunai_Incarnon_Genesis`: "Concealed Explosives is disabled in Incarnon Form".
- Effect: mean extra damage per projectile, without faction: Entropy Spike 0.20 × 250 = 50, on an unmodded Bolto (64) +78 %, with Hornet Strike +24 %; Thunderbolt 0.30 × 250 = 75, on a charged Dread (336) +22 %, with Serration +8.4 %; Concealed Explosives 200, or 0 on a direct hit.
- Proposed correction: one effect kind "explosion of fixed size": chance p per projectile that lands, D = 250 × (1 + F), one Blast instance, radial, no crit, no status roll, parent of extra hits. p = 0.20 / 0.30 / 0.80. Concealed Explosives 0 on a direct hit, bug switch on. Exclusions (pages): Thunderbolt not on Lenz and without effect on Zhuge Prime, and an arrow
  that explodes is "dissolved" (no punch-through, no Mutalist Cernos cloud); Concealed Explosives without effect on Aegrit and Cantare. Thunderbolt's explosion carries effects of a hit (Evensong's Puncture).
- Confidence: high; Thunderbolt's page does not say whether its explosion can crit or give a status (assumed no, as the other two).
- Verification: confirmed (2026-12-29): the four pages opened, 50 / 64, 75 / 336 and the modded shares recomputed, no row in docs/mechanics (grep). Exclusions added.

### R3-AU-04 Wild Frenzy fires at a fixed rate that no bonus changes
- Severity: major
- Spec location: 04 §5.3 ("FR +4.00 on the alt-fire")
- Evidence: (S, with numbers) `W:Wild_Frenzy` §Notes, rev 2821827: "Both Grakata and Prisma Grakata will have a fire rate of 40 / 44.44 / 50 / 57.14 / 66.67 / 80, despite the Prisma variant having a higher fire rate"; "Abilities and mods that modify fire rate have no effect on this alternate fire mode"; "Aiming will be disabled during the burst"; "the player still has to
  reload".
- Effect: the spec gives 20 × (1 + 4) = 100 rounds/s for Grakata (+25 %) and 21.67 × 5 = 108.4 for Prisma Grakata (+35 %); with a fire-rate mod of +90 % it gives 118 (+47.5 %).
- Proposed correction: attack record "Wild Frenzy": the primary attack with fire rate **set** to 80 (rank table above), FR bonuses and penalties ignored, whole magazine per use, `while_aiming` effects off, then a reload. The crit bonus of Critical Delay stays, its fire-rate penalty does not act.
- Confidence: high
- Verification: confirmed (2026-12-29): page table 40 to 80 for both variants; 100, 108.4 and 118 against 80 recomputed; 04 §5.3 has "FR +4.00". The card's "+400 %" is 4 × 20, not 1 + 4.

### R3-AU-05 Biotic Rounds has no row, so its bonus is either always on or lost
- Severity: major
- Spec location: 04 §5.1 (quoted as an example of an unconditional line), §5.3 (no row; the data-build rule then excludes it)
- Evidence: (S) `W:Biotic_Rounds` rev 2801914: "+150% Viral damage, +150% Magnetic damage, and +150% status chance"; "Viral and Magnetic bonuses are additive to similar mods"; "Status chance bonus is additive to similar mods like Rifle Aptitude"; "Additional weak point kills will refresh the effect duration". Module: "On Weak Point Kill … for 15s".
- Effect: AX-52 with one 90 % element: composition (1 + 0.9 + 3.0) / 1.9 = 2.58 times the damage; status chance 18 % → 45 %.
- Proposed correction: row: E[VIR] +1.50, E[MAG] +1.50 (non-combining), ΣSC_rel +1.50, class (c) `on_weak_point_kill`, 15 s, `refresh`. Remove it from the examples in §5.1.
- Confidence: high
- Verification: confirmed (2026-12-29): page and module agree; 04 §5.1 is headed "Unconditional weapon-mod stat lines" and lists the mod; no row in §5.3; 2.58 and 45 % recomputed. 01 EC-01-53 already calls it conditional, so the documents disagree with each other.

### R3-AU-06 Static Discharge adds hits worth 53 to 77 % of a pair of heavy attacks
- Severity: major. Also in `round3-flat-and-excluded-bonuses.md`, §4 (row Static Discharge) (found independently, same values)
- Spec location: 04 §5.3, 07 §6; only its rank formula stands in 09 §5.3
- Evidence: (S) `W:Static_Discharge` §Notes, rev 2688723: "all enemies within 4 meters of the player will be dealt damage when heavy attacking"; "Deals a 1 damage Electricity proc at the start of the windup"; "Starting with heavy attack one (the spin) then following up with heavy attack two … 24% damage hitting every 0.2 seconds …, then a
  single hit dealing 800% damage"; "Starting with heavy attack two … 80% damage hitting every 0.2 seconds …, then a single hit dealing 240% damage". §Patch History, U19: "(at least) 5 ticks of damage during the charge attack".
- Effect: if "%" is a share of the normal attack's damage (Prova 128) and there are 5 ticks: 128 × (5 × 0.24 + 8.00) = 1,178 per pair of heavies beginning with the spin, 128 × (5 × 0.80 + 2.40) = 819 beginning with the strike; one heavy attack of Prova deals 768, the pair 1,536: +77 % or +53 % without combo. The single last hit of 1,024 is larger than one heavy attack.
- Proposed correction: two mod-made child attacks of the heavy attack, Electricity, 4 m around the player, shares by order as above, and one forced Electricity status at the start of the wind-up (1 damage). Flag the base ("normal attack damage") and the tick count as inferences; the "5 ticks" come from a patch note of Update 19, before the heavy attacks were reworked.
- Confidence: medium (one page note; base of the percentage, mods and combo multiplier are not stated): test R3-T3.
- Verification: corrected (2026-12-29): page quotes match, 1,178 and 819 recomputed. Corrected: compared with the pair of heavy attacks the gain is +77 % / +53 %, not "larger than the heavy attack" as a whole; the forced status and the age of the tick count were missing.

### R3-AU-07 Sentient Barrage removes the explosion and makes the alternate fire refill itself
- Severity: major
- Spec location: 04 §5.3 (only the +300 %); 06 §6.7 (the alternate fire needs kills)
- Evidence: (S) `W:Sentient_Barrage` intro, rev 2729947: "The discharge now has infinite body Punch Through but no longer explodes. Each enemy hit will refill one charge, and reaching a full charge this way increases the Critical Chance and Critical Multiplier of the next discharge". `W:Battacor`: up to 3 charges; "3 charges does 3x
  damage"; the explosion is "inflicting the same damage as the beam itself".
- Effect: single target: the discharge loses its explosion (208 of 416 at the target, −50 %) and with it the better status roll (explosion 50 %, beam 8 %). One enemy refills 1 charge, so a one-charge discharge can be repeated without kills: 208 per 0.4 s charge + 0.2 s = 347 per second, against 330 for the primary fire (inference). The +300 % needs three enemies hit and never comes on a single target.
- Proposed correction: with the mod: delete the child "Secondary Fire AoE"; schedule: first use with 3 charges, then one-charge uses at the attack's own rate; crit bonus only with user input "enemies hit ≥ 3".
- Confidence: high for the lost explosion and the refill; low for the repeat rate. Note for Primary Compression (added by verifier): WFCD list, Compression, row 44: "Sentient Barrage augment does not remove damage bonus from Alt-Fire".
- Verification: confirmed (2026-12-29): page intro, `W:Battacor` and module (208 + 208, charge 0.4 s, rate 5, primary 330 per second) opened; 347 recomputed. The page has no notes section, so the schedule stays an inference. Lost status chance added.

### R3-AU-08 The extra Electricity status of Prototype Shock Coils grows with status chance
- Severity: major
- Spec location: 02 §4.7.2 (E-2.20: "0.20 is not scaled by SC"), OQ-234; 04 §5.3
- Evidence: (S) `W:Prototype_Shock_Coils` §Notes, rev 2814671: "The status chance added by this augment is an independent second roll which also scales with all sources of improved Status Chance." Module: "20% base chance".
- Effect: with +90 % status chance 0.38, with +120 % 0.44, with +240 % 0.68 instead of 0.20: 1.9 to 3.4 times as many of these procs.
- Proposed correction: x_ele with p = 0.20 · (1 + ΣSC_rel) + ΣSC_abs, then M_sc, as E-2.11 with SC0 = 0.20; above 1 it gives more than one proc. This closes that half of OQ-234; "per pellet or per shot" stays open.
- Confidence: high for scaling; medium for ΣSC_abs ("all sources").
- Verification: confirmed (2026-12-29): page note opened, 02 E-2.20 says "0.20 is not scaled by SC"; 0.38, 0.44, 0.68 recomputed. One page note, no test.

### R3-AU-09 Avenging Truth needs the flat term after the damage bucket
- Severity: major. Also in `round3-flat-and-excluded-bonuses.md`, R3-FL-04, which orders all flat terms (found independently, same values)
- Spec location: 00 §1.3 (flat additions after the base bucket are out of scope), 01 §9 OQ-120; no document names the mod
- Evidence: (S, worked example) `W:Avenging_Truth` §Notes, rev 2654944: "The damage stored is added to the Heavy Attack damage after base damage mods like Pressure Point and is affected by the Combo Multiplier"; "applied after base damage bonuses but before elemental damage bonuses"; Silva & Aegis Prime, Pressure Point, Shocking Touch, 4.0x, 3,000 stored:
  "[(1590 × (1 + 120%)) + 3000] × (1 + 90%) × 4".
- Effect: that example: 49,385 instead of 26,585, ×1.86.
- Proposed correction: define the slot X_post in ST-4: Y = B′·(1 + A) + X_post, multiplied by elements, G, F, combo and crit. Members: Avenging Truth (user input: stored damage; one heavy attack per charge). The same slot can hold the effects that 00 §1.3 leaves out today
  (Ballistic Battery; Volt's passive has its own place, after elements), and BP-08 of document 10 already asks for it.
- Confidence: high for the place of the term.
- Verification: confirmed (2026-12-29): 49,384.8 against 26,584.8 recomputed; heavy attack 1,590 is in the module; the mod is in no spec document (grep). The example leaves a possible cap and other factors open.

### R3-AU-10 Spectral Spirit puts Doom on every hit, and Doom deals a share of each hit again
- Severity: major
- Spec location: 04 §5.6 (Grave Spirit row), §5.7; "Doom" stands in the spec only as a condition of Grave Spirit
- Evidence: (S) `W:Doom`, rev 2816036: "stores [Str]35% of every damage instance dealt by Dagath herself within a time limit of 2 seconds. After the time limit elapses …, the spectral sickle strikes its victim to inflict the stored damage as True damage. Phantom Wrath can be triggered again repeatedly"; "capped at 100%, achievable with 286% Ability Strength"; "based on damage dealt
  after all sources of enemy Damage Reduction"; "is also multiplied by Viral status effects"; "affected by" Roar and vulnerabilities. "Strike Doomed foes while Grave Spirit is active to … double the damage stored". `W:Spectral_Spirit` rev 2790188: "Damaging abilities and weapons will apply Doom to enemies"; "will only gain the critical damage bonus … while she is in her spectral
  form"; the doubling "is effectively removed".
- Effect: damage on a Doomed target × (1 + 0.35 · Str · V), V = the Viral factor that acts a second time: without Viral 1.35 (Str 1) to 2.00 (Str 2.86); if the stored damage already contains Viral, with 10 Viral stacks (V = 4.25) 2.49 to 5.25.
- Proposed correction: a user-enabled debuff "Doom": s = min(1, 0.35 · Str), one True instance per 2 s window of s times the damage dealt in it; Viral, Roar and vulnerability act on it again, armor does not. Grave Spirit without the augment doubles the stored amount. With the augment every hit applies it, but only in the spectral form: 10 s × Dur, then a cooldown of 25 s, 1 s shorter per kill (`W:Grave_Spirit`, `W:Spectral_Spirit`); Doom then stays
  15 s × Dur. So at base Duration at most 10 of 35 s for the crit bonus against Doomed targets (+1.00 · Str) and 25 of 35 s for Phantom Wrath, more with kills. Roar and vulnerabilities also act a second time on the stored damage.
- Confidence: high for the 35 % and the cap; low for what is inside the stored number: test R3-T4.
- Verification: corrected (2026-12-29): pages of Doom, Grave Spirit and Spectral Spirit opened, factors 1.35 to 5.25 recomputed. "Permanent" and "always true" were wrong: the form lasts 10 s and has a cooldown. The page says only that the stored damage is taken after damage reduction; whether it contains Viral stays open (R3-T4).

### R3-AU-11 Bursting Mass: the damage of its explosion is not modelled
- Severity: major
- Spec location: 04 §6.2 and 00 E-14 (name it only as "never triggers extra hits"), 09 §5.3 (rank formula of the share), 04 §5.6 (the orb as a buffing field)
- Evidence: (S, worked example) `W:Bursting_Mass` §Notes, rev 2729960: "Adds a separate damage instance to the orb, dealing the accumulated weapon damage in a 15m radius"; "Accumulated damage will be reduced to 66% of the total and Electricity will be added but this will never combine"; the added Electricity is +100 / +366 / +500 / +366 % at 1 / 2 / 3 / 4 multishot;
  "does not inflict status effects"; "Critical bonus damage is not absorbed and the explosion cannot crit"; "Faction damage bonuses cannot contribute damage, but faction bonuses on Mutalist Quanta itself will improve the explosion"; "falls off linearly".
- Effect: per shot through the orb 2.00 × 0.66 = 1.32 times its non-critical damage with the field's Electricity, on top of the shot itself. The page's example (Kulstar, Hornet Strike, Pathogen Rounds, double orb) is recomputed: 845 + 760 + 3,092 = 4,697.
- Proposed correction: reservoir attack (as R3-AU-02) of the Mutalist Quanta, charged by shots of any weapon through the orb: Σ non-crit weapon damage without F × 0.66 with the field element, × 2.00, × (1 + F of the Quanta), × (1 − d / 15 m) for the distance d to the orb, once per orb, one orb at a time. User input: shots through the orb. Attacks that deal damage by a separate explosion do not count
  unless they explode inside the orb.
- Confidence: high
- Verification: corrected (2026-12-29): 845 + 760 + 3,092 = 4,697 recomputed. Added: the linear falloff to 0 at 15 m, the limit of one orb, the exclusion of explosions, and two places where the spec already names the mod.

### R3-AU-12 Spontaneous Singularity replaces the Simulor's attacks
- Severity: major
- Spec location: 04 §5.3, 06 §4.3; the mod is in no document
- Evidence: (S) `W:Spontaneous_Singularity` rev 2729669: "alters the orbs to instantly detonate upon hitting an enemy, dealing additional damage and a chance of generating a singularity …, but removes their ability to bounce off surfaces or merge"; "Singularities last for 5 seconds"; "Orbs that trigger a singularity do not explode". Module: 90 %, 18 %.
- Effect: mean explosion per orb 0.82 × 1.90 = 1.558 times the "Orb Explosion" (Simulor 200 → 312, Synoid Simulor 240 → 374) if the 90 % is its own factor; 1.10 times with Serration if it is added to A. "Orb Merging Damage" (100 / 125) disappears.
- Proposed correction: with the mod, one attack: "Orb Explosion" on contact, factor 1.90 (bucket flagged), happening with probability 0.82 per orb; with 0.18 a singularity of 5 s (Synoid data: 50 Magnetic, 4 per second, no status); no merge attack. The explosion keeps its data: forced Electricity status, falloff 60 % (Simulor) or 100 % (Synoid) over 5 m. A singularity is a buffing field
  (04 §5.6, `W:Buffing_Fields`), so 18 % of the orbs can still make one.
- Confidence: high for the behaviour; low for the bucket and for the singularity's damage: test R3-T5.
- Verification: corrected (2026-12-29): page and module opened, 1.558, 312, 374 and 1.10 recomputed. "No field orb" was too strong: `W:Buffing_Fields` counts "a single orb … or singularity" as a field. Forced status and falloff added.

### R3-AU-13 The body-shot penalty of Meticulous Aim counts twice on damage over time
- Severity: major
- Spec location: 03 §9.2 (body part "in the seed", once); 02 EC-02-43 states the rule and hands it to 03, where it does not exist
- Evidence: (S) `W:Meticulous_Aim` §Notes, rev 2803276: "The -45% bodyshot damage is always applied twice to Slash, Heat, Toxin, and Blast, but will not apply to Electricity or Gas if they are from a headshot."
- Effect: procs of body hits: 0.55² = 0.3025 instead of 0.55; the spec is 82 % too high.
- Proposed correction: 03 §9.2: a second factor (1 − ΣBP) on the ticks of SLA, HEA, TOX and on Blast. "Always" can mean that it also hits the procs of headshots (once, or twice): flagged, default once, because the tick itself is not a headshot.
- Confidence: high for body hits; low for headshots: test R3-T6.
- Verification: confirmed (2026-12-29): page note opened; 03 §9.2 has the body part once "in the seed" and no other rule; 02 EC-02-43 points to 03. 0.3025 against 0.55 recomputed.

### R3-AU-14 Anabolic Pollination is missing from the companion buffs
- Severity: major
- Spec location: 04 §5.11; 01 Table 4.10-B
- Evidence: (S) `W:Anabolic_Pollination` rev 2823858: +100 %, 15 s, "Cooldown of 16s"; "Toxin damage bonus does not combine with other elements"; "affects all players' weapons, archguns (when used as a heavy weapon), all players' companions"; §Bugs: "Doesn't affect Exalted Weapons".
- Effect: with two 90 % elements (2.8 + 1.0) / 2.8 = ×1.36; with one ×1.53; plus Toxin statuses.
- Proposed correction: class (u) row: E[TOX] +1.00, non-combining, not on exalted weapons, companion weapons and amps included. The spores lie for 10 s and each touch renews the 15 s, so with a cooldown of 16 s the buff can be permanent. Whether it raises Toxin DoT is not stated: `dot_scaling` yes, by the default of 03 §9.3, flagged.
- Confidence: high
- Verification: corrected (2026-12-29): page opened, 1.36 and 1.53 recomputed, no hit in docs/mechanics. "Up to 15 of 16 s" was wrong: "can be refreshed by touching the spores again", and the trail lasts 10 s. Amps added.

### R3-AU-15 Loyal Merulina stacks a second Sea Snares vulnerability
- Severity: major
- Spec location: 04 §5.7 (Sea Snares, one entry)
- Evidence: (S) `W:Loyal_Merulina` §Notes, rev 2818130: "Damage vulnerability from the Sea Snares from Loyal Merulina stack with regular Sea Snares from her 1 and is multiplicative like all forms of damage vulnerability"; it works "even if Yareli's Sea Snares ability is overridden".
- Effect: at Strength 1: (1 + 1.00)² = 4 instead of 2.
- Proposed correction: a second entry "Sea Snares (Merulina)" of +1.00 × Str in the multiplicative group, only with the augment, same layer mask as Sea Snares.
- Confidence: high
- Verification: confirmed (2026-12-29): page and `W:Sea_Snares` (100 % × Str at rank 3) opened; (1 + 1)² = 4.

### R3-AU-16 The data list Balefire's alternate fire as an ordinary attack; it exists only with Aegis Gale
- Severity: major. Also in `round3-flat-and-excluded-bonuses.md`, R3-FL-05 (found independently, same values)
- Spec location: 01 Table 4.3-A and 04 §2.14 (rows 95 and 96 only); 06 §11.3
- Evidence: (S) `W:Aegis_Gale` §Notes, rev 2788462: "a burst-fire volley of 4 projectiles"; "[Str]500 base damage plus a bonus [Str]15% of Hildryn's max shields, all dealt as pure Electricity damage"; "Bonus damage is added to the shot's base damage before weapon mods are applied"; "calculated upon casting Aegis Storm, snapshotting"; 5 % / 1.5x / 10 %; "a
  total time of 2.5s per 4 shots". `Module:Weapons/data`, Balefire Charger, "Alt Fire Shot": Burst, BurstCount 4, FireRate 0.75, 500 Electricity, without a word about the mod.
- Effect: with 3,000 maximum shields 950 instead of 500 per shot, ×1.90. Without the augment the attack would be offered although it cannot be fired.
- Proposed correction: gate "Alt Fire Shot" on Aegis Gale and Aegis Storm; base = (500 + 0.15 · maximum shields) · Str at the cast; shots 0.4 s apart, 1.3 s between volleys (1.6 per second). Input: maximum shields.
- Confidence: high
- Verification: confirmed (2026-12-29): page and module opened; the module burst (3 × 0.4 s + 1 / 0.75 s = 2.53 s for 4 shots) agrees with the page's 2.5 s. Fire rate bonuses act on it; overshields do not count.

### R3-AU-17 Holograms of Hall of Mirrors are copies of your attacks, and an augment multiplies them
- Severity: major. Also in `round3-flat-and-excluded-bonuses.md`, R3-FL-11, with Duality and Celestial Twin (found independently, same values)
- Spec location: 04 §3.1 and register AC-130 ("clone damage, out of scope"); 00 §1.3
- Evidence: (S) `W:Hall_of_Mirrors` rev 2836516: at maximum rank two holograms fire guns at 40 % × Str of the weapon's damage each, four copy melee attacks at 20 % × Str each; "Hall of Mirrors' damage multiplier also reduces critical/status chance by the same amount … unless the multiplier is pushed to 100%"; "inherited from the modded stats". §Bugs: "Arsenal lists the damage multiplier
  as 20%, but for ranged weapons it is actually 40%". `W:Hall_of_Malevolence` rev 2659191: 5 % per kill, 10 stacks, "applied multiplicatively and not affected by Ability Strength". `W:Total_Eclipse` rev 2729767: also applies to the holograms.
- Effect: a gun without crits ×1.80; with 100 % crit chance at 4.0x, ×1.44, because the holograms crit at 40 %. With ten kills of Hall of Malevolence ×2.20 and ×1.66.
- Proposed correction: they are no specter with its own aim data but copies of each shot, so model them as extra instances: 2 (guns) or 4 (melee) copies with factor m = 0.40 / 0.20 × Str on damage, min(1, m) on crit and status chance, × 1.50 with the augment, Solar Eclipse only with Total Eclipse. Not on them: arcane and Galvanized stacks (except Melee Retaliation, Melee Doughty and Secondary Fortifier), the melee combo multiplier, shard bonuses to abilities. Thunderbolt's explosion comes at full damage.
- Confidence: high for the numbers; whether the copies hit the same target is a user statement. The manager must decide the scope: it contradicts AC-130.
- Verification: corrected (2026-12-29): pages opened, 1.80, 1.44, 2.20 and 1.66 recomputed. "Arcanes do not act" was too short: the page lists exceptions, and Galvanized stacks and the combo multiplier are excluded too. That the 1.5 does not raise the crit chance is an inference.

### R3-AU-18 Two sources that move damage falloff are missing
- Severity: major
- Spec location: 06 §8.1 (ΣPS), 04 §5.3, §5.6
- Evidence: (S) `W:Overpressured_Rounds` rev 2814672: "increases the Buckshot's Falloff Distance and decreases its spread on Rifle kill, and restores a portion of the current magazine on Buckshot kill"; module: 120 %, "for next attack with Buckshot", 50 %. `W:Jet_Stream` §Notes, rev 2811808: "The Projectile Speed increase affects the damage falloff distance of weapons that
  have it, such as shotguns, similarly to Projectile Speed mods"; × Str, 100 %, "an additional 3 seconds after leaving".
- Effect: EFV-5 Jupiter "Buckshot" (falloff 5 to 10 m, reduction 0.9921) at 8 m: 40.5 % of the damage; with either bonus 100 %, ×2.47.
- Proposed correction: ΣPS +1.00 × Str for Jet Stream (class (u)); for Overpressured Rounds a factor on d_s and d_e of the Buckshot, class (c) `on_kill`, `next_shot`. Whether its 120 % adds to ΣPS is not stated (inference: it adds).
- Confidence: high for Jet Stream; medium for Overpressured Rounds (its page notes are empty)
- Verification: confirmed (2026-12-29): EFV-5 data 5 to 10 m, 0.9921; 40.5 % and ×2.47 recomputed; neither mod is in docs/mechanics. The notes section of Overpressured Rounds is empty, the spread value is "?".

### R3-AU-19 Valence Formation gives every weapon hit a guaranteed status
- Severity: major
- Spec location: 04 §5.6 (row without the proc), 02 §4.7.2 (the list of forced procs from buffs does not name it)
- Evidence: (S) `W:Valence_Formation` rev 2837893, intro: "allows weapons to gain the corresponding element of an ability whenever it is cast, with a guaranteed status effect"; §Notes: "can give its elemental damage and guaranteed proc to Airburst …"; on Vile Discharge "it will only add the guaranteed status effect, not the elemental damage". Module: "a 200% bonus to your weapons with
  guaranteed Status for 20s".
- Effect: 100 base damage, Serration, status chance 20 %, Toxin imbued: the hit deals 795, one Toxin proc 6 × 397.5 = 2,385. Without the forced proc 795 + 0.133 × 2,385 = 1,113 per hit, with it 3,498: ×3.14.
- Proposed correction: one forced proc of the imbued element on every weapon instance while the buff runs (02 E-2.14, buffs row).
- Confidence: high for every hit and every pellet: §Tips says "each pellet will gain the boosted damage and proc the element on every hit", and beams get one per merged tick ("modding for multishot will not increase the number of hits"). Excluded by page: the tether of the thrown Ferrox (bug), the explosion of
  Concealed Explosives (`W:Concealed_Explosives` §Tips). Only impact plus explosion of a launcher stays open: test R3-T7.
- Verification: corrected (2026-12-29): the page itself settles the pellet question, which the draft left to a test; 795, 1,113, 3,498 and ×3.14 recomputed; 04 §5.6 and 02 §4.7.2 lack the proc.

### R3-AU-20 Shadow Haze does not act on radial attacks
- Severity: major
- Spec location: 02 §4.2 (ΣCC_abs), 04 §5.6
- Evidence: (S) `W:Shadow_Haze` §Notes, rev 2816291: "The bonus does not apply to radial attacks on weapons such as Ogris."
- Effect: an explosion with 50 % crit chance at 4.0x is calculated at 4.0 instead of 2.5 times its base, +60 %; at 25 % +86 %, at 100 % +37.5 %.
- Proposed correction: gate `non-radial`, as for the Puncture bonus. It does act on amps, and not on abilities that can crit (page).
- Confidence: high
- Verification: confirmed (2026-12-29): page note opened; 02 §4.2 marks only Puncture as non-radial; 60 %, 86 % and 37.5 % recomputed.

### R3-AU-21 Ballistic Bullseye: beams multiply it by multishot, some melee projectiles do not take it
- Severity: minor
- Spec location: 04 §5.6, 02 §4.2
- Evidence: (S) `W:Ballistic_Bullseye` §Notes, rev 2782434: "Critical Chance bonus is multiplied by Multishot on beams without a radial component (e.g. Ocucor, Nukor, and Enkaus)"; it "applies to melees, with some exceptions": Exodia Contagion, Tenet Exec waves, Sampotes waves.
- Effect: a beam with multishot 2.2 and full charge gets +110 points of crit chance instead of +50.
- Proposed correction: on merged beam ticks +0.50 · Str · MS; excluded attack list as quoted.
- Confidence: medium (one page note)
- Verification: confirmed (2026-12-29): page notes opened; 0.5 × 2.2 = 1.10. One page note, no test.

### R3-AU-22 Tether Grenades removes the contact hit
- Severity: minor
- Spec location: 04 §5.3, 06 EC-06-61 ("assumed detonated on impact")
- Evidence: (S) `W:Tether_Grenades` §Notes, rev 2673609: "do not make contact with enemy bodies, reducing contact damage to zero"; "Increases in-air explosion damage by 1.2x, but deals normal damage if the granade lands and the tether activates"; "On Secura Penta, the radial falloff is reduced to 50% from 60%"; "Self-detonation occurs 10 seconds after landing".
- Effect: Penta 350 instead of 425 per grenade (−17.6 %), detonated in the air 420 (−1.2 %); Secura Penta 300 or 360 instead of 375.
- Proposed correction: with the mod, impact attack off (grenades pass through bodies: infinite body punch-through), explosion × 1.2 with the user statement "detonated in the air" (default off), Secura `Reduction` 0.5.
- Confidence: medium (one page note)
- Verification: confirmed (2026-12-29): page and module opened; 350 / 425, 420 / 425 recomputed.

### R3-AU-23 Armor strips from augments and a tome mod
- Severity: minor
- Spec location: 04 §5.7 (strip list), 05 §9.3; register AC-135 adds other sources
- Evidence: (S) `W:Gastro` rev 2787199: each explosion "permanently strips [Str]75% armor", "Stacks with each bounce for a maximum of [Str]225% armor strip". `W:Jahu_Canticle` rev 2794669: 5 % armor and shields per kill, "Can fully armor strip an enemy". `W:Seeking_Shuriken` rev 2821637: "The armor reduction of multiple Shuriken can stack". `W:Abating_Link`: "Armor
  reduction is temporary, enemies will regain their Armor when no longer tethered". `W:The_Relentless_Lost` rev 2732059: +35 % Strength per stack, 3 stacks, for The Lost.
- Effect: Gastro 100 % at Strength 0.45; two Seeking Shuriken 1.40, full strip at Strength 1; Gaze 0.50 × (1 + 1.05) = 1.03, a full strip at Strength 1, but only on **other** enemies inside the aura around the Gazed one (`W:The_Lost`: it "weakens other enemies'" shields and armor), and only while they stay there; Jahu Canticle after 20 kills.
- Proposed correction: rows: Gastro 0.75 × Str per bounce, up to 3; Jahu Canticle 0.05 per kill (user count) on armor and shields; hits N as a user count for Seeking Shuriken; Abating Link only while the link holds; +0.35 per stack to the Strength used for Gaze.
- Confidence: high for the values; medium for Gaze (the page says "for the ability")
- Verification: corrected (2026-12-29): pages opened, 0.45 and 1.025 recomputed. Gaze strips the enemies around the target, not the target, which is invulnerable; two Gaze auras do not stack. No name but Seeking Shuriken, Abating Link and Gaze occurs in docs/mechanics.

### R3-AU-24 Syndicate radial effects are in no document
- Severity: minor. Also in `round3-flat-and-excluded-bonuses.md`, R3-FL-10 (found independently, same values)
- Spec location: 04 §5.3 (none), 09 §16 only for compatibility
- Evidence: (S) `W:Syndicate_Radial_Effects` rev 2777323: "a radial explosion that deals 1000 elemental damage within a 25-meter radius with guaranteed Status Effect proc"; Justice Blast, Truth Gas, Entropy Magnetic, Sequence Radiation, Blight Viral, Purity Corrosive; "With the exception of Justice" for the status; "30-second cooldown"; 1,000 affinity;
  "considered as Warframe Abilities"; "Roar increases the Radial Effect's damage. On the other hand, Eclipse's damage buff does not". Module: 24 weapon augments and Truth's Flame carry the line; the wiki adds the innate effect of the primary and secondary Syndicate weapons.
- Effect: at most 1,000 / 30 = 33 DPS plus one status: 6 of 30 s for Gas, Magnetic and Viral, 8 s for Corrosive, 12 s for Radiation (one more type for Condition Overload 20 to 40 % of the time).
- Proposed correction: class (c) effect per weapon, default off: 1,000 × (1 + Roar) of the type per 30 s and one external status; list the line as known so the data build does not report 24 unknown lines.
- Confidence: high
- Verification: corrected (2026-12-29): page and module opened, 24 augments counted. The status lasts by its type (03 §4.1), not 6 s for all. 12 weapons have the effect built in.

### R3-AU-25 Two conditional schedule lines without a row
- Severity: minor
- Spec location: 04 §5.3; 06 §5.6, §5.7
- Evidence: (S) `W:Zazvat-Kar` rev 2821076: "increases Ammo Efficiency by 75% while airborne". `W:Aero_Agility` rev 2721929: +100 %, "Stacks additively with other reload speed mods"; module: "while Aim Gliding".
- Effect: Akstiletto Prime: time spent firing 83.7 % → 95.4 %, sustained DPS +13.9 %. Rubico Prime: +42 % sustained DPS at best.
- Proposed correction: AE +0.75, class (c) `while_airborne`; ΣRL +1.00, class (c) `while_airborne` with aim glide, snipers. User uptime, default 0 under `simulated`.
- Confidence: high for values; the bucket of Zazvat-Kar is an inference
- Verification: confirmed (2026-12-29): pages and module opened; 83.7 %, 95.4 %, +13.9 % and +42 % recomputed.

### R3-AU-26 Some melee mods carry stat lines for the other slots
- Severity: minor
- Spec location: 04 §5.1, 01 §4.8 R2 (the n-th `UpgradeTypes` entry belongs to the n-th line)
- Evidence: (S) `W:Amalgam_Furax_Body_Count` rev 2831726: "The +45% Fire Rate to Secondary Weapons applies to Mesa's Regulators, Hildryn's Balefire Charger, Dante's Noctua, …"; "does not apply to Titania's Dex Pixia". Module: Amalgam Furax `UpgradeTypes` has WEAPON_FIRE_RATE, Amalgam Ripkas has WEAPON_RELOAD_SPEED ("+20% Reload Speed on Shotguns"), Amalgam Javlok has
  WEAPON_MELEE_COMBO_GAIN_EXTRA_CHANCE ("while Blocking with a Shield").
- Effect: an import by `UpgradeTypes` gives the Furax +45 % attack speed that it does not have, and the secondary nothing (up to ×1.45 in burst DPS).
- Proposed correction: a field `slot_scope` for a stat line: Furax → secondary (list of exalted weapons as quoted), Ripkas → shotgun in the primary slot, Javlok → sword and shield while blocking (class (c)). The loadout, not only the weapon, must be an input for them, as for Combo Fury and Mark of the Beast.
- Confidence: high
- Verification: confirmed (2026-12-29): the three `UpgradeTypes` lists and the pages opened. Regulators, Balefire Charger, Noctua, Corecracker and Glory take the Furax bonus.

### R3-AU-27 Current pages settle open marks of these mods
- Severity: minor
- Spec location: 04 §5.3, §5.11, §14 (OQ-443); 02 §4.7.2 (OQ-234)
- Evidence: (S) and proposed value, per mod:

| Mod | Settled | Page, revision |
|---|---|---|
| Critical Precision | ΣCC_rel, "additive with similar buff such as Point Strike"; "added individually for each projectile"; a missed burst takes 100 points; switching to Semi or Auto removes all | `W:Critical_Precision`, 2805104 |
| Exposing Harpoon | ΣCC_rel, worked example 20 % × (1 + 300 % + 150 %); "activation only requires hitting an enemy with the secondary fire", also bosses: trigger = alternate-fire hit, not a pull | `W:Exposing_Harpoon`, 2729959 |
| Critical Mutation | ΣCC_rel with Pistol Gambit, ΣCD_rel with Target Cracker | `W:Critical_Mutation`, 2805108 |
| Pain Points | ΣWP, "additive with Pistol Acuity" | `W:Pain_Points`, 2836912 |
| Eximus Advantage | A, "additively with base damage bonuses like Hornet Strike"; not on exalted weapons | `W:Eximus_Advantage`, 2801605 |
| Empowered Quiver | ΣCD_rel, "increase a rifle's critical multiplier by 220%" with Vital Sense; Strength is read at the cast | `W:Empowered_Quiver`, 2837996 |
| Amanata Pressure | random type without Void and Tau; drawn "for each enemy hit"; since 44.1.4 also on heavy slams | `W:Amanata_Pressure`, 2822659 |
| Conductive Sphere | its Electricity adds nothing to the Electricity DoT; a second sphere adds a proc and Electricity, but no second status damage bonus; some explosive weapons (Acceltra) get the Electricity, "but the guaranteed electric status is not" (added by verifier) | `W:Conductive_Sphere`, 2826531 |
| Shock Trooper (added by verifier) | "Does not apply to Archguns"; 04 §5.6 and 01 Table 4.10-B exclude only exalted weapons | `W:Shock_Trooper`, 2832360 |

- Effect: no number changes except: Amanata heavy slams get the proc; Exposing Harpoon is reachable on bosses and can be class (b).
- Proposed correction: replace the UNVERIFIED marks by these entries.
- Confidence: high
- Verification: corrected (2026-12-29): all eight pages opened, values hold; the patch line for Amanata is 44.1.4. Two exclusions added (Conductive Sphere on explosives, Shock Trooper on archguns).

### R3-AU-28 Necrophagic Vigor can be calculated from health and magazine
- Severity: minor
- Spec location: 04 §5.3 (user input: health drained)
- Evidence: (S) `W:Necrophagic_Vigor` §Notes, rev 2814695: "Requires a max health of 720 …, and a fully depleted magazine on reload"; "Health consumed is proportional to the percentage of the magazine being replenished"; "based off of maximum health, NOT current health"; "additive with mods such as Point Strike and Vital Sense".
- Effect: 740 health, empty magazine: 370 drained, +360 %. 1,500 health with half a magazine: 375 drained, +360 %. 400 health: 200 drained, +200 %.
- Proposed correction: bonus = min(3.60, 0.20 · floor(0.5 · H_max · refilled share / 20)); input: maximum health.
- Confidence: high (whole steps are an inference). Bug on the page (July 2026): no bonus for a player who is not the host.
- Verification: confirmed (2026-12-29): page and rank table opened (720 health for the cap); the three examples recomputed.

### R3-AU-29 Which weapon-specific mods act in the Incarnon form
- Severity: minor
- Spec location: 06 §6.6; `round2-2026-12-incarnon-catalogue.md`, open point 9
- Evidence: the pages of the weapons, the mods and the Genesis adapters:

| Mod (weapon) | In the Incarnon form | Source |
|---|---|---|
| Double Tap (Latron) | only the explosion, not the direct hit; switching saves and restores the stack | (S) `W:Double_Tap` §Bugs, 2800533; R2-IN-06 |
| Hata-Satya (Soma Prime) | works and is fed by the form; switching either way resets it | (S) `W:Hata-Satya`, 2657473; 33.5 notes |
| Stockpiled Blight (Kunai) | no: "it specifies Magazine capacity and Kunai's Incarnon Form uses charges to fire, not ammo" | (S) DE, 33.5 notes on `W:Soma_Incarnon_Genesis` |
| Metamorphic Magazine (Gorgon), Tainted Mag and other magazine lines | no, by the same DE statement; 06 §6.6 already says so | (S) for Kunai, (R) for the others |
| Concealed Explosives (Kunai) | disabled | (S) `W:Kunai_Incarnon_Genesis` |
| Winds of Purity (Furis) | works, life steal and Purity | (S) `W:Winds_of_Purity`, 2710496 |
| Dizzying Rounds (Bronco) | the stun reaches the ricochet, "regardless of distance" | (S) `W:Dizzying_Rounds`, 2729954; WFCD list, CO sheet, row 247 |
| Burning Hate (Hate) | works: the spectral blades deal Heat | (S) `W:Burning_Hate` §Tips, 2774281 |
| Primed Chamber (Vectis) | no longer on every shot: that was a bug and is fixed. That it still acts on the first shot is an inference | (S) `W:Vectis_Incarnon_Genesis` §Patch History; (A) |
| Entropy Detonation (Obex) (added by verifier) | works together with the radial attacks: "This combos well with Obex's Syndicate augment Entropy Detonation" | (S) `W:Obex_Incarnon_Genesis` |
| Target Acquired (Vectis) | works, additive with the zoom bonus | (S) `W:Vectis_Incarnon_Genesis` |
| Unseen Dread (Dread), Gilded Truth (Burston Prime), Bhisaj-Bal (Paris Prime), Bright Purity (Skana), Eximus Advantage (Zylok), Amalgam Furax (Furax), Neutralizing Justice (Miter), Thunderbolt (Dread, Paris) | no source; stat lines assumed to act, as every other mod does | – |

- Effect: Stockpiled Blight in the form: magazine × 1 instead of × 3. Without the Hata-Satya reset, up to +500 % crit chance would be carried into the form.
- Proposed correction: put the table into 06 §6.6; default "a stat line acts, a magazine line does not".
- Confidence: high for sourced rows
- Verification: corrected (2026-12-29): all rows with a source opened and the adapter pages of the last row searched for the mod names. Obex has a source; the page of Vectis does not say that the first shot keeps the bonus.

### R3-AU-30 Kinetic Ricochet lets one projectile hit the target again
- Severity: minor
- Spec location: 04 §5.1, 06 §8.4
- Evidence: (S) `W:Kinetic_Ricochet` rev 2673621: "Shots will bounce off of enemies and terrain"; "Shots can hit the same enemy multiple times"; "Works very well with Magnetize, allowing each projectile to hit the target all 6 times"; "reduce the range of the projectiles from infinite to 100 meters"; not on Tenet Tetra's grenade.
- Effect: up to 6 times the damage per shot inside Magnetize; otherwise it depends on the room.
- Proposed correction: input "hits per projectile" (1 to 6, default 1); range limit 100 m, less after each bounce ("After just two bounces, the projectile will fizzle out after traveling less than 32 meters"). With punch-through the shots do not bounce off enemies.
- Confidence: high
- Verification: corrected (2026-12-29): page opened; the range loss per bounce and the conflict with punch-through were missing.

### R3-AU-31 The augment flags of the data module cannot be used as a filter
- Severity: minor
- Spec location: 09 §3.1; docs/data/pipeline.md
- Evidence: comparison of `Module:Mods/data` with the wiki pages and categories (2026-12-29):
  - 16 PvE mods for a single weapon have no `IsWeaponAugment`: Biotic Rounds, Dreadful Killshot, Sentient Barrage, Critical Mutation, Overpressured Rounds, Prototype Shock Coils, Photon Overcharge, Metamorphic Magazine, Necrophagic Vigor, Sentient Surge, Clip Delegation, Volatile Variant, Velox Conclusion, Sentient Incision, Leaded Gas, Eximus Advantage.
  - 8 have no `IsAbilityAugment`: Rousing Plunder, Viral Tempest, Undying Rampage, Redline Barrage, Blazing Glory, Controlled Slide, Anchored Glide, Ironclad Flight.
  - Harkonar Scope (all snipers) and Medi-Ray (companions) are flagged as weapon augments and are none.
  - 7 flagged ability augments are replaced and carry `{{Archived}}` on the wiki: Corroding Barrage, Divebomb Vortex, Fatal Teleport, Iron Vault, Negation Swarm, Resonating Quake, Shield Transference; likewise the precepts Retarget, Striker, Swift Deth, Warrior and the Conclave mod Static Alacrity. The module has no field for that.
  - Nightwatch Napalm's card text ("30% damage over 6s") is outdated by its own page.
- Effect: a flag-based import misses 24 augments and offers 7 that no longer exist.
- Proposed correction: find augments by `Type` (a weapon or warframe name); hand list of the 12 replaced mods as "not selectable"; the Conclave rule stays the one of AC-25.
- Confidence: high
- Verification: confirmed (2026-12-29): list rebuilt by script: 16 and 8 unflagged augments, 12 pages with `{{Archived}}`, the two false flags.

### R3-AU-32 Two mods change when a projectile explodes
- Severity: minor
- Spec location: 06 §9.3
- Evidence: (S) `W:Volatile_Variant` rev 2823911: "removes the embed delay so shots explode instantly on impact"; "Barbs explode each time they hit an enemy, allowing multiple explosions per shot". `W:Adhesive_Blast` rev 2721908: "removes the grenade's immediate explosion; it will explode after the 'fuse' duration of 4s ends"; list of ten launchers.
- Effect: timing only: Adhesive Blast moves each explosion 4 s back, in a 10 s window up to 40 % of them fall out.
- Proposed correction: child delay override: Sporothrix 0 with Volatile Variant; +4.0 s with Adhesive Blast on Ogris, Tenet Ferrox, Tenet Envoy, Tonkor, Torid, Zarr, Helstrum; for Penta none, with Napalm Grenades 4 to 5 s (the two pages differ: "'fuse' duration" of 4 s, "about 5 seconds").
- Confidence: high
- Verification: corrected (2026-12-29): pages and module (Sporothrix delay 0.9 s) opened, ten launchers counted. The fuse of Napalm Grenades is given as 4 s on one page and about 5 s on the other.

### R3-AU-33 Leaded Gas changes Gas clouds that already exist
- Severity: minor
- Spec location: 03 §9.2, §9.3 (the elemental factor of a proc is fixed when it is created)
- Evidence: (S) `W:Leaded_Gas` §Notes, rev 2825498: "This applies retroactively to gas clouds created before the buff was activated, and will no longer apply to lingering gas clouds after it expires"; the hit that triggers the buff can already give Gas "on multishot".
- Effect: ×4 or ×1 on the remaining ticks at the moment the buff starts or ends; nothing while weak-point hits keep the 6 s buff alive.
- Proposed correction: for GAS read the Leaded Gas part of E^dot at tick time (event simulation); the expected-value view needs no change under permanent uptime.
- Confidence: high
- Verification: confirmed (2026-12-29): page note opened; 03 §9.2 and §9.3 fix the elemental factor at creation.

### R3-AU-34 Augments and precepts that hold statuses on the target have no preset
- Severity: minor
- Spec location: 00 §6.1 (T-43); extends register AC-139
- Evidence: (S) the pages named in §2.2 and §2.3, all "guaranteed" or stated counts:

| Status | Sources |
|---|---|
| 10 Cold, frozen 10 s | Chilling Globe (50 % chance) |
| Cold | Ice Wave Impedance 1 per s, at most 6, none on Overguard; Coolant Leak 3 per 10 s |
| 10 Radiation | Chaos Sphere |
| Radiation | Pacifying Bolts 1 per bolt; Hallowed Reckoning 1 per s; Hallowed Eruption 1; Cataclysmic Gate 2 per s, with Heat |
| Electricity | Shocking Speed 1 per s; Electro Pulse; Brood's Oversurge 1 (v) |
| Corrosive | Fatal Attraction 1 per s for 5 s (v); Strain Eruption 1 (v); Cataclysmic Gate 2 per s with a Haste Mote (v) |
| Magnetic | Repo Audit 1 (v); Magnetic Strike 1 per Impact status (v) |
| Impact | Bell Ringer 4 per claw hit (v); Staggering Shield 1 (v); Crescent Devolution 1 (v) |
| Toxin | Larva Burst 1 per enemy held (v); Trample 1 (v) |
| Gas | Gaseous Quake up to 10; Gastro 2 per bounce |
| Blast | Volatile Recompense 1 per hit; Neutron Star 1 (v, possibly a bug) |
| Viral | Viral Tempest 1 or more per projectile; Viral Quills up to 10 spores; Infectious Bite 1; Endoparasitic Vector 1 per s for 4 s (v); Panzer Devolution (v) |
| Slash | Noctua Swarm 1 per s; Draining Bite 5; Surging Blades 1 (v) |
| Heat | Blazing Pillage 1; Cataclysmic Gate; Jade's Judgment 1 per 0.5 s, Pyroclastic Flow, Neutron Star, Infernum 1 per hit (v); Focused Prospectus 5 per s for 4.5 s (v) |
| Puncture | Piercing Roar 5 (already in AC-139); Crescent Charge 5; **Protector Posture 4 per claw hit (v)**: with this mod a beast keeps the target near the cap of 5 Puncture, +25 points of crit chance |
| one of Cold, Toxin, Electricity, Heat | Explosive Legerdemain (v) |
| all types of a weapon | Elemental Sandstorm (melee weapon, liftable enemies only); Manifold Bond (companion weapon) |

- Effect: every distinct type is one more n for Condition Overload (+0.80 on the melee bucket each); 10 Cold turns on Biting Frost. "(v)" marks rows added by the verifier. Companion claws and precepts with an ordinary status chance (Arc Coil, Synergized Prospectus, Acidic Spittle, Molecular Conversion, claw elements) come on top.
- Proposed correction: add these to the editable preset list of AC-139. Irradiating Disarm does **not** belong there: "affected enemies are not inflicted with Radiation status" (rev 2773230).
- Confidence: high for the counts; the uptime is the user's
- Verification: corrected (2026-12-29): every listed source opened; the counts hold except the cap of Ice Wave Impedance. 20 further sources stood as "none" in §2.2 and §2.3 and were added.

### R3-AU-35 The status chance of Chromatic Blade and Reactive Storm has no row (added by verifier)
- Severity: major
- Spec location: 01 §4.4 and §4.10 (only the element change); 02 §4.6, 04 §5.6 (no row). No line of docs/mechanics names either mod together with status chance.
- Evidence: (S, worked examples) `W:Chromatic_Blade` §Notes, rev 2823003: "Status chance bonus is additive with other status chance mods and is affected by Ability Strength", example 0.15 × [1 + (3 × 1.3) + 0.4]; §Bugs: in the Simulacrum the bonus "is applied twice". `W:Reactive_Storm` §Notes, rev 2834872: the same form with 2.5, "69.7% status chance".
- Effect: at Strength 1 Exalted Blade 15 % → 60 % (4 times as many statuses), Desert Wind 15 % → 52.5 % (3.5 times).
- Proposed correction: two rows in 04 §5.6: ΣSC_rel +3.00 × Str on Exalted Blade, +2.50 × Str on Desert Wind, always on with the augment. The page does not exclude the slams from the status bonus, only from the element change.
- Confidence: high
- Verification: confirmed (2026-12-29): found, sourced and computed in this pass (0.15 × 4, 0.15 × 3.5; base status chance 0.15 in the module); not seen by a second agent.

### R3-AU-36 Sixteen stances multiply the status chance of single attacks, two multiply elements (added by verifier)
- Severity: minor
- Spec location: 07 §4.1 and OQ-714, 02 EC-02-53 (the module field `StatusMultiplier` "has no documented meaning; ignored")
- Evidence: (S) `W:Tranquil_Cleave`, `W:Blind_Justice`, `W:Decisive_Judgement` §Notes: "Certain attacks have status chance multipliers", with the same attacks and values as the six `StatusMultiplier` entries of `Module:Stances/data`. `W:Four_Riders`, `W:Carving_Mantis`, `W:Gaia's_Tragedy` and others:
  "Status chance bonus is multiplicative to modded status chance". 13 more stances have such a line on their page and nothing in the module; all values are in §2.3.4. `W:Burning_Wasp` and `W:Coiling_Viper`: some attacks multiply Electricity and Toxin damage by 1.25 or 1.5; the module holds only the Impact part.
- Effect: mean status chance per hit: Breathless Lunge (Tranquil Cleave) ×1.29, Consent Decree (Decisive Judgement) ×1.50, Zatōs Creed (Blind Justice) ×1.14.
- Proposed correction: close OQ-714: `StatusMultiplier` is a factor on the modded status chance of that hit (member of M_sc,w); a hand table for the 13 stances that the module lacks; a factor per element for the two whip stances. The multiplier of Butcher's Revelry (×3) sits on a ground finisher, which gives no status since Update 34.
- Confidence: high for the values; the pages do not say whether ΣSC_abs is multiplied too, nor whether the whip factors act on modded elements.
- Verification: confirmed (2026-12-29): all 89 stance pages searched by script, the 18 pages read, module compared; not seen by a second agent.

### R3-AU-37 Anti-Grav Grenade and Infectious Bite deal damage of your weapon again (added by verifier)
- Severity: minor
- Spec location: no document names them. Same kind as the "reservoir" of R3-AU-02 and R3-AU-10.
- Evidence: module, Anti-Grav Grenade: "After 6s afflicted enemies come crashing down, causing Impact Damage equal to 80% of the damage taken while floating"; `W:Anti-Grav_Grenade` §Patch History, U37: the maths was fixed for rank and for "damage against shields"; cooldown about 20 s. `W:Infectious_Bite` §Notes: the pustules "will absorb damage and burst after either 3 seconds or
  the pustules have absorb enough damage, dealing all accumulated damage to enemies within 3 meters"; U37: "100% at max rank". Module, Volatile Parasite: "100% of accumulated damage", source of the damage not stated.
- Effect: Anti-Grav Grenade up to +80 % on what lands in the 6 s; over a 20 s cycle +24 % at an even rate. Infectious Bite up to +100 % on 3 s, if the host counts as an enemy in range.
- Proposed correction: two user-enabled reservoirs with window and share (6 s, 0.80, Impact; 3 s, 1.00, type unknown), default off.
- Confidence: medium that the damage of the player counts (the text says "the damage taken"); low for armor, for Viral and for the host of Infectious Bite: test R3-T8.
- Verification: confirmed (2026-12-29): module text and pages opened, 0.8 × 6 / 20 = 0.24; not seen by a second agent.

### R3-AU-38 Rumbled gives Atlas a thrown attack that uses the mods of Landslide Fists (added by verifier)
- Severity: minor
- Spec location: 01 §4.3 (Landslide Fists with Landslide only)
- Evidence: (S) `W:Rumbled` rev 2837379: "Thrown boulders deal 100 Impact damage, with a fixed blast radius of 3 meters. Radial damage deals 75 Impact damage with no damage falloff"; "35% Critical Chance, 1.0x Critical Multiplier and 15% Status Chance"; "Throw damage scales with Ability Strength and mods equipped on Landslide Fists"; "Condition Overload is multiplicative to base damage sources on direct hits"; the
  "fire rate" follows Casting Speed; the slam (50 Impact) takes no mods.
- Effect: a whole attack is missing: 175 Impact per throw at the target before mods.
- Proposed correction: attack record on Landslide Fists, gated on the augment, base × Str, no attack speed.
- Confidence: high for the numbers; the throw rate is not on the page.
- Verification: confirmed (2026-12-29): page opened, no hit for the name in docs/mechanics; not seen by a second agent.

## 4. In-game tests

No numbers yet; SPEC-13 gives them.

### R3-T1 What do Napalm Grenades do to the damage of Penta and Carmine Penta?
- Status: open
- Settles: R3-AU-01
- Impact: about ×1.73 on two weapons, and the type
- Setup: Penta without other mods, on a target without armor, with and without Napalm Grenades. Direct hit, then a shot next to the target. Repeat with Hellfire.
- Expected:
  - without: 75 and 350; with: two equal Heat numbers (Secura Penta: 325 and 325) and a separate 100
  - if both parts become "explosion + 25": 375 and 375 (that they are equal is a sheet verdict, WFCD r178 and r179)
- Source: `W:Napalm_Grenades`
- Result:

### R3-T2 How is the discharge of Embolist treated on the enemy?
- Status: open
- Settles: R3-AU-02
- Impact: up to ×2 on Embolist
- Setup: Embolist with Vile Discharge, note the charge shown, release it on a new target: (a) without armor, (b) with armor, (c) with 10 Viral stacks.
- Expected:
  - (a) the charge number; (b) reduced by armor; (c) × 4.25 on health
- Source: `W:Vile_Discharge`
- Result:

### R3-T3 What is 100 % for Static Discharge?
- Status: open
- Settles: R3-AU-06
- Impact: hits of about 1,000 on a weapon whose heavy attack deals 768
- Setup: Prova (128) with Static Discharge only, stand 3 m from the target so that the weapon does not hit. Two heavy attacks, starting with the spin. Repeat with Pressure Point, and at 4x combo.
- Expected:
  - share of the normal attack: ticks of 31 and one hit of 1,024; share of the heavy attack (768): 184 and 6,144
  - with Pressure Point × 2.2 if mods act; at 4x × 4 if the combo multiplier acts
- Source: `W:Static_Discharge`
- Result:

### R3-T4 Does Phantom Wrath store damage that already contains Viral?
- Status: open
- Settles: R3-AU-10
- Impact: 1.35 against 2.49 times the damage on a Doomed target with 10 Viral stacks
- Setup: Dagath at Strength 1, Doom on a target without armor, one shot of known size D. Then the same with 10 Viral stacks from an ally or a primer.
- Expected:
  - without Viral: sickle 0.35 D
  - with 10 stacks: 0.35 D × 4.25 (stored before Viral) or 0.35 D × 4.25² (stored after)
- Source: `W:Doom`
- Result:

### R3-T5 Is the 90 % of Spontaneous Singularity a factor of its own?
- Status: open
- Settles: R3-AU-12
- Impact: 1.90 against 1.34 with Serration
- Setup: Simulor (Orb Explosion 200) with the mod: alone, then with Serration. Watch the damage of a singularity.
- Expected:
  - alone 380; with Serration 1,007 (own factor) or 710 (added to Serration)
- Source: module text; the page is silent
- Result:

### R3-T6 Does Meticulous Aim lower the procs of headshots?
- Status: open
- Settles: R3-AU-13
- Impact: factor 0.55 or 0.30 on DoT from headshots
- Setup: Vulkar with a Toxin mod and high status chance, with and without Meticulous Aim: Toxin ticks from a body hit and from a head hit.
- Expected:
  - body: 0.3025 times the tick without the mod
  - head: (3 + 1.05 × 3) / 3 = 2.05 times (no penalty), 1.13 times (once), 0.62 times (twice)
- Source: `W:Meticulous_Aim`
- Result:

### R3-T7 Does Valence Formation force one status on the impact and one on the explosion of a launcher?
- Status: open (the pellet part of the draft is settled by the page: one per pellet)
- Settles: R3-AU-19
- Impact: number of forced procs on launchers
- Setup: Lavos with the buff (Cold), a launcher with low status chance that hits directly; count the Cold stacks after one shot.
- Expected:
  - 2 (impact and explosion) or 1
- Source: `W:Valence_Formation` (tips), `W:Vile_Discharge` ("able to apply the status effects to the direct hit and explosion")
- Result:

### R3-T8 Does Anti-Grav Grenade deal 80 % of the player's damage again? (added by verifier)
- Status: open
- Settles: R3-AU-37
- Impact: up to +80 % in 6 of about 20 s; Infectious Bite up to +100 % in 3 s
- Setup: Para MOA with only Anti-Grav Grenade, no companion weapon damage. One durable target without armor. While it floats, deal a known sum D; read the Impact number when it falls. Repeat with 10 Viral stacks and with armor. The same with Medjay Predasite and Infectious Bite, with a second enemy within 3 m.
- Expected:
  - 0.8 D if the player's damage counts, 0 or a small number if only the companion's does; with Viral 0.8 D × 4.25 or × 4.25²
- Source: `Module:Mods/data`, `W:Anti-Grav_Grenade`, `W:Infectious_Bite`
- Result:

## 5. Checked and found correct

- Agree with the current pages: Range Advantage (A), Damzav-Vati (non-combining Viral), Entropy Burst (points after mods), Deadly Sequence, Stinging Truth (flat rounds after the magazine mods), Harkonar Scope (not only while aiming), Lasting Purity and Spring-Loaded Broadhead (own factor; the second not twice on DoT), Amalgam Argonak
  Metal Auger (6 per dagger instance, DoT included), Amalgam Daikyu, Nightwatch Napalm (150 per tick, 6 ticks, 68 %, 3 s), Burning Hate, Hunter's Bonesaw, Amalgam Ripkas (crit line), Target Acquired, Power Throw, both Volatile glaive mods.
- Ability augments: the six elemental augments and Thermal Transfer, Smoke Shadow, Champion's Blessing, Enraged, Primal Rage, Rift Torrent, Merulina Guardian, Piercing Navigator, Concentrated Arrow, Gastroparesis, Conductive Sphere (field Electricity without DoT scaling: this part of OQ-316 is settled).
  - Verification: confirmed (2026-12-29): the pages of all mods named above opened and compared with the spec rows; Harkonar Scope rests on the patch note of Update 38 against an older note on the same page.
- Register clusters whose proposal this reading confirms: AC-25, AC-32 (Ambush, Fired Up, Lohk Canticle), AC-38, AC-39, AC-40, AC-42 (augments), AC-44 (augments), AC-49 (Prey of Dynar), AC-165, AC-168.
  - Verification: confirmed (2026-12-29) for AC-25, 32, 38, 39, 40, 42, 44, 49, 165 and 168: register row and page compared for the mods of this file only. AC-44: the row of Blazing Glory also needs its forced Heat status and the cap of +250 % (already in `audit-2026-12-frame-buffs.md`).

## 6. Open points

1. The questions of tests R3-T1 to R3-T8.
2. No source for the Incarnon form: the eight mods in the last row of the table in R3-AU-29.
3. Not stated on the pages and assumed by rule: the bucket of Sentient Barrage's +300 %, Clip Delegation, Overpressured Rounds' 120 %, Elusive Retribution; whether Thunderbolt's explosion can crit; whether Anabolic Pollination raises Toxin DoT.
4. Scope decisions for the manager: hologram copies (R3-AU-17 against AC-130), the flat slot after A (R3-AU-09 against 00 §1.3), Doom (R3-AU-10). The owner's last message ("they're not optional") speaks for taking all three in.
5. Explosions of killed enemies (Acid Shells, Vulcan Blitz, Thermagnetic Shells, Entropy Detonation) stay without value on a single target. `W:Acid_Shells` has a full formula, also for the extra hits on them, for a later multi-target mode.
6. Doom and Hall of Mirrors are abilities, found here because an augment changes them. Other sources that copy or store weapon damage are in `round3-flat-and-excluded-bonuses.md` §5 and R3-FL-12; Doom is not there, nor are Gaze (the Gazed enemy "stores all damage prevented by its invulnerability and receives it in full", `W:The_Lost`; added by verifier) and the two companion mods of R3-AU-37.
7. The claws, precepts and bonds of companions are listed but not modelled: companion AI damage is out of scope by 00 §1.3. If the owner wants it in, 29 claw mods and the precepts marked "companion AI damage" need their own research.

## Refuted during verification

- R3-AU-10, draft: "The augment makes it permanent on the target and sets the Doom row … to always true." Only in the spectral form, 10 s × Dur with a cooldown of 25 s.
- R3-AU-12, draft: "no field orb." `W:Buffing_Fields` counts a singularity as a buffing field.
- R3-AU-14, draft: "uptime up to 15 of 16 s." The buff is renewed by touching the spores, which lie for 10 s; it can be permanent.
- R3-AU-17, draft: "Arcanes do not act on them." Three arcanes do; Galvanized stacks and the combo multiplier do not.
- R3-AU-19, draft: the pellet question is open. The page answers it.
- R3-AU-23, draft: Gaze as a strip on the target. It acts on the enemies around the Gazed one.
- R3-AU-24, draft: every syndicate status lasts 6 s. Radiation 12 s, Corrosive 8 s.
- R3-AU-29, draft: "no source" for Entropy Detonation (Obex); and "(S)" for Primed Chamber on the first shot, which is an inference.
- §2.2 and §2.3, draft: 42 rows with "none". 24 put guaranteed statuses on the target, store damage, lengthen a crit buff or add an attack; 18 stances have a status chance or element multiplier. "stance, no bonus" was also wrong as a reason for the other 40 stances.
- §2.2, draft: Chromatic Blade "Status Chance +300 %" without Strength; its row and that of Reactive Storm pointed to a spec section that has only the element.

## Verification

One pass, 2026-12-29, by a second agent with its own scripts.

**By script**

- **Mod list.** `Module:Mods/data` parsed again (1,583 mods; flags 74 and 227). Every flagged mod and every mod whose `Type` is not one of the broad types has exactly one row: 626 rows, missing 0, double 0, wrong table 0, wrong `Type` 0, empty cells 0. The list of types left out was incomplete in §1 (Archmelee, Antique, Plexus); corrected.
- **Card texts.** All 626 compared with `Description`: no difference except three that are shortened.
- **Pages.** All 622 pages fetched again: every revision id is the current one, and the cached text is the live one except `Rakhali's Charge` (two bullets differ, no weapon effect).
- **Quotes.** The quotes of §3 compared with the pages and the module: every quote of a page was found on the page it cites.
- **Numbers.** All effects of §3 and all expected values of §4 recomputed from the module and the pages: no wrong result. The corrections concern rules and conditions, not arithmetic.
- **Conclave rows.** "Conclave only" (53 rows) compared with the `Conclave` field, the internal path and the pages: no error. Two mods flagged Conclave work in PvE and have a row (Vexing Retaliation, Ice Wave Impedance).
- **Community sheets.** All cached tabs searched for the names of the mods in §2 (not the stances): entries for Napalm Grenades (one reading, three verdicts), Vile Discharge (AC-68), Sentient Barrage, Volatile Variant (AC-39), Dizzying Rounds, Concentrated Arrow (AC-68), Acid Shells and Synergized Prospectus ("Doesn't get any mods"). The draft had not used them. Nothing contradicts a row.
- **Flags and replaced mods** of R3-AU-31: 16 + 8 and 12 found again.

**By hand**

- The source of every finding, and the spec sections and register rows that it names (grep over all of `docs/mechanics/` for every mod of a finding).
- All rows with an effect (209 in the draft): notes of the page read against the row. 17 of these rows were changed. Of long pages the first 1,000 to 1,500 characters of the notes were read.
- The rows with "none" (417 in the draft). A sample of a fifth was to be read; since the first companion rows were already wrong, all were read: the text of every row, the notes of about 70 companion pages (the first 1,000 to 1,500 characters), the notes of the 127 PvE ability augments that are not replaced (searched for words about weapons, status, vulnerability, armor and finishers, the hits read, 19 pages read at length) and the bonus lines of all stance pages. 42 rows were wrong and are now rows with an effect.

**Verdicts:** 38 findings: 19 of the 34 drafted ones confirmed, 15 corrected, 0 refuted as a whole; 4 added (R3-AU-35 to 38, seen by one agent only).

**Not checked**

- The game. Only R3-AU-01 has a dated test (April 2023, one attack); everywhere else "confirmed" means that the cited page says it.
- Combo tables of the stances against the module; the videos and forum threads that pages cite.
- Whether a companion's claw hits as often as the preset "4 Puncture per hit" suggests.
- The values in `round3-flat-and-excluded-bonuses.md`: only the overlap of six findings was compared (same values).
