Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: enemies without a module record, and the units of Fornax and Perita

## 1. Scope and method

**How to use this file.** Section 2 has one record per enemy: what a source gives, what is unknown, and whether the app can offer it. Section 3 lists what the spec has wrong
or lacks. Section 4 has the tests that would fill the gaps.

**Main result.** No source gives health, shield or armor of a Kuva Lich, Sister of Parvos, Technocyte Coda or Hound, and none gives the health per rank. They cannot be offered with
built-in values; they can be offered if the user types the values. Three gaps close without a test: a Kuva Thrall is not an enemy of its own but a Grineer unit with 25 % less damage taken,
Skittergirl's base health is 600 at level 1, and 39 of the 40 records of the two new factions have the minimum values (all but Raspos). The pages do state several rules for adversaries that the spec
lacks: their own damage-type table, a Lich's armor that cannot be stripped, and a Sister's shield that blocks Toxin.
The verifier added two gaps of the same kind on enemies that do have a record: the Tusk Thumpers (R3-EN-19) and the Hunhullus (R3-EN-20).

**What I read.** Wiki pages in raw text, from the cache where the copy is current, else fetched on 2026-12-29. Revisions (each finding cites the page; the number is here):
`W:Kuva_Lich/Main` 2822927 (2026-11-03); `W:Kuva_Lich/Gameplay` 2757818 (2026-04-03); `W:Kuva_Lich/Patch_History` 2787386 (2026-06-20); `W:Sisters_of_Parvos/Main` 2827120 (2026-12-04); `W:Sisters_of_Parvos/Gameplay` 2803878 (2026-08-27); `W:Sisters_of_Parvos/Patch_History` 2787385 (2026-06-20); `W:Sisters_of_Parvos_(Ascension_Mode)` 2728296 (2026-01-31); `W:Technocyte_Coda/Main` 2827358 (2026-12-06); `W:Technocyte_Coda/Gameplay` 2792410 (2026-07-10); `W:Technocyte_Coda/Patch_History` 2787387 (2026-06-20); `W:Adversary_System` 2833541 (2026-12-16); `W:Hound` 2775542 (2026-05-08); `W:Skittergirl` 2716200 (2025-12-17); `W:Damage_Reduction` 2839206 (2026-12-29); `W:Enemy_Body_Parts` 2839221 (2026-12-29); `W:Fornax_Drowners` 2838209 (2026-12-26); `W:Sump_Dazannah` 2838605 (2026-12-27); `W:Hokra_Brothers` 2838000 (2026-12-25); `W:Update_45:_Tau` 2837578 (2026-12-24); `W:Damage/Radiation_Damage` 2832155 (2026-12-15); `W:Damage/Impact_Damage` 2838909 (2026-12-27); `W:Damage_Type_Modifier` 2838015 (2026-12-25); `W:Faction_Damage_Bonus` 2838941 (2026-12-28); `W:Shield` 2837030 (2026-12-22); `W:Sharpened_Claws` 2795302 (2026-07-24); `W:Railjack/Crew` 2827321 (2026-12-05); `W:Roathe_(Boss)` 2796771 (2026-08-03); `W:Candidate` 2774030 (2026-05-03); `W:Fornax` 2839246 (2026-12-29); `W:Update_31` 2801556 (2026-08-21); `W:Module:Enemies/data/fornaxdrowners` 2837980 (2026-12-25); `W:Module:Enemies/data/sumpdazannah` 2838279 (2026-12-26).
Each unit page's revision is in its row of 2.7 and 2.8. Also `W:Shield`, `W:Bosses`, `W:Overguard`, `W:Sentient`, `W:Faction_Damage_Bonus`, `W:Damage_Type_Modifier`, `W:Damage/Impact_Damage`, `W:Sharpened_Claws`,
`W:Railjack/Crew`, `W:Kuva_Larvling`, `W:Candidate`, `W:Void_Flood`, `W:Fornax`, `W:Roathe_(Boss)`, the pages of the five Coda members, and the talk pages of the adversaries. The Update pages 26, 27, 30, 31, 38, 39, 40, 44 and 45 were searched for
these names, not read through. "L" is a line of the raw text; for `W:Damage_Reduction` it is the line of the cached copy, one edit older (the current revision only rewrote the armor part at the top; add 9 to each line). `W:Thrall_Pact`, which the ticket names, is a mod of Revenant and has nothing to do with Kuva Thralls.

**How I looked for numbers that are not on the pages.** All 14 enemy modules (1,101 records, parsed with lupa); the archived module `Enemies/data/pre-U36`; the wiki's search in the article, talk, user and module
namespaces; the edit history of the adversary pages; the cached community sheets (no hit for these enemies); four screenshots on the wiki (the profile screens of Lich, Sister and Coda; they list weaknesses, resistances or immunities, but no health);
two web searches, which found no figures. The inspiration's data has 1/1/1 for Lich and Sister and is no source.

**Three kinds of evidence:** *tested* (a reading with numbers; there is none in this file), *stated* (a page or module says it), *assumed* (my inference, marked so).

**Not covered.** The scaling class of the two new factions (AC-14, IGT-14), their damage-type modifiers (AC-04), faction bonuses (AC-12), Eximus values (AC-11, AUD-DE-09) and the Hokra adaptation (AC-15) were settled or
opened by the first round and are only referred to. Damage that enemies deal, drops and quotes were left out. Forum and Reddit threads were not opened. I did not start the game.

## 2. Records

Field names are those of `05` §4.1. "unknown" means that no source above gives it; such a field stays empty. A record "can be offered" when base level, health, armor or shield, and faction have a source.

### 2.1 Kuva Lich

| Field | Value | Source |
|---|---|---|
| base level, health, shield, armor | unknown. It has a shield, health and armor | `W:Kuva_Lich/Gameplay` L29, L31. The commented infobox of `W:Kuva_Lich/Main` L17 to L19 has 1 / 1 / 1; revision 2247503 added them as "placeholder values for health/shield/armor so they will show up in infobox" |
| health per rank and level | unknown: "increasing health scaling as they rank up"; U40 "increased the health multipliers per level and per rank" | `W:Damage_Reduction` L434 to L435. No number before or after |
| level | rank 1: 55 to 75; 2: 50 to 60; 3: 55 to 70; 4: 75 to 90; 5: 90 to 110 (enemy level on the controlled nodes); **final fight in Railjack: 63 to 70** (added by verifier) | `W:Kuva_Lich/Main` §Level (rank 5: L125); `W:Adversary_System` L145 |
| health bars | three; each stops at 5 % for a Mercy, and the Lich then "gradually recover[s] health for 10 seconds". The final fight in Railjack has "one large health bar", ended "once depleted" (no 5 % named) | `W:Kuva_Lich/Gameplay` L29, L40 |
| overguard | none stated | – |
| faction | Grineer | `W:Kuva_Lich/Main` intro |
| scaling class | not stated; Grineer by the rule of `05` §6.2, but the per-rank multipliers come on top | assumed |
| body parts | "All humanoid Grineer have a 3x headshot multiplier" and the critical headshot bonus. The hidden infobox says "Head 2x" | `W:Enemy_Body_Parts` L285 (current, general); `W:Kuva_Lich/Main` L24 (commented out). Use 3x, flagged |
| damage types | own table per Lich: weakness +25 %, resistance −50 %, immunity −100 % (R3-EN-01). On the wiki's screenshot of 2019 the element of the weapon bonus is under Resistances | `W:Kuva_Lich/Gameplay` L31; image "Kuva-lich-screen.jpg" |
| status | cap 4 on every status, Impact 6 by the page (the spec has 5: R3-EN-08); Radiation 4, amplifies only the damage of allies | same line; U27.3 note `W:Kuva_Lich/Patch_History` L563 |
| armor strip | immune (R3-EN-02); shields can be removed | `W:Kuva_Lich/Gameplay` L31 |
| damage reduction | attenuation, size unknown; U40.0.3 raised the limit per hit | `W:Damage_Reduction` L320 |
| shield regeneration | natural regeneration, no rate | `W:Shield` L375 |

**Verdict: values missing: base level, health, shield, armor.** Offer it only with values typed by the user.

**Verification (2026-12-29):** corrected: every row compared with its line; level of the final fight, recovery and the screenshot added. No number for health, shield or armor in the three Lich pages, `W:Adversary_System`, the talk pages, the 14 modules or the archive `pre-U36` (own search).

### 2.2 Sister of Parvos

| Field | Value | Source |
|---|---|---|
| base level, health, shield, armor | unknown. It has all three | `W:Sisters_of_Parvos/Gameplay` L30, L34. The hidden 1 / 1 / 1 of `/Main` came with revision 2246195, "Putting placeholder values for health/shield/armor" |
| health per rank and level | unknown, as for the Lich | `W:Damage_Reduction` L434 to L435 |
| level | the same five ranges as the Lich, and 63 to 70 in the final fight (added by verifier) | `W:Sisters_of_Parvos/Main` §Level (rank 5: L280); `W:Adversary_System` L145 |
| health bars | three, each to 5 %; one in the final fight, where she is "invulnerable until her guardians are defeated" (two Specters and her Hound); one, without Mercy, for the variant in Ascension | `/Gameplay` L30, L43; `W:Sisters_of_Parvos_(Ascension_Mode)` L19 |
| overguard | none stated | – |
| faction, scaling class | Corpus; class not stated, Corpus by `05` §6.2 | `/Main` L36; assumed |
| body parts | Head 3x, no critical headshot bonus ("all Corpus humanoids"). Hidden infobox: "Head 2x" | `W:Enemy_Body_Parts` L13, L44; `/Main` L23 (commented out) |
| damage types | own table as for the Lich; "typically have complete immunity to damage of her progenitor element", but the wiki's own screenshot of a Sister lists the element of her weapon bonus (Radiation) under Resistances, not Immunities | `/Gameplay` L34; `/Main` L63 |
| status | cap 4 on every status, Impact 6; Radiation 4 | `/Gameplay` L34; `W:Damage/Radiation_Damage` L28 |
| shield | "Toxin damage and status will also not bypass the Sister's shields" (R3-EN-07); "very high natural shield regeneration and low regeneration delay", no rate | `/Gameplay` L34; `/Main` L287 |
| armor strip | works: "both the Sister's shields and armor can be stripped" | `/Gameplay` L34 |
| damage reduction | attenuation, size unknown, limit per hit raised in U40.0.3. Electricity Sisters: Null Star "presumably" 15 % (stated for converted Sisters only) | `W:Damage_Reduction` L320; `/Main` L421 |

**Verdict: values missing: base level, health, shield, armor.**

**Verification (2026-12-29):** corrected: rows compared with their lines, screenshot opened (Radiation is the weapon bonus and stands under Resistances); level and guardians of the final fight added.

### 2.3 Technocyte Coda (Harddrive, Zeke, Drillbit, Packet, DJ RoM)

| Field | Value | Source |
|---|---|---|
| base level, health, shield | unknown. "both having shields and a single health bar" (in a duet) | `W:Adversary_System` L155 |
| armor | unknown, and no page says whether it has any | – |
| health per rank | they "do not level up", so there is no rank. The size of the health is not published; the U40 sentence on rank multipliers names Liches and Sisters only | `W:Technocyte_Coda/Main` L401; `W:Damage_Reduction` L435 |
| health bars | duet: one each. Concert: the frontman has two and regenerates while his bandmates live. "increased health" for a Coda after hits of the stage show (three hits per buff), no number | `W:Technocyte_Coda/Gameplay` L21, L24 |
| level | unknown (that of the Höllvania mission) | – |
| faction, scaling class | Techrot in the text and in the page's category, "Infested" in the page header (R3-EN-11); class Techrot, assumed | `/Main` L16, L2; `W:Technocyte_Coda` L8 |
| body parts | unknown. Techrot default: "usual multiplier is closer to 1.5x", headcrit not on "much of" Techrot | `W:Enemy_Body_Parts` L14, L44 |
| damage types | own table: weakness +25 %, resistance −50 %, immunity −100 % | `/Gameplay` L11 |
| status | cap 4 on every status, Impact 6; Radiation amplifies only the damage of allies | `/Gameplay` L11 |
| armor strip, Toxin through the shield | not stated: the normal rules apply | – |
| damage reduction | attenuation, size unknown, limit per hit raised in U40.0.3 | `W:Damage_Reduction` L320, L507 |
| differences between the five members | abilities only; no page gives a difference in health | `/Main` §Abilities |

**Verdict: values missing: base level, health, shield (and whether it has armor).**

**Verification (2026-12-29):** confirmed: rows compared with their lines. The word "armor" does not occur on `/Main` or `/Gameplay`, and `/Patch_History` has it only in the general U40 text. The final-fight level is given for Lich and Sister only.

### 2.4 Kuva Thralls

| Field | Value | Source |
|---|---|---|
| base level, health, shield, armor, faction, scaling class, body parts, immunities | those of the Grineer unit that was converted: "behaviorally identical to standard Grineer troops but have various bonuses" | `W:Kuva_Lich/Main` L183; the unit's own record in `Enemies/data/grineer` |
| which units | "most Grineer units can be converted", except Latchers, Hyekkas, Drahk, Rollers, Noxes and Guardsmen; by patch notes also not Demolishers, Prosecutors, Ghoul Expired, turrets, security cameras and the carriers and targets of a mission (added by verifier) | L190; `W:Kuva_Lich/Patch_History` L709 to L710, L740 to L741, L783, L822 to L823 |
| damage reduction | 25 % "on top of their armor" | `W:Damage_Reduction` L288; `W:Kuva_Lich/Main` L183 |
| attenuation | listed in U40; probably gone since U40.0.2, but Thralls are not named there (R3-EN-09) | `W:Damage_Reduction` L488, L335 |
| status | normal (a bug that made them immune was fixed in U26) | `W:Kuva_Lich/Patch_History` L781 |

"Various bonuses" may include more than the 25 %; the page names only the Lich's movement ability. The wiki has no page or record for single Thrall types.
**Verdict: can be offered**, as an option on the Grineer records (R3-EN-03).

**Verification (2026-12-29):** corrected: list of units that cannot be Thralls extended from the patch history; the rest as on the page.

### 2.5 Hounds of a Sister

| Field | Value | Source |
|---|---|---|
| base level | 1 (spawn level 75) | `W:Hound` L14, L15 (infobox) |
| health, shield, armor | unknown. The infobox has 1 for each protoshield and alloy armor, added as "placeholder values" (revision 2247502). It once said "Variable" (revision 2214638). The bonuses per part (Cela, Urga, Zubb) are commented out | `W:Hound` L11 to L12 |
| models | Bhaira, Dorma, Hec; no page gives different defences | `W:Hound` §Variations |
| faction, scaling class | Corpus; Corpus | `W:Hound` infobox; assumed |
| body parts | unknown; Corpus default (Head 3x, no critical headshot bonus) | `W:Enemy_Body_Parts` L13, L44 |
| damage reduction | "They receive 25% less damage" (R3-EN-06); attenuation removed in U40.0.2 | `W:Sisters_of_Parvos/Main` L340; `W:Damage_Reduction` L356 |
| status | "a maximum of 4 stacks of any Status Effect"; the other page: 4, Impact 6 (R3-EN-08) | `/Main` L340; `/Gameplay` L34 |
| shield | Toxin does not bypass it | `W:Hound` L35; `/Main` L340 |

The figures of the companion Hound (350 to 450 health after U36) belong to the player's pet, not to the enemy: do not use them.
**Verdict: values missing: health, shield, armor.**

**Verification (2026-12-29):** confirmed: infobox, the edits 2214638 and 2247502 and the companion values (Adlet, Garmr, Raiju) opened. `W:Hound` L31 adds, without a number, that Hounds are "more durable" than Thralls.

### 2.6 Skittergirl

| Field | Value | Source |
|---|---|---|
| base level | 1: "Base Health refers to the Health Value at Level 1" | `W:Skittergirl` L29 |
| health | **600** (50 before U40.0.3) | `W:Skittergirl` L27 |
| damage reduction | 90 %; no attenuation since U40.0.3 | `W:Skittergirl` L18, L26 to L27 |
| shield, armor | unknown; no page mentions any | – |
| faction, scaling class | unknown; "a Void manifestation that haunts the Zariman Ten Zero" | `W:Skittergirl` L7 |
| body parts, immunities | unknown | – |

**Verdict: values missing: faction, and whether she has shield or armor.** If a user picks "no shield, no armor, neutral", the health is sourced.

**Verification (2026-12-29):** confirmed: L18, L26 to L29. The page names no faction, shield or armor.

### 2.7 Fornax Drowners

Fields from `Module:Enemies/data/fornaxdrowners` (24 records). No record has `Shield`, `Overguard`, `Multis` or `ProcResists`. Faction `Fornax Drowners`; scaling class open (AC-14).
"Relative" is the unit that the page calls it a version of; its values are from `W:Enemy_Body_Parts` L756 to L791. They are a hint, **not** a source for the Drowner. "Simulacrum: no" means the module's `ExcludedFromSimulacrum`.

| Unit | Base level | Health | Armor | Other module fields | Body parts and weak points | Notes from the page | Simulacrum | Page revision | Verdict |
|---|---|---|---|---|---|---|---|---|---|
| Alliance Clotholyst | 1 | 375 | 100 | EximusHealth 412 | unknown | page is a template without content; ally by its name (assumed) | no | 2839068 | can be offered |
| Drowner Aerofolis | 1 | 325 | 50 | – | unknown. Relative Aerolyst: Body 1x, Head 1x, no headcrit | "always vulnerable to damage and do not have protective canisters" (L23): no canister parts, no invulnerable phase | yes | 2833512 | can be offered |
| Drowner Aeroglabe | 1 | 325 | 50 | – | unknown. Relative Aerolyst: as above | same sentence (L23) | yes | 2836591 | can be offered |
| Drowner Aerospira | 1 | 325 | 50 | – | unknown. Relative Aerolyst: as above | same sentence (L23) | yes | 2836592 | can be offered |
| Drowner Alkonost | 1 | 375 | 50 | EximusHealth 412 | unknown. Relative Amalgam Alkonost: Body 1x, Head 1x, no headcrit | "Up to three of its allies within 20 meters are granted complete damage immunity" (L14): an aura on others, not on itself | yes | 2834401 | can be offered |
| Drowner Brachiolyst | 1 | 200 | 20 | – | unknown. Relative Brachiolyst: Body 1x, Head 3x, no headcrit | – | yes | 2837880 | can be offered |
| Drowner Clotholyst | 1 | 375 | 100 | EximusHealth 412 | unknown. Relative Typholyst has no table row | "do not share their boss variant's unique immortality" (L27) | yes | 2833749 | can be offered |
| Drowner Dowager | 1 | 15,000 | 500 | – | unknown; a "Vehiculyst" (L7), no head named | can be destroyed at once by a Parazon anchor on its back (L20) | no | 2834392 | can be offered |
| Drowner Raknolyst | 1 | 325 | 50 | EximusHealth 357 | unknown; no relative with a row ("Raknoid-like", connection "unknown") | heals allies | yes | 2839226 | can be offered |
| Drowner Soldato | 1 | 175 | 25 | – | unknown | – | yes | 2833716 | can be offered |
| Drowner Stevidact | 1 | 325 | 50 | – | unknown | crates it carries can be destroyed, "it will not affect the Stevidact" | yes | 2834318 | can be offered |
| Drowner Summulyst | 1 | 325 | 50 | – | unknown. Relative Summulyst: Body 1x, Head 3x with headcrit | the relative's 30 % damage reduction is not stated for the Drowner: do not copy | yes | 2832649 | can be offered |
| Drowner Vomvalyst | 1 | 300 | 50 | EximusHealth -1 | unknown. Relative Eidolon Vomvalyst: Body 1x only, no head | no Eidolon spectral form (page intro) | yes | 2838332 | can be offered |
| Fornax Vulchie | 1 | 125 | 25 | – | unknown; "floating bipedals or crawling torsos" | appears in the Black Rain; hostile to other Drowners | yes | 2839276 | can be offered |
| Hokra-Ruuv | 1 | 10,000 | 1,000 | – | unknown; a "core" with its own hitbox exists (R3-EN-14) | adaptation AC-15; two invulnerable rotating shields; has regenerating shields, amount unknown | no | 2838290 | can be offered, shield flagged |
| Hokra-Skoth | 1 | 10,000 | 1,000 | – | as Hokra-Ruuv | adaptation AC-15; "deflects damage with his quadruple blades"; shield amount unknown | no | 2838660 | can be offered, shield flagged |
| Hokra-Sten | 1 | 10,000 | 1,000 | – | as Hokra-Ruuv | adaptation AC-15; shield amount unknown | no | 2839069 | can be offered, shield flagged |
| Hokra-Vekk | 1 | 10,000 | 1,000 | – | as Hokra-Ruuv | adaptation AC-15; shield amount unknown | no | 2838004 | can be offered, shield flagged |
| Hokra-Zef | 1 | 10,000 | 1,000 | – | core and "head hitbox" exist (R3-EN-14), multipliers unknown | adaptation AC-15; the head leaves the body as the drone; shield amount unknown | no | 2838013 | can be offered, shield flagged |
| Hokra-Zef's Drone | 1 | 5,000 | 1,000 | – | unknown | own health, armor and adaptation (L20); "regenerating shielding" (L38), amount unknown; bug: can become invulnerable near the level cap | no | 2838013 | can be offered, shield flagged |
| Jeldrin | 1 | 150,000 | 100 | SP health bonus 440,000 | unknown | phase 2; shares one health bar with Zoff; invulnerable at half health (R3-EN-15) | no | 2838895 | can be offered (as "twins, phase 2") |
| Jeldrin & Zoff | 1 | 60,000 | 150 | SP health bonus 440,000 | unknown | phase 3, the fused form; Steel Path bonus doubted by the module itself (R3-EN-15) | no | 2838895 | can be offered, Steel Path flagged |
| Raspos | 1 | unknown | unknown | – | unknown | quest only; health and armor are commented out in the module | no | 2837889 | values missing: health, armor |
| Zoff | 1 | 150,000 | 100 | SP health bonus 440,000 | unknown | the same shared bar: do not add it to Jeldrin's | no | 2838895 | can be offered (as "twins, phase 2") |

`W:Fornax_Drowners` L28 also lists **Drowner Ionyx** "(Ringway only)". It has no page and no record: **values missing: all**. The Drowner Lobalysts of the patch notes (`W:Update_45:_Tau` L614) have none either; the Stevidact's internal name is
`TscLobalyst`. Hive-drowned units in the Black Rain are "versions of themselves ... gaining new attacks" (`W:Fornax` L108); no change of health is stated.

**Verification (2026-12-29):** confirmed: my own parse of the module gives the same 24 records; base level, health, armor, Eximus health, Steel Path bonus and Simulacrum flag agree in 24 of 24 rows. All unit pages read; the notes and the revisions of all rows are right. The drone of Hokra-Zef also "cannot be targeted by abilities" (`W:Hokra-Zef` L42, listed as a bug).

### 2.8 Sump Dazannah

Fields from `Module:Enemies/data/sumpdazannah` (16 records). No record has `Shield`, `Multis` or `ProcResists`. Faction `Sump Dazannah`; scaling class open (AC-14). The faction "consist[s] entirely of Dax" (`W:Sump_Dazannah` L15), apart from its vehicles and drones.

| Unit | Base level | Health | Armor | Other module fields | Body parts and weak points | Notes from the page | Simulacrum | Page revision | Verdict |
|---|---|---|---|---|---|---|---|---|---|
| Ancient Thumper | 1 | 12,500 | 100 | – | Body 0 ("takes no damage", L11); 4 legs take damage, multiplier unknown; knee pad with 1,000 base health on each (L35) | health gates 75, 50, 25 and 1 % (L37), after each of which one leg "becomes immune to damage"; armor can be stripped "only in Phase 2" (L70); at 1 % it is invulnerable to weapons (R3-EN-13) | no | 2838076 | can be offered (legs, phase 2) |
| Salvaged Bolkor | 1 | 1,000 | 600 | – | hull (unknown) and an autocannon with "a seperate health bar" (L14, amount unknown). Relative Tusk Bolkor: Chassis 1x only | immune to all statuses but Heat, Electricity, Corrosive (L15, AC-125) | no | 2837307 | can be offered |
| Sump Arcus | 1 | 150 | 35 | EximusHealth 262 | unknown; humanoid Dax | page has no combat text | yes | 2837218 | can be offered |
| Sump Bloodeye | 1 | 150 | 35 | EximusHealth 262 | unknown; humanoid Dax | page has no combat text | no | 2835598 | can be offered |
| Sump Breachgunner | 1 | 325 | 150 | EximusHealth 357 | unknown; humanoid Dax | page has no combat text | yes | 2837223 | can be offered |
| Sump Bushi | 1 | 175 | 125 | EximusHealth 268 | unknown; humanoid Dax | page has no combat text | yes | 2837222 | can be offered |
| Sump Captor | 1 | 5,000 | 150 | overguard 4 | unknown; mounted ("This mounted terror") | rider and steed: which hitboxes count is unknown | yes | 2833562 | can be offered |
| Sump Cataphract | 1 | 250 | 150 | overguard 12; EximusHealth 262 | unknown; mounted ("heavy cavalry") | as Sump Captor | no | 2838734 | can be offered |
| Sump Feldsher | 1 | 75 | 20 | EximusHealth 243 | unknown; humanoid Dax | page has no combat text | yes | 2837220 | can be offered |
| Sump Fusilier | 1 | 100 | 35 | EximusHealth 250 | unknown; humanoid Dax | page has no combat text | yes | 2837221 | can be offered |
| Sump Grenadier | 1 | 200 | 150 | overguard 4; EximusHealth 262 | unknown; mounted ("mounted sappers") | as Sump Captor | no | 2833563 | can be offered |
| Sump Interdictor | 1 | 150 | 35 | EximusHealth 262 | unknown; **a drone**, no head named | "a variant of the ... Support Drone" (L7), passive (corrected by verifier: R3-EN-16) | no | 2835596 | can be offered |
| Sump Marauder | 1 | 325 | 150 | EximusHealth 357 | unknown; humanoid Dax | page has no combat text | yes | 2837227 | can be offered |
| Sump Sandstalker | 1 | 100 | 50 | EximusHealth 250 | unknown; humanoid Dax | page has no combat text | yes | 2837224 | can be offered |
| Sump Yabusame | 1 | 150 | 35 | EximusHealth 262 | unknown; mounted (internal path `HMTauMountedUnits`) | as Sump Captor | no | 2836883 | can be offered |
| Support Drone | 1 | 250 | 150 | – | unknown; a drone, no head named | "programmed to shield and protect" (module description) | yes | 2831717 | can be offered |

"Sump Steeds" (`W:Update_45:_Tau` L626) and a "Sandstorm Commander" (L2442) are named in the patch notes without page or record: **values missing: all**.

**Verification (2026-12-29):** corrected: my own parse gives the same 16 records; base level, health, armor, overguard, Eximus health and Simulacrum flag agree in 16 of 16 rows. The Interdictor is a drone, not a Dax. The steeds are objects of their own: "Sump Steeds raised by Nekro's Shadows of the Dead being counted as enemies" (`W:Update_45:_Tau` L569), so a rider's record need not include its mount.

## 3. Findings

Severity as in the earlier rounds: major = a wrong number of 10 % or more on the enemies concerned, minor = the rest. None is critical: nobody can select an adversary today. Ten major, ten minor (two of the major ones were added by the verifier). "Effect" was calculated with python3.

### R3-EN-01 Every adversary has its own table of weaknesses, resistances and immunities
- Severity: major
- Spec location: `05` §4.4, §4.5, §5.3 (E-5.1); T-23
- Evidence (stated): `W:Kuva_Lich/Gameplay` L31: "A Lich can have a weakness (+25% damage), resistance (-50% damage) or immunity (-100% damage) to a particular damage type. As a Lich levels up, the type against which it is vulnerable to may become one of those it resists." The same for Sisters
  (`W:Sisters_of_Parvos/Gameplay` L34) and Coda (`W:Technocyte_Coda/Gameplay` L11). The game shows the list on the adversary's profile screen (wiki images "Kuva-lich-screen.jpg", "CorpusSisterScreen.jpg", "Example Technocyte Coda.jpg"), so a user can copy it; a line can hold several types. A search of all of `docs/mechanics/` finds no such rule; the field it needs, `type_res[t]` in E-5.1, exists but is fixed data per enemy, not an input.
  The screenshots of Lich (2019) and Sister (2021) show the element of the weapon bonus under Resistances. The one of a Coda (2025-04-12, after U36) shows Magnetic under Resistances although Techrot is weak to Magnetic, and shows no faction weakness: the screen lists the adversary's own table, not the faction's.
- Effect: a factor 1.25, 0.5 or 0 on the damage of each listed type. A Heat-only weapon does nothing to an adversary immune to Heat.
- Proposed correction: an adversary takes a scenario input, one choice per damage type: none, weak, resistant, immune. It enters E-5.1 as an external type-resistance entry ρ^res = −0.25, 0.5 or 1. Default: none, with a note in the UI to copy the list from the profile screen.
  It multiplies with the faction modifier φ (assumed, from "Sources of damage type resistance stack multiplicatively", `W:Damage_Type_Modifier`). No page says whether the table adds to the faction's modifiers or replaces them.
- Confidence: high that the table exists; medium for +25 % and −50 % (the sentence is from 2021-08-25, revision 2224565, before U36 set the faction modifiers to ±50 %); low for the combination. Tests EN-T2, EN-T1.
- Verification: confirmed (2026-12-29): the three pages and the four screenshots opened, revision 2224565 compared with its predecessor (it adds the three percentages), spec searched for the rule. The combination with the faction modifier stays assumed.

### R3-EN-02 A Kuva Lich's armor cannot be stripped, a Sister's can
- Severity: major
- Spec location: `05` §9.6, §4.5; `04` §5.7 (Sharpened Claws)
- Evidence (stated): `W:Kuva_Lich/Gameplay` L31: "While their shields can be removed, their armor cannot be stripped." `W:Sisters_of_Parvos/Gameplay` L34: "unlike Kuva Liches, both the Sister's shields and armor can be stripped". `W:Sharpened_Claws` L30: "Cannot armor strip Kuva Liches". `05` §9.6 knows only the last one, as a gate of that mod.
- Effect: on armor at the 2,700 limit the spec would let 4 Corrosive stacks (strip 26 % + 3 × 6 % = 44 %) raise health damage by ×3.27, full Heat strip ×3.64, both ×5.24, and a full ability strip ×10. All of them must be ×1.
- Proposed correction: Kuva Lich: `armor_strip_immune = all`. Sister and Coda: `none`. Corrosive and Heat still apply as statuses.
- Confidence: medium-high. The sentence is of 2022-09-08 (revision 2293547) and does not say whether Corrosive and Heat status count as stripping; "all" is the plain reading. Test EN-T1.
- Verification: corrected (2026-12-29): quotes and the edit of 2022 confirmed. Two factors recomputed: ×2.91 was the value of 3 stacks (38 %), the right one for 4 is ×3.27; both strips together ×5.24, not ×4.99 (`03` corr_strip, E-5.9). The 4 stacks are the status cap; Lich armor itself is unknown, so 2,700 is an example.

### R3-EN-03 A Kuva Thrall is an option on a Grineer record, not an enemy of its own
- Severity: major
- Spec location: `05` §4.1 (keys of hand-authored rows), §4.5, EC-05-68, EC-05-73, OQ-526; T-23
- Evidence (stated): `W:Kuva_Lich/Main` L183: "a select few of these soldiers are turned into Thralls, who are behaviorally identical to standard Grineer troops but have various bonuses ... they receive 25% less damage compared to their standard counterparts"; L190 names the exceptions.
  The spec waits for a base record "Kuva Lich Thralls" that cannot exist, so its 25 % row attaches to nothing.
- Effect: health damage ×0.75, time to kill ×1.33, on any convertible Grineer unit.
- Proposed correction: a scenario option `kuva_thrall` (default off) on records of faction Grineer or Kuva Grineer except bosses, objects, turrets and cameras, Latcher, Hyekka, Drahk, Roller, Nox, Guardsman, the Demolisher family, Prosecutors and Ghoul Expired (the last three groups: `W:Kuva_Lich/Patch_History` L710, L740, L741). It sets `innate_dr[HP] = innate_dr[SH] = 0.25` on top of the unit's own values. Remove Thralls from the list of enemies without a record.
- Confidence: high; "various bonuses" may hide more. That the 25 % also covers shields is the plain reading of "less damage".
- Verification: corrected (2026-12-29): L183 and L190 as quoted; the patch history names more units that cannot be Thralls, added here and in 2.4. Bosses and objects are left out by inference.

### R3-EN-04 The faction default denies the new factions the critical headshot bonus
- Severity: major
- Spec location: `05` §4.3, source 3 (faction defaults)
- Evidence: Neither module has `Multis`, and `W:Enemy_Body_Parts` has no row ("Perita, Duviri yet to be added", L271; Fornax is not mentioned). The two factions therefore fall under "all other factions": Head 3.0, h = 1. The page says of headcrit that "it activates reliably on the heads of ... Dax Anarchs ... and most Infested and Sentient foes" (L44),
  and 3.0x is typical for Sentient and Anarchs (L13). "Sump Dazannah consist entirely of Dax" and are "Dax descendants of the Anarchs" (`W:Sump_Dazannah` L15, L10). "Fornax Drowners are Sentients" (`W:Fornax_Drowners` intro, L59).
  Two more lines support it (added by verifier): "All Sentient drones have a 3x headshot multiplier, and most can be headcrit" (`W:Enemy_Body_Parts` L750) and "All Anarchs have a 3x headshot multiplier and can be headcrit" (L991).
  One thing speaks against it for the Sump: the five Dax records of the module (`unaffiliated:` Dax Arcus, Equitem, Gladius, Herald, Malleus) have "Head: +1 Crit Tier, 1.5x Critical Damage" instead of a 3x head.
- Effect: critical headshots at crit multiplier 4.4: ×1.81 at 50 % crit chance, ×2.0 at 100 %, ×2.08 at 150 %, against h = 1. If the Sump had the head of the module's Dax, the average head hit at 0 / 50 / 100 % crit chance would be 6.6 / 9.4 / 12.2 times a body hit without crit, against 3 / 14.7 / 26.4 with the proposed row.
- Proposed correction: two rows in the default table: Sump Dazannah 3.0, `is_head`, h = 2 (as Anarchs); Fornax Drowners 3.0, `is_head`, h = 2 (as Sentient). Both flagged as assumed. Exceptions: R3-EN-16. For Drowner Aerofolis, Aeroglabe, Aerospira, Alkonost and Brachiolyst the relative has no headcrit, and all but the Brachiolyst's have a 1x head: show a stronger warning there.
- Confidence: medium for the Sump, low to medium for the Drowners. Tests EN-T3, EN-T4.
- Verification: corrected (2026-12-29): default table of `05` §4.3 read, all quotes found, factors recomputed. Evidence for both sides added; the proposed rows stand, still as assumptions.

### R3-EN-05 No source gives an adversary's health, and base value times level curve cannot express it
- Severity: major
- Spec location: `05` §4.1 (`adversary`), §6.2, §6.3 (E-5.3), §7.1 (E-5.4), EC-05-73, OQ-526
- Evidence (stated): `W:Damage_Reduction` L434 to L435 (U40): "Since Liches and Sisters have increasing health scaling as they rank up, we have not increased their Base Health, but rather increased the health multipliers per level and per rank." No base value, no multiplier, before or after. The visible or hidden values 1 / 1 / 1 are placeholders by the words of the edits that added them (2.1, 2.2, 2.5).
  `W:Railjack/Crew` L67 confirms only "Higher ranks of Kuva Liches and Sisters of Parvos will have higher health and shield stats", for converted ones.
- Effect: not computable. A formula with a checked example, as the ticket asks, does not exist in any source I found.
- Proposed correction: for `adversary` records the user enters the **final** pools (health of one bar, shield, armor) of his fight. The engine then skips E-5.2 to E-5.5 and the Steel Path factor for them. Fields stay empty by default, and the enemy cannot be evaluated until health is filled in. Never import a value of 1 from an infobox.
- Confidence: high that no wiki source has it. Test EN-T1 gives a way to read the values.
- Verification: confirmed (2026-12-29): the U40 sentence stands with the same words in `W:Damage_Reduction` and in the three patch histories; no number in any page searched for 2.1 to 2.3. The crew ranges of `W:Railjack/Crew` L69 (2,000 to 3,000 health) are for Syndicate crew, not for adversaries.

### R3-EN-06 Hounds take 25 % less damage and are capped at 4 stacks of every status
- Severity: major
- Spec location: `05` §4.4 (cap rows), §4.5 (Hounds row); `03` §6.1
- Evidence (stated): `W:Sisters_of_Parvos/Main` L340: "They receive 25% less damage, Toxin does not bypass their shields, and receive up to a maximum of 4 stacks of any Status Effect." `/Gameplay` L34 repeats the cap for "Sisters and their Hounds", "with the exception of Impact which can stack up to 6 times". The spec has the Toxin rule and the Radiation cap, but not the 25 % and not the general cap.
- Effect: damage ×0.75; Viral at 4 stacks instead of 10 multiplies health damage by 2.75 instead of 4.25 (by the usual +100 % and +25 % per stack of `03`).
- Proposed correction: `innate_dr[HP] = innate_dr[SH] = 0.25`; `status_caps.all = 4` (Impact as for the Lich). It takes effect once a Hound has health, shield and armor, typed by the user.
- Confidence: high for both statements; the layers of the 25 % are not named.
- Verification: confirmed (2026-12-29): both statements at L340, cap repeated at `/Gameplay` L34; spec rows of §4.4 and §4.5 read (Radiation cap and Toxin only); 2.75 and 4.25 recomputed.

### R3-EN-07 A Sister's shield blocks Toxin
- Severity: major
- Spec location: `05` §10.2 (E-5.15), §4.1 (`toxin_blocked`); `00` D-050, OQ-029
- Evidence (stated): `W:Sisters_of_Parvos/Gameplay` L34: "Toxin damage and status will also not bypass the Sister's shields" (added 2024-05-01, revision 2616553). The spec names only Treasurer and Hounds.
- Effect: the spec sends all Toxin, direct and ticks, to health while the shield is up; a pure Toxin build would skip the shield completely. In fact the shield must go first. The size depends on the unknown shield.
- Proposed correction: Sister of Parvos: `toxin_blocked = absorb`. No statement for the Lich or the Coda: keep `none`. OQ-029 gets one more member and stays open.
- Confidence: high for the statement.
- Verification: confirmed (2026-12-29): sentence at L34, added by revision 2616553. `W:Damage/Calculation` L289 names Treasurer and Hounds with the word "like", so it does not exclude the Sister.

### R3-EN-08 The status cap of 4 is stated for Sisters and Coda
- Severity: minor
- Spec location: `05` §4.4 ("Sisters and Coda membership UNVERIFIED"); `03` §6.1, OQ-320
- Evidence (stated): `W:Sisters_of_Parvos/Gameplay` L34, `W:Technocyte_Coda/Gameplay` L11 and `W:Adversary_System` L157: "they can only receive up to 4 stacks of any status effect with the exception of Impact which can stack up to 6 times".
- Effect: none on the cap of 4, the spec's assumption was right; Impact 6 instead of 5.
- Proposed correction: remove the UNVERIFIED mark, close OQ-320 (R-F). Impact (corrected by verifier): four current pages say 6 for adversaries and Hounds; the general page says 5 (`W:Damage/Impact_Damage` L23; U33.6 "Reduced the maximum amount of stacks from 10 to 5", L376). By the owner's rule the statement for the specific enemy beats the general one, so the value is **6**, flagged, instead of the spec's `min(5, 6) = 5`,
  which is an inference. OQ-314 stays as the test. Only effects that count Impact stacks notice it.
- Confidence: high for the cap of 4, medium for Impact.
- Verification: corrected (2026-12-29): the cap of 4 is stated on all pages named. The researcher kept Impact 5; the source order gives 6. The sentence goes back to the U27.3 note, before U33.6 cut the general cap, so the confidence for 6 is low to medium.

### R3-EN-09 Thralls stand in the list of enemies with unknown attenuation, probably wrongly
- Severity: minor
- Spec location: `05` §4.5 (last row), EC-05-53
- Evidence: U40 listed "Kuva Lich Thralls" (`W:Damage_Reduction` L488). U40.0.2: "Damage Attenuation is now solely reserved for true Bosses and enemies with the HUD health bars", and "regular objective enemies can be one-shotted again" (L334 to L335). The list of enemies that lost it names the Hounds (L356) but not the Thralls. No page gives Thralls a HUD health bar; they are regular units with a waypoint marker.
- Effect: only a flag today (`attenuation_unknown`), but it would mark every Thrall result as unreliable.
- Proposed correction: Thralls: `attenuation = none`, assumed. Adversaries keep `unknown`; add that U40.0.3 raised the limit per hit for all three (L320).
- Confidence: medium. Test EN-T5.
- Verification: confirmed (2026-12-29): the U40 list, the U40.0.2 text and its list of 14 groups read; Thralls are in the first and not in the second. No page has a later statement. The conclusion stays an inference.

### R3-EN-10 Skittergirl's base health is known
- Severity: minor
- Spec location: `05` §4.5, OQ-526
- Evidence (stated): `W:Skittergirl` L27, L29 and `W:Damage_Reduction` (U40.0.3): 90 % damage reduction, base health "increased from 50 to 600", at level 1.
- Effect: with the Default curve 64,676 health at level 100, an effective 646,764 with the 90 %; 319,290 effective at level 60.
- Proposed correction: L0 = 1, health 600, `innate_dr` 0.90, scaling class Default (assumed), attenuation none; shield, armor and faction empty. Offer her only as an enemy with typed values, or leave her out: she is an objective, not a target of builds.
- Confidence: high for 600 and 90 %; the rest is unknown. Test EN-T6.
- Verification: confirmed (2026-12-29): page and patch note read; 64,676, 646,764 and 319,290 recomputed with E-5.2.

### R3-EN-11 The Coda's faction: Techrot in the text, Infested in the page header
- Severity: minor
- Spec location: `05` §4.1, §5.1; `01` Table 4.15-C
- Evidence: `W:Technocyte_Coda/Main` L16: "prototype Techrot Adversaries"; `W:Adversary_System`: "Techrot Technocyte Coda". The base page is in Category:Techrot (`W:Technocyte_Coda` L8; added by verifier). The page header (L2) and the cross-links of the Lich and Sister pages say "Infested".
- Effect: Gas and Magnetic ×1.5, Cold ×0.5 (Techrot) against Slash and Heat ×1.5 (Infested). Bane of Infested gives nothing against Techrot (`W:Faction_Damage_Bonus` L8).
- Proposed correction: faction Techrot (two statements in the text and the category beat a navigation header).
- Confidence: medium-high.
- Verification: confirmed (2026-12-29): all lines read, modifiers compared with `05` §5.1; one more piece of evidence added.

### R3-EN-12 A Lich or Sister in a mission has three health bars, and each ends at 5 %
- Severity: minor
- Spec location: `05` §4.1; `08` (time to kill)
- Evidence (stated): `W:Kuva_Lich/Gameplay` L29: "a shield bar and three health bars. Depleting a Lich's health bar to 5% will cause them to stumble"; Sisters the same (L30); final fight one bar (L40; Sister L43). Coda: one bar in a duet, two for the frontman in the concert (`/Gameplay` L24).
  The 5 % is stated only for these three bars. The final fight ends "once depleted" (L40; Sister L43), the Ascension Sister is "immediately defeated upon depletion" (L19), and a Coda is "downed" without a percentage (`/Gameplay` L5).
- Effect: the health to remove is 0.95 of a bar, times 3, in a mission, and the whole bar elsewhere. Attenuation is proportional to "Max Health"; whether that is one bar or all three is not said.
- Proposed correction: fields `health_bars` (3, 1 or 2) and `kill_fraction`: 0.95 for the three mission bars of Lich and Sister, 1 for the final fight, the Ascension Sister and (assumed) the Coda; report the time per bar. State that the user's typed health is that of one bar.
- Confidence: high for the count; the meaning of Max Health is open.
- Verification: corrected (2026-12-29): the 5 % had been applied to every bar; the pages state it for the mission bars only. Title, effect and rule changed.

### R3-EN-13 Ancient Thumper: the body takes no damage
- Severity: major
- Spec location: `05` §4.3 (hand rows, `default_part`); AC-125 has only its health gates
- Evidence (stated): `W:Ancient_Thumper` L11: "The Ancient Thumper's body takes no damage. Only its four legs can be damaged, and each leg is covered by an armored knee pad." L35: "Each knee pad has 1,000 base health." L37: gates at 75, 50, 25 and 1 %. L70: strip works "only in Phase 2". L40: invulnerable at 1 %, then beaten with its own mines.
  Added by verifier: after each step "one leg whose knee pad has been destroyed becomes immune to damage", so the phase "needs at least four separate hits" (L37). The legs "work like those of the Tusk Thumper" (L35), and there the armor plates "count as headshots for Incarnon weapons", while "the actual weak spots do not count as headshots" (`W:Tusk_Thumper` L63, revision 2815864).
- Effect: without a hand row the faction default gives Body 1x and Head 3x, so a head shot reads three times too high and a body shot shows damage where there is none. At level 100 on the Default curve the Thumper has 1,347,425 health and each knee pad 107,794 on top (8 % of the bar per pad).
- Proposed correction: parts Body P = 0; Leg P = 1 (assumed), `is_head = false`, `default_part` = Leg; no head. At most 25 % of the health per hit (24 % in the last step). Knee pads as a separate object with 1,000 base health, not modelled. The kill is 99 % of the health, in four steps.
- Confidence: high for the body and the pads; the leg's multiplier is unknown.
- Verification: corrected (2026-12-29): all lines read; 1,347,425, 107,794 and 8 % recomputed. The immunity of a finished leg, the four hits and the headshot flags were missing. `05` §4.4 makes the three Tusk Thumpers immune to every status; no page says so for the Ancient Thumper, so do not copy it.

### R3-EN-14 The Hokra Brothers have shields and extra hitboxes that the module does not show
- Severity: minor
- Spec location: `05` §4.1, §4.3, §4.5
- Evidence (stated): `W:Hokra_Brothers` L11: when no player is in the same room "the Hokra Brothers will rapidly regenerate to full health and shield". `W:Hokra-Zef` L38: "The drone's regenerating shielding can be depleted". The six module records have no `Shield`. Update 45.0.3: "Fixed the Hokra Brothers' cores (and their related hitboxes) being in the incorrect position" and "Fixed Hokra-Zef's head hitbox remaining on his body".
- Effect: time to kill is too short by the time for the shield, unknown.
- Proposed correction: keep health and armor, mark the shield as unknown with a user field, list the part "Core" without a multiplier in the data notes. Do not guess that the core is a weak point.
- Confidence: medium (two sentences by editors, one patch note). Test EN-T7.
- Verification: confirmed (2026-12-29): the three sentences and both patch notes read (one paraphrase made exact); no `Shield` in the six records.

### R3-EN-15 Jeldrin and Zoff: three records for two phases, and a doubted Steel Path bonus
- Severity: minor
- Spec location: `05` §7.2 (list of flat health bonuses), §4.6
- Evidence: Module: Jeldrin and Zoff 150,000 health, 100 armor, `SteelPathHealthBonus` 440,000 each; "Jeldrin & Zoff" 60,000, 150 armor, 440,000 with the comment "Might be 150000?". Page: "two separate entities with a shared health bar" (L35), invulnerable at half health (L37), and only in phase 3 "they gain armor" (L40), which may contradict the 100 armor of phase 2. No page says whether phase 2 ends at half health or goes on after the reinforcements.
- Effect: Steel Path base of the fused form 1,250,000 with 440,000 and 525,000 with 150,000, a factor 2.38.
  A lead (added by verifier): two other Sentient bosses, Dactolyst and Hunhullus in `Enemies/data/sentient`, have the same base health, 150,000 and 60,000, with bonuses of 440,000 and **170,000**. With 170,000 the fused form would have 575,000. A pattern, not a source.
  Counting both twins would double phase 2.
- Proposed correction: offer two targets, "twins, phase 2" (one record of 150,000, shared) and "fused, phase 3". Add the three bonuses to the list of §7.2, the fused one flagged. Keep the module's armor: the page gives no number, and "gain armor" also fits a rise from 100 to 150.
- Confidence: high for the values in the module, low for the fused bonus.
- Verification: corrected (2026-12-29): module values and comment, page lines and both products confirmed; the reason for keeping the armor was wrong (the page is this boss's own page) and is replaced; the parallel with Dactolyst and Hunhullus added.

### R3-EN-16 Vehicles and drones of the new factions must not get a default head
- Severity: minor
- Spec location: `05` §4.3, source 3
- Evidence: the default adds Head 3x to every record without data. Drowner Dowager is a "Vehiculyst" transport (page L7), Salvaged Bolkor a landing craft (its relative Tusk Bolkor has "Chassis (1x)" only, `W:Enemy_Body_Parts` L398), Support Drone a drone, Sump Interdictor "a variant of the ... Support Drone" (`W:Sump_Interdictor` L7; added by verifier), and the Vomvalyst's relative has "Body (1x)" and no head (L778).
- Effect: head shots three times too high on five units, six times on critical hits after R3-EN-04.
- Proposed correction: hand rows with a single part Body, P = 1, for these five, flagged as assumed; the selection `head` then falls back to the body with the flag `no_head_part`.
- Confidence: medium.
- Verification: corrected (2026-12-29): lines read; the Sump Interdictor was missing.

### R3-EN-17 Fifteen module records have no usable health and must not be offered
- Severity: minor
- Spec location: `05` §4.6 ("any non-positive base value is treated as 0 with a warning"); `pipeline.md` §7
- Evidence (script over the 14 modules): no `Health`: `fornaxdrowners:Raspos`, `grineer:Kuva`, `grineer:Grineer Queens`, `unaffiliated:` Liminus, Persecutor Liminus, Bladeswarm Lich, Bloodfrenzy Sister, Bloodfrenzy Raptor, Bloodfrenzy Hyena. Zero: `corpus:Cryo Sentry`, `grineer:Ogma Elite`. −1: `grineer:Elite Exo Ramsled`, `narmer:` Narmer Firbolg, Narmer Bolkor, Narmer Coildrive.
  `05` §4.6 speaks of placeholder values only in the inspiration's data; the wiki modules have four records with −1 of their own.
- Effect: with health 0 the time to kill is 0. The two names "Bladeswarm Lich" and "Bloodfrenzy Sister" look like adversaries, but are empty records of an event.
- Proposed correction: a record without positive health is imported as "incomplete": listed only with the filter for incomplete enemies, evaluated only after the user types health.
- Confidence: high.
- Verification: confirmed (2026-12-29): my own parse of the 14 modules (1,101 records) gives the same 15 names and the same split (9 without, 2 zero, 4 negative).

### R3-EN-18 More combat enemies without a record than OQ-526 names
- Severity: minor
- Spec location: `05` OQ-526, §4.4, §9.6
- Evidence: comparing the wiki's Category:Enemies (653 pages) with names and links of the modules leaves 135 pages (150 in my stricter comparison, which counts subpages and plural pages); most are group pages, objects or old versions. Real targets among them: **Candidate** (the Sister's larval stage; base level 1, "Head: 2.0x" in its infobox, no health), **Roathe (Boss)** (no health; "limited to a maximum of four stacks, and his armor cannot be stripped", L90), **Anarch Bolkor**, **Anarch Firbolg**, and the **Sister of the Ascension mission**. Without a page: Drowner Ionyx, Sump Steeds, Sandstorm Commander (2.7, 2.8).
- Effect: they cannot be selected. Kuva Larvling has records (800 health, 300 armor).
- Proposed correction: add these names to OQ-526; add for Roathe the cap 4 and `armor_strip_immune = all`, kept as a data gap like the Lich's row.
- Confidence: high that the records are missing. I did not check all 135 names one by one.
- Verification: confirmed (2026-12-29): 653 pages counted again; none of the names in bold is a key, name or link in the 14 modules; `W:Roathe_(Boss)` L90 and `W:Candidate` L13, L15 read. I went through the list by title. The Golden Maw (quest) and the Void Shade also lack a record, and their pages give no health; the other titles are groups, subpages, objects, old versions or non-combat pages by their names, not opened one by one.

### R3-EN-19 Tusk Thumpers get a head they do not have (added by verifier)
- Severity: major
- Spec location: `05` §4.3 (hand rows, `default_part`), §4.4
- Evidence (stated): `W:Tusk_Thumper` L12 (revision 2815864, 2026-10-04): "The heavy armor on the Tusk Thumper makes its body impervious to all forms of attack"; the plates on the knees must be destroyed to "reveal a green weak spot on each leg"; "Each weak spot constitutes a quarter of the Thumper's health". L63: the weak spots do not count as headshots.
  The records `grineer:` Tusk Thumper, Tusk Thumper Bull, Tusk Thumper Doma and `narmer:Narmer Thumper Doma` have no `Multis`, and `W:Enemy_Body_Parts` has no row, so §4.3 gives them Body 1x and Head 3x with the critical headshot bonus.
- Effect: body hits show damage where there is none; head shots read ×3 without and ×6 with a tier 1 crit on a part that does not exist.
- Proposed correction: a hand row for the four ids: Body P = 0; Leg weak spot P = 1 (assumed), `is_weak_point`, `is_head = false`, `default_part` = Leg weak spot; four quarters of the health. `narmer:Narmer Thumper Doma` is missing in the status-immunity row of §4.4, whose source names only the other three: flag it.
- Confidence: high for the body and the head; the multiplier of the weak spot is unknown. For Bull, Doma and Narmer Doma I infer it from the page of the plain Tusk Thumper.
- Verification: confirmed (2026-12-29): found and sourced in this pass; page, module records and spec sections read. No second agent has checked it.

### R3-EN-20 The Hunhullus cannot be armor stripped (added by verifier)
- Severity: major
- Spec location: `05` §9.6, §4.5 (`armor_strip_immune`), §4.3
- Evidence (stated): `W:Hunhullus` L77 (Patch History 41.0.2, revision 2834277): "Fixed the Hunhullus not being immune to armor stripping." `05` names Archons, Profit-Taker Orb and Commandeered Primes only. The page's §Phase 1 (L16) also gives Synovia weak points with "7,000 base health", "a 2x damage multiplier and a 2x Critical Damage multiplier"; the record has no `Multis`.
- Effect: base armor 105 gives 1,423 at level 100 (DR 65.3 %), so a full strip in the engine raises health damage by up to ×2.88. It must be ×1.
- Proposed correction: `sentient:Hunhullus`: `armor_strip_immune = all`; Synovia part P = 2, h = 2 with its own 7,000 base health.
- Confidence: high for the immunity to stripping; whether Corrosive and Heat status count is as open as for the Lich.
- Verification: confirmed (2026-12-29): found and sourced in this pass; 1,423 and ×2.88 calculated with E-5.2 and E-5.9. No second agent has checked it.

## 4. In-game tests

New tests, without numbers of the main list. Existing ones that also concern these enemies: IGT-14 (scaling class), IGT-17 (faction bonuses), IGT-18 (Hokra cap per hit).

How to read armor: with a weapon whose types are all neutral, r = damage number on health ÷ damage number on an unarmored neutral target, corrected for part and damage reduction. Then armor = 2,700 × ((1 − r) ÷ 0.9)². Examples: r = 0.2 gives 2,133, r = 0.3 gives 1,633, r = 0.4 gives 1,200; r = 0.1 is the limit of 2,700. Use small hits, so that attenuation is negligible.

### EN-T1 What are the health, shield and armor of a Kuva Lich, a Sister and a Coda?
- Status: **needed**: no source
- Settles: R3-EN-05, R3-EN-02, part of OQ-526
- Impact: whether adversaries can be offered with built-in values
- Setup: Solo, normal path, no Mercy until the end of the reading. A weak automatic weapon without status or crit, types that the profile does not list and that are neutral to the faction. Note rank and level of the adversary. Add up all numbers until the shield is gone, then until it stumbles; note one single number on health. Repeat with a Lich at rank 1 and at rank 5, and at two levels of one rank.
- Expected:
  - shield = sum of the numbers on the shield (corrected for `05` §10); health of a bar = sum ÷ 0.95; armor from r
  - strip: after 4 Corrosive stacks the number on a Lich stays the same (armor cannot be stripped) or rises up to ×3.27 (Corrosive counts)
  - two levels of one rank give the curve, two ranks at the same level the rank multiplier
- Regenerating shields spoil the sum: do not pause between shots.
- Source: `W:Kuva_Lich/Gameplay` L29, L31
- Result:

### EN-T2 Does an adversary's own table multiply with the faction's modifiers?
- Status: **needed**: the wiki is silent
- Settles: R3-EN-01
- Impact: factor 1.5 on Impact and Corrosive (Lich), Puncture and Magnetic (Sister), Gas and Magnetic (Coda)
- Setup: a Lich whose profile does not list Impact and Puncture. Compare non-critical body hits of a pure Impact and a pure Puncture source of equal damage. Then the same on a Lich that is weak or resistant to Impact.
- Expected:
  - not listed: Impact ÷ Puncture = 1.5 (faction applies) or 1.0 (the table replaces it)
  - Impact resistant: 0.75 (multiplied) or 0.5 (replaced)
  - Impact weak: 1.875 (multiplied) or 1.25 (replaced)
- Also possible in one screen: a Coda that lists Magnetic under Resistances (Techrot is weak to it): 0.75 (multiplied) or 0.5 (replaced) against a neutral type.
- Result:

### EN-T3 Can the heads of Sump Dazannah and Fornax Drowners be critically headshot?
- Status: **needed**: the page has no row for them
- Settles: R3-EN-04
- Impact: up to factor 2 on head shots of most of the 40 enemy records
- Setup: Simulacrum, Sump Bushi and Drowner Soldato, one weapon with a single pellet, no headshot or weak-point bonus. Note four numbers per enemy: body and head, without and with a crit of tier 1.
- Expected (M = head number ÷ body number):
  - both without crit: M is the head multiplier, 3 by the general rule
  - both with crit: the same M (no critical headshot bonus) or 2 × M (bonus), so 6 instead of 3
  - Sump only: a head hit that is always one crit tier higher than the body hit means the head of the module's Dax (+1 tier, 1.5x critical damage)
- Result:

### EN-T4 Do the altered Drowners keep the head of their relatives?
- Status: **needed**
- Settles: R3-EN-04, R3-EN-16
- Setup: as EN-T3, on Drowner Aerofolis, Alkonost, Brachiolyst, Summulyst, Vomvalyst and Raknolyst (all in the Simulacrum).
- Expected: head ÷ body without crit: Aerofolis and Alkonost 1 (as the relatives) or 3 (general rule); Brachiolyst and Summulyst 3 either way, with crit 3 and 6 as the relatives; Vomvalyst no head; Raknolyst open.
- Result:

### EN-T5 Do Kuva Thralls still have damage attenuation?
- Status: useful
- Settles: R3-EN-09, R3-EN-03
- Setup: a controlled node; the same strong single hit on a Thrall and on a normal unit of the same kind and level (for example Heavy Gunner), neither killed by it.
- Expected: Thrall ÷ normal unit = 0.75 (reduction only) or clearly less, and falling with stronger hits (attenuation).
- Result:

### EN-T6 Does Skittergirl have armor?
- Status: useful
- Settles: R3-EN-10
- Setup: Void Flood on the Zariman, note her level; one weak hit with neutral types.
- Expected: number ÷ listed damage = 0.10 (no armor), less with armor.
- Result:

### EN-T7 How large is a Hokra brother's shield, and is the core a weak point?
- Status: useful
- Settles: R3-EN-14
- Setup: Steel Path in Tau; note brother and level. Add up the numbers on the shield; then compare one hit on the glowing core with one on a limb, without and with a crit.
- Expected: shield sum = 0 (no shield) or the scaled shield; core ÷ limb = 1 (no weak point) or more.
- Result:

## 5. Checked and found correct

**Verification (2026-12-29):** corrected: all lines checked against `05`, `02`, the register and the pages. One exception to the second line: the spec's Impact cap of 5 for adversaries is not what the pages say (R3-EN-08).

- `05` §4.5: Thralls 25 % and "on top of their armor"; Skittergirl 90 % without attenuation; Hounds block Toxin: all as quoted.
- `05` §4.4: the cap of 4 for all three kinds of adversary, and Radiation 4 for Liches, Sisters and Hounds.
- `05` §4.1: none of the enemies of OQ-526 has a record in the 14 current modules, nor in the archive `pre-U36`. The spec's rule not to use the values 1 / 1 / 1 is right; the edits themselves call them placeholders.
- EC-05-53: the U40.0.2 list, as on the page.
- AC-125 (health gates of Ancient Thumper, statuses of Salvaged Bolkor) and AC-15 (Hokra numbers) agree with today's pages.
- `02` E-2.8, `c_k = 1 + k·(h·CDM − 1)` with the modded multiplier: `W:Enemy_Body_Parts` L45 was reworded on 2026-12-29 (revision 2839221) to "the weapon's total critical multiplier ... including mods and flat bonuses", which is what the spec does.
- The cached copies of both faction modules are the current revisions.

## 6. Open points

What only a reading in the game can settle:

1. Kuva Lich, Sister, Coda: health of one bar, shield, armor, at a noted rank and level (EN-T1). The most useful single reading: a rank 5 Lich, final fight, level on the nameplate, sum of all numbers on the one bar.
2. A lead for the ranks: the Dry Dock shows health and shield of a converted Lich as crew (`W:Update_31` L5903). Two converted Liches of ranks 1 and 5 would show a ratio per rank. Whether the enemy uses the same ratio is not known.
3. Whether an adversary's own table replaces the faction modifiers (EN-T2), and whether +25 % still holds after U36.
4. Hounds: health, shield, armor; the same method as EN-T1 at level 55 to 110.
5. Coda: whether it has armor; the number of health added by the stage buff.
6. Skittergirl: armor, shield, faction (EN-T6).
7. Body parts of all 40 units of the new factions (EN-T3, EN-T4), and for the four mounted Sump units whether hits on the steed count for the rider.
8. Hokra Brothers: shield and core (EN-T7). Salvaged Bolkor: health of the autocannon. Ancient Thumper: multiplier of the legs.
9. Jeldrin & Zoff: the Steel Path bonus of the fused form: health on Steel Path ÷ health on the normal path at the same level is 20.8 with 440,000, 9.58 with 170,000 and 8.75 with 150,000.
10. Raspos, Drowner Ionyx, Sump Steeds, Sandstorm Commander: everything. Raspos can be met only in the quest.
11. The size of the attenuation of adversaries (OQ-510, AC-124).
12. (added by verifier) Impact stacks on an adversary: 5 or 6 (OQ-314). Leg weak spots of the Thumpers: multiplier.

## Refuted during verification

No finding was refuted as a whole. Single statements that did not hold:

- "4 Corrosive stacks raise health damage by ×2.91, both ×4.99" (R3-EN-02, EN-T1): the first is the value of 3 stacks. Right: ×3.27 and ×5.24.
- "Keep Impact 5" for adversaries (R3-EN-08): the pages of the adversaries say 6, and by the owner's source order they beat the general page.
- "Each bar ends at 5 %" for every adversary fight (R3-EN-12): stated only for the three mission bars of Lich and Sister.
- "Sump Interdictor: unknown, passive unit" beside "all humanoids are Dax" (2.8), and four units without a head (R3-EN-16): the Interdictor is a drone, so there are five.
- "Page prose is general" as the reason to prefer the module's armor for Jeldrin and Zoff (R3-EN-15): it is the boss's own page.

## Verification

One verifier pass, 2026-12-29. Nothing was tested in the game, and nothing in this file is of the kind "tested". The verdict of each finding is in its last line; records and section 5 have theirs after the words "Verification (2026-12-29)", so that the count of findings and the count of verdict lines agree.

**Rebuilt by script** (my own parser and queries, not the researcher's):

| What | Rows | Differed |
|---|---|---|
| Table 2.7 against `Module:Enemies/data/fornaxdrowners` | 24 | 0 in the module fields |
| Table 2.8 against `Module:Enemies/data/sumpdazannah` | 16 | 0 in the module fields; 1 in the hand-written columns (Interdictor) |
| Records without positive health in the 14 modules (1,101 records) | 15 | 0 |
| Revision numbers of the pages (section 1 and the tables) against the wiki | 72 | 0 |
| Quotes of 12 characters or more against the cached pages | 95 strings | 0 wrong; the ones a script cannot find are edit comments, labels or joined quotes and were read by hand |
| Category:Enemies, article pages | 653 | 0; pages without a record 150 against 135, by a stricter comparison |
| Calculated numbers | all | 2 (R3-EN-02) |

**By hand:** the cited lines of the adversary, Hound, Skittergirl, faction, boss and unit pages; the seven old revisions with their edit comments; the four screenshots; the spec sections `05` §4.1 to §4.6, §5, §6, §7.1, §7.2, §9, §10.2 and the rows of `03`; the register rows AC-04, AC-11, AC-12, AC-14, AC-15, AC-124, AC-125.

**Verdicts:** 20 findings: 12 confirmed (two of them new, R3-EN-19 and R3-EN-20), 8 corrected (02, 03, 04, 08, 12, 13, 15, 16), 0 refuted. Records 2.1 to 2.8: 4 confirmed, 4 corrected. Section 5: corrected.

**Not checked:** the researcher's web searches and his reading of the older Update pages; forum and Reddit threads; the 150 unmatched category pages beyond their titles; R3-EN-19 and R3-EN-20 have been seen by one agent only.
