Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: the open questions of spec documents 00, 01, 02 and 03

## 1. Scope and method

**How to use this file.** Section 2 is the short answer. Section 3 has every open question with its outcome; search it by id (OQ-nnn). Section 4 has the decisions marked UNVERIFIED that have no question id. Section 5 has the findings (R3-QA-nn), section 6 the tests that are still needed.

**Main result.** The four documents hold 124 questions. The wiki answers 45, answers 47 in part and leaves 23 open; 9 no longer matter (counts after verification). In 20 cases the spec's current decision is wrong or incomplete; 8 of those were already in the register. Every question was reached.

**What I read.** The question tables, the decisions marked UNVERIFIED and the rules behind them; the register; the test list; about 90 wiki pages, most of them by section; the modules for damage types, weapons, stances, mods and arcanes; the findings on the community sheets and the two documents linked from them. "W:Page L12" is line 12 of the raw text in `research/external/cache/wiki/`; where a copy with a revision number exists (`Page@2839192.wiki`), that newer copy is meant.

**How the tables were built.** A script read the question rows of the four documents and cut question and decision to a readable length; the outcomes are written by hand. A second script looked up each English quote in the cached page. A third listed the 216 lines with UNVERIFIED: 189 carry a question id on the line or within two lines, 27 do not (section 4).

**Kinds of evidence.** *Tested*: a page or an edit comment gives a reading. *Stated*: a page says it. *Assumed*: my inference, marked so. Nothing here was tested by us. "Right" in the column Decision means that the sources do not contradict the spec, not that they prove every detail; the text says which part is backed.

**A warning about fresh wiki edits.** In the night of 28 to 29 December one unregistered editor (shown as `~2026-BackToSecretCorrupted64993`) changed 29 pages within 65 minutes, many on exactly our open points, some with readings in the edit comment ("tested in game: ..."). By the owner's rules these count: they are the newest statements and some are tested. I do not know who the editor is. **If it is someone working for this project, these edits are our own reasoning and not independent evidence.** They carry OQ-307, OQ-314, the test half of OQ-008 (with OQ-304) and the test, not the formula, of OQ-016. OQ-014 does **not** rest on them: the sentence that fire rate "affects both the speed of the burst as well as the time between bursts" and the one on net negative bonuses were on `W:Fire_Rate` before (corrected by verifier). The manager should ask the owner.

**The same account also edited the data modules (added by verifier).** On 26 and 27 December it changed the modules our data build reads: `Weapons/data/*` (attack links, triggers, slam values, multishot and explosion counts), `Mods/data`, `Arcane/data`, `DamageTypes/data` (new fields for stacks, duration and tick damage), `Enemies/data/*`, and the attack names in the catalogue of `W:Condition_Overload_(Mechanic)`. Most comments cite the game's Public Export. If the editor belongs to this project, module fields added then are no second source for the pages they were taken from.

**Not covered.** Question ids of documents 04 to 09 that 00 to 03 mention (such as OQ-401, OQ-413, OQ-507, OQ-531). Forum and Reddit threads (the proxy refuses `forums.warframe.com`). The clusters already in the register were not checked again, only linked.

## 2. The answers that change damage most

| Rank | What | Size | Id |
|---|---|---|---|
| 1 | Electricity and Gas ticks take a Sonar spot a second time | ×5 on those ticks (rank 3, 100 % Strength, one node; more with several nodes or more Strength) | R3-QA-02 |
| 2 | Detect Vulnerability does not enter DoTs | those DoTs are ×2.75 too high today | R3-QA-01 |
| 3 | Bubonico's explosion adds 9 s to every status | DoTs of 15 ticks instead of 6 | R3-QA-09 |
| 4 | Primary Debilitate also makes Slash (from Rend), with faction three times | a missing DoT source | R3-QA-10 |
| 5 | Prototype Shock Coils' 20 % grows with status chance | 60 % instead of 20 % at +200 % | R3-QA-03 |
| 6 | Proton Snap's status chance is added after mods | Galatine example 96 % instead of 56 % | R3-QA-11 |
| 7 | Electricity, and by the same sentence Gas, gets an extra tick at fractional status duration | +9 to +14 % on that DoT for common mods | R3-QA-04 |

Open, with a large effect: whether elements scale with the Incarnon flat (OQ-102, 127 against 81 on the Furis), how that flat splits (OQ-101), whether Phoenix Talons scales with Serration (OQ-020, 17 %), and crits on a marked head (OQ-227, factor 2). For OQ-102 the evidence leans to the spec's reading. The form of the exalted Strength bonus (OQ-109) is no longer open: a wiki page gives it with a number (R3-QA-16, added by verifier).

- Verification: corrected (2026-12-29): ranks 1 to 7 checked against the findings; rank 7 now covers Gas, OQ-109 taken off the open list.

## 3. All questions

Outcome: *answered*, *partly*, **open**, *not relevant* (a UI or modelling choice, or a case that does not exist). Decision: "right" keeps the spec's rule, "**change**" means it is wrong or incomplete, "keep" is a default without a source. The last column is the verifier's verdict; "confirmed" means that the cited line was opened and says what the row says, and for an open question that nothing better was found.

### 3.1 Document 00

| Id | Question (cut) | Current decision (cut) | Outcome | Decision | Answer and source | Verified 2026-12-29 |
|---|---|---|---|---|---|---|
| OQ-001 | In Adding-CO attacks, do faction, crit, body part and elemental composition multiply the CO term? | yes (E-11) | partly | right | Crit does multiply the CO part (readings of April 2023, AC-197). For the rest `W:Condition_Overload_(Mechanic)` §Math writes an adding attack as "(Base Weapon Damage × Most Damage Bonuses × Other Damage Multipliers) + (Base Weapon Damage × CO)" and lists what is left out (falloff, Eclipse, Longbow Sharpshot, Incarnon flats, some stance multipliers); faction, body part and elements are not on that list. Body part and faction stay with IGT-01. | confirmed: §Math read; AC-197 by the register row only |
| OQ-002 | Is the CO term inside the quantization scale, and does the Incarnon flat enter the scale? | no: the CO part is multiplied by the quantized composition (sourced: Zhuge Prime catalogue row, "the 'real' … | answered | right | `W:Condition_Overload_(Mechanic)` L381, Zhuge Prime: "the "real" in-game value is 48.4375 for both the base damage and aptitude damage". The other half is OQ-030/102. | confirmed |
| OQ-003 | Proc count rule for SC > 1: `floor + Bernoulli(frac)`? | yes | partly | right | Mean and independence are stated: `W:Status_Effect` L334 "The type of each proc is independently drawn"; table §Average Procs: 150 % gives 1.5. That a pellet gives only 1 or 2 is the natural reading of "Values over 100% have a chance to inflict multiple Status Effects", not stated. No effect on averages. | confirmed |
| OQ-004 | Are proc weights computed on quantized types? | yes | **open** | keep | No page says whether weights use quantized values (`W:Status_Effect` L472 only "Damage ÷ Total Damage"). **The proposed test cannot work** (R3-QA-13). Size: at most 2.3 percentage points (Halikar Wraith, charged throw) on an unmodded weapon. Test T14. | corrected: maximum recomputed over all attacks |
| OQ-005 | Rounding of fractional status durations (DoT ticks and debuffs) | ticks `floor(6(1 + SD))`; debuffs continuous | partly | right | Ticks: rounded down (`W:Lasting_Sting` L43 "status duration always rounding down"; `W:Hunter_Munitions` L37: 11.4 s gives 11 ticks). Electricity is OQ-307. Expiry of debuffs at fractions: silent. Effect below 1 s of uptime per stack. | confirmed |
| OQ-006 | Same weapon, later Heat procs: faction once (inherit rule) or twice? | twice | answered | right | `W:Damage/Heat_Damage` L86: "If both the initial proc and a subsequent proc have a faction damage bonus, '''each bonus will be applied once''' to the new proc's damage". Same weapon: (1+F)(1+F), so twice. | confirmed |
| OQ-007 | Do Blast-element bonuses scale Blast procs? | no | answered | right | `W:Damage_over_Time` L175: Blast and Slash procs "cannot be increased in this way" (edit of 2026-11-29: "clarification that blast isnt buffed by +blast sources"); `W:Damage/Blast_Damage` L56. The old conflict between the two pages is gone. Same as AC-119. | confirmed |
| OQ-008 | Does the 4-stack cap of status-capped enemies limit DoT instances? | yes | answered | right | `W:Status_Effect` L230 (2026-12-29): "Some bosses, such as Acolytes, limit every status effect to '''4''' stacks"; edit comment "tested in game on an Acolyte, and on Lech Kril, who has none". Which statuses were tested is not said. | confirmed |
| OQ-009 | Overguard level input `L − 1` or `L − BaseLevel`; Steel Path on overguard | `L − 1`; no SP factor | partly | right | `W:Enemy_Level_Scaling` L19: "except Overguard, which uses q = Current Level − 1". A Steel Path factor on overguard is not mentioned anywhere on the page. Rest: AC-11, IGT-13. | confirmed |
| OQ-010 | Eximus base health variable: `L − BaseLevel` or absolute level | `L − BaseLevel` | answered | **change** | Settled by AC-11: an Eximus scales from base level 1 (level-scaling gadget). The spec's `L − BaseLevel` is wrong for Eximus units. | confirmed against the register row only |
| OQ-011 | Overflow at overguard and shield breaks; DoT ticks during the shield gate; DoT on overguard | CD-08 | partly | right | Shield: `W:Shield` L343 "a shield gate that lasts 0.1 seconds, during which only 5% of the damage dealt will damage their health. However, targeting weakspots will completely bypass"; slams are "completely blocked"; "status effects or Xata's Whisper can still damage". Overguard: `W:Overguard` L39 no gate for enemies; the excess is AC-17 / IGT-15. | confirmed |
| OQ-012 | Semi-auto cap value and duplex cadence (Tigris) | semi-auto cap 10 /s; Duplex: two shots (press and release, release gap 0, UNVERIFIED) per 1/FR sequence … | answered | right | `W:Fire_Rate` L8: "Semi-Auto weapons are capped at 10 rounds per second"; Duplex: "the interval between the shots in a sequence remains completely voluntary", so gap 0 is the player's best case. Remove UNVERIFIED from D-077. Whether 10/s also bounds Duplex sequences is not said. | confirmed |
| OQ-013 | Beam ramp shape and per-weapon start values | linear, 0.2 | partly | **change** | New reading of 2026-12-29 (`W:Continuous_Weapon` L21): "12 of 34 damage with an unmodded Kuva Nukor, which fits one tick into the ramp-up". The first hit is above the start value. The reading does not fit the 30 % of the weapon page, neither as start (14) nor as first tick (10); 20 % with one interval gives 11 (R3-QA-08). Linear shape: R3-AMP-12. Other start values: AC-78. | corrected: the page value of AC-78 fails for this weapon |
| OQ-014 | Burst delay division by `(1 + ΣFR)` | yes for positive ΣFR | answered | right | `W:Fire_Rate` L6 (older text): on burst weapons fire rate "affects both the speed of the burst as well as the time between bursts"; L198 to L200 (2026-12-29): "Positive Fire Rate bonuses shorten the Burst Delay as well", Modded Burst Delay = Burst Delay / (1 + Fire Rate Bonus); "not affected by net negative Fire Rate bonuses". Remove UNVERIFIED from E-6.5 and D-080. | confirmed: also by text older than 28 December |
| OQ-015 | Magazine-1 weapons other than Vectis: reload delay of 1/FR? | no delay | partly | right | `W:Reload` L13 (added 2026-08-10): "Weapons that have a Magazine Size of 1 will not have Reload Delay". Against it `W:Tonkor` L39 (text of 2018): "Pressing the reload key manually after firing will remove the delay". The newer rule stays. The two agree for a player who presses the reload key: 1.70 s per shot either way; only holding fire would give 2.02 s. The edit of 2026-08-10 only corrected the grammar, so the rule is older. Test T18, low priority. | corrected: no conflict for best play; date of the rule |
| OQ-016 | Head-crit doubling of absolute crit damage; placement of field crit multipliers (Electric Shield) for tiers ≥ 2 | doubles total CDM; field multiplier on CDM | partly | right | First half **tested 2026-12-29** (edit comment on `W:Critical_Hit` and `W:Enemy_Body_Parts`): "at 9 Cold stacks, a yellow crit of 1.6k on the body is 9.9k on the head, 3 × 2 = 6x": the 2× takes in the flat crit damage of Cold (other flat sources assumed alike). The rounded numbers allow 5.97 to 6.42, which excludes a 2× without the flat part. The formula with "2 × Total Critical Damage Multiplier" was on `W:Critical_Hit` before. Second half: `W:Electric_Shield` L15 "''multiplicative'' to all other sources of critical damage" fits a factor on CDM, but also says "effectively doubling the damage of critical hits"; they differ from tier 2 up. Test T10. | corrected: tested for Cold only |
| OQ-017 | Do the Puncture crit-chance and Cold crit-damage bonuses carry into DoT seeded by the hit? | yes | answered | right | `W:Damage/Calculation` §Damage Over Time: "critical DoTs use the inducing hit's effective critical multiplier"; Cold and Puncture act on that hit (`W:Damage/Cold_Damage` L21, `W:Damage/Puncture_Damage` L20). | confirmed |
| OQ-018 | Hunter Munitions: one roll per crit instance independent of tier? | yes | answered | right | `W:Hunter_Munitions` L38: the 30 % "is independent to itself" and only "indirectly affected by its Critical Chance"; its worked cases use 0.3 for a hit that "crits". No tier is mentioned. | confirmed |
| OQ-019 | Riven faction stat with Bane: additive? | additive | answered | right | `W:Faction_Damage_Bonus` §Other Sources lists riven faction traits as Faction Damage Bonuses; `W:Roar` L15 and the Damage Blessing are "additive with other sources of Faction Damage". Stated for the group, no riven example with numbers. | confirmed |
| OQ-020 | Is Phoenix Talons' flat physical scaled by base-damage mods? | yes | **open** | keep | `W:Focus/Madurai` L28 only: 0.3 × base damage "added as a flat bonus after physical mods". Not whether Serration multiplies it. Size: with +165 % damage 1.30 against 1.113 on a purely physical weapon. Test T06. | confirmed |
| OQ-021 | Heavy-attack swing times and stanceless neutral loop durations | `07` fallback | **open** | keep | No page gives swing times. The stance module has a `Duration` on 11 of its 134 heavy entries (`00` §1.5 counts 6 of 44 shared combos), the other 123 have none. `W:Melee` gives wind-up times only. Belongs to document 07. | corrected: the module has some values |
| OQ-022 | U40 attenuation parameters per boss (MDPI, MDPS model) | documented values only | **open** | keep | The U40 notes (on `W:Damage_Reduction`) give the principle, not the numbers: "Actual MDPI and MDPS values will be balanced around the content type". AC-124 stands. | confirmed: quote read |
| OQ-023 | DoT "+1" accumulator and f32 tick arithmetic | +1 on, f64 | answered | right | "+1" on, once per tick group; "Intermediate DoT operations use binary32 arithmetic" (`W:Damage/Calculation` §Damage Over Time). f64 differs by about 1 in 10⁷, visible only where a number sits on a rounding edge. | confirmed |
| OQ-024 | Combination position of the exilus slot, of hypothetical weapon-arcane or Incarnon primary elements and of warframe-arcane elements (Theorem Demulcent); Nourish, Valence … | exilus after slot 7 (position 8); warframe arcanes at position 10 (`01` OQ-103, OQ-104, OQ-119); the Violet … | partly | right | No exilus weapon mod and no weapon arcane adds a primary element (scan of the 2026-12-28 modules). The artifact Zid-An Uskos adds Heat to secondaries but "does NOT combine" (`W:Zid-An_Uskos`; AC-32). One Incarnon perk does: Dual Toxocyst Neurotoxin (OQ-104). Theorem Demulcent: OQ-119. Arcane Thermodynamic does not combine (AC-27). | confirmed: own scan of 157 exilus mods and all arcanes; one source added |
| OQ-025 | Electricity and Gas proc headshot behaviour (1× vs Deadhead counted twice) | 1× base, HS bonuses apply once | answered | **change** | Headshot bonuses count twice: `W:Primary_Deadhead` L41 "Both of these procs will have 1.69x headshot damage from the bonus". Already decided in AC-119; it also carries OQ-312 (R3-QA-02). | confirmed |
| OQ-026 | Game uses f32 scaling with the documented operation order; armor `floor` | yes | answered | right | `W:Enemy_Level_Scaling` L27, L60: binary32 "in the displayed order", and "do not rearrange the expression". Armor `floor` comes from the gadget (D-045). | confirmed for binary32; the armor `floor` (gadget, D-045) not opened |
| OQ-027 | Elemental mods scale off the progenitor-inclusive base | yes | answered | right | `W:Coda_Weapons` L145 and `W:Tenet_Weapons` L116: "This additional bonus damage applies as weapon base damage, meaning elemental mods and status that scale from base / modified base damage will be affected". | confirmed |
| OQ-028 | Do sibling pellets of one shot see each other's Corrosive, Heat, Cold and Puncture procs? | no (Viral analogy) | partly | right | Stated for Viral only (`W:Damage/Viral_Damage` L34: "Multishot hits of the same shot do '''not''' benefit from each other's Viral procs"). Corrosive, Heat, Cold, Puncture: silent. Test T17. | confirmed |
| OQ-029 | Complete list of enemies whose shields block Toxin | Treasurer, Hounds | partly | **change** | The list lacks two: Sisters of Parvos (`/Gameplay` L34: "Toxin damage and status will also not bypass the Sister's shields") and Shadow Stalker (`W:Shadow_Stalker` L55: "do not bypass Shadow Stalker's shields", text of 2015). The infobox field `protoshield` is no marker: it is the old Proto Shield class. See R3-QA-07 and R3-EN-07. | confirmed |
| OQ-030 | How the Incarnon flat splits across damage types | proportional to `Bw_t + V_t` (`01` E-1.3) | **open** | keep | Same as OQ-101. | confirmed |

### 3.2 Document 01

| Id | Question (cut) | Current decision (cut) | Outcome | Decision | Answer and source | Verified 2026-12-29 |
|---|---|---|---|---|---|---|
| OQ-101 | How is the Incarnon flat split across types (restates OQ-030)? | proportional to `Bw_t + V_t` | **open** | keep | No page says how the flat splits. `W:Vectis_Incarnon_Genesis` L132 only says each type is "correctly calculated". Composition and proc weights depend on it when the base has several types. Test T03. | confirmed |
| OQ-102 | Do elemental bonuses use the base including the Incarnon flat (B') or the original base? | B' (inspiration agrees) | partly | right | B' is supported, not proved. "Elemental bonuses calculate using the '''full''' base damage" (`W:Damage/Calculation` L113), and the perks "Increase Base Damage by +X". The flat +20 of the Miter perk Plentiful Mayhem "'''is''' affected by physical mods, elemental mods" (`W:Miter_Incarnon_Genesis` L63), and hits raised by the Vectis perk are "affected as expected by all modded bonuses, such as ... elemental damage" (`W:Vectis_Incarnon_Genesis` L49). No page has a number (sources added by verifier). On the Furis with Primed Heated Charge 127.5 against 81. Test T03, high priority. | corrected: open → partly |
| OQ-103 | Position of the exilus slot in the combine order (overview OQ-024) | after slot 7 (position 8) | not relevant | – | No exilus weapon mod adds an element (module scan, 2026-12-28). | confirmed: own scan |
| OQ-104 | Position of primary elements from weapon arcanes or Incarnon perks | after exilus, before warframe arcanes and innate | **open** | keep | Now real: Dual Toxocyst Neurotoxin, "On Headshot: +70% Toxin for 3s". Whether it combines is not stated (`W:Dual_Toxocyst_Incarnon_Genesis` L105). AC-34, IGT-82. | confirmed |
| OQ-105 | Does a mod-made secondary add to an innate secondary of the same type (Tenet Detron + Heated Charge → one Radiation of 79.04 per pellet before quantization; Tenet … | yes | partly | right | `W:Damage/Calculation` L114: elements "count separately as a sum of their final element", but the example is mod plus aura. `W:Damage` L243 says mods work "''independently'' of the innate secondary elements". Effect: rounding only, under 1/32 of base. | confirmed |
| OQ-106 | Negative per-type values: does the game keep them (wiki sign rule)? How do enemy-side terms and proc weights treat them? What happens when `1 + A ≤ 0`? | keep the sign; Y0 = 0 for `1 + A ≤ 0` (each factor on melee projectiles). Proposed for `02`: weights from … | **open** | keep | Wiki silent on the hit total. AC-56, IGT-33. | confirmed against the register row only |
| OQ-107 | Is quantization evaluated in f32, and how are near-ties resolved? | f64, `floor(abs(r)·32 + 0.5)` | partly | right | The rule sign(x)·⌊abs(x)·32 + 0.5⌋/32 is on the page word for word. Its precision for direct hits is not; near-ties need a share within 1e-6 of a half step. | confirmed |
| OQ-108 | Phoenix Talons with stance physical bonuses, with Unairu Impact, and with the base-damage bucket (overview OQ-020); Unairu Impact scaled by Impact mods? | weights `(1 + P_t)(1 + S^phys_t)` (literal reading of `W:Focus/Madurai` line 34); PT not × stance; Unairu not … | partly | right | `W:Focus/Madurai` L34: other physical bonuses "affect the weighting ... It does not change any other factor" (weights as in the spec); L38: "no interaction with Bind, Marrow nor Rend". Stance factor on PT and Unairu's Impact: silent. | confirmed |
| OQ-109 | Exalted model 2 form (Neutralizer, Lizzie): `A += m·Str − 1` or `A += m·Str`? | `m·Str − 1` | answered | right | **`W:Neutralizer` L28** (since 2026-11-09): the multiplier "is subtracted by 1 before being added to the weapon's Weapon Damage bonus, thus giving a real Damage Multiplier of -0.85 at 12% Strength", with 0 damage beside Vile Acceleration (−15 %). That is `m·Str − 1` (R3-QA-16). Lizzie (`W:Exalted_Solo` L17) and Corecracker (`W:Corecracker` L12) use the same wording ("additive"); the same form is assumed for them. T04 is only a check now. | refuted as open: answered (R3-QA-16) |
| OQ-110 | Sentient Incision against targets whose health type is not on the page's list (Stalker, Tenno, Neutral): no element, or a fallback? (Non-combining is settled by the mod … | nothing | **open** | keep | `W:Sentient_Incision` names no fallback. The sister mod: "Damage remains Impact as when adapting to an enemy without any health type" (`W:Reactive_Storm` L45), which supports "nothing". | confirmed |
| OQ-111 | Does the progenitor bonus apply to AoE child attacks and to slams? | yes | partly | right | Explosions: yes. `W:Kuva_Ogris` L132 (26.0.7): fixed "the Elemental bonus only being applied to the "on impact" ... and not the explosion". Slams: only the general "applies as weapon base damage". | confirmed |
| OQ-112 | Galatine Impact after U40 (1/32 → 1/32 of the base instead of 0): does Shattering Impact now trigger? | 1/32 rule | partly | right | `W:Damage/Calculation` §Trivia still says 2.5 % Impact rounds to 0, which was true for sixteenths; by the page's own 1/32 rule 0.8 rounds to 1. The formula wins. IGT not needed. | confirmed: 4.55 / 182 × 32 = 0.8 |
| OQ-113 | Bane applicability where no page states it (Orokin sources vs Zariman, unreachable with today's `05` mapping) and for enemies whose type-modifier override differs from … | no; affiliation; F applies on overguard | partly | **change** | Wolf of Saturn Six and Shadow Stalker take Sentient bonuses (AC-12). Zariman and the overguard layer: silent. | confirmed against the register row only |
| OQ-114 | Does Summoner's Wrath apply to companion robotic weapons? | yes (companion damage) | answered | right | `W:Summoner's_Wrath` L37: "stacks additively with other faction multiplier bonuses like Roar and Bane melee mods in the case of non-beast companions with melee weapons"; L30: applies again to DoT. | confirmed |
| OQ-115 | Riven faction plus bane: additive (overview OQ-019)? | additive | answered | right | See OQ-019. | confirmed |
| OQ-116 | Reactive Storm: does the Phoenix Talons share of Impact convert, and does Unairu Impact? | PT share converts, Unairu does not | partly | right | `W:Reactive_Storm` L28-29: "Only Desert Wind's Impact damage is altered"; Impact mods "increase the amount of altered elemental damage". Phoenix Talons and Unairu shares: silent. Effect small. | confirmed |
| OQ-117 | Absorb: `W:Absorb` line 14 calls it an "additive weapon damage bonus" without naming the partner bucket (Arcane Rise, Provoked and Primary Plated Round are settled by … | A | answered | right | `W:Universal_Weapon_Bonuses` §Damage lists Absorb beside Vex Armor, Provoked and Vigorous Swap, which add to Serration; `W:Absorb` L14 calls it additive. | confirmed |
| OQ-118 | Does an inactive conditional element hold its combine position? | no | partly | **change** | `W:Proton_Snap` L37: beside another Toxin source it "will not allow for changing of elements, and will instead work based on where the first Toxin mod is placed (including Proton Snap)". So the slot is held even while inactive (R3-QA-05). Without another Toxin source the spec's answer is right (L36). | confirmed: L36, L37; also covers innate Toxin (R3-QA-05) |
| OQ-119 | Position of warframe-arcane elements (Theorem Demulcent) relative to mods and innate elements | position 10: after every weapon-side position, before the innate group | partly | right | `W:Theorem_Demulcent` L36: "additive with elemental mods with the element of the paired Residual Arcane, and combines with modded elements". The example has one mod, so the order against two mods or an innate element is open. The spec's test stands. | confirmed |
| OQ-120 | Flat damage additions (Ballistic Battery after base-damage bonuses, Volt passive after base and elemental bonuses, Energy Channel after the crit multiplier, `F:core` … | excluded (no document covers them; E-1.4 to E-1.10 cannot express a post-A per-type flat) | answered | **change** | The formulas exist; nothing justifies the exclusion any more. Worked out in `round3-flat-and-excluded-bonuses.md`. Example on `W:Ballistic_Battery` L17: "300 × (1 + 1.65) + 5000". | confirmed |
| OQ-121 | EV composition: is the 64-state enumeration limit of E-1.14 and its approximation accurate enough? | exact ≤ 64 joint states; beyond, combining primaries enumerated, the rest by expectation | not relevant | – | A question about our evaluator, not about the game; `08` settles it by EV against MC. | not a game claim |
| OQ-122 | Does Reactive Storm's converted element scale its DoT (Heat, Electricity, Toxin, Gas vs Infested, Anarchs, Narmer, Infested Deimos)? | no (`dot_scaling` false: converted base, not a bonus) | **open** | keep | `W:Reactive_Storm` is silent on DoT. The sister mod's element "does not scale status damage" (`W:Sentient_Incision` L47, listed as a bug). The spec's test stands. | confirmed |
| OQ-123 | Exalted Strength details: Strength scaling of attacks whose page gives no Strength value (Artemis Bow Concentrated Arrow explosion); "Ability Strength is additive and … | m_str on every attack; model 1; 125 | partly | right | Landslide: "Ability Strength is multiplicative to base damage modifiers" (L15, changed 2026-12-10): model 1. Concentrated Arrow's explosion carries the Strength icon at 500 (L35): scales. Exalted Shadow rank 1: 125 is the newer text (2024 against 2021). Left: the wording for Shattered Lash. | corrected: quote and dates seen; `W:Exalted_Shadow` still has 150 at rank 1 in its infobox (L11) |
| OQ-124 | Does the Simulor field Electricity combine with weapon elements? | no (as Electric Shield and Mutalist Quanta) | answered | right | `W:Simulor` L62: "The electricity damage gained from shooting through an orb does not merge with other elements." `W:Buffing_Fields` still says "needs testing"; the weapon page beats it. | confirmed |

### 3.3 Document 02

| Id | Question (cut) | Current decision (cut) | Outcome | Decision | Answer and source | Verified 2026-12-29 |
|---|---|---|---|---|---|---|
| OQ-201 | (Closed 2026-11-24: 00 §2.4 adopted it.) Piercing Navigator: 00 §2.4 listed it under `cc_base_add` (before mods, from `W:Calculating_Bonuses`); `W:Piercing_Navigator` … | ΣCC_abs (00 §2.4 `sum_cc_abs`) | answered | right | `W:Piercing_Navigator` L27-28: "flat, applying '''after ''' mods", 10 % × (1 + 150 %) + 250 % = 275 %. `W:Calculating_Bonuses` L105 still says before; the mod's own page wins. | confirmed |
| OQ-202 | (Closed 2026-11-24: 00 E-13 and D-095 adopted `Part_dot = Part`.) Does a DoT inherit the Sonar multiplier? `W:Sonar` (revision 2026-09-25, after the U44 rework: "All … | yes: 00 E-13 `Part_dot = Part` (D-095, section 1.4 rule 3); Detect Vulnerability by analogy, UNVERIFIED (`03` … | answered | right | `W:Sonar` L25. `W:Damage_over_Time` was reworded on 2026-12-05 and still says no; the ability's own page describes the change of Update 44, so D-095 stays, flagged. For Detect Vulnerability see OQ-312. | confirmed: conflict stays; the edit of 2026-12-05 "trimmed" the old sentence, no new check |
| OQ-203 | (Closed 2026-11-24: 00 §2.4 `headcrit` adopted it.) Head-crit factor beyond {1, 2}: Juggernaut 4, Ropalolyst 0.2, Eidolon/Lephantis/Hemocyte 2 on non-head weak points, … | h = data value (00 §2.4) | answered | right | `W:Enemy_Body_Parts` L46: Juggernaut 4x, Ropalolyst 0.2x. Also: an Archon's shard is 4.5x with the crit bonus "at a value of 3x, rather than 2x" (L842); `05` needs that row. | confirmed |
| OQ-204 | Internal Bleeding / Hemorrhage / Magnetic Welt when the instance already has a rolled Slash / Magnetic | suppressed (mod pages), while Hunter Munitions stacks (its page) | answered | right | All three mod pages: no second proc "alongside any other Slash sources, such as a weapon's innate Slash" (`W:Internal_Bleeding` L28; `W:Hemorrhage` L28; `W:Magnetic_Welt` the same for Magnetic). Hunter Munitions "can stack" with rolled Slash, but not with forced Slash (its L39). `W:Seeking_Talons` L23 says the same for its own proc. | corrected: Magnetic Welt speaks of Magnetic; Hunter Munitions half added |
| OQ-205 | Order of Vigilante and Critical Promotion; does a promoted non-crit trigger "on crit" effects and Vigilante? | Vigilante on the rolled k0; promotion after; "on crit" reads the final k | partly | right | `W:Vigilante_Set` L39: "X% chance for +100% flat crit chance ''on crits''", so not on a rolled non-crit. The order against a promotion part and "on crit" triggers after promotion: silent. AC-119. | confirmed |
| OQ-206 | Do True, Finisher and Cinematic damage dilute proc weights? | excluded from the denominator | **open** | keep | Only Basmu's pulse has True damage (`W:Damage/True_Damage` L12), 10 damage per pulse. No practical effect; no test proposed. | confirmed |
| OQ-207 | How do Tau, custom "vulnerable to status chance" and Pageflight combine? | separate factors (00 §6.3) | **open** | keep | `W:Status_Effect` §Status Vulnerability names Tau and Pageflight as two sources of one "Status Vulnerability" and gives no example with both. Tau 10 stacks with Pageflight at 50 %: ×3.0 or ×2.5. Test T09. | confirmed |
| OQ-208 | Kohm: is the per-pellet division by the spool pellet count or by the modded pellet count? | spool count (data), multishot mods add pellets without further division | partly | right | The division by the spool count is stated (`W:Kohm` L30) and in the data (0.75 / 12 = 0.0625). Nothing says that multishot mods divide again; `W:Multishot` gives every projectile "an independent chance". | confirmed: 0.75 / 12 = 0.0625 |
| OQ-209 | Melee Doughty: absolute or relative bucket; quantized or unquantized share; rounding of ties; which SC (arsenal value, per-attack value with combo and heavy-only terms, … | absolute; unquantized share; half up; per attack, weapon-side SC_w of the hit (combo and heavy-only terms in, … | partly | **change** | `W:Melee_Doughty` L33-43: result "+9.7x Critical Multiplier" (absolute), "Modded Status Chance" with Weeping Wounds at 12x, share of modded (unquantized) damage, "rounded to one decimal place", stance physical bonuses count. The example recomputes: 119 × 2.2 / 312.8 × 20 % × 5.8 gives +9.7. Tau on the target: silent. AC-57. | confirmed |
| OQ-210 | Prelude of Might is two perks: Braton Incarnon (θ_P 0.50, X 3.4 / 3.3 / 3.0 / 3.0) and Furis Incarnon (θ_P 0.40, X 3.0). Are the page values current, and does the Furis … | per-weapon values from each page; both use the final CC of the instance | answered | right | Both pages are current: Braton below 50 %, 3.4 / 3.3 / 3.0 / 3.0; Furis below 40 %, +3x, "Condition is affected by the critical chance increase effect of Puncture status". | confirmed |
| OQ-211 | 1×-headshot attacks: on non-head weak points and weak spots; weak-point crit chance; which ΣHS members still apply (the page names only Deadhead) | P → 1 on every weak point (× M_son on spots); weak-point CC still applies; every ΣHS member applies | partly | right | `W:Critical_Hit` L419: a 1x weapon "will not benefit from the critical bonus, even if the headshot multiplier is raised". `W:Enemy_Body_Parts` L1013: "not affected by the Weak Point Damage stat on Rivens and most other sources", only Deadhead is named as exception. Of the spec's other members I see only Prowl that can reach a 1x weapon (assumed). | confirmed |
| OQ-212 | Each launcher pellet spawns its own explosion? Generated-pellet count for rules on "projectiles created by multishot" on MS0 > 1 weapons (Tenet Detron, MS0 10: 00 E-11 … | yes; `n_pel − 1` (pellets j ≥ 1, as 00 E-11) | partly | **change** | Tenet Detron: settled by AC-64. One explosion per projectile: only the general formula on `W:Damage/Calculation` (direct and area hit each with the full average shot). The WFCD sheet (r14, r28, r49, r167, r210) confirms the other half: explosions of hitscan shots take no multishot. | confirmed: five sheet rows read; Tenet Detron row r320 agrees with AC-64 |
| OQ-213 | Quanta example in `W:Multishot` says instances "always remain 2 per tick" while the same section says beams on one target merge | merge (CD-10) | answered | right | `W:Multishot` L21 (2021-05-06): beams of Quanta on one target are "considered a single damage instance"; it is newer than the example (2021-04-06), and `W:Continuous_Weapon` L21 agrees. | confirmed |
| OQ-214 | Internal Bleeding threshold for charge and spool weapons: FR or effective fire rate; spool state | modded FR (06 `fire_rate`), full spool | partly | right | `W:Internal_Bleeding` L34: for bows "the threshold is still depending of the Fire Rate, even if it is an hidden stat", so the stat counts, not the real cadence. Spool weapons: silent. | confirmed |
| OQ-215 | Microwave application on Nukor: every hit, per beam tick, or rolled? | forced on every instance (hand-authored) | **open** | keep | `W:Microwave` and `W:Nukor`: "can proc", no rate. Matters for the first tick only. | confirmed |
| OQ-216 | Stun: counted by CO (`W:Status_Effect` §Independent says yes; `F:addmul` §1.2 list says no); no StatusType exists | crowd-control-only here; `03` decides CO counting (proposal: STN in 00 §2.2 if counted) | **open** | keep | See OQ-310. | confirmed |
| OQ-217 | (Closed 2026-11-24: 00 D-073 now says three times.) Primary Debilitate: `W:Primary_Debilitate` says faction applies three times on its Heat/Electricity/Toxin DoT; D-073 … | trigger rule here; faction three times (00 D-073); the seed of its proc → `03` (OQ-313) | answered | **change** | Three times, now also for Slash: `W:Primary_Debilitate` L31 names "Slash, Heat, Electricity, and Toxin" (R3-QA-10). | confirmed: Slash was added on 2026-12-13 for Rend |
| OQ-218 | Does an Encumber Impact trigger Internal Bleeding; is an immune Encumber type re-rolled; do Hunter Munitions, Internal Bleeding, Welt or Seeking Talons procs count as "a … | no; dropped; no (only rolled and weapon/stance forced procs trigger it) | **open** | keep | `W:Hemorrhage` L2 says "every Impact status effect", which would include one from Encumber; nothing more. Effect: Encumber gives Impact in 1 of 13 cases. | confirmed |
| OQ-219 | Ragdoll state: duration and which forced Ragdoll procs (counts in `03` E-3.13) keep the target ragdolled; does Magnetic Welt still trigger on a discarded Impact; is a … | state model: `03` §8.10 E-3.13 (owner per 00 §7.1 and §7.2; 3 s, entered by forced Ragdoll or … | partly | right | `W:Ragdoll` L5-6: "Any status proc that rolls the Impact damage type will instead inflict no status", Hemorrhage and Internal Bleeding still trigger; bosses, Acolytes and overguarded units cannot be ragdolled. Magnetic Welt and the duration: silent. | confirmed |
| OQ-220 | Cross-stat Incarnon perks ("Base Critical Chance by +x % of current Status Chance", "Base Status Chance by +x % of current Critical Chance", inspiration changelog … | hooks: base addition computed from the other stat's final value without its own cross term, one pass … | answered | **change** | AC-168: the five perks and their buckets are on the pages. | confirmed: finding AUD-WB-22 read; two of five perk pages opened |
| OQ-221 | `ExtraHeadshotDmg` semantics (0.2, 0.5, −2) | −2 → 1× flag; positive → ΣHS except Cernos Prime (unique factor) | answered | right | `W:Primary_Deadhead` L33-34: adds to "innate headshot damage bonuses on weapons such as Kuva Chakkhurr"; Cernos Prime "is unique and stacks multiplicatively". | confirmed |
| OQ-222 | Exact f32 decode order of the CDM quantization (one ulp) | correctly rounded quotient | not relevant | – | `W:Critical_Hit` §Quantization gives the decode (code × 32/4095). The order of operations changes 1 in 10⁷. | confirmed: decode formula read |
| OQ-223 | (Closed 2026-11-24: 00 E-7 adopted it.) Overview E-7 said `Part = 1` on body hits; Meticulous Aim, body parts ≠ 1 and Sonar body spots need `P_body·(1 − ΣBP)·M_son` | E-2.10 = 00 E-7 (radial and body hits use the body part's P and h, as `05` §4.3 and its OQ-524 request) | answered | right | `W:Meticulous_Aim` L34-36, same example. The page adds a DoT rule the spec lacks (R3-QA-12). | confirmed |
| OQ-224 | Does radial damage take the weak-spot multiplier of a torso spot (`W:Sonar`: "A sonar spot on an enemy's torso will increase the damage of many AoE damage sources")? … | yes for both, when the spot is on the torso (L_σ = torso, or hit_part with T-03 = body) | partly | right | Sonar: stated (`W:Sonar` L24). Detect Vulnerability: its page says nothing about area damage. | confirmed |
| OQ-225 | (Closed 2026-11-24: adopted as T-32, 00 §6.1.) A scenario input for weak spots. For each enabled source σ (Sonar `s_son = 2 / 3 / 4 / 5 × Str` by rank; Detect … | T-32; defaults `L_σ = hit_part`, ν = 1 (E-2.10) | not relevant | – | A UI decision, adopted. | not a game claim |
| OQ-226 | Internal Bleeding threshold at exactly 2.5 (IB, Hemorrhage, Welt pages: excluded; Hunter Munitions page: "<= 2.5"); bow fire rates (IB page: Cinta 1.5; data: 0.667 on … | strict `< 2.5`; data FireRate; child uses the parent's FR | answered | right | "If the weapon's fire rate is exactly 2.5 it won't count" on three pages. Cinta: the page's 1.5 came in with "untested by me" (2024-03-24); the module's attack rows say 0.667. | confirmed: three pages; edit comment of 2024-03-24 and module 0.667 seen |
| OQ-227 | A weak spot on a head-crit head: does the crit keep the head-crit factor (h = 2) or lose it (`W:Sonar`: "Critical hits on Sonar spots will not become headcrits")? | keeps h (a spot grants no head-crit but removes none) | **open** | keep | `W:Enemy_Body_Parts` L25: nodes "retain their original body/head designation"; `W:Sonar` L19: "Critical hits on Sonar spots will '''not''' become headcrits". Read literally the second halves crits on a marked Grineer head. Test T08. | confirmed |
| OQ-228 | Does the Meticulous Aim bodyshot penalty apply to radial instances ("'Bodyshot' means anything but a headshot")? | yes | answered | right | `W:Meticulous_Aim` L36: ""Bodyshot" means anything but a headshot"; a radial hit is never a headshot (`W:Enemy_Body_Parts` L1046). | confirmed |
| OQ-229 | (Closed 2026-11-24: adopted as T-03 `part(<name>)`, 00 §6.1.) Let T-03 select any part by name (Juggernaut maw and belly, crit-promotion parts listed after the first … | T-03 `part(<name>)` | not relevant | – | A UI decision, adopted. | not a game claim |
| OQ-230 | Torid Incarnon: is "+3 Multishot on last shot" a base addition or an addition after mods; does "all multishot bonuses are increased by 60 %" scale ΣMS or the final MS? | MS0+ = 3 on the last shot; ΣMS' = 1.6·ΣMS | partly | right | In the form "all multishot bonuses are increased by 60%" (`W:Torid_Incarnon_Genesis` L67) is a statement about the bonuses, so 1.6·ΣMS. "+3 Multishot on last shot": base or after mods is not said. The spec's test stands (7.6 against 4.9). | confirmed |
| OQ-231 | Encumber "instant": do a projectile pellet and its zero-delay explosion share one Encumber proc; how long is the cooldown; in which order are simultaneous instances … | one proc per `08` proc event; pellets then children in (p, q) order | partly | right | `W:Secondary_Encumber` L29-35: "a max of '''1''' additional status effect per instant of time, similar to a very short cooldown"; explosions "only proc up to once on a single target at a time"; delayed hits roll again. The length of the cooldown is not given. | confirmed |
| OQ-232 | Primary Debilitate: which component of the combined status is added; which type if several combined statuses qualify on one instance; do Magnetic Welt's Magnetic and an … | uniform component, uniform qualifying type; yes | partly | **change** | "This arcane will only activate once per damage instance"; it works for Bind and Rend, not for Marrow (cap 8), not on capped bosses (`W:Primary_Debilitate` L32-37). The odds between the two components are not given (R3-QA-10). | confirmed: see R3-QA-10 for bosses with raised caps |
| OQ-233 | Part and target flags of `05`: does a `crit_disabled` part (Scaldra TI-92 turret) or an object target also suppress "on crit" triggers (Hunter Munitions, on-crit … | k = 0 for every rule, promotion included; ΣCC_WP still applies, only ΣWP is dropped | **open** | keep | TI-92 turret: "downgrades all hits to non-crits" (`W:Enemy_Body_Parts` L953), which fits k = 0. Triggers and Acuity's crit chance: silent. Two enemies. | confirmed |
| OQ-234 | Random-type and chance procs of `04` effects (E-2.20): Prototype Shock Coils "shots have a 20% base chance": per pellet or per shot, and is the 0.20 scaled by … | per instance (pellet, merged beam tick), fixed 0.20; uniform over ENC13 (`04` Decision) | partly | **change** | Prototype Shock Coils: "an independent second roll which also scales with all sources of improved Status Chance" (L29). The fixed 0.20 is wrong (R3-QA-03). Amanata: random "for each enemy hit", never Void or Tau; equal odds not stated. | confirmed: L29; `W:Amanata_Pressure` L29, L30 |

### 3.4 Document 03

| Id | Question (cut) | Current decision (cut) | Outcome | Decision | Answer and source | Verified 2026-12-29 |
|---|---|---|---|---|---|---|
| OQ-301 | (Crit part settled 2026-11-24: overview E-13 adopted `seed = Y·(1 + F)·G·b·c_k·Part_dot`, as `W:Damage/Calculation` lines 632-635 require.) Remaining: (1) is the … | (1) yes; (2) the oldest proc's (E-3.5) | partly | **change** | (2) Mostly gone with AC-18: "stacks from different sources form separate tick groups", so only Heat can mix. (1) Part in the seed: no example; the seed holds the crit multiplier, the weak-point factor is only named for the average. Effect at most 1 damage per tick group. | confirmed |
| OQ-302 | Heat pulse grid: anchored to the first ignition, or restarted by refreshes? Does a joining proc contribute to a pulse less than 1 s after it? | grid anchored at ignition; joins from the next pulse | **open** | keep | `W:Damage/Heat_Damage` L64: a new proc is added "onto the existing Heat DoT, while also '''refreshing''' the duration"; the pulse clock is not described. Test T12. | confirmed |
| OQ-303 | Heat strip: does re-ignition during the ramp-down continue from the current step? Which SD sets the step interval when sources differ? | continue from the current step; SD of the longest-duration proc | **open** | keep | Steps and recovery are stated (0.5 s up, 1.5 s down, both longer with status duration); re-ignition during recovery is not. Test T13. | confirmed |
| OQ-304 | Does the 4-stack cap of status-capped enemies limit Heat's pool? | yes, oldest leaves | answered | right | See OQ-008: "every status effect". | confirmed |
| OQ-305 | Frozen (E-3.11): are all 10 Cold stacks removed at the freeze? What n_COL do CO-type bonuses and Secondary Shiver see while Frozen (10, 0, or the live count of kept … | removed; 10; fresh; 0.50 | partly | right | Settled by AC-123 except one: crit damage at 10 stacks on enemies that slow but do not freeze (Demolishers). The table of `W:Damage/Cold_Damage` gives 9: +0.50, 10: "Freeze" +1.0. Test T16. | confirmed: page table read; AC-123 by the register row only |
| OQ-306 | Blast: (1) host damage at detonation: one 0.3·H hit per stack (Blast page) or nothing, the stacks being consumed into the radial (Calculation page; D-306)? (2) Is H the … | (1) one hit per stack; (2) modded-base product; (3) one per stack; (4) yes, weapon side, also at detonation | answered | right | (1), (3), (4): AC-121. (2) now too: the worked example on `W:Damage/Blast_Damage` L72 takes a gun with +210 % elements and counts the detonation as "0.3 × 100 × (1 + 0.55)^2", "Elemental Damage doesn't apply". H is the modded base. | confirmed |
| OQ-307 | Electricity and Gas tick count at fractional SD (`floor(6(1+SD))` vs ticks at 0 .. ceil(D) − 1) and at negative SD (2016 table: Tesla Chain still occurs) | floor; nullified at SD ≤ −1 | partly | **change** | `W:Damage_over_Time` (2026-12-28) now limits the lost tick: "At their base duration of 6 seconds, the last tick of Electricity and Gas falls on the very end and deals no damage". With the page's formula ⌊D⌋ + 1 a fractional duration keeps its last tick (R3-QA-04). `W:Lasting_Sting` (2021) contradicts this for Gas; the newer sentence names Gas too. | corrected: Gas follows the newer sentence |
| OQ-308 | Magnetic break proc: equal split into ticks? total factor `N/6` or exactly `1 + SD`? crit? "+1"? V_sd and M_tick? which stack's source? n before or after the breaking … | equal split; N/6; no crit; no +1; neither; newest stack's source; before; right after the breaking group, … | partly | right | `W:Damage/Magnetic_Damage` L34-40: status damage twice (×3.61), faction twice, Electricity mods count, base damage mods "'''no''' effect", duration "a final multiplier to the total damage". Crit, "+1" and timing: silent. The tick count follows OQ-307. | confirmed |
| OQ-309 | Knockdown duration; Lifted `M(c)` (`W:Lifted` line 6) or `1 + M(c)` (`W:Melee` line 690 and the 4× / 5 s caption at line 684); M(c) taken before or after the hit's combo … | 3 s; M(c) before consumption; no; yes | partly | right | Lifted: `W:Melee` L1707 "default duration of 1 second, increased by 1 additional second for each Combo Multiplier", `W:Lifted` L6 "up to 12 seconds at 12x": M(c) fits 12x, 1 + M(c) fits the first sentence. Overguard: enemies "can receive Status Effects" but ignore the crowd control, so they count. Knockdown time: silent. Test T11. | confirmed |
| OQ-310 | Does Stun count for CO (Status_Effect page) or not (CO Mechanic page)? Do weapon and stance data use "Stagger" for Impact procs? Evidence for: `W:Damage/Impact_Damage` … | no; no ("Stagger" is CC only) | partly | right | "Stagger" is not Impact: `W:Status_Effect` gives Impact `PT_KNOCKBACK` and Stagger `PT_STAGGERED` as separate rows. Stun is contradicted: that page says it "Counts as an individual status", the CO page's list leaves it out. Only 3 weapon attacks force Stun, but the stance module has 9 entries: the first heavy attack of **all daggers** (default and four stances), the aerial attacks of Cobra & Crane and Sigma & Octantis, and two Hysteria combos. Test T07. | corrected: 9 stance entries, daggers included |
| OQ-311 | Void: stacks and SD scaling; Tau: SD scaling, and whether a Tau weapon's own stacks raise its own status chance. For self-application: the in-game text "all subsequent … | one refreshing instance, SD scales; Tau SD scales and self-applies (follows the inspiration and the in-game … | partly | **change** | Void: one stack (AC-123). Duration: the only statement is `W:Point_Attraction` L27, "Not affected by Status Duration mods", and it is about that mod's own fixed 0.5 to 2 s (R3-QA-14). For other Void sources the wiki is silent; keep "SD scales", flagged. Tau on itself: IGT-06. | corrected: change limited to Point Attraction |
| OQ-312 | (Sonar settled 2026-11-24: overview D-095 adopts `W:Sonar` lines 25-26, DoTs inherit Sonar spots.) Remaining: do Detect Vulnerability spots carry into the DoT too (by … | yes; no (the host tick uses Part_dot only, §12) | partly | **change** | Both halves go against the spec (R3-QA-01, R3-QA-02): Detect Vulnerability is named as **not** entering DoTs; Electricity and Gas ticks "are able to double-dip the Sonar effect" (`W:Sonar` L26). The first half is the weaker one: no test since Update 44. | confirmed: both quotes; first half with low confidence |
| OQ-313 | (Faction count settled 2026-11-24: overview D-073 says three times.) Remaining: what seeds a Primary Debilitate proc, whose extra hit deals 0 damage? | `S_p = S_i·(1 + F_i)` from the inducing instance, X_p of its own type, no "+1" (§9.8) | **open** | keep | `W:Extra_Hit` L138: "a 0-damage Extra Hit that applies a guaranteed status effect"; the seed is not described. The spec's TV-03-40 is the test. | confirmed |
| OQ-314 | Puncture cap on non-VIP overguarded enemies (Evensong page implies 4); Kuva Lich Impact cap after U33.6 | 5; 5 | answered | **change** | Tested 2026-12-29 (`W:Damage/Puncture_Damage`, edit comment): "in game, both an enemy with Overguard and a VIP (Lech Kril) take 5". The spec's 5 is right, against `W:Evensong` L46 (4). The spec's cap of 3 is for a VIP **with** overguard, which was not tested; the current page has no such limit (R3-QA-06). Impact on a Lich has no damage effect. | corrected: the exact case of the cap is untested |
| OQ-315 | (Settled 2026-11-24: overview §6.3 added `heatInheritFaction`, F_inh, default 0, and D-028's compat flag.) T-26 `heatInherit`: should it carry the external source's … | F_tick,p = F_inh with T-26 set (§10.3) | not relevant | – | A UI decision, adopted; the game rule is sourced. | not a game claim |
| OQ-316 | Which non-mod elemental sources scale their element's DoT: Violet shard Electricity, riven or spliced Gas, custom `heatAdd`, Fireball Frenzy, Conductive Sphere field … | all yes except buffing-field elements | partly | right | Fireball Frenzy "'''does''' contribute to DoT" (`W:Fireball_Frenzy` L30); a riven's spliced Gas counts (`W:Damage_over_Time` L174); Conductive Sphere's element does not (L26, "bug"). Violet shard: silent; by the general rule yes. | confirmed |
| OQ-317 | Do several Emerald shards add their Corrosive cap bonuses (14-stack text) and do they raise a status-capped enemy's cap of 4 to 6 or 7 per shard? | additive; yes | answered | right | `W:Primary_Debilitate` L37: "using two Tauforged Emerald Archon Shards to increase the cap of Corrosive back to 10" on bosses: 4 + 3 + 3. `W:Status_Effect` L230: one shard, 4 to 6 (that sentence is by the editor of section 1; L37 is not). | confirmed |
| OQ-318 | Bubonico alternate-fire "+9 s pre-mods" status duration: what is it added to? | not modelled | answered | **change** | `W:Bubonico` L49-50: "Explosion has an innate '''+9s''' status duration bonus ... applied '''before''' other percentage sources"; edit comment "Time bonus is additive". D = (D0 + 9)·(1 + SD) (R3-QA-09). | confirmed |
| OQ-319 | Vauban passive and Mecha Empowered on status damage: does each damage calculation (the proc-creating hit and each tick) test the condition, so that a proc applied while … | per-calculation: seed dip from the hit, tick dip M_tick at each tick | partly | right | `W:Vauban/Abilities/Passive` L17: applied before, "the damage bonus will apply only once. Similarly, the damage bonus ... is lost should the enemy no longer be incapacitated". "Similarly" points to losing one of the two dips, as the model does; not certain. | confirmed |
| OQ-320 | Do Sisters of Parvos and Technocyte Coda have a global cap of 4 for every status (no cached page says so; the U27.3 note covers Kuva Liches only)? | yes (as `05` data) | answered | right | `W:Sisters_of_Parvos/Gameplay` L34 and `W:Technocyte_Coda/Gameplay` L11: "they can only receive up to 4 stacks of any status effect" except Impact. The spec's "no cached page says so" is wrong. See `round3-enemies.md`. | confirmed |
| OQ-321 | (Modelling settled 2026-11-24: overview §4.1 adopted the per-view split.) Overguard-dependent caps (Cold 4, no Frozen, VIP Puncture 3) and the overguard ragdoll immunity … | `overguard` view `og_present = true` (spawn state), `health`, `armor`, `shield` views `false`, each view its … | not relevant | – | A choice of our views; the game rule (Cold 4 under overguard) is sourced. The VIP part follows OQ-314. | not a game claim |
| OQ-322 | (Symbol settled 2026-11-24: overview §2.4 and E-15 now write `heat_strip(k_h)`.) Heat strip after the episode: the strip persists through the 6 s ramp-down with no Heat … | no presence gate (§8, E-3.8) | answered | right | `W:Damage/Heat_Damage` L98: armor returns "every 1.5 seconds for 6 seconds". `W:Status_Effect` was brought into line on 2026-12-29. | confirmed |
| OQ-323 | (Settled 2026-11-24: overview §2.4, §3.1a and CD-06 carry `status_dur_type[s]`.) Per-type status duration: Ash's passive (+50 % Slash duration, additive with SD) needs a … | SD_s defined here (§5) | answered | right | Ash: +50 % duration, Slash only (`W:Universal_Weapon_Bonuses` §Status Duration). | confirmed |
| OQ-324 | Status-damage vulnerability V_sd: are Burning Hate, Pageflight and the custom `vuln_status_damage` one additive group (Burning Hate and Pageflight are, per … | one additive group, snapshotted at creation; not on the break proc | answered | right | `W:Burning_Hate` L32-34: "additive with Dante's Final Verse - Pageflight's Status Damage increase", only for procs "dealt '''after''' the vulnerability is applied". The custom stat is ours; the break proc is not named. | confirmed |
| OQ-325 | Harmony DoT detonation (E-3.14): one damage instance per DoT instance or one per status or one in total? "+1" once per remaining tick or once per instance? Remaining … | per instance; per remaining tick; current pool; yes; yes | partly | right | `W:Harmony` L11-12, L29: full damage of all ticks, statuses removed, the heavy's own procs included. `W:Damage_over_Time` L186 to L190 lists Harmony among effects that make DoTs "apply all of their damage ticks in a single damage instance", and the in-game text says "into a single instance" (`W:Harmony` L3): against one instance per tick, silent on one per status or one in all. It matters for rounding and per-hit caps only. | corrected: second source added |
| OQ-326 | Ragdoll state (§8.10): duration, and whether it removes Impact stacks or Knockdown (ownership settled 2026-11-24: overview §7.1 and §7.2 make `03` the owner, `07` OQ-734) | 3 s; no | **open** | keep | No page gives a duration (`W:Ragdoll`, `W:Status_Effect`). | confirmed |
| OQ-327 | Does M_OG (Secondary Fortifier) multiply DoT ticks and Blast hits that land on overguard? (Overview E-13 now applies M_OG,p on every type, Slash included, as `05` E-5.17 … | yes, the proc's own M_OG,p, not inherited by Heat procs | answered | right | `W:Secondary_Fortifier` L37-39: "DoTs will also steal Overguard"; the extra damage "is not inheritable and is dynamically applied". | confirmed |
| OQ-328 | Electricity and Gas consolidation: "same pulse" = identical landing time (this model) or a shared per-target pulse clock as Heat has? Are Magnetic-break instances … | identical time; not consolidated | answered | **change** | AC-18: "tick on a shared pulse, but stacks from different sources form separate tick groups". A break proc has its own group only if its source counts as different. | confirmed |
| OQ-329 | Do procs discarded for immunity or nullified by SD ≤ −1 fire on-proc triggers (status-triggered arcanes and mods)? | no (not delivered, §6.4) | **open** | keep | Silent. Matters only for immune targets and for builds at −100 % status duration. | confirmed: nothing found |
| OQ-330 | Do range falloff Φ(d) and bow charge scaling (G_F members) carry into DoT seeds? | yes, through Y | partly | right | `W:Damage_Falloff` does not mention status damage, but `W:Larva_Burst` L33 does for an ability's explosion: "Damage falloff will reduce the explosion damage received by far away enemies, and thus the DoT damage from the resulting Toxin procs" (added by verifier). Weapon range falloff and bow charge: by analogy only. At half damage 18 against 35 per Slash tick from a hit of 100. Test T05. | corrected: open → partly |
| OQ-331 | Does Gas replacement at the cap cancel the replaced cloud's pending ticks? Does a cap that drops (overguard returning) remove existing stacks? | yes; no | partly | right | "Any instances after the 10th will replace the oldest instance" (`W:Damage/Gas_Damage` L44); a replaced cloud cannot go on ticking under that wording. A falling cap: silent. | confirmed |
| OQ-332 | Heat procs from extra hits (E-14): does Heat inherit override E-14's tick-level elemental and faction factors when the proc joins an episode? | yes (inherit wins) | answered | right | `W:Damage/Heat_Damage` L88: "ALL sources of Heat status can benefit from Heat inherit, even sources like Warframe abilities or Companion precepts". | confirmed |
| OQ-333 | (Settled 2026-11-24: overview D-037 and T-16 adopted it.) Saryn's passive applies to every status of Saryn's weapons, not only to Toxic Lash procs | +0.25 SD on every proc of the build when Saryn is the frame; T-16 implies it (§5) | answered | right | `W:Universal_Weapon_Bonuses` §Status Duration: Saryn's passive 25 %. | confirmed |
| OQ-334 | Event order of derived instances: radial child instances of the same shot after all its pellets, as instances of S (n_j, no sibling debuffs)? | yes | **open** | keep | Silent. Changes the CO count of the first shot only. | confirmed |
| OQ-335 | (Settled 2026-11-24: the overview adopted (1) to (5), and §3.8 step 6 now prints 343.787408, the k = 1 tick with c_k in the seed.) Overview edits proposed by this … | adopted | not relevant | – | Editing notes for 00, all adopted. | not a game claim |
| OQ-336 | External statuses (T-43, §6.3): with external Cold, does Frozen remove the external stacks and how many own stacks remain after thaw? With external Blast, do external … | Frozen removes own stacks only, `min(3, cap_COL − N_ext,COL)` own thaw stacks; external Blast counts and … | not relevant | – | Rules for a user input; the Heat part is backed by L64 ("refreshing the duration of all previous stacks"). | confirmed: L64 read |

## 4. Decisions marked UNVERIFIED without a question id

The other 189 marks belong to a question of section 3 or of another document. "U-03-172" is line 172 of document 03.

| Id | Decision | Outcome | Answer and source | Verified 2026-12-29 |
|---|---|---|---|---|
| U-00-33, -150, -907 | definitions of the word | not relevant | – | confirmed |
| U-00-233 | split of the Incarnon flat | open | OQ-101 | confirmed |
| U-00-296, U-03-615, -616, -1212 | Frozen and `cold_cd(10)` | partly | OQ-305 | confirmed |
| U-00-445 | sampling rule of procs | partly | OQ-003 | confirmed |
| U-00-455 | place of `M_cdf` | partly | OQ-016 | confirmed |
| U-00-607 | "+1" by a single editor | answered, right | OQ-023; the text was revised by the same editor on 2026-12-14 and is still there | confirmed |
| U-00-629 | no "+1" for procs of extra hits | open | The page gives the "+1" to "weapon-generated" procs and does not name extra hits. Effect at most one damage unit per tick group. Belongs to `04` OQ-413 | confirmed |
| U-00-982 | hits spread evenly inside a melee combo | open | No page has hit times. Effect on averages: none | confirmed |
| U-00-1233 | choice of metric | not relevant | our definition | confirmed |
| U-01-248, -932 | converted physical damage adds to the target type | partly, right | A case exists now: Ruvox's form converts 100 % of Impact to Puncture (`W:Ruvox` L17, L54; AC-34). That the sum is added is not said | confirmed |
| U-01-371 | form of exalted model 2 | answered, right | OQ-109, R3-QA-16 | corrected: was open |
| U-01-1057, -1097 | old review notes | not relevant | their tags are already withdrawn | confirmed |
| U-02-198 | Shotgun Vendetta adds to other multishot | open | `W:Shotgun_Vendetta` has no note on stacking; the general rule (`W:Calculating_Bonuses` L88) says percent bonuses of one kind add | confirmed |
| U-02-955 | Secondary Cryogenic: once per hit with Puncture | open | `W:Secondary_Cryogenic` does not say. Its Cold lasts longer with the weapon's status duration (L35) | confirmed |
| U-02-1184 | each launcher projectile explodes | partly, right | OQ-212 | confirmed |
| U-03-172 | Void status: longer with status duration; one stack | **change** for Point Attraction only | R3-QA-14 | corrected |
| U-03-175 | Knockdown lasts 3 s | open | OQ-309 | confirmed |
| U-03-649 | how Microwave is applied | open | OQ-215 | confirmed |
| U-03-1043 | host damage of a Blast detonation | answered, right | AC-121 | confirmed |
| U-03-1296 | Impact lasts 6 s | answered, right | `W:Status_Effect` L43, `W:Damage/Impact_Damage` L23; also AC-119 | confirmed |

- Verification: confirmed (2026-12-29): own scan finds the same 216 lines and the same 27 without a question id within two lines.

## 5. Findings

### R3-QA-01 Detect Vulnerability must not enter DoTs

- Severity: major
- Spec location: 03 §9.1 (E-3.4), §9.2, §18 (OQ-312); 00 E-13, D-095; 02 §4.5
- Spec says: a Detect Vulnerability spot multiplies the DoT "by analogy" with Sonar.
- Evidence (stated): `W:Damage_over_Time` §DoT Damage Scaling: "Natural Body Part Multipliers apply, but the damage bonuses from Sonar and Detect Vulnerability do not" (reworded 2026-12-05). `W:Damage/Slash_Damage` L60: "weakspots generated by Sonar or Detect Vulnerability only increase the initial hit, not the DoT" (2019, edit comment "tested and inversely added note").
- Against: Update 44 converted the precept "so it matches Banshee's updated Sonar" (`W:Detect_Vulnerability` §Patch History), and for Sonar the ability's page says since 2026-09-25 that DoTs are now affected.
- Proposed rule: `Part_dot` = Part without `s_dv`; keep `s_son` in it (D-095). Flag it and offer a switch. No page says that this precept reaches DoTs, so ruling R-F leaves no other default.
- Confidence: low to medium. Test T01, high priority.
- Verification: confirmed as the default under the source rules, with lower confidence (2026-12-29): the three quotes and the patch note read. No page says that the precept enters DoTs, one current page says it does not. But the edit of 2026-12-05 only "trimmed" an older sentence whose Sonar half the project already rejects (D-095); the "tested" of the Slash page is from 2019; and the editor of the Sonar page explains the change by the hit's damage now being the base of the DoT, which would hold for a spot of the same kind. Keep the switch. Whether an Electricity or Gas tick that lands on the marked part takes the 2.75 itself is not stated either.

### R3-QA-02 Electricity and Gas ticks take the hit part's bonuses a second time, Sonar included

- Severity: major
- Spec location: 03 §12, §18 (OQ-312); 00 OQ-025; register AC-119
- Spec says: the host's tick "uses the inherited Part_dot and nothing more, so headshot bonuses and a Sonar spot count once".
- Evidence (stated): `W:Sonar` L26: "AoE DoTs (Electricity, Gas, and the 10-stack / on-death portion of Blast) are able to double-dip the Sonar effect, as their base damage will be increased by the resulting proc, and then further increased by hitting a body part affected by Sonar". `W:Primary_Deadhead` L41 has the same for headshot bonuses with a number (1.69x). `W:Damage/Electricity_Damage` L49: the tick "is able to hit heads and other body parts by itself", at 1x.
- Proposed rule: an ELE or GAS tick on the host is a hit of its own on the same part with P = 1 and h = 1: multiply by `(1 + ΣHS)` on a head, and by `M_son` when the part is marked. Extend AC-119 with the Sonar half. That the tick lands on the part that was hit is assumed (the Deadhead page implies it for heads). Blast's radial does not touch the host.
- Confidence: medium-high that it happens; medium for the part. Test T02.
- Verification: confirmed (2026-12-29): `W:Sonar` L26 (added 2026-09-25), `W:Primary_Deadhead` L41, `W:Damage/Electricity_Damage` L49 and the same sentence on `W:Damage/Gas_Damage` read; T02 recomputed (50.5, 250.5, 1,252.5). The spec knows the sentence (EC-03-29) but reads it as "on other enemies"; the page does not limit it so. The factor is M_son, so it is higher than 5 with more nodes or Strength.

### R3-QA-03 The 20 % of Prototype Shock Coils scales with status chance

- Severity: major (one weapon)
- Spec location: 02 §4.7.2 (E-2.20), §8.2 (OQ-234); 04 §5.3
- Spec says: a fixed 0.20 per instance, "not scaled by SC".
- Evidence (stated): `W:Prototype_Shock_Coils` L29 (2026-08-28): "The status chance added by this augment is an independent second roll which also scales with all sources of improved Status Chance."
- Proposed rule: chance `0.20·(1 + ΣSC_rel) + ΣSC_abs`, times `M_sc`. "All sources" would include the flat ones and Tau; that reading is assumed.
- Confidence: high for percent bonuses, medium for the rest.
- Verification: confirmed (2026-12-29): L29 read, edit of 2026-08-28 without a comment; the card says "20% base chance"; 0.2 × 3 = 0.6.

### R3-QA-04 Electricity and Gas get their last tick when the duration is not a whole number of seconds

- Severity: major
- Spec location: 03 §5 (E-3.1), §7.3, §13, §18 (OQ-307); 00 CD-06; test IGT-34
- Spec says: `floor(6·(1 + SD))` ticks for every DoT.
- Evidence (stated): `W:Damage_over_Time` gives "Total Ticks = ⌊Tick Rate × (Duration − Delay Time)⌋ + 1" with a worked example, and says since 2026-12-28 23:53 UTC "At their base duration of 6 seconds, the last tick of Electricity and Gas falls on the very end and deals no damage, so 6 of their 7 ticks do". The first audit left this open (AUD-DE-04) because the page then said "last tick deals no damage" without a limit. That limit is now there.
- Against, for Gas: `W:Lasting_Sting` L38-43 lists Gas among the effects whose number of ticks grows, and says +100 % and +110 % do not differ "due to status duration always rounding down".
- Proposed rule: `N = ceil(6·(1 + SD) − ε)` for ELE, GAS and the Magnetic break proc, flagged. Slash, Toxin and Heat unchanged. (Corrected by verifier: the draft kept Gas at floor. The new sentence names both statuses and is five years newer than the note on `W:Lasting_Sting`, so R-F (c) gives Gas the same rule. The register, section 4.1, row AUD-DE-04, decided Gas for floor on the older text; the manager has to reopen it, and IGT-34 has to count Gas too.)

| Status duration | +30 % | +45 % | +55 % | +90 % |
|---|---|---|---|---|
| Electricity and Gas, spec | 7 | 8 | 9 | 11 |
| Electricity and Gas, new | 8 | 9 | 10 | 12 |

- Confidence: medium for Electricity, low to medium for Gas. The sentence comes from the editor named in section 1 and cites the table on the page, not a test. No page has a fractional example for these two; the result follows from the formula. IGT-34 decides it.
- Verification: corrected (2026-12-29): formula, sentence and the page's 3.4 s example (7 ticks at 2 per second, first at 0 s) read; tick table recomputed, no difference. Gas now follows the same rule.

### R3-QA-05 A conditional element keeps its place in the combine order while it is inactive

- Severity: minor
- Spec location: 01 §4.10.1, EC-01-53, §9 (OQ-118)
- Evidence (stated): `W:Proton_Snap` L37, quoted in OQ-118.
- Proposed rule: the position of an element is the first slot that holds a mod of that element, active or not; its amount counts only while active. An element without any active amount takes no part.
- Example: Proton Snap in slot 0, North Wind in slot 1, Molten Impact in slot 2, a Toxin mod in slot 3. Inactive, today's rule gives Blast and Toxin; the page's rule gives Viral and Heat in both states. TV-01-28 (no other Toxin mod) stays as it is.
- Confidence: medium (one mod page; other conditional elements assumed alike).
- Verification: confirmed (2026-12-29): L36 and L37 read. The page adds the case of "a weapon with innate Toxin damage": the innate Toxin then sits at Proton Snap's slot, active or not. The rule above covers this, since the innate amount is active.

### R3-QA-06 The Puncture cap of 3 on VIP enemies with overguard is doubtful

- Severity: minor (no enemy is flagged `vip` today)
- Spec location: 03 §6.1 (E-3.2), EC-03-16, OQ-314, OQ-321; 00 CD-07; 05 §4.4, OQ-515; 08 §4.5
- Evidence (tested): edit of `W:Damage/Puncture_Damage`, revision 2839201, 2026-12-29: "Removed the limit of 3 stacks I added in my last edit: in game, both an enemy with Overguard and a VIP (Lech Kril) take 5".
- Limits: the comment does not describe a VIP **with** overguard, which is what the Update 36 note speaks of. The current page gives 5, and 6 with four mods (AC-20).
- Proposed rule: no special cap for `vip` by default (5 with or without overguard), flagged. The line of E-3.2 (`og_present` and `vip`) is exactly the case the Update 36 note names ("instead of the intended 3") and the test did not cover; the current page, whose editor took the limit off again, beats the old note under R-F (c). OQ-515's VIP list is then not needed. The same edit comments say that Lech Kril has no general limit of 4, which supports the spec's rule for ordinary bosses (`05` OQ-531).
- Confidence: high for a cap of 5 on ordinary overguarded enemies and on a VIP without overguard; low for a VIP with overguard.
- Verification: corrected (2026-12-29): edit comments of revisions 2839199 and 2839201, the page and its Update 36 note read. The draft said that the cap "does not exist"; the test does not show that.

### R3-QA-07 Two more enemies whose shields stop Toxin

- Severity: major against these enemies
- Spec location: 05 §10.2 (E-5.15); 00 D-050, OQ-029
- Evidence (stated): Sisters of Parvos and Shadow Stalker, quotes in OQ-029. The first is also R3-EN-07.
- Proposed rule: `toxin_blocked = absorb` for both; the Shadow Stalker entry flagged, since the sentence is from 2015. Drop the plan to scan infoboxes for `protoshield`: it marks the Proto Shield class removed in Update 36, and Alad V, The Sergeant and Corrupted Nullifier carry it.
- Confidence: high for the Sister, low to medium for Shadow Stalker.
- Verification: confirmed (2026-12-29): both lines read (Sister: added 2024-05-01; Shadow Stalker: present since 2015-12-22, before the rework of enemy shields). A search of the cache for other shields that Toxin does not pass found only Treasurer and Hound. The infobox field is on dozens of pages and usually holds an amount of shield (Alad V 1,500, The Sergeant 1,000, Corrupted Nullifier 150).

### R3-QA-08 The first hit of a beam is not at the start value

- Severity: minor
- Spec location: 06 §7.1 (E-6.15); 00 D-078, OQ-013; register AC-78; test IGT-77
- Evidence (tested): `W:Continuous_Weapon` L21, revision 2839259 of 2026-12-29 by another editor: "12 of 34 damage with an unmodded Kuva Nukor".
- Calculation: 34 is 21 × 1.6 = 33.6 (a 60 % progenitor bonus, assumed). A shown 12 means 34.2 % to 37.2 % of full damage. A start of 20 % after 0.1 s gives 33.3 %, shown as 11, so the page's own explanation does not quite fit; 20 % after 0.11 to 0.13 s fits, and so does the weapon page's 30 % after 0.04 to 0.06 s. A first hit exactly at 20 % or 30 % would show 7 or 10 and is ruled out.
- Proposed rule (corrected by verifier): the first tick has the level `s + (1 − s) / (0.6·FR)` with s = 0.20, as in R3-AMP-12. For Kuva Nukor use this instead of the 0.30 of AC-78: it gives 11.2 against the 12 read, while a start of 0.30 with one interval gives 14.0 and 0.30 as the first tick gives 10.1. A tested reading beats the untested page value (R-G). For the other beams of AC-78 follow R3-AMP-12: take the page value as the level of the first tick and do not add the interval to it.
- Confidence: medium; one reading, target not named. Effect only in the first 0.6 s.
- Verification: corrected (2026-12-29): revision 2839259 (editor Niconator666, "tested with an unmodded Kuva Nukor"), base 21, 10 ticks per second and all products recomputed. The draft's rule (one interval on top of the AC-78 value) gives 14 and contradicts the reading it rests on.

### R3-QA-09 Bubonico's explosion adds 9 seconds to its statuses

- Severity: major (Bubonico and Coda Bubonico)
- Spec location: 03 §5, §18 (OQ-318); 02 §4.10
- Evidence (stated): `W:Bubonico` L49-50; `W:Coda_Bubonico` L14, L58. Edit comment of 2022: "Time bonus is additive. This is relevant for radiation, which has a base duration of 12s instead of 6s."
- Proposed rule: a per-attack field `status_dur_flat` = 9 on the radial attack; `D_s = (D0_s + flat)·(1 + SD + SD_s)`. Viral lasts 15 s, a Heat, Toxin or Slash proc has 15 ticks, 28 with +90 %. How it acts on Blast's fuse and on Frozen is not said.
- Confidence: high.
- Verification: confirmed (2026-12-29): both pages and the edit comment read; 15 and 28 ticks recomputed. Only the explosion (Viral 143) has it, not the direct hit of the burst (Impact 9). `W:Status_Effect` §Sources of Status Duration says "+9s pre-mods".

### R3-QA-10 Primary Debilitate reaches the Tau combinations and Slash

- Severity: major
- Spec location: 02 §4.7.5 (E-2.17b), §8.2 (OQ-217, OQ-232); 03 §9.8; 00 D-073
- Spec says: only elemental pairs trigger it; faction three times on Heat, Electricity and Toxin.
- Evidence (stated): `W:Primary_Debilitate` L31 (faction three times on "Slash, Heat, Electricity, and Toxin"), L35-36: it does not work on bosses with a lower cap, nor "on Marrow due to this status being capped to 8 stacks", and "will still work as expected for Bind and Rend".
- Proposed rule: add Bind (Impact or Tau) and Rend (Slash or Tau) to the set SE of E-2.17b; Marrow never qualifies; a target capped at 4 does not, except for Corrosive when two Tauforged Emerald shards raise its cap to 10 (L37). Slash from it takes faction three times. The components follow from the arcane's text ("one of the base Status Effects it is composed of"); the edit of 2026-12-13 says "you can now create Slash with Debilitate if you run Rend damage".
- Confidence: high for the triggers and for Slash from Rend, medium for the odds. The register has no row on this arcane.
- Verification: confirmed (2026-12-29): L31 to L37 and the module text read; `W:Damage/Tau_Damage` L25 to L27 for the parts; no row for the arcane in the register. `W:Extra_Hit` L139 still names only Heat, Toxin and Electricity (older). Exception for Corrosive added.

### R3-QA-11 Proton Snap's status chance is flat

- Severity: major
- Spec location: 04 §5 (row "Proton Snap", L1239); 02 §4.6 (E-2.11)
- Spec says: `SC_rel +0.50`.
- Evidence (stated, with an example): `W:Proton_Snap` L29-31: "Total Status Chance = Base Status Chance × (1 + Normal Status Chance Mods) + Proton Snap"; Galatine at 2.0x combo: 20 % × (1 + 90 % + 40 %) + 50 % = 96 %. The spec gives 56 %.
- Proposed rule: move it to `ΣSC_abs`. It also gives status to attacks that have none (L33), and a stance's status multiplier does not multiply it (L34-35). The rifle mod Proton Jet does add to other mods (`W:Proton_Jet` L30); its row is right.
- Confidence: high.
- Verification: confirmed (2026-12-29): formula, example and the stance rule (L34, L35) read; 96 % and 56 % recomputed. `04` L1239 still says SC_rel.

### R3-QA-12 Meticulous Aim lowers DoTs twice

- Severity: minor (Vulkar and Vulkar Wraith)
- Spec location: 02 §4.5 (ΣBP); 03 §9.2, §9.4
- Evidence (stated): `W:Meticulous_Aim` L37 (2025-05-25): "The -45% bodyshot damage is always applied ''twice'' to Slash, Heat, Toxin, and Blast, but will not apply to Electricity or Gas if they are from a headshot."
- The spec half knows this: `02` EC-02-43 says "applied twice to Slash, Heat, Toxin, Blast DoT (→ 03)", but `03` has no rule for it (added by verifier).
- Proposed rule: a tick factor of 0.55 on Slash, Heat, Toxin and Blast from this weapon; on Electricity and Gas only when the hit was not a headshot. After a headshot the first factor is not there (assumed), so those ticks take 0.55 once; read literally ("always applied twice") they would take 0.3025.
- Confidence: medium.
- Verification: corrected (2026-12-29): L37 read; the gap is in `03` only, and the headshot case has a second reading.

### R3-QA-13 The test proposed for OQ-004 cannot work

- Severity: minor
- Spec location: 00 §8 (OQ-004)
- Evidence: the test says that any Impact proc from Nagantaka Prime disproves weights from quantized values. Both fire modes of Nagantaka and Nagantaka Prime have a **forced** Impact proc (`Module:Weapons/data/primary`, `ForcedProcs = { "Impact" }`; `W:Internal_Bleeding` L46). A scan of all primary, secondary and melee attacks found no other attack with a type below 1/64 of its damage.
- Correction: use test T14.
- Confidence: high.
- Verification: confirmed (2026-12-29): own scan of all primary, secondary and melee attacks: the only types below 1/64 are Impact on the two fire modes of Nagantaka (1.01 %) and Nagantaka Prime (0.98 %), all four with a forced Impact proc.

### R3-QA-14 The Void status of Point Attraction is not lengthened by status duration

- Severity: minor (changes only how long Void counts for Condition Overload)
- Spec location: 03 §4.1 (row VOI), §5, §8.8, §18 (OQ-311)
- Evidence (stated for one source): `W:Point_Attraction` L27: "Not affected by Status Duration mods such as Lingering Torment or Hunter Track". The table of `W:Status_Effect` §Status Duration does not list Void.
- Proposed rule: Bullet Attractor from Point Attraction lasts 0.5 / 1 / 1.5 / 2 s by rank, not 3 s, and does not scale. For every other Void source keep the spec's "SD scales", flagged.
- Confidence: high for the mod; the wiki is silent on the rest.
- Verification: corrected (2026-12-29): the draft carried the sentence over to all Void procs. It is about a mod with its own fixed duration. The table on `W:Status_Effect` leaves out Void, but Tau as well, so the gap proves nothing.

### R3-QA-15 Marks that can go, and sentences that are no longer true

- Severity: minor
- Remove UNVERIFIED from: D-028 and OQ-006, OQ-007, D-053 for DoTs (OQ-008), D-077 (the value 10), D-080 and E-6.5, OQ-017, D-016 (OQ-018), OQ-019, D-025 ("+1"), OQ-026, OQ-027, OQ-109 (D-104, BP-10; added by verifier), OQ-114, OQ-117, OQ-124, OQ-204, OQ-210, OQ-213, OQ-221, OQ-228, OQ-304, OQ-317, OQ-320, OQ-322, OQ-324, OQ-327, OQ-332.
- Correct: 03 §6.1 "no cached page states a global cap" for Sisters and Coda (it does, OQ-320); 00 OQ-008's row; `W:Damage_over_Time` "disagrees on scaling" of Blast in D-034 (no longer).
- `W:Damage/Calculation` was revised on 2026-12-28: its worked examples use +180 % for Piercing Caliber and Maim now (Nagantaka Prime 962.3 instead of 951.5). TV-01-03 uses 1.2; its arithmetic is right, the value is that of before Update 45.
- By-product for document 06: magazines round to the nearest whole number, tested on 2026-12-29 (`W:Ammo` edit comment: Lex Prime 10.4 fires 10 shots, 12.8 shows 13 in the Arsenal). By the editor of section 1. `06` §5.5 can drop the conflict with "rounded up".
- Confidence: high.
- Verification: confirmed (2026-12-29): the difference between revisions 2831612 and 2839192 read (962.3125 against 951.5); the comment on `W:Ammo` read; OQ-109 added.

### R3-QA-16 The exalted Strength form `m·Str − 1` is stated on the wiki (added by verifier)

- Severity: minor (the spec's rule is right; its mark and a planned test go)
- Spec location: 01 §4.3 (model 2), §7 (D-104), §9 (OQ-109); 10 BP-10 (level `guess`); register AC-55
- Evidence (stated, with a number): `W:Neutralizer` L28: "Neutralizer can reach 0 damage if Cyte-09's Ability Strength is 12% or less and the weapon is equipped with Vile Acceleration. This is because Neutralize's Damage Multiplier is subtracted by 1 before being added to the weapon's Weapon Damage bonus, thus giving a real Damage Multiplier of -0.85 at 12% Strength."
- Calculation: 1.25 × 0.12 − 1 = −0.85; 1 − 0.85 − 0.15 = 0. With `m·Str` the result would be 1.00, not 0.
- Proposed rule: no change of E-1.1; level `stated` for Neutralizer, `inferred` for Lizzie and Corecracker, whose pages use the same words. Close OQ-109.
- Confidence: high for Neutralizer, medium-high for the other two.
- Verification: added by the verifier; not checked by a second person.

## 6. In-game tests

Tests that exist already stay as they are: IGT-01 (OQ-001), IGT-06 (OQ-311), IGT-13 (OQ-009), IGT-15 (OQ-011), IGT-33 (OQ-106), IGT-34 (OQ-307, now more important), IGT-57 (OQ-212), IGT-82 (OQ-104). The tests written in the question tables of 01 and 02 for OQ-119, OQ-122, OQ-230 and in 03 for OQ-313 (TV-03-40) still fit.

Unless noted: Simulacrum, one unarmored target that is neutral to the damage used, no mods but those named, non-critical body hits, numbers as shown on screen. "Base 100" is an example; scale it to the weapon.

| Test | Question | Setup | Expected under each reading |
|---|---|---|---|
| T01 | OQ-312, Detect Vulnerability | Helios with the precept at rank 5. Weapon with base 100 that forces Slash. Hit the marked part (1x) and read the ticks | not in the DoT: hit 275, ticks 35. In the DoT: ticks 97 |
| T02 | OQ-312, double dip | Sonar rank 3, 100 % Strength, base 100, Electricity proc on the marked body part; read the ticks on that enemy | not at all 51; once 251; twice 1,253. With Slash instead: 175 (in the DoT) or 35 |
| T03 | OQ-101, OQ-102 | Furis Normal Attack (3 / 14 / 3), perk +28. (a) Primed Heated Charge only. (b) no mods, on Corpus flesh (Puncture ×1.5) | (a) elements on base with flat 127.5; on the old base 81. (b) proportional split 64.5; even split 60; all into Puncture 69 |
| T04 | OQ-109 (check only; `W:Neutralizer` gives the first form) | Neutralizer, Serration, body hit, 100 % and 200 % Strength | m·Str − 1: 739.5 and 1,058.3. m·Str: 994.5 and 1,313.3 |
| T05 | OQ-330 | Base 100 with a falloff to 50 %, forced Slash, once near and once beyond the falloff end | falloff in the DoT: ticks 35 and 18. Not: 35 and 35 |
| T06 | OQ-020 | Weapon with one physical type, base 100, Serration, Phoenix Talons on | scaled by Serration 344.5; flat 295 |
| T07 | OQ-216, OQ-310 | Condition Overload, stance Cobra & Crane or Tatsu's souls: stun, then hit at once, no other status | Stun counts: ×1.8. Not: ×1.0. The stance entry also gives Impact; use the souls |
| T08 | OQ-227 | Grineer head (3x) marked by Sonar ×5, base 100, crit 2.0×, one yellow crit | head-crit kept 6,000; lost 3,000 |
| T09 | OQ-207 | Weapon at exactly 100 % status, one element; target with 10 Tau stacks and Pageflight at 50 %; count procs over 50 hits | multiplied 3.0 per hit; added 2.5 |
| T10 | OQ-016 | Weapon with crit 2.0×, base 100, crit chance 100 to 200 %, through one Electric Shield (its +50 % Electricity counts; compare white hits through the shield); orange crits | factor on the multiplier: 7× the white number; factor on the whole crit: 6× |
| T11 | OQ-309, OQ-326 | Condition Overload; force a Knockdown, a Lifted (combo 1x and 4x) and a Ragdoll; hit every half second | the time at which ×1.8 falls to ×1.0: Knockdown 3 s?; Lifted 1 and 4 s, or 2 and 5 s. For Ragdoll: the time after which Impact icons appear again |
| T12 | OQ-302 | Two Heat procs with different seeds (100, then 300), 0.5 s apart | grid from ignition: ticks at 1.0 s (51 or 201), 2.0 s. Restarted: first tick at 1.5 s |
| T13 | OQ-303 | Armored, level-locked target; ignite, wait until the burn ends, ignite again 3 s later, read the armor | goes on from the current step: 50 % again 1 s later. Starts over: armor jumps back first |
| T14 | OQ-004 | Weapon without forced procs, one physical type at 5 to 10 % of base, and a riven that cuts this type until its modded share is about 1 % of base; 500 procs | raw weights: about 5 procs of the type. Quantized: none |
| T15 | OQ-232 | Primary Debilitate rank 5, 10 Corrosive stacks held, 200 extra procs | equal odds: 100 Electricity to 100 Toxin, give or take 21 |
| T16 | OQ-305 | Demolisher with 10 Cold stacks, base 100, crit 2.0×, yellow crit | +0.50: 250. +0.55: 255. +1.0: 300 |
| T17 | OQ-028 | Armored target; shotgun, all pellets on target, forced or certain Corrosive; read the pellets of the first shot | same number for all pellets (no benefit) or rising numbers |
| T18 | OQ-015 | Tonkor, no mods, hold fire for 10 shots without the reload key, film it | 1.70 s per shot, or 2.02 s |

Control for the edits named in section 1: at 9 Cold stacks a yellow crit on a Grineer head must show six times the body crit (OQ-016), and an enemy with overguard must show 5 Puncture stacks (OQ-314).

Added by verifier: count Gas as well as Electricity in IGT-34 (13 or 12 ticks at +110 %), and count Puncture stacks on a VIP that has overguard (3 or 5).

- Verification: confirmed (2026-12-29): every number of T01 to T18 that follows from a formula recomputed, none differs.

## 7. Open points

- **Who is the editor of 28 and 29 December?** See section 1. Until then treat the answers that rest on those edits (section 1) as good but not independent.
- **The 23 open questions** keep their defaults. T08, T06, T03 and T05 change numbers most (T03 and T05 belong to questions that are now partly answered). Nobody can settle OQ-021, OQ-022 without frame timing or numbers from the developers.
- **OQ-202 (Sonar in DoTs) is still a conflict between two wiki pages**, and the page that says no was edited later (2026-12-05), but only to shorten it. T02 settles it together with OQ-312.
- **Shattered Lash** still has the wording "additive and multiplicative" that `W:Landslide` dropped on 2026-12-10; assumed to be the same case, so model 1.
- **Archon shards** (4.5x, crit bonus 3x) are on the body-part page and the Archon pages, but the module has no part data for Archons; `05` should check that its import of the page table takes the footnote.
- **Cached copies age quickly.** Between 28 and 29 December 15 of the 62 pages I compared had changed. New copies lie beside the old ones as `Page@<revision>.wiki`; some copies were refreshed in place by others today, so line numbers in older findings may be off by a few.

- Verification: corrected (2026-12-29): counts and test order updated. The number of changed cache copies (15 of 62) was not recounted.

## 8. Verification

One pass on 2026-12-29 by a second agent.

**By script**

| Check | Result |
|---|---|
| Current revision of 115 wiki pages fetched and compared with the cache | the copies used here are current; `W:Banshee` and `W:Tau` (looked up by the verifier only) differ or are absent |
| English quotes looked up in the pages | 161 pieces; 114 found on the page named in the row, the other 47 (edit comments, formulas, the spec's own words, quotes without a page beside them) checked by hand |
| Line numbers beside quotes | 5 off by one to eleven lines, corrected |
| Tables 3.1 to 3.4 against the four documents | 124 ids, none missing; outcome counts recomputed (44 / 45 / 26 / 9 before, 45 / 47 / 23 / 9 after) |
| Lines with UNVERIFIED | 216 and 27, as stated |
| Module scans: types below 1/64, forced Stun, True damage, exilus mods, arcanes, heavy durations | 1,011 weapon records, 134 heavy stance entries, 157 exilus mods; three statements corrected (OQ-004, OQ-021, OQ-310) |
| Calculations and test numbers | all recomputed; none differs, but the rule of R3-QA-08 did not reproduce its own reading |
| Page histories | dates and comments of about 25 cited sentences; the 29 pages in 65 minutes confirmed (23:51:57 to 00:56:25 UTC) |

**Verdicts.** Findings: 9 confirmed (01, 02, 03, 05, 07, 09, 10, 11, 13), 1 confirmed with an addition (15), 5 corrected (04, 06, 08, 12, 14), 1 added (16). None refuted as a whole. Questions: see the last column; three changed their outcome (OQ-102, OQ-109, OQ-330).

**Not checked**
- Register clusters that a row only links (AC-11, AC-12, AC-56, AC-123, AC-197 and others): the register row was read, not its sources.
- The level-scaling gadget (armor `floor`), three of the five cross-stat perk pages of OQ-220, and the forum threads.
- Whether a search with other words would answer more of the 23 open questions. Three of the draft's 26 had an answer or evidence in pages already cached, so others may have too.

## 9. Refuted during verification

- "OQ-109 is open" (3.2): `W:Neutralizer` L28 answers it (R3-QA-16).
- "OQ-014 rests on the edits of 28 and 29 December" (section 1): older sentences on the same page say it.
- "The Puncture cap of 3 on VIP enemies does not exist" (R3-QA-06): the test did not cover a VIP with overguard.
- "Gas stays at floor" (R3-QA-04): the source order gives Gas the same rule as Electricity.
- "Let the ramp run for one tick interval and keep the start values of AC-78" (R3-QA-08): gives 14 where 12 was read.
- "The same default for other sources" of Void (R3-QA-14): the sentence is about one mod with a fixed duration.
- "No page or module gives swing times of heavy attacks" (OQ-021): the stance module has 11.
- "`W:Damage_Falloff` is silent, so OQ-330 is open": `W:Larva_Burst` L33 states it for an explosion.
