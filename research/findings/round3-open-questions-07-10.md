Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: the open questions of spec documents 07, 08, 09 and 10

## 1. Scope and method

**How to use this file.** Section 2 is the short answer. Section 3 has the new data in tables (heavy attacks, status chance, combo gain, Mercy). Section 4 has every open question with its outcome; search it by id. Section 5 has the decisions marked UNVERIFIED that carry no question id. Section 6 has the findings (R3-QD-nn), section 7 the tests that are still needed, section 8 the open points.

**Main result.** The four documents hold 97 questions. 35 are answered, 28 partly answered, 12 stay open and 22 no longer matter (closed earlier, choices of our own model, or about the inspiration). In 18 rows the spec's current text must change; 3 of those were already in the register or in a parallel file (OQ-721, OQ-725, OQ-737). Every question was reached.
- Verification: confirmed (2026-12-29): question rows and outcomes counted by script against the four documents (41, 11, 26, 19; no id missing). Corrected by the verifier in this pass: the stanceless hammer loop, table 3.5 and its default, Tak & Lug's procs, the claim about the fresh edits, and several smaller points; all are marked in place and listed in section 9.

**What I read.** The question tables and the rules behind them; the register; the test list; the parallel files of this round. On the wiki: `Melee`, `Melee_Combo`, `Attack_Speed`, `Stance`, `Mod`, `Polarity`, `Riven_Mods`, `Valence_Fusion`, `Exalted_Weapon` and about 200 more pages, most of them by section or search, **among them all stance pages and melee class pages. Most of the stance pages had never been cached**, and they answer several questions. The modules for stances, melee weapons, guns, mods, arcanes and zaw parts. The five community spreadsheets as files, with cell notes.

**The sheet nobody had used here.** PB23, tab *Melee Stances sheet v2* (April 2023, Prof_Blocks_007), holds a base damage reading for every strike of 63 stances, with slides, walls, aerials and heavies. Round two used it for Condition Overload only. A script compared it with today's stance module: 900 inputs, 53 differ. Of these, 6 differ only in notation, 16 are Hysteria, which Update 39 rebuilt later, 8 are treated in R3-QD-04 and R3-QD-08, and the rest is in table 3.5. So the module's percentages are now backed by readings for 847 inputs.
- Verification: confirmed (2026-12-29): rebuilt with an own parser of the workbook and of the module: 63 stances, 900 comparable inputs (slams and ground finishers left out), 53 differ, 16 of them Hysteria, 6 notation, 8 in R3-QD-04 and R3-QD-08. Narrowed: this holds for the **percentages**. The physical factors (+25 % Slash and so on) were not compared; the verifier did that in table 3.6, and there the module has gaps

**How the tables were built.** A script read the question rows and cut question and decision to a readable length; the outcomes are written by hand. For a conflict between two pages I looked up when each sentence was written, by searching the page history; revision numbers are given where they decide. A script looked up each English quote of section 4 in the cached page.

**Kinds of evidence.** *Tested*: a reading in a sheet, or an edit that says it was tested. *Stated*: a page or patch note says it. *Inferred*: my conclusion, marked so. We tested nothing ourselves. In the column Decision, "right" means the sources do not contradict the spec; "**change**" means the text must change; "keep" is a default without a source.

**Names.** `W:Page` is a wiki page; PB23 and WF are the sheets as coded in `round2-2026-12-community-sheets.md`; "R3-NT", "R3-KZ", "R3-AN" and "R3-QA" are findings in the parallel files on sheet notes, kitguns and zaws, archmelee, and documents 00 to 03. B is the weapon's listed damage, E the sum of elemental mods, IC Initial Combo.

**Fresh edits.** `round3-open-questions-00-03.md` warns of an unregistered editor who changed 29 pages in the night to 29 December. **Corrected by the verifier:** one deciding sentence does. The "%" in "+40% Attack Speed" (OQ-720) was added on 2026-12-29 at 00:44 (revision 2839212); before, `W:Melee_Combo` said "+40 Attack Speed", which is the very ambiguity of the question. The answer stands through register AC-103, which is older.
- Verification: corrected (2026-12-29): contributions of that editor listed; the diffs of `Melee`, `Melee_Combo`, `Fire_Rate`, `Trigger_Type`, `Stealth` and `Damage/Heat_Damage` read. No other quoted sentence of these six pages was touched

**Not covered.** The Reddit list of attack speeds that `W:Attack_Speed` links (proxy refuses `www.reddit.com`) and the forum threads (refused). For document 10 I did not redo the audits: rows OQ-1001, 1005, 1007, 1008, 1016 and 1019 give the state of the sources, not a new check of every attack.

## 2. What changes damage most

| Rank | What | Size | Finding |
|---|---|---|---|
| 1 | Heavy attacks of the seven Sparring weapons use the wrong multipliers | first heavy up to 1.8 times too high with elements, its Slash procs 2.4 times; second heavy 3.75 times | R3-QD-01 |
| 2 | Hammers without a stance lose most of their combo; heavy blades and two exalted combos lose part | ×4.7 (hammer; corrected, was ×3.7), ×1.7 (heavy blade), ×1.7 and ×2 (two Iron Staff combos) | R3-QD-04 |
| 3 | Desert Wind's first heavy lacks +200 % Impact | ×3 without elements, ×1.7 with E = 1.8 | R3-QD-02 |
| 4 | Diwata's combo averages 167 %, not 100 % | ×1.67 | R3-QD-06 |
| 5 | Nine stances and the heavies of three classes have status chance multipliers; the spec applies none | rolled procs +10 to +60 % per loop, up to +75 % on one heavy (corrected) | R3-QD-05 |
| 6 | The combo count stops at 220 | six heavies at 90 % efficiency after a long combo: 24 % less | R3-QD-03 |

Open, with a large effect: how long a heavy swing takes (OQ-701, sets the rate of every heavy build), whether Blood Rush counts on a heavy before or after the combo is spent (OQ-724, factor 5.4 on crit chance), and whether an explosion sees the statuses of its own direct hit (OQ-803, factor 2 on a fresh target).

- Verification: confirmed with two corrections (2026-12-29): all sizes recomputed (1.6 and 1.81; 2.4; 3.75; 3.0 and 1.71; 1.67; 55 against 72). The hammer and the status row were corrected.

## 3. New data

### 3.1 Heavy attacks, read on one weapon per class

PB23, April 2023, base damage without mods. "Spec" is table 9-A of document 07 with κ_w.

| Class (weapon) | Heavy 1 | Heavy 2 | Row | Against the spec |
|---|---|---|---|---|
| Sword, Sword and Shield, Nikana, Fist, Claws, Nunchaku, Staff | 5.0 | 5.0 | r39, r1511, r867, r1005, r729, r499, r1971 | same |
| Hammer, Heavy Blade, Scythe, Polearm | 6.0 | 6.0 | r2385, r2247, r1603, r1741 | same |
| Rapier, Whip | 4.5 | 4.5 | r1695, r1419 | same |
| Dagger, Dual Daggers, Dual Swords, Tonfa | 2 × 2.5 | 2 × 2.5 | r591, r361, r223, r2155 | same |
| Warfan | 2 × 2.5 | 5.0 | r2063 | same |
| Blade and Whip | 4.0 | 3 × 4.0 | r545 | same |
| Heavy Scythe | 3 × 2.0 | 2 × 6.0 | r2569 | same |
| Dual Nikanas | 3 × 2.0 + 6.0 | 1.0 + 2.0 + 3.0 | r2615 | same |
| Assault Saw | 6 × 1.0 | 6.0 | r2477 | same |
| Two-Handed Nikana | 6.0 | 3.0 (the sheet does not say "two hits") | r2523 | same as 2 × 3.0 if both hit |
| Machete | **4 × 1.25** | 5.0 | r1327 | confirms AC-98 (5x); IGT-54 is answered |
| Gunblade (Vastilok) | 4.0 per shot, +25 % physical | 4.0, +25 % | r1879 | same, confirms AC-154 |
| **Sparring** (Hirudo) | **5.0 with Impact +200 %** | **4 × 1.0** | r1143 | spec: 6.5 and 5 × 1.625 |
| Shadow Claws | 2 × 4.0 | 2 × 4.0 | r2707 | same |

The first Sparring heavy explains the odd numbers of `HeavyAttack` exactly. With s = Impact share of the weapon, 5 × (1 + 2·s):

| Weapon | s | 5 × (1 + 2s) | `HeavyAttack` / B |
|---|---|---|---|
| Kogake, Kogake Prime, Obex, Prisma Obex | 0.70 | 12.0 | 12.0 |
| Korrudo | 0.57 | 10.7 | 10.699 |
| Hirudo, Coda Hirudo | 0.15 | 6.5 | 6.5, 6.503 |
| Desert Wind (pure Impact, same animation) | 1.00 | 15.0 | 15.0 |

- Verification (heavy table): confirmed (2026-12-29): all 53 heavy inputs of the sheet read and compared with the module and with table 9-A. For Machete the sheet has a fifth number of 1.5 (738, note "Seemingly very small hitbox"), see 3.2. For the whip both columns are labelled "Input 1"; read as heavy 1 and 2.
- Verification (Impact share): confirmed (2026-12-29): shares and `HeavyAttack` / B recomputed from the module for the seven weapons and Desert Wind. The Desert Wind row is weaker evidence than the others, because its second heavy (5 × 300 %) also adds up to 15. The formula also gives 8.0 for Shadow Claws, whose heavy is 2 × 4.0; that is a coincidence.
- **The reading itself separates the two hypotheses (added by verifier).** With the sheet's rounding, a Hirudo strike of 100 % reads 396.09 and one with +200 % Impact 517.97. 5 × 517.97 = 2,589.8; 6.5 × 396.09 = 2,574.6. The sheet read **2,590**. So this is a test of "5x with +200 % Impact", not only a label.

### 3.2 Status chance multipliers of stance attacks

From the Notes of the stance pages (most of them written by the module's main editor, 2025). "Status chance bonus is multiplicative to modded status chance" (`W:Crossing_Snakes`), so the factor goes on the final status chance of that strike.

| Stance or class | Combo and input | Factor | In the module |
|---|---|---|---|
| Iron Phoenix | Neutral and Block 1 | 2.0 | no |
| Spinning Needle | Neutral 1 and 3 | 2.0 | no |
| Stalking Fan | Neutral and Block 3 | 2.0 | no |
| Sundering Weave | Neutral 1 and 2; Forward Block 2 | 1.5 | no |
| Cyclone Kraken | Neutral 1 and 2; Block 2 and 3 | 1.5 | no |
| Gaia's Tragedy | Forward 4; Forward Block 1 and 3 | 2.0 | no |
| Tranquil Cleave | Neutral 1: strikes 2, 3; Neutral 3 | 1.5, 1.25; 2.0 | yes |
| Blind Justice | Forward 3 (Zatōs Creed), strike 3 | 2.0 | yes |
| Decisive Judgement | Neutral last; Forward Block 1 strike 1, and 2 | 1.5; 2.0, 2.0 | yes |
| **Claws, heavy** ("Three Lessons") | heavy 1 and 2 | 1.5 | no |
| **Dual Swords, heavy** ("Northern Coil") | heavy 2 | 1.25 | no |
| **Two-Handed Nikana, heavy** ("Lover's Farewell") | heavy 2 | 1.75 | no |

- The three heavy rows are read from the combo name: these names are the class heavies in the stance module. Crossing Snakes' own Forward Block has the name Northern Coil too, but Carving Mantis and Swirling Tiger carry the same note and have it only as heavy.
- "Three Lessons" is also the heavy of fists. No fist page has the note, so fists stay at 1.0, flagged (T-5).
- Machete heavy 1 has a fifth hit of 150 % with 1.1x status chance "that only hit enemies to the left of the player, and only when extremely close" (`W:Sundering_Weave`). Leave it out. The module's editor removed it on 2025-05-08: "not an intended part of the stance" (revision 2680755, added by verifier).
- Verification: confirmed (2026-12-29): the notes of all stance pages searched by script (the pages of all PvE stances are cached), every combo name resolved to its key in the module, the module's six entries compared: all rows right, none missing. The notes were written from 2021 on (Iron Phoenix: 2021-09-06 "Adds status chance"), mostly by two editors; none names a test. So the kind of evidence is *stated*. The same data stand in `round3-augments.md`, R3-AU-36.

### 3.3 Combo gain that differs from "percent ÷ 100"

| Attack | Points | Source |
|---|---|---|
| Homing Fang, Neutral and Block 1, strike 1 (200 %) | 1 | `W:Homing_Fang` |
| Tranquil Cleave, Neutral 2, strike 1 (100 %) | 3 | `W:Tranquil_Cleave` |
| Gaia's Tragedy, Forward Block 2 (250 %) | 2 per strike; its slam parts 0 | `W:Gaia's_Tragedy` |
| Seismic Palm, Forward Block 3 | its pulse adds 1 | `W:Seismic_Palm` |
| Swirling Tiger, Forward Block 3, phantom strike | 0 | `W:Swirling_Tiger` |
| Hysteria Neutral, inputs 1 to 6 | 1, 1, 2, 2, 2, 3 | patch note 39.0 |
| Hysteria Block | 1, 1, 2, 2 | patch note 39.0 |
| Hysteria Forward | 2, 3, 3, 3 | patch note 39.0 |
| Hysteria Forward Block | 2, 2, 2, 2, 3, 3 | patch note 39.0 |
| Redeemer Prime with True Punishment | 20 per enemy and shot instead of 10 (bug) | `W:Redeemer_Prime` |
| Shadow Clones | 3 per enemy hit (`W:Shadow_Clones`) against 20 per recast (patch note 38.5, `W:Blade_Storm`) | stays with AC-10 |

The Hysteria patch note gives one number per input. For inputs with several strikes (Neutral 3, 4 and 6) I read it as points per strike, as `W:Hysteria_(Stance)` does ("hits grant 2 Combo").

- Verification: confirmed (2026-12-29): each row read on its page; the Hysteria rows equal the "New" lines of patch note 39.0 (1/1/2/2/2/3, 1/1/2/2, 2/3/3/3, 2/2/2/2/3/3). "Per strike" stays an interpretation.

### 3.4 Enemies that show a Mercy prompt (OQ-1011)

`W:Parazon` §Mercy. All humanoid Eximus, Rogue Arcocanid and Rogue Culverin Eximus, and:

| Faction | Units |
|---|---|
| Grineer | Heavy Gunner, Bombard, Bailiff (each with variants), Nox |
| Corpus | Scrambus, Comba, Nullifier Crewman and variants, Derivator Crewman, Amalgam Heqet, Machinist, MOA |
| Infested | Toxic, Nauseous, Lobber and Electric Crawler; Ancient Disruptor, Healer, Protector, Toxic Ancient; Tar and Swarm Mutalist MOA; Deimos Carnis |
| Corrupted | Heavy Gunner, Bombard, Ancient |
| Murmur | Hollow Vein, Severed Warden, Anatomizer, Unseeing Herald, Lumbering and Shuffling Fragment |
| Scaldra, Techrot | Dedicant, Eradicator; Obsolyte |
| Anarchs, Fornax Drowners, Sump Dazannah | Libritor; Aeroglabe, Alkonost; Breachgunner, Marauder |

Above level 150 the threshold falls by 1 % per 5 levels, to at least 10 %; each Impact proc adds 8 %. Base thresholds and caps (added by verifier): 40 % of health, 60 % on Corpus with all shields removed, 80 % on Eximus; Impact raises them to at most 80 %, on Corpus and Eximus 100 %.

- Verification: confirmed (2026-12-29): compared line by line with the page's list; no unit missing or added.

### 3.5 Strikes where the stance module and the readings differ

Without Hysteria (rebuilt in Update 39) and Exalted Blade (R3-QD-08). The module's editor changed several of these stances in July and August 2023, after the sheet; his edits do not say "tested".

**Default (corrected by the verifier): the reading, flagged, with the module's value as alternative.** The first version kept the module and asked for a decision. None is needed: decisions.md §2.2 puts a dated reading above an entry without a test, and a later wiki edit wins only if it says it was tested. The history of the module (twelve revisions evaluated) makes most rows clearer still:

- **Only four of these inputs were changed after the sheet:** Vermillion Storm Forward Block 3 (2023-08-06, again early 2025) and 2 (early 2025), Brutal Tide Forward Block 2 (2023-08-04), Ravenous Wraith Block 2 (after May 2025). Just before those edits the module gave exactly what the sheet read. For these four the later edit is a real alternative.
- **In all other rows the module's number is older than the reading** (it already stood in revision 2575683 of 2023-03-20), so the reading is both the tested and the newer one.

| Stance, input | Module | Reading (PB23 row) |
|---|---|---|
| Swirling Tiger, Forward Block 3 | 2 × 100, 2 × 200 | 2 × 100, 1 × 200 (r296). **Explained:** the second 200 % is the phantom strike, R3-QD-10 |
| High Noon, Forward 3 | shot 100 (+ slam part) | shot 100 **and** a blade strike of 100 (r1851), R3-QD-11 |
| Defiled Snapdragon, Forward Block 2 | 3 × 100, 200 | 2 × 100, 200 (r526) |
| Vermillion Storm, Forward Block 2 and 3 | 4 × 50, 3 × 100; 8 × 50, 2 × 200 | 3 × 50, 3 × 100; 6 × 50, 1 × 200 (r710) |
| Brutal Tide, Forward Block 2 | 300, 2 × 100, 300 | 300, 100, 300 (r1170) |
| Rending Crane, Forward Block 1 | 100, 300, 100 | 100, 300 (r2320) |
| Ravenous Wraith, Block 2 | 2 × 100, 2 × 200, 2 × 300 | 2 × 100, 2 × 200, 1 × 300 (r2697) |
| Ravenous Wraith, slide and aerial | 100 | slide 2 × 200, aerials 200, 200, 2 × 200 (r2707); `SlideAttack` is also 2.0 × B |
| Primal Fury, Block 2 | 200, 200 (`Slam`) | one strike of 200 (r2835). No conflict: until July 2024 the module had "Direct 200, Slam 100" |
| Aerial of Polearm and Staff | 300 | 200 (r1741, r1971) |
| Aerial 2 of Sword and Shield; aerial 1 of Tonfa | 1 × 200; 2 × 200 | 2 × 200; 3 × 200 (r1511, r2155) |
| Wall of Warfan | 200 | 300 (r2063), as `W:Melee` says |

- Verification: corrected (2026-12-29): rows rebuilt by script. One row was wrong and moved to "Refuted" (Eleventh Storm); Ravenous Wraith's aerial 3 is two strikes; the default was changed as explained above. Reference to the ground finisher (left out of this table): Tonfa reads 2 × 1,000 (r2155), the module has 1 × 1,000.

### 3.6 Physical factors of stance strikes: the module against the readings (added by verifier)

The sheet also notes for every strike which physical bonus fits its reading ("Slash +25%"). A script compared these with `SlashMultiplier`, `ImpactMultiplier` and `PunctureMultiplier`. Most agree. These do not:

| Stance, input | Module | Reading (PB23 row) | Stance page |
|---|---|---|---|
| Carving Mantis, Neutral 2 | none | Slash +25 % (r232) | as the reading: "The last 5 attacks of Rapid Incisions" |
| Carving Mantis, Forward 2 | none | third strike Slash +25 % (r241) | as the reading |
| Cyclone Kraken, Forward 2 | none | all physical +50 % (r1345) | as the reading: "Every attack of Leviathan Rain" |
| Gemini Cross, Forward Block 3 | none | Slash +25 % (r2136) | as the reading |
| Rending Crane, Forward 1 | none | second strike Slash +100 % (r2311) | as the reading |
| Wise Razor, Neutral 4 | none | strikes 2 and 3 Puncture +50 % (r2486) | as the reading |
| Wise Razor, Neutral 2 and 3 | Puncture 1.5 | none (r2486) | names only the last attack |
| Grim Fury, Forward 3 | none | Impact +25 % (r1115) | names only the last attack |
| Final Harbinger, Forward 4 | none | Slash +25 % (r1483) | silent |
| Pointed Wind, Forward 3 | none | Slash +10 % (r609) | silent |
| Shattering Storm, Block 2 | none | Impact +50 % (r2421) | silent |
| Shattering Storm, Forward Block 3 | Impact 1.5 on both strikes | none (r2412) | "The last attack": +50 % |
| Astral Twilight, Neutral 3 | 1.25 on all three | on one of three (r1198) | as the module |
| Astral Twilight, Forward Block 1 to 3 | 1.25 | none (r1216) | as the module |
| Bullet Dance, Neutral 5 | 1.25 | none (r1888) | "Every attack": +25 % |
| Cleaving Whirlwind, Forward Block 2 | Slash 1.25 | none (r2228) | "Both Sundered Tusk and Drifting Stampede": +25 % |

- **Sure:** the first seven rows, where page and reading agree against the module. Put them into the pipeline's override table.
- **By decisions.md §2.2** the reading also decides the others, flagged. In the last five rows the page contradicts it; the author may have missed a bonus there, so a check in the game is worth more than the rule.
- The shots of High Noon (Neutral 1, Forward 1, Forward Block 1 and 2, heavies) read +25 % where the module has nothing: that is AC-154. Two further differences cannot be seen on the weapon that was read (Tranquil Cleave Neutral 1 on Nikana Prime, Coiling Viper Forward Block 1 on Atterax) and are left out.
- **Effect:** up to one quarter of a strike's Slash or Impact, on Rending Crane's strike the double; a few percent of a loop.

## 4. All questions

Outcome: *answered*, *partly*, **open**, *not relevant*.

### 4.1 Document 07 (melee)

41 questions: 14 answered, 13 partly, 4 open, 10 not relevant.

| Id | Question (cut) | Current decision (cut) | Outcome | Decision | Answer and source |
|---|---|---|---|---|---|
| OQ-701 | Heavy swing time per class and weapon; does `Duration` exclude the wind-up; when is the first damage frame; can the next heavy be … | T_sw from data or 1.95 s median; Duration excludes wind-up; damage at the end … | partly | right, one option goes | Attack speed acts on the swing, not on the wind-up: `W:Attack_Speed` §Mechanics "the initial heavy attack charging animation will stay the same, but the actual heavy attack swing will be sped up"; `W:Melee` §Wind Up "a wind-up time of 0.6s, meaning the actual Heavy Attack will be performed 0.6s after tapping". So wind-up excluded from the swing, and damage at its end, are backed. `heavy_cancel` rests on a tip of **2016-01-15** (revision 1203863), older than the melee rework of Update 26: drop the option. **No source gives the swing times** (corrected by verifier: the module has a heavy `Duration` for 2 of 28 classes, Dual Swords 3.3 s and Dual Nikanas 4.4 s, and for Edun, Syam, Sampotes and Hysteria); the "true attack speed" list is on Reddit, which the proxy refuses. Test T-6. |
| OQ-702 | Which heavy comes next: strict alternation (`W:Melee` line 574), the model's facing direction (`W:Stance` line 52), reset after … | strict alternation from heavy 1, never reset | answered | right | `W:Melee` §Heavy Attack Damage: "Each weapon type has two Heavy Attacks: a first and second Heavy Attack, repeating in sequence" (revision 2816305, 2026-10-06). The "left or right" sentence of `W:Stance` dates from 2020-10-10, so the newer one wins. Reset after a pause: silent. Which heavy a Dual Swords slide uses: silent ("exceptions include Dual Swords"); no default plan needs it. |
| OQ-703 | Strike spacing inside a combo; restart of the light loop at input 1 after a heavy | uniform per strike; restart | **open** | keep | No page gives times inside a combo. The module's editor notes only one measured stance (Hysteria, "frame by frame recording at 60fps", revision 2601059). Effect: only when procs land, not the loop's damage. |
| OQ-704 | Combo gain rounding; Additional Combo Count Chance per hit or per point and above 100 %; the riven curse "Chance to Gain Combo … | half-up per strike; +1 per gaining hit; floor + Bernoulli; curse = probability … | answered | right, plus exceptions | Extra points come **per hit, not per point**, and above 100 % the surplus counts: `W:Shadow_Clones` "each proc of the effect only awards one additional hit alongside the initial 3. Stacking mods to reach above 100% chance can award additional hits"; `W:Focus/Naramon` "Say you have 200% combo gain chance ... Your single hit nets you 3 combo". Curse of 100 % or more: `W:Tandem_Bond` says its own points still come "even in cases where the negative chance is past 100", so ordinary hits give none. That a stance hit of 300 % also gets only one extra point is *inferred* from the ability counter of Shadow Clones (verifier); `W:Melee_Combo` says "awarding an extra combo point either on hit, on block". Rounding half up fits the module, but single attacks differ: R3-QD-09. Gunblades: AC-149; Redeemer Prime with True Punishment is "currently bugged to do 4x the base combo". |
| OQ-705 | Is the raw combo count capped? | no cap | answered | **change** | **The count is capped at the last tier: 220, Venka Prime 240, Dex Nikana 110.** Patch note 26.1: "Increased the Combo Counter cap of the Venka Prime from 220 to 240"; 23.9.1: "Removed the unintentional Melee Combo Counter cap of 180 for the Gram Prime"; `W:Redeemer_Prime`: "occasionally possible to get a combo count of 221"; `W:Shadow_Clones`: "up to a maximum counter of 220". R3-QD-03. |
| OQ-706 | Order of percent and flat combo-duration terms | percent on base, then flat | answered | right | `W:True_Punishment` §Notes: "The Combo Duration penalty is calculated from the melee weapon's base value. Meaning it always subtracts exactly 2.5 seconds and therefore is easily counteracted by Combo Duration mods". So 5 × 0.5 + 12 = 14.5 s. |
| OQ-707 | Wind-up formula `WU0/(1 + ΣWU)` (`W:Swift_Momentum` line 32, marked {{Cite}}); regeneration during wind-up | yes; yes | partly | right | The formula is stated (`W:Swift_Momentum` §Notes, still marked "citation needed") and fits `W:Melee` ("no cap", "diminishing returns"). Whether Initial Combo regenerates during the wind-up: silent; only "While winding-up, the combo counter decay is paused". Test T-8. |
| OQ-708 | Tennokai wind-up: its own bonus s_tk (`W:Melee` line 722) and the exclusion of other wind-up bonuses (line 723) | WU_tk = WU0/(1 + s_tk), s_tk = 0 | partly | keep | Exclusion of other wind-up bonuses: stated (`W:Melee` §Tennokai "**not** affected by Wind Up Speed bonuses from other sources"). The size of Tennokai's own bonus is on no page, mod card or patch note. Test T-9. The `tennokai` plan is a lower bound until then. |
| OQ-709 | Deterministic Tennokai spacing ceil(1/p) instead of a geometric wait | ceil(1/p) | not relevant | keep | A choice of our model (fixed spacing instead of a random wait), not a game rule. |
| OQ-710 | Do Slam-typed stance entries hit the struck target (stanceless Hammer Neutral)? Do they award combo and apply their forced procs … | no damage, no gain, no procs; Serene Storm entry excluded | answered | **change in part** | Readings (PB23, April 2023) for 69 inputs with a `Slam` entry. A 100 % slam part beside a direct strike or shot never shows on the struck target (61 inputs); neither does the 400 % part of the Sparring heavy. But `Slam` entries of 200 to 400 % in Primal Fury and Four Riders, two of them the only entry of their input, are ordinary strikes with mods, crits and CO. R3-QD-04. Gain: none for the 100 % parts (`W:Gaia's_Tragedy` "does not generate combo"), except Seismic Palm's pulse (1). |
| OQ-711 | Glaive cycle (flight, detonation, catch); does the charge pause the combo timer and the release refresh it; one hit and one … | data ChargeTime / FireRate; yes; yes; one each; gain first; T_slam 1.0 s | partly | right | Volatile explosion and detonation on one throw: `W:Volatile_Quick_Return` "After hitting and getting the regular explosion from this mod, the glaive can still be manually detonated ... during the same throw". Consecutive throws for Power Throw: `W:Power_Throw` "holding the melee button before the Glaive is caught". Timer refresh on a heavy: `W:Melee_Combo` §Tips. Flight, catch and slam times: silent. New doubt: the glaive will "ignore all obstacles and punch through anything in its path on return", so a lone target may be hit twice. Test T-11. |
| OQ-712 | Heavy crit doubling on heavy slams | doubled | partly | right | `W:Melee` §Interactions: riven crit chance and True Steel variants "apply their bonuses twice on Heavy Attacks"; §Heavy Slams: "calculated similarly to Heavy Attacks, except that the Heavy Attack Multiplier is always 3x". Heavy slams are not named in the crit sentence. Test T-12. |
| OQ-713 | Exact internal base attack speed (k/60 or its f32 neighbour) | k/60 in f64 | not relevant | keep | Below 1e-6 relative; no number changes. |
| OQ-714 | Meaning of stance `StatusMultiplier` | ignored | answered | **change** | **It is a status chance multiplier.** All six module values equal a note on the stance page, for example `W:Tranquil_Cleave`: "The third attack of Breathless Lunge has a 2x status chance multiplier" (module: 2). Six more stances and three class heavies have one that the module lacks. R3-QD-05. |
| OQ-715 | `Finisher` and `Disarmed` proc names | crowd control only (`03` table 4.2 adopted it) | not relevant | keep | Closed in the spec (`Finisher` and `Disarmed` are crowd control only). |
| OQ-716 | Shared-combo columns of the stance CO table apply to every stance of the class and to stanceless weapons | yes (`04` E-4.6 follows it since 2026-11-24) | partly | right | AC-192 replaces the table by values per hit. The module copies the class's shared combos into every stance (`FromWeapon`), and the sheet reads them once per class. The sheet did not read stanceless weapons, so for them the rule is inferred. |
| OQ-717 | Heavy-only bonuses and crit doubling on heavy projectiles (table 9-C), hitscan heavy gunblade shots and Exalted Blade heavy waves | 9-C projectiles: combo yes, heavy bonuses no; hitscan gunblade heavy shots and … | answered | right for hitscan and exalted, else AC-101 | Gunblades: `W:Redeemer`, `W:Sarpa` "Charged shots are affected by ... Heavy Attack mods". Exalted Blade waves: 38.6 "Fixed Heavy Attack mods not being triggered by Exalted Blade's energy blades". Projectiles: `W:Syam` "Only applies Killing Blow's bonus ... if the user is in a Wind Up animation while the attack lands. Other bonuses ... 2x value of True Steel type mods seem to be working normally". The rest is AC-101, IGT-55. |
| OQ-718 | Desert Wind light and wave damage scaled by combo? | no | partly | right | `W:Desert_Wind` (2022): "Melee and wave damage can be increased by the combo counter"; `W:Melee_Combo` §Mechanics: it "does not multiply the damage of your normal attacks". The first is true of heavy attacks as well, so the two need not conflict. PB23 r2717 to r2748: 30 light readings, all exactly 875 (100 %), with no combo factor. Test T-2 (last line). |
| OQ-719 | Zaw slam and heavy slam stats; zaw slide and wall attacks (class combo vs the module's `Multi.Slide` / `Multi.Wall`); zaw wind-up | synthesized (Leap × B, 3 × B, SC 0.10); class combos; table 9-A typical wind-up | answered | right | Answered by the parallel file: R3-KZ-16 and its §3.2. Slams 2x and 3x, class combos for slide and wall, class wind-up. Open there: slam type of polearm and hammer zaws. |
| OQ-720 | Incarnon melee form: bucket of +100 % Melee Damage, unit of "+40 Attack Speed", activation cost | A; +0.40 ΣAS; form active for the window | answered | right | `W:Melee_Combo` §Melee Incarnon Weapons: native weapons "+3 Range and +40% Attack Speed" for 90 s; Genesis weapons "+100% Melee Damage" for 180 s. The "%" is an edit of 2026-12-29 (section 1), so the source that decides the unit is AC-103, settled in round two; it also has the exceptions. |
| OQ-721 | Exalted Blade finisher multipliers (table 12×/16× vs ability page 400 %/3200 %) | table 9-E | partly | **change** | See R3-NT-08 and IGT-164: exalted melee weapons have a stealth multiplier of 4, which explains the 3200 % of the ability page (8 × 4). Exalted Blade itself was not read. Finisher mode only. |
| OQ-722 | Toggle T-30 "melee plan" (8.1) with its parameters (combo K, M_trig, heavy policy, `heavy_cancel` and t_dmg, T_slam, glaive throw … | adopted as overview T-30 (2026-11-24) | not relevant | keep | Closed (toggle T-30). |
| OQ-723 | Heavy multipliers of multi-strike classes (Dagger, Dual Daggers, Dual Swords, Tonfa, Warfan), Sparring, Heavy Scythe, gunblades … | class table + stance data (E-7.40); κ_w on both heavies | answered | **change for Sparring and Tak & Lug** | Readings for every class (PB23, table 3.1 below) confirm the class table: Dagger, Dual Daggers, Dual Swords, Tonfa 2 × 250 %, Warfan 2 × 250 % / 500 %, Heavy Scythe 3 × 200 % / 2 × 600 %, Machete 4 × 125 %, gunblades 400 %. **Sparring is wrong: 500 % with +200 % Impact, then 4 × 100 %.** With that, the factor κ_w is needed for no Sparring weapon. R3-QD-01, R3-QD-07. |
| OQ-724 | Do Blood Rush, Weeping Wounds and Gladiator read the combo before or after a heavy spends it? | before | **open** | keep | No page says whether Blood Rush, Weeping Wounds and Gladiator read the combo before or after it is spent. Test T-7. Effect with Blood Rush at 12x: a factor of 5.4 on crit chance. |
| OQ-725 | Does the light stance multiplier S_j multiply the Incarnon flat X? Is X multiplied by the slam's 2× and the heavy slam's 3×? | yes for S_j; no for slams | partly | changed by AC-94; right for slams | Light strikes: AC-94 (not multiplied). Heavy slams: `W:Melee` "Increased base damage from Incarnon Genesis is not multiplied by the Heavy Attack Multiplier", and for heavy slams that multiplier "is always 3x". Normal slams (2x): inferred. Test T-12. |
| OQ-726 | S_j and H_j are ST-1 base factors (E-7.20, E-7.20b) for every CO behaviour, not `G` members | adopted: overview 2.4, 3.1, 3.1a, 3.3 and `04` E-4.6 (2026-11-24); `08`'s S_j … | not relevant | keep | Closed. |
| OQ-727 | Cadence and combo rules of weapons and attacks without stance timing: `cycle_loop` (Diwata, pseudo-exalted weapons, Vinquibus … | 1 / AS and 1 / FireRate; no combo interaction; no damage until curated | partly | **change for Diwata** | Diwata has a combo: `W:Diwata` "one combo called Faerie's Waltz"; readings PB23 r2854 to r2859: 100, 100, 100, 200, 200, 300 %. R3-QD-06. Harrowing Spire Block: `W:Harrowing_Spire` "The Block combo shot is considered a melee attack", so scale the shot by its 300 % (inferred). Cadences: silent; for archmelee see R3-AN-03. Test T-10. |
| OQ-728 | Combo expiry while the count is below IC (regeneration running): no change, or snap to IC? Timer when D_cb is undefined | no change; no timer | **open** | keep | Nothing beyond the U35.5 note the spec already quotes. Effect: one or two tiers right after an expiry during regeneration. Test T-8. |
| OQ-729 | Relentless Combination on the expected path: Slash-proc expectation without target-state SC terms (Tau) and without enemy status … | as stated (E-7.13b) | not relevant | keep | An approximation of the expected-value path, not a game rule. |
| OQ-730 | Gunblade `[Ranged, Slam]` pairs: does the shot's AoE child hit the shot's target and apply its forced procs (Bleed + Stagger … | no; override `["", "Slam"]` | answered | right | The shot's area part does not show on the shot's target: Vastilok reads one number per shot and no slam number on all 18 `[Ranged, Slam]` inputs (173 at 100 %, 691 at 400 %); High Noon Forward 3 shows a blade strike besides (R3-QD-11). It hits "nearby enemies" (`W:Bullet_Dance`, `W:High_Noon`), for one unmodded pellet's damage, and takes only Seismic Wave. High Noon Block input 1 reads one 300 % strike with +25 %, so the override `["", "Slam"]` is right. |
| OQ-731 | Does a `Ranged` entry's stance physical bonus apply to the gunblade shot? | yes | answered | right | `W:Bullet_Dance`: "Every attack does 25% bonus physical damage"; Vastilok reads 173 against 139 without the bonus (PB23 r1858, r1860). Same as AC-154. One exception: R3-QD-11. |
| OQ-732 | Rounding of the live combo count after a spend and during regeneration | floor(η·c⁻); whole regeneration points; EV unrounded | **open** | keep | No source on rounding after a spend. At most one point. |
| OQ-733 | Stealth eligibility of heavy strikes, heavy shots and waves, slams, throws and explosions; does a slam count as true-melee … | light-type strikes and gunblade shots sourced; light waves and the others … | partly | right | Heavy shots: stated (`W:Redeemer`, `W:Sarpa`: "Stealth melee damage multiplier"). Waves and gunblade shots do not start the cooldown (`W:Stealth` §Stealth Damage Bonus). Slams, throws and explosions: the page says "standard melee attacks" and no more. Test T-13. Stealth switch only. |
| OQ-734 | `03` keeps the ragdoll state model (E-3.13) fed by this document's crowd-control proc events (`02` OQ-219, `03` OQ-326) | adopted: overview 7.1 and 7.2 make `03` §8.10 the owner | not relevant | keep | Closed (owner of the ragdoll state is `03`). |
| OQ-735 | Power Spike decay floor at IC; combo gain of Melee Duplicate copies | floor at IC; no gain | answered | right | Floor: `W:Melee_Combo` §Initial Combo "a minimum value of combo points when idle or after a combo reset", and Power Spike decays "every reset". Copies: `W:Extra_Hit` "Extra Hits do **not** provide extra Melee Combo" and lists Melee Duplicate as one. |
| OQ-736 | Exalted Blade: light wave percentages from the stance data vs "same base damage" (`W:Exalted_Blade` line 19); heavy waves' … | stance data; `heavy`, both hit; Normal Attack types, slam flags | partly | **change** | Light waves: `W:Exalted_Blade` "the same base damage as the attacks that release them", and PB23 reads each wave at the multiplier of its own strike. The module's 100 % for the wave of Neutral input 2 is wrong (R3-QD-08, R3-NT-14). Heavy waves: no combo multiplier (edit of 2026-02-22 "tested potential bugs with ... heavy attack interactions"). Two or four waves: still a conflict; the newer note (2026-10-19) counts "4 instances of Melee Afflictions for a total of 28 status proc". Hysteria's opening heavy: silent. |
| OQ-737 | Archmelee weapons (Archwing melee) and Ironbride are out of scope (overview 1.3) | adopted (overview 1.3); not scheduled | not relevant | **overtaken** | The owner put everything that changes weapon damage in scope. See R3-AN-01 to R3-AN-07 for archmelee weapons and Ironbride. |
| OQ-738 | `08` E-8.0's melee sub-instances are the pellets of gunblade shots and 9-C Count attacks only (MS ≡ 1 for melee strikes) | adopted (`08` E-8.0) | not relevant | keep | Closed (a rule about our instance records). |
| OQ-739 | Overview rows D-064 and D-065 `Compat` with the paths of section 12 (D-706 and D-707 are already `Compat` here), so that melee … | adopted (overview register: D-064 → E-7.39, heavy combo; D-065 → E-7.38, hit … | not relevant | drop | Concerned the inspiration as a test oracle; ruling R-E. |
| OQ-740 | Melee Animosity: is the ground-throw and Volatile-explosion benefit without consumption still current? (The per-input stacking is … | modelled (`anim_read`); per input | answered | right | `W:Melee_Animosity` §Bugs, revision of 2026-11-21: ground throws "**will** benefit from the bonus but will **not** consume stacks. Same applies to explosions that do not use the heavy attack input". |
| OQ-741 | Exalted Blade family wave CO: (a) do `04` rows 188-189 (`Light Waves` adding 2.0, `Heavy Waves` multiplying; tested on Exalted … | (a) all three (adopted by `04`: the rows list them, OQ-444; Decision … | partly | (a) and (c) right; adding is in doubt | (a) AC-196: WF r426 to r431 list all three blades. (b) R3-NT-04: the ratio must not be applied to the strikes at all. Whether light waves add 200 % or multiply is open again: R3-NT-07, IGT-163. |

Verification of table 4.1 (2026-12-29), every quote found in its page by script and read in context, every named revision opened:

- *Confirmed:* OQ-702, 703, 705, 706, 707, 708, 711, 712, 714, 716, 717, 718 (30 readings of 875 recounted), 721, 723, 724, 725, 727, 728, 731, 732, 733, 735, 736, 737, 740, 741.
- *Corrected in place:* OQ-701 (durations), 704 (inference marked), 710 (follows R3-QD-04), 720 (source of the unit), 730 (wording).
- *Not relevant, confirmed:* OQ-709, 713, 715, 722, 726, 729, 734, 738, 739: the spec rows read; each is closed there or a rule of our model.
- "Open" and "silent" rest on the cached pages and a word search over them; the forum and Reddit were not read. OQ-719, 721, 737 and 741 refer to parallel files, all cross-checked; their verdicts were not repeated.

### 4.2 Document 08 (evaluation and outputs)

11 questions: 1 answered, 1 partly, 1 open, 8 not relevant.

| Id | Question (cut) | Current decision (cut) | Outcome | Decision | Answer and source |
|---|---|---|---|---|---|
| OQ-801 | (Closed 2026-11-24: overview 4.2 adopted the proposal.) Live count of s = certain forced procs + a random part, per-event … | adopted: A-3, E-8.2, E-8.3 (the combination with the count is this document's … | not relevant | keep | Closed (modelling). |
| OQ-802 | (Closed 2026-11-24: overview T-22 and CD-12 adopted it.) Default T-22 on for families in the game profile | adopted: on in the game profile, off in the compat profile (4.1, section 9) | not relevant | keep | Closed (toggle T-22). |
| OQ-803 | Is a child instance (explosion) that lands at the same time as its parent's pellets part of the same shot (it does not see the … | same shot, after the pellets (4.2) | **open** | keep | No page says whether an explosion sees the statuses of the direct hit that caused it. Nearest facts: `W:Damage/Viral_Damage` "Multishot hits of the same shot do **not** benefit from each other's Viral procs"; Sangodae's extra hit does see them (AC-47). Test T-14. Up to a factor 2 on the first explosion on a fresh target, nothing once Viral is up. |
| OQ-804 | (Closed 2026-11-24: overview 4.1 adopted the per-view rule of `03` OQ-321.) Overguard-dependent caps in the views | adopted: `og_present` true in the `overguard` view, false in the `health` … | not relevant | keep | Closed; the game rule is sourced, the view split is ours. |
| OQ-805 | Mixed Heat durations in one pool (Nightwatch Napalm 3 s procs with 6 s procs): does each proc keep its own duration inside the … | EV: one D = maximum (5.4) | answered | right | `W:Damage/Heat_Damage` §mechanics: "the status duration is reset to the longest status duration out of any of the existing Heat stacks affecting the target ... all future Heat stacks will also use the increased status duration". So one duration, the maximum. In an Ogris build the 3 s procs of Napalm last 6 s once one 6 s proc is active. |
| OQ-806 | (Closed 2026-11-24: overview 2.4 and 4.2 adopted the arrival rule.) Steady μ as the long-run mean each consumer sees at its … | adopted: A-10, E-8.13 (periodic schedule from an infinite past; `dps_sustained` … | not relevant | keep | Closed (modelling). |
| OQ-807 | (Closed 2026-11-24: overview CD-14 adopted the grid; `03` §7, `06` E-6.11 and `07` state their time tests on it.) One time model … | E-8.0a | not relevant | keep | Closed (time grid). |
| OQ-808 | (Closed 2026-11-24: overview T-41 adopted a per-attack hit fraction.) Accuracy and spread for shotguns and AoE children | T-41, default 1 (all hit); application 4.1, E-8.2, E-8.17 and `06` E-6.24 | not relevant | keep | Closed (user input T-41). |
| OQ-809 | The former D-806 (Toxin-only `armorFull` map of the Armor-row TTK) is the second half of overview D-052 (Toggle —). Request to … | D-806 retired; D-052 covers it with Toggle —, so shielded Toxin scenarios are … | not relevant | drop | Concerned the inspiration; ruling R-E deletes the rows. |
| OQ-810 | (Closed 2026-11-24: `04` E-4.2 now follows `02`.) Encumber attribution: the event's single Encumber proc lands on instance i with … | `02`'s rule; E-8.2's forward pass carries it (5.6) | not relevant | keep | Closed; `02` owns the rule. |
| OQ-811 | Melee Duplicate. (Closed 2026-11-24: `04` E-4.15 (bug path) and OQ-419 state the CO-count and debuff reading and that the … | as `04` E-4.15 (TV-08-28) | partly | right | Closed as a decision. What is stated: the bug exists (`W:Melee_Duplicate` §Bugs "this arcane will duplicate the extra damage instance"), and "Forced status procs will apply to the duplicated hit". What value the copied extra hit has stays with 04 OQ-419. |

Verification of table 4.2 (2026-12-29): *confirmed:* OQ-803 (open; the Viral sentence read), 805 (page: "all future Heat stacks will also use the increased status duration"; `W:Nightwatch_Napalm`: its status "uniquely lasts for only 3 seconds"), 811; and as not relevant 801, 802, 804, 806 to 810 (spec rows read, all marked closed there).

### 4.3 Document 09 (build rules)

26 questions: 13 answered, 7 partly, 3 open, 3 not relevant.

| Id | Question (cut) | Current decision (cut) | Outcome | Decision | Answer and source |
|---|---|---|---|---|---|
| OQ-901 | Non-matching drain: round half up (Mod page) or round up (Polarity page)? | `floor(1.25d + 0.5)` | answered | right | `W:Mod` gives a table: "rounded mathematically: drain of 0-1 will increase by 0, drain of 2-5 by 1, drain of 6-9 by 2, drain of 10-13 by 3, drain 14-16 by 4". `W:Polarity` said "rounded to the closest integer" until 2026-09-30; "rounded up" came in with a merge (revision 2814602) and has no test behind it. A specific table beats that sentence. Point Strike 9 costs 11. |
| OQ-902 | Aura/stance mismatch bonus: 80 % floor or 75 % rounded? | `floor(0.8b)` | answered | **change** | `floor(0.75·b + 0.5)`. `W:Mod`: "reduces it by 25%, rounded mathematically". The edit (revision 2223559, 2021-08-17) argues from numbers: with 20 % "we would get 6 capacity with a 7 capacity aura if rounded mathematically or 4 capacity with a 6 capacity aura if rounded down". That implies 5 and 5 in the game, which only 25 % gives; it does not say where they were read. **Against it (added by verifier): two pages still say 20 %**, `W:Aura` (2015-11-20) and `W:Polarity` ("non-matching polarities reduce it by 20%", in the page since 2014-06-09 and carried along by the rewrite of 2026-09-30). Both sentences are older than the edit on `W:Mod`. R3-QD-12. |
| OQ-903 | Drain of a non-Umbra mod in an Umbra slot; Umbra mod in an ANY slot | mismatch; mismatch | answered | **change for Umbra mods in an ANY slot** | `W:Polarity` §Notes: the universal polarity "does **not** decrease or increase the cost of mods with Umbra polarity" (2026-12-20). So Sacrificial Steel costs 16 there, not 20. A normal mod in an Umbra slot is a mismatch by the general sentence "a slot with a different polarity". R3-QD-12. |
| OQ-904 | One riven per weapon: no wiki statement | enforced | partly | keep | No page says "one riven per weapon". `W:Mod` says "variants of the same mod cannot be equipped together". Arsenal check T-15. |
| OQ-905 | Riven drain: base value range and growth per rank | user input d_u at rank r_u, `ξ(r) = d_u − r_u + r`; default `ξ(8) = 18` … | **open** | keep | No page or export gives riven drain; `W:Riven_Mods` §States only says that "mod space" is revealed on unveiling, so it differs per riven. Forma count only, no damage. |
| OQ-906 | Arcane slots of Dex Pixia (a Secondary record that acts as Razorwing's archgun) and of the Necramech exalted weapons Arquebex and … | Dex Pixia secondary; Arquebex and Ironbride none | answered | right | Dex Pixia: `W:Razorwing` "can be equipped with secondary mods and Arcane Enhancements" and "counted as a secondary". Arquebex: `W:Arquebex` "lacks Arcane Enhancement slots". Ironbride: `W:Arcane_Enhancement` "Archmelees, and Necramechs do not have associated Arcanes and slots". |
| OQ-907 | Can Duplex weapons (Tigris, Zylok) equip Cannonade? Are per-attack trigger fields complete for alt-fires? | no; inherit the weapon trigger | answered | right | `W:Fire_Rate` §Locking Fire Rate: "**all** of the listed trigger types must be Semi". Duplex is its own trigger type (`W:Trigger_Type`; `W:Zylok`: "Fixed Trigger Type in Arsenal being incorrectly listed as "Semi" instead of "Duplex""). No page tries it on a Tigris. Completeness of the alternate-fire fields is a data check. |
| OQ-908 | Minimum capacity formula and Legendary-Rank capacity (three pages disagree) | ignored; `capacity_override` | answered | right for rank 30; formula known | `W:Mod`: "15, plus 1 per 2 Mastery Ranks. ... After Mastery Rank 30, minimum mod capacity increases by 1 per Legendary Rank"; the patch note of 38.5 gives 17 at rank 4. `W:Mastery_Rank`: only "on equipment whose rank can be increased above 30", doubled by a Catalyst. The new page `W:Mod_Capacity` (2026-12-22) says otherwise and contradicts the patch note. No effect at rank 30. |
| OQ-909 | Valence hidden precision; does a new 58-59.9 % roll still snap to 60 % at drop time; does the U36 snap (named for Kuva and Tenet) … | display tenths are exact; snap at all times; Coda as Kuva and Tenet … | answered | right | Snap: 36.0 "Kuva and Tenet weapons with 58% Elemental Bonus or above will now automatically round that value up to 60%"; `W:Valence_Fusion` now names Coda weapons in the same rule and lists 58.0 % as "0 (automatically rounded up to 60.0%)". Hidden digits: "reports of 52.7% Valence Weapons fusing to both 57.9% and 60.0%", so they exist. Effect at most 1.3 % of the base damage. |
| OQ-910 | Physical riven trait threshold: share of which attack, and the exceptions | share of the default attack, warning only | answered | right | `W:Riven_Mods` footnote 2: "Weapons with less than 25% of a physical damage type **usually** cannot roll that respective trait ... Occasional exceptions exist". A warning is the right form. |
| OQ-911 | Can Swap Polarity move exilus, aura or stance polarities; can a Forma re-apply the same polarity (overlevel Forma count)? … | warframe exilus swaps; aura, weapon exilus and stance do not; not needed | answered | **change** | Aura slot: swappable since 38.5 ("Enabled the ability to move the Polarity of the Aura Slot"). Exilus slots: 38.5.5 "Fixed not being able to swap the polarity on the Exilus Slot"; `W:Polarity` names the Weapon Adapter in the same rule. Stance slot: **not** swappable, 38.5.3 "Fixed being able to swap the Stance Polarity with other Slots". R3-QD-12. |
| OQ-912 | Do Kuva, Tenet and Coda variants share the base weapon's riven (as `Family` says)? | yes | answered | right | `W:Riven_Mods` §Notes: "variants of a particular weapon, including ... Kuva, Tenet, Coda, and Syndicate variants". |
| OQ-913 | Are multi-tag `CompatibilityTags` "any of"? | yes (data evidence) | answered | right | 32.3.3 "Fixed being unable to equip Sniper Ammo Mutation on Snipers". Snipers carry only one of the two tags, so any one is enough. |
| OQ-914 | Can Longbow Sharpshot, Shotgun Vendetta and Akimbo Slip Shot be equipped on other weapons of their slot? | yes, no effect | answered | **change** | They are gated by weapon type. `W:Longbow_Sharpshot`: "Cannot be equipped on crossbows" ("Programmed to only be equipped on long bows", revision 2582666). `W:Arcane_Enhancement`: "Bow-only Primary Arcanes". 40.0.3 had to allow Shotgun Vendetta on Corvas and Mandonel and Akimbo Slip Shot on Dual Decurion. R3-QD-13. |
| OQ-915 | Toggles for capacity mode (`ignore`, `current`, `any_forma` default, `budget(N)`, allowed Forma types, `frame_complete` for … | adopted as overview T-35, T-36 and T-37 (2026-11-24) (T-37 narrowed to T-13 by … | not relevant | keep | Closed (toggles T-35 to T-37). |
| OQ-916 | Compatibility nodes of exalted primaries without a wiki statement (Lizzie) | Primary, Rifle, Assault Rifle | partly | right | `W:Lizzie`: "uses Rifle Mods". Assault-rifle-only mods: silent. Arsenal check T-15. |
| OQ-917 | Does a missing `CompatibilityTags` field mean "no tags" (72 guns)? | yes | **open** | keep | Silent. It matters only for mods that need `PROJECTILE`: among the 76 guns without tags, 16 have a projectile attack (Arca Plasmor, Strun, Lex, Vondar, Higasa and others) and would be refused Terminal Velocity, Lucky Shot or Heavy Warhead. T-15. |
| OQ-918 | Riven value display: round or truncate (tolerance size); is W computed in f32 before the product (`04` OQ-424)? | one display unit tolerance; per E-4.18 | partly | right | Single precision before the product is stated ("The game uses single-precision intermediate calculations"). Percentages are rounded; Initial Combo is cut off (edit of 2026-12-14: "including Initial Combo floor rounding"). A tolerance of one display unit covers both. |
| OQ-919 | Exalted weapons: is the X-EXALT list complete? Galvanized Crosshairs (the Galvanized counterpart of Hydraulic Crosshairs, not … | Galvanized Crosshairs keeps `POWER_WEAPON`; requirements as in X-EXALT | partly | right | `W:Exalted_Weapon` (38.5) names "Argon Scope (Galvanized Scope)" but only "Hydraulic Crosshairs", and `W:Regulators` confirms the aim rule. Galvanized Crosshairs on Balefire Charger, Noctua, Corecracker: silent. The module's `POWER_WEAPON` tag is still on 14 of the 18 mods that 38.5 released (corrected; not on Embedded Catalyzer, Pressurized Magazine, Targeting Subsystem and Dispatch Overdrive), so it proves nothing. Crit chance up to a max-stack mod on three weapons. T-15. |
| OQ-920 | Does Synth Charge legality on a secondary kitgun follow the assembled magazine (loader), or is it decided per chamber? | assembled `Mag0` (E-9.7) | partly | right | `W:Synth_Charge`: "based on the **base** Magazine Capacity of a gun". Kitguns are not named. T-15. |
| OQ-921 | Can riven Initial Combo roll negative (range table L312) or not (footnote L1108)? | negative is `illegal_unverified` | answered | **change** | Cannot be negative: `W:Melee_Combo` "Riven Mods can include positive initial combo, but not negative initial combo"; `W:Riven_Mods` now marks it "Positive values only" in both tables. Severity `illegal`. |
| OQ-922 | Haalvu's exilus polarity is `Universal` in `M:Weapons`: unpolarized (as Dual Heat Swords' stance slot) or Any? | unpolarized | partly | right | `W:Haalvu` lists "Innate two Madurai polarities" and no third. In the module "Universal" also marks Dual Heat Swords' stance slot, which has none. Forma count only. |
| OQ-923 | Is Cannonade legality of a Genesis weapon judged with or without its Incarnon form when the Genesis is not installed (Torid … | without (legal until the Genesis is installed) | partly | right | `W:Semi-Rifle_Cannonade`: "Weapons with an Incarnon mode must have Semi-Auto trigger type for both firing modes". A weapon without the adapter has no such mode. T-15. |
| OQ-924 | Riven drain default when a link carries none | `ξ(8) = 18` (conservative); see OQ-905 | **open** | keep | See OQ-905. |
| OQ-925 | Proposals to other documents: `04` §1.5 to reference X-RANK (E-9.13) instead of keeping its own arcane rank table (adopted by … | as stated in this document | not relevant | keep | Closed (requests to other documents). |
| OQ-926 | (Closed 2026-11-24: adopted as overview T-37, which covers T-13 only.) Proposal to the manager: T-37 (caster of T-13 … T-16) … | adopted: T-37 covers T-13 (default `ally`); T-14 … T-16 always self-cast | not relevant | keep | Closed (T-37 covers Roar only). |

Verification of table 4.3 (2026-12-29):

- *Confirmed:* OQ-901 (page table equals `floor(1.25d + 0.5)` for drains 0 to 17), 903, 904, 905, 906, 907, 908, 909, 910, 911, 912, 913, 914 (module types: Longbow Sharpshot `Bow`, Shotgun Vendetta `Shotgun`, Akimbo Slip Shot only `Secondary`, so its gate must be written by hand), 916, 917 (76 and 16 recounted), 918, 920, 921, 922, 923, 924.
- *Corrected in place:* OQ-902 (two opposing pages were not named; the change stays, confidence medium), 919 (14 of 18 mods).
- *Not relevant, confirmed:* OQ-915, 925, 926.

### 4.4 Document 10 (behaviour profiles)

19 questions: 7 answered, 7 partly, 4 open, 1 not relevant.

| Id | Point (cut) | Outcome | Decision | Answer and source |
|---|---|---|---|---|
| OQ-1001 | CO of the flagged attacks: mode of the two Ballisticas, the Gorgon and Vectis forms, Vondar, Scyotid's listed hit, Hate's blade; ratio of the Opticor … | partly | keep | Ballistica pair, Incarnon form: multiplying (page row for the Prime, WF r242, r245). Vondar, both fires: adding 1.0 (WF r215, r216, second-hand). Gorgon and Vectis forms: adding (WF r73, r92, second-hand). Zylok: R3-NT-05. **Open:** Scyotid (page "Does not apply", WF r300 "Adds"), Hate's blade (WF r382 "Unknown"). Tests as listed. |
| OQ-1002 | (settled by R-F: the page's current rows decide, bugged or untested) whether Stahlta's automatic fire takes Primary Compression: the sheet keeper's … | answered | right | Settled in document 10 (R-F). A check only (CS-T09). |
| OQ-1003 | (settled by R-F: none, the page excludes beams) | answered | right | Settled in document 10: the page excludes beams. |
| OQ-1004 | BP-07 (a verdict without a number); BP-11 for Vinquibus; the inferred half of BP-12; Azothane's value (BP-13) | partly | keep | Vinquibus: see OQ-727, take `scaled`. BP-07: AC-94. Azothane: 85 or 170, two sentences of one page; IGT-52. |
| OQ-1005 | BP-15 Noctua, Boar's beams and bounces, BP-17 for Phantasma Prime, BP-22 curve, Vondar's gauge | partly | right for Noctua | Noctua: `W:Noctua` fragments seek enemies "at a 60 degree angle **behind the struck enemy**" and its "greatest damage potential is in hitting enemies behind the first target", so 0 on a lone target. Boar, Phantasma Prime, the BP-22 curve, Vondar's gauge: silent. |
| OQ-1006 | whether Dauntless' flat counts per pellet and inside the CO base; BP-25 for rivens and ineligible first types | **open** | keep | `W:Secondary_Dauntless` has an empty Notes section. IGT-47, IGT-08. |
| OQ-1007 | BP-26 | **open** | keep | `W:Damage/Tau_Damage`: "It increases Status Chance received from all **other** status sources"; the tooltip: "Status Chance of all subsequent attacks". IGT-06. |
| OQ-1008 | T-44 entries | partly | keep | Handled in `round3-open-questions-00-03.md` as far as the wiki answers it; the tests stay. |
| OQ-1009 | BI-02 beyond one melee copy and on slams, BI-04 masks, BI-05 stage, whether Sangodae shares BI-03 | partly | right | More than one copy: `W:Blood_Gambit` gives the series "100, 60, 36 and 22" over two enemies, so each further hit takes the follow-through once more; three hits on one enemy give 100, 60, 36 (inferred). Slams: `W:Melee` excludes them from follow-through. Takedown: "ignores armor, but is still affected by units with innate Damage Reduction"; before or after the first target's armor: IGT-26. Sangodae: IGT-27. |
| OQ-1010 | when a buff that the Snapshotting page does not list reads Strength | answered | **change** | `W:Snapshotting` §Definition: abilities use "the Ability Strength ... of the Warframe that cast them, **polled at the moment of casting**. Most properties of the ability are defined by those stored values". So an unlisted buff is `snapshot`, not `unknown`, but for weapon buffs only as an assumption (verifier: the page also says "weapon buffs like Wrathful Advance or Shock Trooper are dynamically updated"). R3-QD-14. |
| OQ-1011 | which enemies show a Mercy prompt | answered | fill the flag | `W:Parazon` §Mercy "These heavy units are:" lists them by faction, new factions included. Table 3.4. |
| OQ-1012 | the cost estimate of 7.5 | not relevant | keep | An engineering estimate (benchmark in T17). |
| OQ-1013 | whether Ceramic Dagger's +80 reaches the dagger's explosion (settled: the progenitor bonus applies to Tenet Detron's donor pellets, WF r320) | answered | **yes, it does** | `W:Ceramic_Dagger_Incarnon_Genesis`: "Direct hits of spectral daggers **and explosions** do not benefit from ... The +100 and +120 ... do not apply either, however the +80 damage from Breacher's Opportunity does". |
| OQ-1014 | the kitgun rows of the Primary Compression table | answered | right | Answered by R3-KZ-14: Sporelacer and charged Tombfinger 100 %, multiplicative; Gaze none. |
| OQ-1015 | (settled by R-F: `W:Dread` states the rule; ×2 from the third hit) | answered | right | Settled in document 10. IGT-64 is a check. |
| OQ-1016 | whether the body part and the faction bonus multiply the CO part of an `adding` attack (00 OQ-001); Innodem's page says no for body part and stance. … | partly | right | See OQ-001 in `round3-open-questions-00-03.md`: crit multiplies the CO part; body part and faction stay with IGT-01. |
| OQ-1017 | Lato and Lato Prime: flat per shot or per pellet; Lato and Boltor: perk status divided by the pellets | **open** | keep | `W:Lato_Incarnon_Genesis`: "Increase Base Damage by +X", "Increase Base Status Chance by +Y%", nothing per pellet. R2-T3, R2-T4. |
| OQ-1018 | which flat Latron Prime's extra projectiles carry; whether Dual Ichor's 440 is before or after the form's +100 % | partly | keep | Latron Prime: `W:Latron_Incarnon_Genesis` "Extra projectiles generated by multishot will **always use the stats of the Latron**", which suggests the Latron's flat too (inferred; the spec keeps the Prime's +6). R2-T1. Dual Ichor: "350 ... (increased to 440 by EVO2)", silent on the form. R2-T6. |
| OQ-1019 | Thalys: which bonuses scale the shards and the Chain Shatter detonation (AC-194); five times the listed damage on the gauge-fed alternate fires of … | **open** | keep | Nothing new on the wiki. SH-T2, SH-T3. |

Verification of table 4.4 (2026-12-29):

- *Confirmed:* OQ-1001 (the cited rows of the WFCD list read), 1002, 1003, 1005, 1006, 1007, 1009, 1011, 1013, 1015, 1016, 1017, 1018, 1019; 1012 as not relevant; 1004, 1008 and 1014 as pointers to other files.
- *Corrected in place:* OQ-1010.

## 5. Decisions marked UNVERIFIED without a question id

The four documents have 142 lines with UNVERIFIED. 119 carry a question id on the line or within two lines and are covered by section 4. The other 23:

| Place | Decision | Outcome |
|---|---|---|
| 07 L211 | High Noon Block 1: `["", "Slam"]` | right, reading PB23 r1869 (OQ-730) |
| 07 L361 | fallback loop times without data | open (OQ-701). `W:Harrowing_Spire` is marked "Incomplete animation stance length" |
| 07 L440 | Tennokai speeds up a glaive's charge | right: `W:Melee` §Tennokai "applies to Glaive (Weapon Type) throws"; size unknown (OQ-708) |
| 07 L494 | light waves gain combo by the stance rule | open for the amount; that they gain is stated (`W:Exalted_Blade`) |
| 07 L495 | a thrown hit gives 1 point | open for the amount; only direct hits count (`W:Volatile_Rebound`) |
| 07 L510 | Tandem Bond's points leave the timer unchanged | **wrong**: R3-QD-13 |
| 07 L644 | heavy attack efficiency adds up | right: `W:Lycath's_Hunt`: a riven's reduction "will subtract from the full 100% efficiency" |
| 07 L663 | each throw hit is a Tennokai event | right in general: "melee hits have a 15% chance"; 45.0 "Fixed Discipline's Merit triggering infinite Tennokai activations when dual wielding a Glaive" shows that it interacts |
| 07 L1011 | strict alternation of heavies | right (OQ-702) |
| 07 L1254 | gunblade shots scale with the stance percent | right, readings: 125 % = 216, 200 % = 345, 300 % = 518 against 173 (PB23 r1888 to r1915) |
| 07 L1595, L1599 | comparison with the inspiration | not relevant (ruling R-E) |
| 08 L830 | thinning for the sustained rate | not relevant (our metric) |
| 08 L1520 | size of a model gap | not relevant (to be measured by our own test) |
| 09 L141 | definition of `illegal_unverified` | not a decision |
| 09 L663 | Arcane Crepuscular in half steps | open; only below rank 5 |
| 09 L724 | mismatched aura and stance | **wrong**: OQ-902 |
| 09 L1132 | riven drain | open: OQ-905 |
| 09 L1549 | a gun riven may have negative Damage | right: the four gun range tables of `W:Riven_Mods` give negative ranges; the footnote "Positive values only" also stands on the melee value itself |
| 10 L116 | melee mods on scaled mini-slams | partly: `W:Gram_Prime` "have their damage multiplied by Melee Combo and have the ability to crit"; mods not named. IGT-49. The page has two cases (added by verifier): slams "with the full slam visual have the ability to crit, but do not have their damage multiplied by Melee Combo" |
| 10 L691, L692, L694 | Blood Gambit copies, magazine elements, Takedown | OQ-1009 |

Verification (2026-12-29): confirmed. The counts were rebuilt by script (142 lines, 23 without an id within two lines, the same 23), the lines read, the quotes checked. Row 07 L510 names the source of the old Decision, `W:Weeping_Wounds` §Bugs; see R3-QD-13.

## 6. Findings

### R3-QD-01 (critical) Sparring heavies: 500 % with +200 % Impact, then 4 × 100 %

- **Spec:** 07 §9.1 table 9-A, E-7.40, E-7.41 (κ_w), EC-07-32, TV-07-10; OQ-723.
- **Evidence.** (1) *Tested:* PB23 r1143, Hirudo: first heavy 5.0 × base with "Impact +200%"; second heavy "four hits", 1.0 each. (2) *Arithmetic:* 5 × (1 + 2·s) gives the arsenal number of all seven Sparring weapons (table 3.1). The "12x" is that number for weapons with 70 % Impact. (3) *The wiki said so until October:* from 2019-12-20 the row read "5x (+200% Impact)" and "5x (1x × 5 hits)", with the comment "Corrected Sparring's Heavy Attack Multiplier (from 12x to 5x (+200% Impact Damage))" (revision 2042064). On 2026-10-02 an edit "improved readability" wrote 12x and "15x (3 × 300% + 2 × 300% Bleed)" (revision 2815286) and names no test. That breakdown is exactly Hysteria's second heavy in the stance module. (4) The stance module has 500 % and 4 × 100 %.
- **Effect.** Without elements the first heavy is the same. With E it is 5 × (1 + E + 2s) instead of 5 × (1 + 2s)(1 + E). Kogake at E = 1.8: 21.0 instead of 33.6 (spec 60 % too high); at E = 3.3: 28.5 instead of 51.6 (81 %). Slash procs use the total before types: 5 instead of 12. Second heavy: 4.0 instead of 15.0.
- **Correction.** Sparring heavy 1 = one strike of 500 % with `ImpactMultiplier` 3 (S^phys = +2.0, multiplied with Impact mods as every stance bonus); the 400 % slam part stays off the target. Heavy 2 = 4 strikes of 100 %, no Bleed. σ = 1. Drop κ_w for these weapons. The module needs an override, because it lacks the Impact factor.
- **Why the sheet beats the wiki here:** a reading with a date against an edit without a test (R-G).
- **Confidence:** high for heavy 1; medium-high for heavy 2 (one weapon, 2023). Test T-1.
- Verification: confirmed (2026-12-29): readings, module and both wiki edits opened; the share formula and all factors recomputed; the edit of 2026-10-02 names no test, and two later rewrites (2026-10-06, 2026-12-07) only repeat its number. Added: the reading of 2,590 fits "5x with +200 % Impact" (2,589.8) and not a flat 6.5x (2,574.6), see 3.1. The rule of decisions.md §2.2 is applied correctly: a dated reading against an untested, newer edit. "4 × 1.0" also stands in the module since before the sheet.

### R3-QD-02 (major) Desert Wind's first heavy also has +200 % Impact

- **Spec:** 07 E-7.40 rule 1, §9.8.
- **Evidence.** `W:Serene_Storm_(Stance)`: "The heavy attack has a 200% Impact bonus. Bonuses such as this multiply with physical mods, but add with elemental ones." The module's `HeavyAttack` is 3,750 = 15 × 250 = 5 × 3 × 250. The heavy is called "Rise From Ashes" and uses the animation of the Sparring heavy, whose first attack has the same bonus. `W:Hysteria_(Stance)` says it for Valkyr's too, but since Update 39 her talons have no Impact.
- **Effect:** 3,750 instead of 1,250 at Strength 100 %; with E = 1.8 factor 1.71.
- **Correction:** S^phys Impact +2.0 on heavy 1. Whether heavy 2 (4 × 300 % + 300 %) has it is not clear; leave it without, flagged.
- **Confidence:** medium-high for heavy 1. Test T-2.
- Verification: confirmed (2026-12-29): note read (added 2022-05-14 by a sheet author, "added note for heavy attack"); numbers recomputed. The sheet did not read Desert Wind's heavies, so this is *stated*, not tested. The note says "the heavy attack" without a number, and heavy 2 (5 × 300 % = 15 × B) explains the arsenal's 3,750 as well as 5 × 3 does; the animation shared with Sparring is what points to heavy 1.

### R3-QD-03 (major) The combo count is capped at the last tier

- **Spec:** 07 §6.2 ("The count itself is not capped"), E-7.13, E-7.15 (no cap on IC), E-7.31; OQ-705.
- **Evidence:** the patch notes and pages quoted at OQ-705. `W:Melee_Crescendo` fits: "it takes 37 kills for a permanent 12x combo (220 / 6 = 36.67)".
- **Effect:** none while the combo stays below 220. After a longer combo, efficiency 0.9 and heavies back to back: 12, 10, 9, 9, 8, 7 (sum 55) instead of six times 12 (72, for an uncapped count of 373 or more). At 0.5: 25 instead of 33 (uncapped count 373 to 399).
- **Correction:** c ← min(c, c_max), c_max = k_tier·(M_cap − 1): 220, Venka Prime 240, Dex Nikana 110. IC uses the same cap. The single gain that crosses the cap may overshoot by a point or two (221 was seen); ignore it.
- **Confidence:** high. Test T-3.
- Verification: confirmed (2026-12-29): four sources read in context, sums recomputed. A fifth source (added by verifier): `W:Venka_Prime`, patch history: "Fixed weapons with a higher max Melee Combo Multiplier (such as Venka Prime) being unable to increase their Combo Counter beyond 12x". No page speaks against a cap. Dex Nikana's 110 and the cap on IC are *inferred* from the rule "last tier".

### R3-QD-04 (major) `Slam` entries that are the main hit do reach the struck target

- **Spec:** 07 §7.1 ("An input made only of `Slam` entries ... deals no modelled damage"), EC-07-36, TV-07-19; OQ-710.
- **Evidence.** *Tested* (PB23): Primal Fury Forward 4 (400 %, `Slam` only) reads 2,588 = 4.0 × base and takes full CO; Block 3 (300 %, `Slam` only) 1,941 = 3.0; Block 1 and 4 show their 300 and 200 %; Four Riders Forward Block 3 shows its 400 %. The 61 inputs whose `Slam` part is 100 % beside another hit never show it, and neither does the 400 % part of the Sparring heavy. The module's comment ("the radial slam is not applied on direct hit") describes only that second case.
- **More evidence (added by verifier).**
  - *The stanceless loops were read after all, under the name of a stance.* `W:Shattering_Storm`: "A modified version of Falling Rock is the standard combo for Hammer melee weapons without a Stance mod on"; the sheet reads Falling Rock as 4.0, **2 × 3.0**, 4.0 with Impact +50 % (r2394). `W:Cleaving_Whirlwind`: "Crowd Fall is the standard combo for most Heavy Blade melee weapons without a Stance mod on"; it reads 3.0, 4.0, 5.0 (r2210). In the two stances the module gives these numbers as direct strikes with a separate 100 % slam; only the stanceless tables call them `Slam`.
  - *History of the module:* until July 2024 Primal Fury had "Direct 400, Slam 100", "Direct 300, Slam 100" and so on. An edit after Update 35.5 merged the pairs into one `Slam` entry (revision 2633982).
  - *Update 35.5 does not change this.* Its note says of the slam rework: "They do not affect Slam Attacks that are part of Stance Combos". The next sentence, "Slam attacks during combos deal flat damage amounts and do not scale with Mods", which the spec quotes, describes the radial part.
  - *Damage type:* `W:Primal_Fury_(Stance)` (2020): "The slams of Rolling Boulder Rush all do Blast damage". The readings contradict that for the main hit: 1,941 = 3 × 647, and 647 contains the +25 % that Slash had on the Infested target; pure Blast would be 1,800. So the strikes have the weapon's own types, and the note fits the radial part.
- **Effect.** Stanceless Hammer loop (corrected by the verifier): 4 + (3 + 3) + 4 = **14** instead of 3 (×4.7), the third input with Impact +50 %; combo gain 14 instead of 3. The first version counted the second 300 % as a radial part (11, ×3.7). Stanceless Heavy Blade: 12 instead of 7 (×1.7). Primal Fury Forward: 10 instead of 6; Block: 16 (with Block 2 as read, 200 % once) instead of 8. Four Riders Forward Block: 15 instead of 11.
- **Correction.** Pipeline overrides: Primal Fury Forward 4, Block 1, 3, 4 and Four Riders Forward Block 3 are direct strikes. General rule: an input whose entries are **all** `Slam` is a direct strike with its percentage, mods, crits and CO. For stanceless hammers and heavy blades it now rests on Falling Rock and Crowd Fall; the second 300 % of hammer input 2 is a direct strike too (override). Exception: Azothane Block 1, whose page describes the shockwave (AC-100).
- **Confidence:** high for the overrides; high for the heavy blade; medium-high for the hammer (raised by the verifier; "modified version" leaves a doubt). Test T-4.
- Verification: confirmed and extended (2026-12-29): all 69 inputs with a `Slam` entry listed by script (61 with 100 %, never seen; the Sparring 400 %, not seen; Primal Fury Block 2, one of two seen; High Noon Block 1, wrong order; the other five seen). Loop sums recomputed; the hammer corrected.

### R3-QD-05 (major) Stance attacks have status chance multipliers

- **Spec:** 07 §4.1 ("stored and not applied"), EC-07-46; 02 EC-02-53; OQ-714. The test list calls it "without a usable test".
- **Evidence:** table 3.2. The module's six values equal the page notes one for one, which gives the field its meaning; the pages have more rows than the module.
- **Effect** on rolled procs per loop: Spinning Needle Neutral +50 %, Iron Phoenix and Sundering Weave Neutral +33 %, Breathless Lunge +29 %, Gale Triton +21 %, Shadow Wing +20 %, Mountain's Rage +60 %. Claw heavies +50 %, second Two-Handed Nikana heavy +75 %.
- **Correction:** field `status_mult` per strike, a factor on the final status chance (multiplicative to mods, Weeping Wounds included). Import from the module, add the rows of table 3.2 by hand.
- **Confidence:** high for meaning and stance rows; medium-high for the three heavies. Test T-5.
- Verification: confirmed (2026-12-29): table 3.2 rebuilt; all seven percentages recomputed as the mean factor over the direct strikes of the loop. Not in the list above: Swift Retribution +10 %, Zatōs Creed +14 %, Flash Flood +13 %, Thunder Hydra +25 %, Ocean's Contempt +33 %, Consent Decree +50 %. Also found by R3-AU-36. The kind of evidence is *stated*; no page names a test.

### R3-QD-06 (major) Diwata has a six-hit combo

- **Spec:** 07 §8.1 (`cycle_loop`), §9.8, E-7.0b ("no D:Stances table"); OQ-727.
- **Evidence.** `W:Diwata`: "has an inbuilt stance mod called Razorwing with one combo called Faerie's Waltz". *Tested* (PB23 r2854 to r2859): six inputs of 1.0, 1.0, 1.0, 2.0, 2.0, 3.0, each with CO at its own multiplier.
- **Effect:** 167 % per strike on average instead of 100 %; 10 combo points per loop instead of 6.
- **Correction:** author the stance table by hand. Duration unknown: keep one strike per 1 / AS, flagged. CO multiplier per hit = stance multiplier. The other four ability weapons stay as they are.
- **Confidence:** high for the multipliers of 2023; unknown for the timing. Test T-10.
- Verification: confirmed (2026-12-29): readings 413, 413, 413, 825, 825, 1,238 and the CO column recomputed. Second source (added by verifier): the notes of Update 29, "Added a Razorwing Stance to the Diwata/Diwata Prime. The Melee Combo 'Faerie's Waltz' ...". The page adds that the animations are those of Veritux, an archmelee weapon.

### R3-QD-07 (minor) Tak & Lug's heavy is four strikes of 300 %; the factor κ_w can go

- **Spec:** 07 E-7.41.
- **Evidence.** `W:Tak_&_Lug` §Bugs: "the actual value is **591 x4** for a total of **2,364** damage"; 591 = 3 × 197. The shield "explodes thrice inflicting forced Blast procs"; "A Sliding Heavy attack ... does **not** throw the shield".
- **Effect:** the total is right today (12x); procs, crit rolls and CO are not (one strike instead of four).
- **Correction:** weapon row 4 × 300 %, three of them, the explosions, with a forced Blast proc. That is stated, not inferred (corrected by verifier): `W:Tak_&_Lug` §Unique Trait: "All three explosions inflict a forced Blast proc. The shield itself also deals damage but does not force a Blast proc", and §Bugs calls 1,773 "the combined total damage of all 3 explosions". The heavy is a melee strike, "not considered a projectile". A sliding heavy does not throw the shield: take the class row for it (inferred). With R3-QD-01 no weapon needs κ_w; delete E-7.41.
- **Confidence:** high for 4 × 300 % and for the procs (raised by verifier).
- Verification: corrected (2026-12-29): page read in full, 591 = 3 × 197 and 2,364 = 12 × 197 recomputed; members of κ_w compared with the spec's list (Hirudo, Coda Hirudo, Korrudo, Tak & Lug): none is left.

### R3-QD-08 (minor) Exalted Blade: waves take the strike's multiplier, slides 214 %

- **Spec:** 07 §9.8 (stance data for light waves), §9.3 (`SlideAttack` fields that disagree are ignored); OQ-736. The two Neutral percentages are also in R3-NT-14.
- **Evidence.** PB23 r2625 to r2663: on all 16 light inputs the wave reads 0.995 of its own strike. `W:Exalted_Blade` says the same. An old note on the stance page (revision 2164828, 2020) explains it: the wave uses "the combo that Excalibur is currently performing AS the energy wave hits". Slide: 1,308 = 2.144 × 610, and its wave 2.14; the weapon field says 536 / 250 = 2.144, the stance module 200 %.
- **Effect:** Neutral input 2: wave 300 % instead of 100 %. Input 3: strike 100 % by the reading, 200 % by the module. Sum of the loop 22 instead of 21. Slide +7 %.
- **Correction:** wave S_j = S of the strike that releases it; input 3 as R3-NT-14 decides; slide 2.144 for the three Exalted Blades. At longer range the wave follows whatever strike is under way; ignore that.
- **Confidence:** high for 2023; medium today (the waves were changed in 38.5).
- Verification: confirmed (2026-12-29): all 16 pairs read (wave / strike 0.993, the sheet uses 0.995 for the distance); sums 22 and 21 recomputed; the note on the stance page still stands today. Input 3 is decided in R3-NT-14: 100 % by the reading, 200 % as alternative.

### R3-QD-09 (minor) Combo gain has listed exceptions

- **Spec:** 07 EC-07-05 (names two "without values"), E-7.13; OQ-704.
- **Correction:** import table 3.3. The values of Homing Fang (1 instead of 2) and Hysteria exist after all. Swirling Tiger's exception is the phantom strike (0). True Punishment on Redeemer Prime: ×4, `known_bug`.
- **Confidence:** high (stated; Hysteria by a patch note).
- Verification: confirmed (2026-12-29): see table 3.3. The page of Redeemer Prime says "instead of the supposed 10", so the base gain is 5 per enemy and shot, as AC-149 has it.

### R3-QD-10 (minor) Two stance effects the module cannot express

- **Spec:** 07 §4.1; 01 E-1.9.
- **Evidence.** (a) *Elements:* `W:Burning_Wasp`: the first attack of Sparking Torture has "a 1.5x damage multiplier for Electricity and Toxin damage", the second "1.1x" Impact and "1.25x" Electricity and Toxin. `W:Coiling_Viper`: Tumbling King 1.25x (first attack Impact, Electricity, Toxin; second Electricity, Toxin). The module has only the 1.25x Impact of Tumbling King. (b) *Phantom strike:* `W:Swirling_Tiger`: the last attack of Dancing Hunter "has an additional phantom hit that does 200% of the weapon's modded elemental damage, but 0% of the weapon's base damage", without combo, able to proc the elements.
- **Effect:** whips with innate or modded Electricity or Toxin: up to +50 % on that part of Burning Wasp input 1. Swirling Tiger Forward Block 3: today a full 200 % strike too much.
- **Correction:** allow stance factors on elements (whether on innate, modded or both is not stated; take both, flagged); mark the second 200 % entry of Swirling Tiger as `elements_only`, combo 0.
- **Confidence:** high that they exist; low for which part of the element is multiplied.
- Verification: confirmed (2026-12-29): the three pages read. The phantom hit is on the page since 2021-08-11 and the reading of 2023 (two strikes of 100 %, one of 200 %) fits it. Also R3-AU-36 for the whips.

### R3-QD-11 (minor) High Noon, Forward input 3: a blade strike and an unboosted shot

- **Evidence.** PB23 r1851 to r1855, Vastilok: input 3 reads 542 (one blade strike of 100 %) and 140 (one shot of 100 % **without** the +25 %; all its other shots read 173). The module has a shot and a slam part.
- **Effect:** one more 100 % blade strike per loop of "Vagabond Blitz".
- **Correction:** add the strike and set S^phys = 0 for this shot, flagged: it was read on one weapon.
- **Confidence:** medium-high for the strike, medium for the missing +25 % (raised by verifier).
- Verification: confirmed (2026-12-29): 542 and 140 read. Second source (added by verifier): in May 2025 the module itself had "one strike of 100, one shot of 100" here (revision 2681609); the edit that added the shots' area damage (2788396, 2026-06-24) replaced the strike by the slam part, most likely by mistake.

### R3-QD-12 (minor) Capacity rules: Umbra, aura and stance mismatch, swapping, minimum

- **Spec:** 09 E-9.14, E-9.15, E-9.20, EC-09-01 to EC-09-04, EC-09-78, TV-09-01, TV-09-17 (b); OQ-901, 902, 903, 908, 911.
- **Corrections.** (1) Umbra mod in an ANY slot: neutral, c = d (Sacrificial Steel 16, not 20). (2) Mismatched aura or stance: `floor(0.75·b + 0.5)`: b = 2, 3, 4, 5, 6, 7, 9 give 2, 2, 3, 4, 5, 5, 7; only 2 and 6 differ from today (1 and 4). (3) Swap Polarity: warframe exilus, weapon exilus and aura slots yes; stance slot no. (4) Minimum capacity 15 + ⌊MR / 2⌋ up to rank 30, + 1 per Legendary Rank on items with rank cap 40, doubled by a Catalyst. (5) Mismatched drain: keep the present rule and drop the mark.
- **Effect:** at most one or two Forma; no damage.
- **Confidence:** high; (2) medium (lowered by verifier: the edit argues from numbers but does not say where they were read, and `W:Aura` and `W:Polarity` still say 20 %, see OQ-902).
- Verification: confirmed except (2), which is weaker than stated (2026-12-29): formulas recomputed for all values; patch notes 38.5, 38.5.3 and 38.5.5 and "an MR 4 player will now have 17 Capacity" read. The other formula differs only for b = 1, 2 and 6 (b = 1 gives 1 instead of 0). T-15 decides it in a minute.

### R3-QD-13 (minor) Legality and inputs: arcanes by weapon type, riven Initial Combo, Tandem Bond

- **Spec:** 09 E-9.30 ("legal in any slot of their family"), E-9.55 T3; 07 E-7.13 (external sources); OQ-914, 921.
- **Corrections.** (1) Arcanes of module type `Bow` only on bows, not crossbows; `Shotgun` only on shotguns, plus Corvas, Corvas Prime and Mandonel; Akimbo Slip Shot on dual pistols, dual shotguns and Dual Decurion (both), not on exalted weapons. (2) Negative Initial Combo on a riven: `illegal`. (3) Tandem Bond's 6 points **do** refresh the combo timer (`W:Tandem_Bond`: "Companion melee attacks reset the combo timer"), ignore the riven curse, and take no extra-point chance ("intended to have a fixed Combo increase of 6"). The bug on `W:Weeping_Wounds` is narrower: Blood Rush and Weeping Wounds keep their own timer until the player hits.
- **Confidence:** high; the exact list for Akimbo Slip Shot medium.
- Verification: confirmed (2026-12-29): pages and data module read. Akimbo Slip Shot has type `Secondary` in the module, so its gate needs a hand record. The reading of `W:Weeping_Wounds` §Bugs is plausible but inferred: it says that the "combo timer for weeping wounds/bloodrush isn't updated" by a companion hit, while a direct hit "resets the combo timer and the mods timer's".

### R3-QD-14 (minor) Strength of buffs: the wiki's general rule is "at the moment of casting"

- **Spec:** 10 §5.1 (`unknown`, "one Strength for the whole window", level `guess`); OQ-1010.
- **Evidence:** `W:Snapshotting` §Definition, quoted at OQ-1010; the list of examples "is not comprehensive".
- **Correction:** default `snapshot` for every buff the page does not list as dynamic: level `stated` for abilities in general, `wiki_assumed` for buffs on weapons (corrected by verifier). No change for a build without timed Strength sources.
- **Confidence:** medium-high; medium for weapon buffs.
- Verification: corrected (2026-12-29): page read in full. The general rule is there, but §Abilities also says of exalted weapons that "weapon buffs like Wrathful Advance or Shock Trooper are dynamically updated". "Like" may mean the whole class, so the level was lowered for them. The spec's sentence "the Snapshotting page is silent on it" is wrong either way.

### R3-QD-15 (minor) Marks that can go

Remove UNVERIFIED and close the row, no change of rule: OQ-702, 706, 717 (gunblades, exalted waves), 730, 731, 735, 740, 805, 901, 906, 907, 909, 910, 912, 913. Remove as pointless: OQ-709, 713, 715, 722, 726, 729, 734, 738, 739, 801, 802, 804, 806 to 810, 915, 925, 926, 1012. In the test list: IGT-54 is answered (4 × 125 %), and the entry on OQ-714 under "without a usable test" is settled.

- Verification: confirmed (2026-12-29): ids compared with the outcome columns; OQ-720 can be closed too (AC-103).

**Vectors and cases to redo:** TV-07-10 (Sparring, Hirudo), TV-07-19 and EC-07-36 (stanceless Hammer), EC-07-32, EC-07-46, EC-07-05, TV-07-22 (waves of input 2), TV-09-01 (mismatches), TV-09-17 (b).

## 7. In-game tests

Still needed, or cheap checks of a large change. Unmodded, one unarmored target that is neutral to the damage, no crits, unless the text says otherwise. Numbers before display rounding. Existing tests that stay as they are: IGT-01, 06, 08, 26, 27, 40, 46, 47, 49, 52, 55, 163, 164; R2-T1, T3, T4, T6; SH-T2, SH-T3.

- Verification: confirmed with two corrections (2026-12-29): the expected numbers of T-1 to T-4, T-6, T-7, T-10, T-12 and T-15 recomputed from the module (T-1 only fits with the 1/32 rounding); T-1 and T-4 corrected.

| Id | Question, weapon and steps | Expected | Settles |
|---|---|---|---|
| T-1 | **Sparring heavies.** Kogake (84 / 18 / 18) with Molten Impact (+90 % Heat) as the only mod. First heavy; then the second | +90 % Heat: **1,988** (5x with +200 % Impact) or 2,745 (12x). Without mods the two give 1,444 and 1,440 (rounding to 1/32), too close to tell, so the element is needed. Second heavy unmodded: four numbers of **120**, or five of 360 | R3-QD-01 |
| T-2 | **Desert Wind heavies** at Strength 100 %. Then light strikes at combo 1x and 12x | heavy 1: **3,750** or 1,250. Heavy 2: numbers of 750 or 2,250. Light strike 250 at both combos, or 3,000 at 12x | R3-QD-02, OQ-718 |
| T-3 | **Combo cap.** Xoris: keep hitting after 12x and read the counter. Then one heavy with Reflex Coil (60 %) | counter stops at **220** (or 221); after the heavy 132. Without a cap: 300 → 180 | R3-QD-03, OQ-732 |
| T-4 | **Hammer without a stance.** Fragor (200), neutral combo on one target | inputs 1, 2, 3: **800; 600 twice; 1,100** (Impact +50 % on input 3; corrected by verifier, was 800). Spec: nothing, 600, nothing. Read the combo counter too: 14 (or 11) against 3 | R3-QD-04 |
| T-5 | **Status multiplier.** A sword with Iron Phoenix and one Heat mod, 100 first strikes and 100 second strikes of the neutral combo; count Heat procs. Then heavies of a claw and of a fist weapon | first strikes twice as many as second strikes, or equal. Heavies: 1.5 times the arsenal chance on claws; fists 1.5 or 1.0 | R3-QD-05 |
| T-6 | **Heavy swing time.** Film Fragor Prime (AS 0.80, wind-up 1.2 s) at 60 fps: two heavies as fast as possible; repeat with Primed Fury (AS 1.24). One weapon per class if time allows | time between the two hits: 1.2 + T / AS. With the spec's fallback T = 1.95: 3.64 s and 2.77 s. Two filmed speeds give T without assumption | OQ-701 (most useful for heavy builds) |
| T-7 | **Blood Rush on a heavy.** Fragor Prime (40 % crit), Blood Rush only, combo 12x, no efficiency; 20 heavies, always built up again | before the combo is spent: 216 %, every heavy orange or red. After: 40 %, most not critical | OQ-724 |
| T-8 | **Regeneration.** Fragor Prime with a high Initial Combo (Corrupt Charge, Ready Steel, innate 30: 84) and Primed Fury, no efficiency. Film the counter through two heavies back to back. Then a weapon with IC above 140 and a combo duration of 2.5 s: one heavy, then wait | the counter climbs during the second wind-up (40 per second), or stands still. When the timer runs out: it goes on climbing, or jumps to IC | OQ-707, OQ-728 |
| T-9 | **Tennokai wind-up.** Film a normal and a Tennokai heavy of Fragor Prime with Mentor's Legacy | normal 1.2 s. The ratio gives the bonus; it is the same with Killing Blow (0.75 s for the normal heavy) | OQ-708 |
| T-10 | **Diwata**: film three full combos; read the six numbers. **Vinquibus** with Harrowing Spire: Block input 1 | 200, 200, 200, 400, 400, 600; time per loop. Vinquibus: 780 (300 % of 260) or 260, and whether a 400 Blast number follows | R3-QD-06, OQ-727 |
| T-11 | **Glaive on a lone target** (Glaive Prime, one charged throw at 5 m, let it return through the target; then with detonation) | one or two throw hits per throw; time from catch to catch | OQ-711 |
| T-12 | **Heavy slam.** Weapon with True Steel and a base crit chance c of 15 to 29 %, 40 heavy slams. Then slams of an Incarnon Genesis weapon with and without its flat X | crit rate c·3.4 or c·2.2. Slam grows by X or 2X, heavy slam by X or 3X (times combo) | OQ-712, OQ-725 |
| T-13 | **Stealth.** Blinded target: heavy strike, slam, glaive throw, explosion, Exalted Blade wave | yellow and eight times (exalted: four times), or white | OQ-733 |
| T-14 | **Explosion after a direct hit.** Launcher or projectile gun with a separate explosion, Viral as its only status, at least 100 % status chance, one pellet, fresh target each shot | explosion number without Viral = R: **R** (same shot) or **2R** (it sees the new stack) | OQ-803 |
| T-15 | **Arsenal checks, no fight.** Drain of Point Strike (9) in a wrong slot; Corrosive Projection rank 4 (6) in a wrong aura slot; Sacrificial Steel in an Omni slot; a second riven of the same weapon; Galvanized Crosshairs on Balefire Charger; Synth Charge on a Catchmoon with a 5-round loader; Semi-Rifle Cannonade on a Torid without adapter; Terminal Velocity on Arca Plasmor; an assault-rifle mod on Lizzie; drain of rivens at rank 0 and 8 | 11 (or 12); +5 (or +4); 16 (or 20); the rest yes or no | OQ-901 to 905, 916, 917, 919, 920, 922, 923, 924 |

## 8. Open points

- **The proxy's gap matters here.** The Reddit list "true attack speed for every melee combo" (2020) is the only known source for OQ-701 and the missing loop times. If the owner can open it, it closes the largest open question of document 07.
- **Do the readings of 2023 still hold?** Update 35.5 changed slams and 38.5 the exalted weapons. I found no later patch note about class heavies in the cached updates, except a range fix in 40.0.
- **`HeavyAttack` of multi-strike classes** (Dagger 2.0, Dual Swords 4.0, Heavy Scythe 18.0) still has no explanation; it is not needed. Keratinos shows 7.0 while its page and the module give 9.0 (six strikes of 100 % and one of 300 %); keep the page.
- **Exalted Blade's heavy: two waves or four.** AC-156 stands. The note with four is of 2026-10-19; the ability page's section with two was last edited on 2026-11-12.
- **Table 3.5** needs no decision (corrected by verifier): decisions.md §2.2 gives the reading. Only four of its inputs were edited after the sheet.
- **Scyotid** (OQ-1001): the page says CO "Does not apply", WF says it adds. Decided in document 10 (§3.4): the page wins as default, state `conflict` with the alternative `adding`.

- Verification (2026-12-29): confirmed; the two marked points corrected. The dates of the two Exalted Blade notes: four waves 2026-10-19 (revision 2820312), two waves on the page since 2025-03-22, section edited 2026-11-12.

## 9. Verification

One pass, 2026-12-29, by a second agent. No test in the game.

**Rebuilt by script, own code**

| What | Size | Different from the file |
|---|---|---|
| Question rows and outcomes of the four documents | 97 | 0 |
| Lines with UNVERIFIED; without an id nearby | 142; 23 | 0 |
| PB23 against the stance module | 900 inputs, 53 differ | 0 in the count; 1 row of table 3.5 wrong |
| Heavies (3.1) | 53 inputs, all rows of the table | 0 |
| Impact share of Sparring weapons | 8 weapons | 0 |
| Status multipliers (3.2) | 12 rows, all PvE stance pages | 0 |
| Combo gain (3.3), Mercy units (3.4) | 11 rows; full list | 0 |
| Inputs with a `Slam` entry | 69 | 0 in the count; the hammer loop wrong |
| Physical factors of stance strikes | about 150 inputs with a factor | new: table 3.6 |
| Quotes of sections 3 to 8 | 153 strings | all wiki quotes found; the rest are edit comments (opened) and quotes of our own documents |
| Tags, arcane types, guns without tags | 76 and 16 guns, 18 mods | 1 (14 of 18, not all) |

**Verdicts of the 15 findings:** confirmed 10 (01, 02, 03, 05, 06, 08, 09, 10, 11, 13), confirmed and extended 1 (04), corrected 3 (07, 12, 14), and 15 (marks) confirmed. No finding was refuted.

**By hand:** 25 named or newly found page revisions opened, twelve revisions of the stance module evaluated, the pages of every quote that carries a conclusion read in context.

**Not checked**

- The Reddit list and the forum (refused by the proxy).
- The answers that only point to a parallel file (OQ-719, 721, 737, 741, 1008, 1014, 1016): those files have their own verification.
- Whether the readings of 2023 still hold. Nothing in the cached patch notes says otherwise, but only a test can tell.
- Statements that a page is "silent" were tested by word search over the cached pages, not over the whole wiki.

## 10. Refuted during verification

- *"Eleventh Storm, Neutral 4: the module has 100, 300, 200, the sheet 300, 200."* The sheet has all three: 377, 1,132 and 754 (r1520 to r1522); the first carries the note "Tiny hitbox?". No difference.
- *"The stanceless hammer loop is 11 (×3.7)."* It is 14 (×4.7), R3-QD-04.
- *"None of the sentences that decide a question here comes from that night."* The unit in OQ-720 does, section 1.
- *"The default of table 3.5 should stay the module's."* Against decisions.md §2.2; the reading is the default.
- *"The `POWER_WEAPON` tag is still on every mod that 38.5 released."* On 14 of 18.
- *"Which of Tak & Lug's strikes force Blast is inferred."* The page states it.
- *"Six of 28 classes have a heavy duration."* Two classes and four single stances.
