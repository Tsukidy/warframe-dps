Status: cross-checked (2026-12-29, one verifier pass)

# Round 3, 2026-12-29: the open questions of spec documents 04, 05 and 06

## 1. Scope and method

**What this file answers.** Documents 04 (bonuses and buffs), 05 (enemies) and 06 (ranged firing) have 112 rows in their question tables and 243 lines marked UNVERIFIED. This file gives each of them one
outcome under the owner's source rules: answered, partly answered, still open, or no longer relevant.

**Main results.**

| Document | Questions | answered | partly | open | no longer relevant | UNVERIFIED lines without a question id | answered | partly | open | not a question |
|---|---|---|---|---|---|---|---|---|---|---|
| 04 | 44 | 15 | 18 | 2 | 9 | 46 | 24 | 11 | 6 | 5 |
| 05 | 36 | 12 | 15 | 4 | 5 | 28 | 10 | 8 | 7 | 3 |
| 06 | 32 | 6 | 17 | 3 | 6 | 42 | 14 | 15 | 7 | 6 |
| all | 112 | 33 | 50 | 9 | 20 | 116 | 48 | 34 | 20 | 14 |

- **Most decisions were right.** Where a source now answers, it usually confirms the decision, and the UNVERIFIED mark can go. The researcher filed 31 findings; one was refuted (R3-OQ-16) and one added (R3-OQ-32) during verification. Of the 31 that stand, 15 are major, none is critical.
- **The largest errors:** the Phantasma's plasma bomb is evaluated at one round's damage, 11 times too low on the impact at full charge (R3-OQ-03, R3-NT-13); the H-09 Efervon Tank and H-09 Apex take 6.7 times too much damage (R3-OQ-30); enemy Necramechs can be stripped of armor in our model and not in the game, up to 10 times too much (R3-OQ-29);
  extra hits on a Sonar spot are 5 times too low (R3-OQ-01); the Tenet Diplos' lock-on fire is about 3.6 times too slow (R3-OQ-02); base damage mods wrongly raise Zymos' spore explosions
  (R3-OQ-25); the Techrot Babau of Temporal Archimedea has 2.1 times the health we give it (R3-OQ-05); Lizzie fires forever although its gauge is empty after 34 seconds (R3-OQ-06).
- **The wiki was edited heavily on the day of this check.** 33 cached pages were older than the wiki, among them `Ammo`, `Fire Rate`, `Reload`, `Continuous Weapon` and `Damage/Calculation`. Four questions were
  decided by an edit of 2026-12-29 (OQ-013, OQ-014, OQ-601, and the valence part of OQ-407). Without the fresh copies OQ-601 would have been answered the wrong way round.

**How the lists were made.** By script: every table row that starts with `OQ-` in the three documents (112), and every other line with the word UNVERIFIED (243). Of those, 127 name or belong to a question; the other
116 are in section 2.6, each with its own outcome. Line numbers are those of commit 0298af3.

**What I read.** For each question the pages it names, from `research/external/cache/wiki/`. I compared the cache with the wiki's current revisions (2,783 pages, through the API) and saved the 33 newer ones as
`<Page>@<revision>.wiki` beside the old copy, so that line numbers cited elsewhere stay valid. Where two statements conflict I looked up in the edit history when each was written. I also used the data modules
(parsed with lupa), the level-scaling gadget, the community spreadsheets (all tabs of the five sheets as text), and the other round 3 files where they treat the same point.

**Codes.** "L12" is a line of the cached page (for `Damage_Reduction` and `Damage_over_Time` the older copy, not the `@` one). WF r69 is row 69 of the tab "CO sheet" of the WFCD list; PB22, PB23, RA as in `round2-2026-12-community-sheets.md`. "Gadget" is `MediaWiki:Gadget-enemyinfoboxslider.js`. AC-nn is
a register cluster. T1 to T33 are the tests of section 4. Evidence is called **tested** only where a page or sheet shows a reading or says so in its edit; everything else is **stated** or, where marked, inferred.

**Not covered.** The questions of document 00 that 05 depends on (OQ-008, 009, 010, 011, 022, 026, 029) belong to document 00. Forum and Reddit threads were not read; the proxy refuses `forums.warframe.com`, `reddit.com` and
`semlar.com`. I did not play the game. All 112 questions and all 243 lines were reached.

## 2. Results

### 2.1 What must change, by effect on damage

| Order | Question | Change | Size | Finding |
|---|---|---|---|---|
| 1 | OQ-520 | Enemy Necramechs: no armor strip of any kind, cap 4 on every status | up to × 1/10 at 2,700 armor | R3-OQ-29 |
| 2 | OQ-515 | H-09 Efervon Tank and H-09 Apex, both forms: 85 % damage reduction, cap 4, second form immune to status; Raptor RX 40 %, Auditor 40 % | × 0.15; × 0.60 | R3-OQ-30 |
| 2b | – | (added by verifier) More unit pages with reductions or immunities the spec lacks: Tomb Guardian, Eidolon Vomvalyst, Mutalist Alad V, Azoth, Derivator Crewman, two Demolishers, Kuva Guardian and others | × 0.2 to × 0.8 | R3-OQ-32 |
| 3 | OQ-512 | Deimos Therid and Undying Flyer: damage reduction that grows with the weapon's DPS | × 0.40 at 20,000 DPS | R3-OQ-31 |
| 4 | OQ-412 | Sonar multiplies an extra hit a second time | extra hit × 5 (× Strength); total on the spot +92 % with Toxic Lash on a gun, +150 % on melee | R3-OQ-01 |
| 5 | OQ-606 | Tenet Diplos lock-on: 2 shots per target, 0.5 s pause | 3.57 shots/s instead of 1 | R3-OQ-02 |
| 6 | OQ-625 | Zymos: base damage mods do not raise the 333 explosion; on all second-stage hits crit damage mods and absolute crit chance count twice | × 1/3.2 with Hornet Strike on the 333; more on crits | R3-OQ-25 |
| 7 | OQ-607 | Phantasma alt-fire: the bomb's damage is per round spent; the printed 15 is one round (reading: 165 at 11) | impact × 11 at full charge, explosion × 11 or × 5.5; bomblets unchanged | R3-OQ-03, R3-NT-13 |
| 8 | OQ-532 | Babau, Temporal Archimedea: 19,000 base health | × 2.11 | R3-OQ-05 |
| 9 | OQ-614 | Lizzie has 275 rounds | 34 s of fire, then nothing without ability casts | R3-OQ-06 |
| 10 | OQ-415 | Eroding Rapids doubles status chance | × 2 while the vortex is up | R3-OQ-08 |
| 11 | OQ-511 | A Void reset also removes the 40 % resistances | × 1.67 per adapted type after a reset | R3-OQ-04 |
| 12 | OQ-521 | Warframe Specters use the Orokin modifiers | × 1.5 Puncture and Viral, × 0.5 Radiation | R3-OQ-12 |
| 13 | OQ-415 | Mandonel's field multiplies Radiation | up to +47 % on that type | R3-OQ-13 |
| 14 | OQ-615 | Peacemaker's rate ramps per burst | 21 instead of 32 shots in the first 3.5 s | R3-OQ-07 |
| 15 | OQ-407 | Finishers of valence weapons are not halved any more | × 2, finisher mode only | R3-OQ-20 |
| 16 | OQ-405, 013, 602, 534, 424, 419, 436 | small ones | below 10 %, or a label | R3-OQ-14, 10, 11, 09, 17, 18, 19 |

- Verification: corrected (2026-12-29): every size recomputed with python3; rows 2, 6, 7 and 16 changed, row 2b added. The order is the researcher's; by size row 7 belongs near the top.

Already in the register or in another round 3 file, and confirmed here: OQ-401 (AC-192), 408 (AC-03), 417 (AC-49, 50), 425 (AC-195, R3-RB-07), 426 (AC-07), 439 (AC-41), 501 (AC-11), 603 (AC-80), 605 (AC-160),
611 (R3-NT-02, R3-NT-09), 613 (AC-77), 616 (AC-79), 617 (AC-09, R3-KZ).

### 2.2 Decisions that are confirmed and can lose their mark

- **04:** OQ-404, 409 (Kuva Bramma), 410, 411, 413, 416, 423, 427, 429, 433, 440; from OQ-415 and 443 the parts of table 2.4 marked "right".
- **05:** OQ-502, 504, 505, 513, 514, 516, 519, 524, 531, 536; OQ-503 except Narmer, Zariman and Stalker; OQ-515 for Evensong.
- **06:** OQ-012, 014, 015, 601, 604; from OQ-607 the sniper combo; from OQ-608 the floor and Shedu; from OQ-609 the scaling with projectile speed.
- Verification: corrected (2026-12-29): the source of each listed id read; OQ-610 taken out, because its quote is about Napalm's blaze and no page states one explosion per rocket (see its row). OQ-601 and OQ-531 now rest on tests by the wiki's editors, OQ-411 on a reading.

### 2.3 Every question

"No longer relevant" covers three cases, named in the row: closed earlier in the spec, a comparison with the inspiration, or a choice of design or model that no source can settle.

#### Document 04

| Id | Question (short) | Decision today | Outcome | Answer and source | Decision right? |
|---|---|---|---|---|---|
| OQ-401 | CO on multi-hit melee inputs: per hit or averaged | same r_in on every hit | answered | Per hit, with its own number. WFCD list, *How to test* r18; PB23 *Melee Stances sheet v2* (readings, 63 stances). Register AC-192; exceptions R3-NT-04 | changes (AC-192) |
| OQ-402 | Shattering Frost: one term, only on Frozen, or per Cold stack | one fixed term with any Cold stack | partly | "Frozen only" is out: the decree's own entry says "+80/160/240% damage to enemies affected by Cold Status" (`W:Decree` §List, in place since 2023-05-06) and beats the list line of the CO page. Same entry: "Has the same behavior as Secondary Shiver" (2024-10-17), and Shiver counts **stacks** (`W:Secondary_Shiver` L2 "per active Cold status effect"). Per stack or once is still open | keep, flag the alternative; T1 |
| OQ-403 | Are G_F members left out of the CO part of a DoT seed | yes | **open** | No page and no sheet shows a tick with CO and a G_F member together. `W:Eclipse` L21 ("Base damage is multiplied separately and then added together") describes the hit only | keep, flagged; T6 |
| OQ-404 | Vauban passive, Navigator: omitted from the adding CO term? | no, both in G | answered | Vauban: "Damage bonus applies multiplicatively to **total damage**" (`W:Vauban/Abilities/Passive` L12). Navigator: "its **total damage** increases" (`W:Navigator` info). Neither is on the CO page's list of ignored effects (`W:Condition_Overload_(Mechanic)` §Math); `W:Universal_Weapon_Bonuses` §Damage Multipliers: "All sources are multiplicative to each other" | right; drop the mark |
| OQ-405 | CO term × (1 + A_w) on melee projectiles; bucket of Provoked, Absorb, Metamorphosis, Shooting Gallery | yes; all four in W | partly | **Shooting Gallery** belongs in M **and** W: it "affects both melee and ranged weapons" (`W:Shooting_Gallery` L19), and every bonus the pages show for both groups is counted twice on these projectiles (Vex Armor L30, Rift Torrent L35-36 with a formula; `W:Exodia_Contagion` L123). **Metamorphosis** stays in W: "Does not work on melee weapons" (L36). **Provoked** never meets a melee projectile: "You can only use your secondary weapon while downed" (L56). **Absorb** on normal melee, and the CO term, are not stated | changes for Shooting Gallery (R3-OQ-14, inferred); rest T7 |
| OQ-406 | (closed) Spiteful Defilement bucket | sum_cd_abs | no longer relevant | Closed in the spec, D-067 | – |
| OQ-407 | Stealth on rank-40 weapons; finisher crit term; halved mods; valence bug | overview formula; Stealth-page crit; halve E and P; ×0.5 | partly | Rank 40: `1 + 0.15 × rank` (`W:Finisher` §Stealth Attack, editor's own check of 2024-09-06): AC-134. Crit term: `W:Stealth` L49 was rewritten on 2026-02-28 to `1 + SDB + tier × (CM − 1)`; the Finisher line (`+ Critical Multiplier`) dates from 2019: the newer one wins. Halved mods: stated (`W:Finisher`), form not shown. **Valence ×0.5:** removed from the page on 2026-12-29 (rev 2839243: "that bug seems to have been fixed") | crit term right; valence factor **goes** (R3-OQ-20) |
| OQ-408 | Maximum distinct statuses | 16 or 17 | answered | 20 (21 types; Knockdown and Lifted exclude each other): AC-03 | changes (AC-03) |
| OQ-409 | Untested attacks; D5a for child projectiles; Bramma bomblet ratio 187/49 | D6 = 1.0; D5a parent ratio | answered | D5a holds on the attack in question: WF r138 "Kuva Bramma Bomblets 382% Adds, Bonus based on mother arrow contact damage of 187" = 187/49 = 3.816. The rest of the untested list is AC-60, AC-114 and round 2 (co-per-attack) | right; row 202 is `listed`, no longer "computed only" |
| OQ-410 | Partial and quick shots: own damage or uncharged reference | own damage (ratio 1) | answered | Own damage. Lanka uncharged: PB23 Primaries r69 expects 850 = 200 × 4.25, reads 850; charged r70 uses the quick shot's 200 (reads 1,711). WF: Lanka, Dread, Drakgoon and the Cernos quick shots 100 %. (They multiply on Cinta and Mutalist Cernos, as their rows say) | right; drop the mark |
| OQ-411 | Kulstar cluster ratio 2.667 or 257 % | 2.667 | answered | WF r344 and RA38 r265: "267% Adds, Based on mother projectile value of 200". Also a reading (added by verifier): PB22 Secondaries r32, bomblet impact 720 = 75 × 3.2 + 200 × 2.4 | right, tested |
| OQ-412 | (1) Sonar again on extra hits; (3) one extra hit per merged beam tick | (1) forced 1× except Xata; (3) one | partly | (1) **Sonar applies again**: "Damage buffs which inflict an Extra Hit (such as Xata's Whisper and Toxic Lash) will have the weak spot bonus applied once to the initial hit, and again to the extra hit, stacking multiplicatively" (`W:Sonar` L22, added 2026-10-29). It names the ability and is newer than the "forced 1x weakpoint multiplier" note of `W:Extra_Hit` (2026-09-30), which concerns the body part. The spec already names this contradiction (04 §6.2, EC-04-39) and chose the other side. (3) not stated; "Each hit of Multishot triggers a separate Extra Hit" (`W:Extra_Hit` L45) and beams merge multishot into one instance (`W:Continuous_Weapon` L21), so one per tick follows | (1) **changes** (R3-OQ-01); (3) right by inference |
| OQ-413 | "+1" in the tick of an extra-hit proc | no | answered | Two worked ticks without it: `W:Toxic_Lash` L17 `78 × 0.5` and `W:Extra_Hit` L39 `57 × (1 + .9) × 0.5` (2026-07-15) | right (weak: pages often leave out the +1) |
| OQ-414 | Primary Debilitate: faction twice or three times; seed | three times; seed open | partly | Three times: `W:Primary_Debilitate` Notes ("three separate times") and `W:Extra_Hit` L125. New: "will only activate once per damage instance" (same Notes), so one proc per merged beam tick. The seed is not stated: the page calls it a "0-damage Extra Hit" that nevertheless deals DoT | right; seed T8 |
| OQ-415 | Undocumented buckets (Absorb, Plunder, Haste Mote, Redline, Temporal Shot, Eroding Rapids, Shotgun Vendetta, Strain Infection, Sacrificial, Mandonel) | as in §5 | partly | Eight of ten answered, see table 2.4. Two change: **Eroding Rapids** is a factor on status chance and **Mandonel** multiplies the Radiation part. Open: none that needs a test except the Sacrificial pair (AC-13) | two change (R3-OQ-08, R3-OQ-13) |
| OQ-416 | Smeeta Charm: floor 200 % or +200 % | floor | answered | "sets **minimum** Critical Chance on weapons to 200%. Weapons that already possess critical chance above this value remain unaffected" (`W:Charm` L92, 2025-01-06). The own page beats the list on `W:Universal_Weapon_Bonuses` | right; drop the mark |
| OQ-417 | Vulnerability values; Strangledome; Magnetize; Splinter Storm | user value; 1.00; 2.0; yes | partly | Values: AC-49, AC-50, AC-141. Strangledome: "receive +100% Damage Vulnerability" (`W:Strangledome` L18), so 1.00 is right. **Magnetize's** Strength scaling stays open (AC-140, IGT-24) | right; Magnetize open |
| OQ-418 | Octavia Amp by sound; Redline battery curve; Garuda kill rate | user inputs | partly | Garuda: +5 % per kill or assist, max 100 %, after 5 s without a kill −1 % per 2 s (`W:Garuda/Abilities/Passive` L3-8). Redline: fire rate 15 to 75 %, attack speed 8 to 40 %, reload 10 to 50 % "based on battery", all × Ability **Duration** (`W:Redline` L19); the curve between the ends is not given. Amp: 25 to 200 % × Strength, no formula for sound (`W:Amp_(Ability)` L19) | right: user inputs |
| OQ-419 | Melee Duplicate: recursion, priority, value of a duplicated extra hit | no recursion; first in buff list; copies value, type and proc | partly | **No recursion**: the page's optimum `CC = (3·CD − 4)/(2·CD − 2)` (L35) is exactly the maximum of `hit × (1 + P(yellow))`; with recursion the total would have no such maximum (derivation in 2.5). **Priority**: "prioritizes the ability occupying the **earlier ability slot**", with a Saryn example (L42-43): needs the slot, not the buff list. The duplicated instance is the extra hit itself (L41; `W:Extra_Hit` Bugs "creates two Xata's Whisper or Toxic Lash instances but no Duplicate"); its proc is not stated | recursion right; priority **changes** (R3-OQ-18) |
| OQ-420 | (closed) Strength toggles | adopted | no longer relevant | Closed, T-33 and T-37 | – |
| OQ-421 | Toggle for Covenant with weak-point ×4 | flat T-18 | no longer relevant | A product choice, no fact is missing: "Up to 50% (200% on headshots)" (`W:Universal_Weapon_Bonuses`). Manager | offer the split |
| OQ-422 | Mecha Empowered: stacking of auras; mark uptime | 1 + 1.50 per aura; duration/interval | partly | Uptime table confirmed: 60/45/30/15 s and 3/6/9/12 s (`W:Mecha_Set` §Set Bonus). "6.25 times damage with **just one of four possible** equipped auras" (`W:Mecha_Empowered` L33) shows that several count, not whether they add or multiply | keep; T9 |
| OQ-423 | Tauforged Violet 0.375 or 0.37; Topaz 0.015 | 0.375; 0.015 | answered | "+25% (+37.5%)" and "1% (1.5%)" (`W:Archon_Shard` §Shard Buffs). The 37 % is patch text of U35.0.9 | right |
| OQ-424 | Riven: splice layout, negative Damage, f32 of W | yes; yes; yes | partly | Splice: the table of spliced ranges uses the four layout columns with the same numbers (elements and combined elements both 91.1 to 111.4 % at +3 −1): yes. Negative Damage: yes on rifle, shotgun, pistol and arch-gun (−133.6 to −163.3 % at +3 −1), **no on melee** (row "Melee Damage": "—"; footnote "Positive values only"). f32: "The game uses single-precision intermediate calculations" (`W:Riven_Mods`, 2026-12-14); the order inside W is not given | melee **changes** (R3-OQ-17) |
| OQ-425 | Vulcax CO split; Mausolon alt-fire "5×" | 2.0 on the beam; 0.33 | answered | Vulcax: 500 on the beam and 500 on the explosion. WF r484 "100% Adds, 167%" uses the same two columns as Mausolon r464 (100 % and 143 % = 2 × 180 / 252), so 167 % = (500 + 500)/600. Same result as R3-RB-07. Mausolon: AC-195, factor 5 on both hits | Vulcax **changes** (R3-RB-07); Mausolon AC-195 |
| OQ-426 | Primary Compression: effectiveness data, radius used | page table; modded radius | answered | Modded radius: Acceltra "+320%" becomes "+460.8% w/ Primed Firestorm" = 4.0 × 1.44 × 0.8 (`W:Primary_Compression` table). Data: AC-07 | right on the radius; data AC-07 |
| OQ-427 | Timers of Conjunction Voltage, Primary Crux, Melee Exposure, Split Flights | shared_lose_all | answered | All four pages say it: "all stacks are removed" (Voltage L48), "All stacks are lost" (Crux L38), "all will expire at once" (Exposure L47), "Stacks expire all at once" (Split Flights L62); also AC-168. The accuracy of E-4.9 is our own MC check, not a wiki question | right; drop the mark |
| OQ-428 | (closed) forms with ρ ≠ 1 | adopted | no longer relevant | Closed (E-11); but see AC-64, AC-67 | – |
| OQ-429 | Default for uncatalogued hitscan explosions | adding with the parent hitscan base | answered | WF *How to test* r50: "Since it is hitscan AOE, the radial scale[s] off the Directs base damage … and will still ignore any +damage from evolutions"; every catalogued row follows it (CO page rows Ambassador to Trumna, Mausolon, Vulcax). The one exception, Zylok, is an error of the wiki row (R3-NT-05) | right; drop the mark |
| OQ-430 | (closed) Sonar and DoT | DoTs inherit Sonar | no longer relevant | Closed (D-095). `W:Damage_over_Time` still says the opposite (L181), `W:Sonar` L25 is newer and specific | – |
| OQ-431 | (closed) class (u) | adopted | no longer relevant | Closed | – |
| OQ-432 | Random timing effects under `simulated` | user uptime | no longer relevant | A modelling choice; no source can settle it. Manager, with `08` | – |
| OQ-433 | Do earlier pellets' Cold procs count for Secondary Shiver | they count | partly | Shiver works like the other CO sources ("consistent with the behavior of other GunCO sources", `W:Secondary_Shiver` Notes), and for those "Multishot instances are treated as **sequential** hits … even on the first trigger pull" (`W:Galvanized_Shot` L44). No page says it for Shiver itself | right by the family rule |
| OQ-434 | (closed) D-060 toggle | adopted | no longer relevant | Closed; the compat profile is out of use (R-E) | – |
| OQ-435 | Ripper's Wail: decay; Heat DoT | user value; raises DoT | partly | The decay is still "?%/s" on `W:Ripper's_Wail`. DoT: "Universal elemental bonuses will increase their respective element's status effect damage over time" (`W:Universal_Weapon_Bonuses` §Elemental Damage) is general and does not name this buff | right by the general rule; decay T10 |
| OQ-436 | Enervate: extra hit in the same tick; projectiles of one shot | separate hit; once per shot | partly | Extra hits trigger it (`W:Extra_Hit` L47). `W:Hit_Mechanic` §Game Tick (not used by the spec) gives the count: at most **two** hit groups per tick, extra hits join the second, and Enervate gains one stack per group. So one bullet + one extra hit = 2; eight bullets + extra hits = still 2. `W:Secondary_Enervate`: projectiles of one shot inside the "grace period" count once; no more than 30 triggers per second | right for one bullet; cap of 2 per tick is new (R3-OQ-19) |
| OQ-437 | Toggle "finisher mode"; quantization of halved bonuses | proposal; quantized | no longer relevant | A product choice; the grid of halved bonuses is below 1/32 of base damage | – |
| OQ-438 | Deadly Maneuvers ×5 or ×6 | ×5 | **open** | Still in conflict. Card and module: "+400%" = ×5; the page's example was 63.1 → 315.5 (×5) from 2020 and was replaced on 2026-09-22 by 108.14 → 648.84 (×6). No reading. **Settled:** it multiplies **after** flat bonuses (108.14 contains Arcane Avenger's 45) | keep ×5, flagged; T2. (Verifier: the ×6 example is the newer statement, so a strict reading of rule (c) would make it the default. Against it: the rank table on the same current page and the game's card both say +400 %. Manager) |
| OQ-439 | Does Mecha Empowered count for the set | no | answered | Yes since U45: AC-41 | changes (AC-41) |
| OQ-440 | Grave Spirit on Doomed targets: replace or add | replaces | answered | "The effects are **doubled** on Doomed enemies" (Update 34 note); "to inflict 100% weapon critical damage bonus" (`W:Grave_Spirit` interactions): 0.50 becomes 1.00 | right; drop the mark |
| OQ-441 | Melee Afflictions: CO in the seed; trigger table current? | no; yes | partly | The page's formula for the "Proc MBD" lists base damage bonus, faction, status damage, crit and body part, not CO; its section carries UpdateMe. Trigger table: "known interactions as of U39", nothing newer | keep, flagged; T11 |
| OQ-442 | Dread Incarnon form below 50 % health | only Hitman's Opportunity on B_ref | partly | WF r69: "Dread Incarnon Form 100% **Multiplies** … Hitman's Opportunity Damage bonus ignores CO, effectively **additive with it**". Rows 67 and 68 (normal shots) carry the note "ignores base dmg evo", row 69 does not. The researcher concluded from the missing note that the flat counts. **Refuted by verifier:** `W:Dread_Incarnon_Genesis` L52 (2026-04-30) says in words that the bonus "ignores the base damage increase from the same perk", and limits only the charge clause to the normal form | right: **keep** `cond_flat_excluded`, flagged (R3-OQ-16 refuted) |
| OQ-443 | Forms left open for the entries added in review | as stated per row | partly | See table 2.4: Hata-Satya, Necrophagic Vigor, Dreadful Killshot, Pain Points, Flux Overdrive, Sentient Surge, Final Tap, Triple Tap, Mesa and Amanata answered; open: Higasa's types, Styanax rounding | partly AC-25, 38, 40, 165, 168; Necrophagic Vigor R3-OQ-15 |
| OQ-444 | Exalted Blade waves on the other two blades; r_in on a wave | all three; no | partly | (a) yes, WF r426-431: AC-196. The *kind* of the light waves is disputed again: R3-NT-07 | see R3-NT-07 |

- Verification: corrected (2026-12-29): all 44 rows read against their sources; the lines cited, the sheet rows and the calculations opened or recomputed. 43 stand (OQ-411 strengthened, OQ-412 and OQ-438 with a remark); OQ-442 reversed; the Extra Hit, Sonar and Decree dates confirmed in the page histories. The rows that only point to a register cluster were compared with that cluster's row.

#### Document 05

| Id | Question (short) | Decision today | Outcome | Answer and source | Decision right? |
|---|---|---|---|---|---|
| OQ-501 | Eximus step factor: level difference or absolute level | L − L0 | answered | Absolute level (gadget): AC-11 | changes (AC-11) |
| OQ-502 | Infested health C2 16.0998 or 16.1 | 16.0998 | answered | `W:Enemy_Level_Scaling` §Health prints 16.0998 (put there on 2026-06-28); the module's 16.100 is the same number rounded. Difference 0.001 % | right |
| OQ-503 | Shield and health curves per class | page; module for Anarchs | partly | Page (2026-04-02): "Anarchs, **Corrupted**" health 0.015, 2.1, 10.7332, 0.685 and shield 0.02, 1.75, 2, 0.75; Techrot shield 1.76 / 3.5 / 0.76; "Murmur, Sentient, and **Unaffiliated**" health = Default. Narmer, Zariman and Stalker are named nowhere; the module's fallback is Default | right; only Narmer, Zariman, Stalker stay flagged; T12 |
| OQ-504 | binary32 details | yes | answered | "f32(z) denotes evaluation and storage in IEEE 754 binary32 precision in the displayed order", growth term `f32(f32(C) × f32(q^E))`, value `f32(f32(Base) × f32(Multiplier))` (`W:Enemy_Level_Scaling` L16-27) | right |
| OQ-505 | Steel Path flat health before or after ×2.5 | before | answered | The gadget adds `steel_path_health_bonus` first and multiplies by 2.5 afterwards. By R-F it is the wiki's statement (as for AC-11) | right; drop the mark |
| OQ-506 | Flat base-armor strips after the clamp | proportional | partly | "applied to the target's **base armor** … it will always take the same number of hits to completely drain the enemy's armor, **regardless of its level**" (`W:Shattering_Impact` L33) rules out subtraction after scaling. Proportional and "recompute with the clamp" both drain in the same number of hits and differ in between | keep, flagged; T4 |
| OQ-507 | Polarize points before or after percentage strips | after the additive group | **open** | `W:Polarize` and `W:Armor` give the amount, not the order. Nearest statement (added by verifier): flat base-armor strips are "applied **before** percentage-based base armor strips, such as Corrosive Projection" (`W:Shattering_Impact` L34). It is about base armor, so it is a hint for Polarize, against today's order, and no proof | keep, flagged; T5 |
| OQ-508 | Sharpened Claws and Corrosive Projection | additive | partly | Conflict stands: own page with a number, "With a rank 1 Sharpened Claws 22% enemy armor will remain" (since 2020-04), against `W:Corrosive_Projection` L35 "multiplicative with these mods" (since 2022-10). The worked number is about this mod, the other line covers three mods at once | keep, flagged; T31 |
| OQ-509 | Shield-break overflow, gate, blocked radials | fractional; 5 %; Toxin never gated; slams blocked | partly | 5 % of the damage in the 0.1 s gate; weak points bypass; "**Some** area of effect attacks (like slam attacks) … completely blocked"; status and Xata's Whisper "can still damage" (`W:Shield` L343). New: a Melee Duplicate of a slam or of Exodia Contagion's explosion "does not bypass enemy Shield Gating" (`W:Melee_Duplicate` L44). Fraction and list of radials are not given | keep; add the Duplicate case (R3-OQ-21); T13 |
| OQ-510 | Attenuation fractions, MDPS, layers | known fractions only | **open** | Nothing new since U40: Hemocyte 5 % and 20 %, Lephantis and Eidolons as in the spec. `W:Archon` (460,000 / 935,000) and `W:Zealoid_Prelate` L39 (1,000,000 / 500,000) still print the flat limits from before U40. (Added by verifier) `W:Misery` L20-39 prints a DPS formula and a crit formula "other Acolytes possess"; both were added on 2025-01-24, before U40 gave the Acolytes the standard attenuation, and nothing says they still hold: do not use. AC-124 | keep; T14 |
| OQ-511 | Adaptation: accumulator, ties, bands; what a reset removes | since spawn; lowest index; bands; 40 % parts stay | partly | "Subsequent adaptation will be done in **descending order of damage proportion**" (`W:Sentient` L296) fits one running total. Bands as written (L311-315). **Reset:** the sentence that the 40 % resistances "cannot be removed" was deleted on 2026-12-10 (rev 2829270); the page now says the reset removes "**all** their acquired damage resistances" (L308) | reset **changes** (R3-OQ-04); ties open |
| OQ-512 | Orphix DPS: which fire rate; DoT ticks | modded fire rate; yes | partly | "(total damage) · (total **fire rate**) · (total multishot) · (body part multipliers)" (`W:Orphix` L32): modded rate, no reload. Ticks: not on that page, but the pages of three enemies with the same mechanic give a second formula for them, DPS = tick damage **with crit** × fire rate × multishot (`W:Deimos_Therid` L44-61, `W:Undying_Flyer` L33-50, `W:Amalgam_Alkonost` L55-57) | rate right; ticks **change** to their own sum (R3-OQ-31) |
| OQ-513 | Guardian Eximus: AoE only, or all damage, for itself | AoE only | answered | "90% Damage Reduction to **Area of Effect** attacks" for itself, and "90% damage reduction to all attacks to their allies in range, **but not for themselves** or special units" (`W:Eximus` L116). The unit's own section beats the list on `W:Damage_Reduction` | right; drop the mark |
| OQ-514 | Treasurer 99 % and 98 % | apply | answered | Stated on the current page (`W:Treasurer` L30-32). U40.0.2 took away its attenuation, not this reduction. New: "Toxin **and True** damage do not bypass the Treasurer's shields and deal no damage" (L54) | right; add True to `toxin_blocked` (R3-OQ-22) |
| OQ-515 | Status caps that no page has; Evensong; VIPs | not applied; Cold only; none | partly | Three of the four units do have a source. **Void Angel**: 4 of any status, Impact 6 (`W:Void_Angel` L41; also R3-AMP-18). **H-09 Efervon Tank**: "a status cap of 4 (Phase 2 is status immune)" (L153). **Demolisher Voidrig**: as every enemy Necramech, see OQ-520. Zealoid Prelate: nothing on its page. **VIPs** (added by verifier): the Puncture cap of 3 was removed from `W:Damage/Puncture_Damage` on 2026-12-29 after a test (Overguard and Lech Kril both take 5): R3-QA-06. Overguard: "can **normally** only receive a maximum of 4 Cold procs" (`W:Overguard` L37), so Cold only is right | caps **change** (R3-OQ-29, 30); Evensong right |
| OQ-516 | Does True damage bypass overguard | no | answered | Overguard "protects Health and/or Shields from being damaged. It is **neutral to all damage types except** … Void" (`W:Overguard` L16); True "ignores shields and armor" only (`W:Damage/True_Damage` L14) | right; drop the mark |
| OQ-517 | Minimum of 1: position | after the multiplicative HP terms | **open** | "When damage is reduced from armor, each damage type has a minimum damage of 1 … Non-Armor sources of damage reduction do not have such a behavior" (`W:Armor` L41) does not give the order | keep; T15 |
| OQ-518 | Squad scaling of Acolytes, Archons, Demolishers | none; archon_hunt; health only | partly | Demolishers: "**health** scales … +50% / +100% / +200%" (`W:Demolisher` L7), so health only is right. Acolytes: "increased their health (scaled by squad size)" (U29 note), no amount | right; Acolyte amount open |
| OQ-519 | Overguard of Thrax units: scaled or fixed | scaled base | answered | The gadget multiplies any unit's own `overguard` by the overguard curve, Eximus or not | right; drop the mark |
| OQ-520 | Enemy Necramechs immune to status? | no; Radiation 4 | answered | Not immune, but capped on **every** status: "Can only receive up to 4 stacks of any status effect with the exception of Impact which can stack up to 6 times" (`W:Necramech_(Enemy)` L90). Next line: "**completely immune to any source of armor strips**, including Corrosive, Heat and Warframe abilities". The immunity text of `W:Necramech` L102 is about the player's | **changes** (R3-OQ-29) |
| OQ-521 | Warframe Specters: neutral or Orokin | neutral | partly | `W:Damage/Orokin` L2 names them: "Orokin refers to the Corrupted … **as well as Warframe Specters**. All units … receive increased damage from Puncture and Viral" (since 2024-07-27). The module sets an empty override on 14 of 16 records. Page against module: the page is the default | **change** to Orokin, flagged (R3-OQ-12); T16 |
| OQ-522 | (closed) unsafe enemies for the oracle | – | no longer relevant | Concerned the comparison with the inspiration | – |
| OQ-523 | Column `source_kind`; default layer mask | data build guesses | partly | The mask is no longer a guess for U37 abilities: "Damage Vulnerability applies normally to Overguard" (`W:Overguard` L19). Petrify is not in the U37 list (`W:Damage_Vulnerability` patch history), so HP stays for it. The column is work, not a question | see R3-OQ-23 |
| OQ-524 | (closed) body values; Eidolon 1× or 2× | 2×, 2× | answered | "Eidolons possess a body part multiplier of 2x, and a critical damage bonus of 2x" (`W:Eidolon_Teralyst` L77, 2022; the same on the Gantulyst and Hydrolyst pages) beats the shared table (Body 1x, 2020) | right; drop the mark |
| OQ-525 | Enemy shield recharge | no regeneration | partly | New: "Enemy shields take a **maximum of 3 seconds** to begin regenerating, depending on depleted amount" (`W:Shield` L108); accumulated damage of 200 % of the shields = the longest delay (U36 note, L465). Rate and shortest delay unknown | store 3 s; T17 |
| OQ-526 | Base records of Lich, Sister, Coda, Thralls, Hounds, Skittergirl | data gap | partly | Worked out in round3-enemies (R3-EN-03, 05, 10): Thrall and Skittergirl closed, the rest have no numbers | see R3-EN |
| OQ-527 | Views on a shielded target with Toxin | all types | no longer relevant | A question of presentation; the owner or manager decides | – |
| OQ-528 | 0.75 resistances of Corpus crewmen | not applied | no longer relevant | Came from the inspiration only, which is no source (R-E). `W:Crewman` and the faction table have nothing | right; delete row and D-501 |
| OQ-529 | (closed) overguard caps in the views | per view | no longer relevant | Closed; the Cold cap while overguard is up is stated (`W:Overguard` L37) | – |
| OQ-530 | Import of the body-part tables | parse the tables | no longer relevant | A pipeline task. The page was edited on 2026-12-29 (rev 2839221); take that one | – |
| OQ-531 | Status caps of ordinary bosses | Cold 4 and Blast 4 only | answered | "**Some** bosses, such as Acolytes, limit every status effect to 4 stacks … **Others, such as Lieutenant Lech Kril, have no such limit**" (`W:Status_Effect` L230, 2026-12-29, edit comment "tested in game on an Acolyte, and on Lech Kril, who has none"); "Bosses … can receive a maximum of 4 Cold stacks" (`W:Damage/Cold_Damage` L28) | right as default; caps of 4 only by name |
| OQ-532 | Legacyte +7,500; Babau in Temporal Archimedea | apply; module record 9,000 | partly | Legacyte: "Steel Path / Temporal Archimedea base health bonus: 7,500" (U40 note, on its own page): apply, still flagged, because the module's editor notes "Doesn't seem to have this in practice despite U40 Patchnotes" (05 §7.2). **Babau:** "increased the Temporal Archimedea base health **bonus** from 1,000 to 9,000" with a base of 10,000 (U40.0.3 note on `W:Techrot_Babau` L66): 19,000 before the ×(2 + 0.5·players), not 9,000 | Babau **changes** (R3-OQ-05); T18 |
| OQ-533 | Prosecutor: Eximus increase on top of 10× | yes | **open** | "Unlike typical Eximus, Prosecutors have 10x base Health **rather than Overguard**" (`W:Eximus` L164): the 10× stands in for overguard, not for the health step, which supports the decision without proving it | keep, flagged |
| OQ-534 | Status immunity: Eidolons, Anu Pyrolyst, Choralyst | ALL | partly | Eidolons: "immune to all Status Effects, **except for Void and Tau**" (`W:Eidolon_Teralyst` L81; Gantulyst L118 and Hydrolyst L113 describe both procs landing). The unit's page beats the UpdateMe gallery. The two drones have only an old infobox field; the module has no `ProcResists`; their sibling Mimic is "No longer immune" | Eidolons **change** (R3-OQ-09); drones T19 |
| OQ-535 | Class DR for DoT ticks (Juggernaut) | inherit the hit's class | partly | The 90 % part applies: Bleed procs "will go through armor but will **not ignore the damage reduction**" (`W:Juggernaut` L62). The extra 50 % for AoE and melee is not discussed for ticks | right for the 90 %; T20 |
| OQ-536 | Does Xata's Whisper reset adaptation | resets | answered | "only Xata's Whisper and The Lost's Deny can do this" (reset Sentient resistances; `W:Damage/Void_Damage` L86), also `W:Sentient` L308. The exception on L17 is about other Void advantages | right; drop the mark |

- Verification: corrected (2026-12-29): all 36 rows read against their sources, the gadget's code included. No outcome changed. Added: OQ-507 a hint, OQ-510 the Misery page, OQ-515 the VIP cap, OQ-531 the test, OQ-532 the module's doubt about the Legacyte. OQ-526 only refers to round3-enemies.

#### Document 06

| Id | Question (short) | Decision today | Outcome | Answer and source | Decision right? |
|---|---|---|---|---|---|
| OQ-012 | Semi-auto cap; Duplex; accessibility option | 10/s; two shots per 1/FR; option not modelled | answered | "Semi-Auto weapons are capped at 10 rounds per second"; Duplex: rate caps "each two-shot sequence" (`W:Fire_Rate` L8). Option: "as fast as it can possibly be fired (**which can be achieved with a held trigger** by selecting [it])" (L71): it does not change the rate. Whether 10/s also bounds Duplex: not stated, matters above FR 10 | right; drop the mark |
| OQ-013 | Beam ramp: shape, first tick, starts | linear, first tick at the start value | answered | **Measured 2026-12-29:** "The first hit already deals more than that: 12 of 34 damage with an unmodded Kuva Nukor, which fits one tick into the ramp-up (20% + 80% × 0.1 s ÷ 0.6 s = 33%)" (`W:Continuous_Weapon` rev 2839259, comment "tested"). Second reading: WF r496 Klamora "first tick is at 31.111....% after ~0.11s of firing" (0.2 + 0.8 × (1/12) / 0.6 = 31.11 % at 12 ticks per second). So the ramp is linear and a tick counts at the **end** of its interval | first tick **changes** (R3-OQ-10, same as R3-AMP-12); Kuva Nukor's start contradicts AC-78 |
| OQ-014 | Burst delay divided by (1 + ΣFR) | yes, positive ΣFR only | answered | "Modded Burst Delay = Burst Delay / (1 + Fire Rate Bonus)"; "not affected by net negative Fire Rate bonuses" (`W:Fire_Rate` §Burst). On 2026-12-29 the formulas there and on `W:Damage/Calculation` were corrected to it | right; closes D-080 |
| OQ-015 | Magazine-1 weapons other than Vectis: reload delay | none | answered | "Weapons that have a Magazine Size of 1 will not have Reload Delay" (`W:Reload` §Weapons With No Reload Delay, 2026-08-10) | right; drop the mark |
| OQ-601 | Magazine rounding | nearest, half up | answered | `W:Ammo` was corrected on 2026-12-29 (rev 2839222) from "(rounded up)" to "(**rounded to the nearest whole number**)"; the mod pages agree | right; the source conflict is gone |
| OQ-602 | Incarnon "Increase Base Magazine Capacity" | after the percent bonuses | partly | Every documented "Increase Base X" perk acts **before** mods: Burston "added before mods, and is thus multiplied by multishot bonuses" (L56), Braton "added as base critical damage and will be affected by mods" (L125), base damage, crit and status alike (AC-190). U36 made this wording uniform. No page shows a magazine number | **change** to before (R3-OQ-11); T3 |
| OQ-603 | Spool: interval; reset | r_k; reset at reload | partly | Pauses do not reset it: "spool-down period in which it can retain its maximum rate of fire" (`W:Prisma_Gorgon` L40; `W:Soma` L44). Its length, and whether a reload is longer, are not given. Coda Bubonico: AC-80 | keep, flagged; T21 |
| OQ-604 | Kohm family: pellets, cost, step | 1 + k; max(1, n/3); 0.2 | partly | The cost rule fits a third weapon: Twin Kohmak "49 shots, with one round left" (L34) = 80 − 79.33 = 0.67, shown as 1; Kohmak 25 shots also fits. Kohm gives 66 shots and 243 against the page's 244. Kuva Kohm: start 20 %, +20 % per shot (L24) | right |
| OQ-605 | Shot when cost > ammo; Bubonico; Grit cost | ceiling rule; per shot; expected value | partly | Bubonico: "Each shot in the burst consumes 3 rounds" (L47): AC-160. Ceiling rule: supported by a third weapon (Twin Kohmak, above). Munitions Grit in the form: "pulls directly from its magazine" (`W:Braton_Incarnon_Genesis` L72); drawn or expected pellets not stated | right |
| OQ-606 | `BurstReloadDelay`; Tenet Diplos lock-on; Athodai spacing | reload lead; BC = 1; 1/12 s | partly | **Diplos:** "burst-fire **2 shots** of seeking projectiles per target … consumes 4 ammo (2 per pistol) per target … ~0.5 second delay after the burst ends (affected by fire rate)" (`W:Tenet_Diplos` L8-12): BC = 2. **BurstReloadDelay** equals 1/FR0 on six of the eight attacks that have it (0.24 = 1/4.17, 0.2 = 1/5, 0.21 = 1/4.67), i.e. it is the ordinary reload delay. Athodai's spacing is not stated | Diplos **changes** (R3-OQ-02); lead right |
| OQ-607 | Sniper combo details; charge levels; Phantasma | yes; yes; yes; scoped; no interpolation; data attack as is | partly | Current shot counts: reading in R3-NT (Sporothrix 2,624 against 1,749 on the first shot); Lanka page L46. One count lost per expired period (`W:Sniper_Rifle` patch note L183-186). Scope needed for building **and** using (L40). AoE does not build (L39). **Phantasma:** damage "directly proportional to the amount of ammo consumed", "11 ammo per second", up to a full magazine, not affected by fire rate (L60-63); the data attack mixes a 1 s charge with a 2-round cost and the damage of one round (readings PB22 r82, PB23 r102, r104: impact 165 = 11 × 15; missed by the researcher). Charge levels: R3-NT-01 | combo right; Phantasma **changes** (R3-OQ-03, R3-NT-13); T22 |
| OQ-608 | Battery: delay floor, Shedu, debt, Dex Pixia | floor limits mods only; unaffected; regenerated; 0.25 s | partly | Shedu: 1 s when emptied, 0.4 s otherwise (L42), "Fixed Reload Speed Mods affecting the Shedu's ammo regeneration delay" (L117): right. Floor: Shedu and Imperator Vandal have printed delays below 0.5 s (0.4; 0.25 and 0.15), so the floor cannot raise a base value: right. Dex Pixia: page 0.3 s (2018) against module 0.25: the page is the default. Debt on batteries: not stated | Dex Pixia to 0.3, flagged; rest right |
| OQ-609 | Falloff: projectile speed; scalar; progenitor | proportional; scalar; none | partly | "will affect a weapon's **entire** Damage Falloff range accordingly" (`W:Projectile_Speed` L21), beams keep their length (L23). Incarnon flat and adding CO ignore falloff (`W:Damage_Falloff` L91-92; WF r4-5: "ignored by CO, and … also ignore falloff entirely"). Progenitor bonus: not stated | right; drop the mark on the scaling |
| OQ-610 | One explosion per launcher projectile; clusters | one per projectile; data count | partly | "Each additional rocket spawned by Multishot will spawn an overlapping copy **of the blaze**" (`W:Nightwatch_Napalm` L40; the researcher's quote left out the last three words) shows that multishot rockets land one by one; that each has its own explosion is inferred from it and from "Rockets explode" (`W:Ogris` L9). The opposite rule is printed only for hitscan and beam explosions (CO page notes; `W:Lizzie` L15). Clusters: AC-70 | right by inference; keep the mark |
| OQ-611 | Lingering effects: first tick, rate, stacking; `FireRate` 0 | immediate; data rate; independent; 1/s, 2 ticks | partly | **Tysis:** "3 ticks of 27 damage, over the course of 2 seconds" (L29), not 2; Stinger the same, "3 ticks … over 2 seconds (the first tick happens immediately on hit)" (L24). The page's formula is `floor(rate × (duration − delay)) + 1` (`W:Damage_over_Time` L147; the researcher left out the delay). It must not be used on the module's `EffectDuration`, which counts ticks on Stinger (3) and Paracyst (5): only Tysis and Coda Tysis need a count of their own. Torid: "Clouds do **not** instantly do damage" (L38), so its first tick is late. Clouds stack (L51, L53). Double hits of attached clouds: R3-NT-02 | Tysis **changes** (R3-NT-09); Torid's first tick R3-OQ-24 |
| OQ-612 | Incarnon form: Primed Chamber; end of form | none; not counted | partly | "Fixed the Vectis Incarnon Form benefitting from Primed Chamber on every shot" (`W:Primed_Chamber` L68): not on every shot; the first one is not discussed. Leaving the form: not stated | keep; first shot T23 |
| OQ-613 | Bow ×2: crossbows, Artemis Bow; efficiency; cycle | Class Bow plus list; debt; yes | partly | Crossbows: AC-77. Fire Rate page: "On **Bows**, most rifle mods … count twice" (L12). Bow cycle = charge + reload (§Fire Rate and Charge Time). Artemis Bow: "Charging speed is affected by fire rate mods" (L29), ×2 not stated | right except crossbows; Artemis Bow flagged |
| OQ-614 | Epitaph cadence and flags; Lizzie ammo | CT + 1/FR; `first` always; infinite | partly | **Lizzie is not infinite:** 275 rounds; timed ability casts "charge 55 ammo. Exalted Solo cannot be used when the fuel gauge is empty" (`W:Lizzie` L26). Epitaph: "The delay between shots is all based on its 1.5 fire-rate (0.67s)", no reload (L52): fits CT + 1/FR. Flags: `CalcIgnoresReload`, AC-24 | Lizzie **changes** (R3-OQ-06) |
| OQ-615 | Peacemaker: fire-rate ramp | linear in time over 3.5 s | partly | Weapon page: "minimum value of 0.25x, ramping up to 1.0x **after 20 bursts**" (`W:Regulators` L18-19, 2026-08-07); ability page: "over 3.5 seconds" (2024-03-23). The newer one names the weapon and ties the ramp to the same 20 bursts as the damage | **change** to per burst, flagged (R3-OQ-07); T24 |
| OQ-616 | Ramp on the AoE child of a beam; Onos | applies; applies | partly | Onos: AC-79, and its first tick is at 100 %: "starting at 100% and ending at 250%" (WF r269), so there is no separate 20 % start. AoE children of beams: only Gaze (Primary) still has one in the module (script); the others were removed | Onos closes the open half of AC-79; rest without effect |
| OQ-617 | Kitgun loaders; Sporelacer; Pax Charge | additive; one attack; `04` | answered | All three answered in round3-kitgun-zaw §3.1 (loaders add; split into two attacks; recharge table) | changes (AC-09, R3-KZ) |
| OQ-618 | Flight time; meaning of `Range` on projectiles | straight; ignored | **open** | No page gives flight rules. Without effect at the default distance | keep |
| OQ-619 | (closed) options | adopted | no longer relevant | Closed; the switch time is stated: "an animation equal to the weapon's reload speed" (e.g. `W:Paris_Incarnon_Genesis` L19) | – |
| OQ-620 | (closed) metric | adopted | no longer relevant | Closed, a modelling choice | – |
| OQ-621 | (closed) timing buffs | adopted | no longer relevant | Closed, a modelling choice | – |
| OQ-622 | (closed) D-082 | – | no longer relevant | Concerned the inspiration | – |
| OQ-623 | (closed) gauges | adopted | no longer relevant | Closed; fill rates in AC-73 | – |
| OQ-624 | Forms: inherited spool; bow cadence | no spool; CT + 1/FR | **open** | `W:Soma_Incarnon_Genesis` L43 describes the form as a "full-auto shotgun" with a lower rate and mentions no spool; no page gives a form's cadence. Phenmor spools down: AC-76 | keep, flagged; T25 |
| OQ-625 | Zymos: gating and head bonus | head hit, stun-capable; part P and h, no ΣHS | partly | Gate right: "if an enemy cannot be stunned (Demolisher, enemies with Overguard) then the spores will never spawn" (L33). Bonus: "**double** damage in addition to double critical multiplier" (L34), written when heads were 2×. New: base damage mods "apply to the 23 contact damage, but **do not apply to the 333 Toxin explosion**" of the spores (L36); crit damage mods and absolute crit chance bonuses "are applied twice" (L42, added by verifier) | add the spore rules (R3-OQ-25); T26 |
| OQ-626 | Speargun throw cycle; Cedo glaive | attack Reload/(1 + RS); 5 s | partly | Throwing "consumes 1 ammo, then reloads the weapon" (`W:Ferrox` L18): AC-83. Cedo: "approximately five" with the comment "value needs testing" (L43) | costs AC-83; times flagged |
| OQ-627 | Arbucep: rounds per trigger pull | 6 | **open** | The page says only that it "simultaneously fires six homing rockets" (L7). Module: six attacks, magazine 36 | keep, flagged; T27 |
| OQ-628 | Two fire modes, one magazine | independent | no longer relevant | A design choice: AC-188 | – |

- Verification: corrected (2026-12-29): all 32 rows read against their sources and the weapon modules. No outcome changed. Corrected: OQ-013 (Klamora's arithmetic), OQ-607 (a reading was missed), OQ-610 (quote cut short), OQ-611 (formula), OQ-624 and OQ-605 (page named), OQ-625 (two more rules).

### 2.4 The parts of OQ-415 and OQ-443

| Question | Item | Answer | Source | Decision |
|---|---|---|---|---|
| 415 | Absorb | fraction: 1.3 Strength and 20,000 damage give √6.5 = 2.55, cap 4.00 | `W:Absorb` L13, L19-20 | right (AC-140) |
| 415 | Plunder | Corrosive cannot combine further; +0.10 × Strength per enemy and per consumed stack, cap 2.00 × Strength | `W:Plunder` L20; `W:Universal_Weapon_Bonuses` | right |
| 415 | Haste Mote, Redline | additive with mods of the same stat | `W:Attack_Speed` L85 "all attack speed bonus is additive unless otherwise stated"; `W:Calculating_Bonuses` §Additive Stacking for fire rate and reload | right |
| 415 | Temporal Shot | operator only | AC-48 | delete |
| 415 | Eroding Rapids | factor on status chance, 1.25 / 1.5 / 1.75 / 2.0 by rank | `W:Focus/Vazarin` L110; `W:Status_Effect` §Status Vulnerability | **changes**, R3-OQ-08 |
| 415 | Shotgun Vendetta | additive | general rule | right |
| 415 | Strain Infection | +1.60 at 8 cysts, for one second, then from 0 again | `W:Strain_Infection` L28-29 | value right, time wrong: R3-OQ-26 |
| 415 | Sacrificial pair, Sentient part | +0.4125 per mod, flagged. The own table prints ×1.65, the notes "+41.3%" | AC-13 | see AC-13 |
| 415 | Mandonel field | Radiation × 2 after mods, IPS +1.00 with mods | `W:Mandonel` §Notes; `W:Buffing_Fields` table | **changes**, R3-OQ-13 |
| 415 | Exodia Contagion after 30 m | "increased by 0/100/200/300% plus (combo level - 1)/4": one bonus, two parts added; against Pressure Point not stated | `W:Exodia_Contagion` L26 | keep, flagged |
| 443 | Hata-Satya | with crit chance mods; "30% × (1 + 500% + 150%)"; an extra hit counts as one more hit | `W:Hata-Satya` L29-31 | AC-40 |
| 443 | Necrophagic Vigor | maximum health; share of the magazine that is refilled; full at 720 health and an empty magazine | `W:Necrophagic_Vigor` L42-48 | R3-OQ-15 |
| 443 | Dreadful Killshot | **current** health, steps of 20 %, full at 1,350 | `W:Dreadful_Killshot` L29-32 | AC-165 |
| 443 | Pain Points, Sentient Surge, Unseen Dread | one shared timer; at most 240 %; additive | their pages | right (AC-168) |
| 443 | Flux Overdrive | AC-38; the page gives the ends of the oscillation (0 and +100.8 %), not its shape | `W:Flux_Overdrive` L30-32 | mean 0.504 is ours |
| 443 | Amanata Pressure, Higasa Serration | random per enemy, never Void or Tau; whether Bind, Marrow and Rend belong to the pool is not said | `W:Amanata_Pressure` L29-30 | ENC13 fits |
| 443 | Final Tap, Triple Tap | Conclave only | AC-25 | delete |
| 443 | Styanax | 1 % per 40 shield points, "in real time"; rounding not stated | `W:Styanax/Abilities/Passive` | keep |

- Verification: confirmed (2026-12-29): the cited lines of all 18 rows read. The entries that repeat a register cluster agree with it.

### 2.5 Calculations used

- **Melee Duplicate has no recursion.** For crit chance c between 1 and 2 and crit multiplier D, a hit is worth D + (c − 1)(D − 1) and is yellow with probability 2 − c. Without recursion the total is that value × (3 − c); its maximum
  is at c = (3D − 4)/(2D − 2), exactly the formula of `W:Melee_Duplicate` L35 (checked for D = 2.5, 4 and 6). With recursion the factor would be 1/(c − 1), which grows without bound as c goes to 1 and has no such maximum.
- **Kohm family**, cost max(1, n/3) per shot: Kohmak 25 shots leave 0.67 of 40 rounds, Twin Kohmak 49 shots leave 0.67 of 80. Both pages say "one round left". Kohm: 66 shots cost 243 (page 244, magazine 245).
- **Beam ramp.** Kuva Nukor: 34 × (0.2 + 0.8 × 0.1/0.6) = 11.3, read 12 (0.338 to 0.368 of 34, so the fit is close, not exact; a first tick after 0.11 s, as WF says for Klamora, would give 11.8); with the first tick at the start value it would be 6.8 (start 20 %) or 10.2 (start 30 %), and with a 30 % start plus one tick 14.2.
  Averaged over 5 seconds from a fresh start the shift by one tick is worth +1.4 to +2.1 % (12 to 8 ticks per second).
- **Peacemaker**, 14.8 shots per second at full rate, no mods: per burst the 40th shot falls at 5.0 s; by time at 4.0 s. Shots in the first 2, 3.5 and 10 seconds: 10, 21, 113 per burst against 14, 32, 128 by time.
- **`BurstReloadDelay` × FR0:** Nagantaka and Nagantaka Prime 1.00; Kuva Kraken, Pandero and Pandero Prime 1.00; Cyanex 0.98; Corecracker 4.17; Tenet Diplos 0.10.
- **Shattering Impact, 6 armor per hit, level-200 Heavy Gunner** (base 500, unclamped 10,816, clamped 2,700), armor after 40, 70 and 80 hits: proportional 1,404, 432, 108; recomputed and clamped 2,700, 1,731, 433; subtracted after scaling 2,460, 2,280, 2,220.
- **Dread Incarnon form** below half health, Serration, two Galvanized stacks, one status: 470 × 2.65 × (1 + 0.8 + 1.0) = 3,487 by the general rule; 470 × 2.65 × 1.8 + 400 × 2.65 = 3,302 today (−5.3 %). The change this was meant to support is refuted (R3-OQ-16).
- Verification: corrected (2026-12-29): all nine recomputed with python3 (optimum for D = 2.5, 4, 6; the four Kohm magazines; ramp and ramp means at 8, 10 and 12 ticks; both Peacemaker forms; the eight `BurstReloadDelay` products; the nine armor values from E-5.2). Only the two times of the 40th shot differed.

### 2.6 The UNVERIFIED lines

Lines that belong to a question share its outcome (line numbers per document):

- **04.** OQ-106: 884; OQ-114: 1680; OQ-209: 1357; OQ-324: 2079; OQ-401: 469; OQ-402: 170; OQ-403: 494; OQ-404: 857; OQ-405: 894, 906; OQ-409: 351; OQ-410: 390; OQ-414: 1849; OQ-415: 1538, 1679, 2205; OQ-417: 1516; OQ-419: 232, 1819, 1825, 1841, 2635; OQ-424: 1974; OQ-425: 2133; OQ-429: 348; OQ-433: 194, 2126; OQ-435: 1481; OQ-436: 976; OQ-437: 1918; OQ-439: 2050; OQ-440: 1461; OQ-441: 1882; OQ-442: 281, 322, 1668; OQ-443: 1260; OQ-444: 473, 568, 2614; OQ-710: 1672; OQ-716: 2598; OQ-740: 1354
- **05.** OQ-009: 797; OQ-010: 702; OQ-011: 1070, 1364; OQ-026: 621; OQ-320: 416; OQ-502: 570; OQ-503: 573; OQ-505: 664; OQ-506: 916; OQ-507: 865, 894, 1488; OQ-509: 1368, 1372, 1375; OQ-511: 1262; OQ-512: 1228; OQ-514: 444; OQ-515: 422; OQ-517: 962, 1581; OQ-519: 808; OQ-520: 399; OQ-521: 1461; OQ-523: 1011, 1121; OQ-525: 1033; OQ-528: 1579; OQ-532: 691, 1469; OQ-533: 724, 1472; OQ-534: 388, 397, 1589; OQ-535: 1172; OQ-536: 1259, 1591
- **06.** OQ-012: 181, 302, 308, 1473; OQ-013: 806; OQ-014: 331; OQ-015: 465; OQ-601: 346; OQ-602: 348; OQ-604: 923; OQ-605: 377, 403, 407, 1379, 1471; OQ-606: 149, 214; OQ-607: 841, 1398; OQ-608: 433, 438; OQ-609: 965, 985; OQ-610: 1096; OQ-611: 1122; OQ-612: 690; OQ-613: 284, 1322; OQ-614: 618, 636; OQ-615: 940; OQ-616: 813; OQ-617: 1292, 1469; OQ-618: 1005, 1435; OQ-623: 762; OQ-624: 712, 738, 899; OQ-625: 1149; OQ-626: 655, 1418; OQ-627: 774; OQ-628: 1442

The pointer is the first question id on the line, or else the nearest one in the text around it.

These lines point to a question that another document owns; those questions are not in the counts above:

| Line | Question | State |
|---|---|---|
| 04:884 | `01` OQ-106, clamp per bucket | open there |
| 04:1354 | `07` OQ-740, thrown weapons and Melee Animosity | answered: still in the page's Bugs section, "ground throws will benefit from the bonus but will not consume stacks" (`W:Melee_Animosity` L46) |
| 04:1357 | `02` OQ-209, Melee Doughty | AC-119 |
| 04:1672 | `07` OQ-710, heavy slams of Arca Titron | the page says "the next Slam Attack"; stance slams benefit without consuming (`W:Arca_Titron` L27, L35); heavy slams are not named |
| 04:1680 | `01` OQ-114, Summoner's Wrath on companion weapons | answered: "stacks additively with other faction multiplier bonuses like Roar and Bane melee mods in the case of non-beast companions with melee weapons", and a second time on DoT (`W:Summoner's_Wrath` L29-37) |
| 04:2079 | `03` OQ-324, custom stat | a design choice |
| 04:2598 | `07` OQ-716, stance cells | AC-192 |
| 05:416 | `03` OQ-320, caps of Sisters and Coda | answered: R3-EN-08 |
| 05:621 | `00` OQ-026, binary32 order | answered: see OQ-504 |
| 05:702, 797 | `00` OQ-010, OQ-009 | AC-11 |
| 05:1070, 1364 | `00` OQ-011, overguard overflow | AC-17 |

#### Document 04, lines without a question id

| Line | What is marked | Outcome | Answer or pointer |
|---|---|---|---|
| 151 | legend of the mark | not a question |  |
| 398 | Longbow Sharpshot on an adding bow with ρ 0.5 | partly | formula stated for Daikyu ("[(1 + Serration) × (1 + Longbow Sharpshot)] + Galvanized Aptitude", `W:Longbow_Sharpshot` L35); ρ 0.5 is the CO page's own row, so the two combine by definition. Keep |
| 409 | Bramma bomblet ratio | answered | OQ-409: WF r138, 382 % |
| 462 | stance cells left blank | **open** | owned by `07` OQ-716 |
| 552 | flag name `ui_5x_UNVERIFIED` | answered | rename: AC-195 |
| 762 | row 181, 5× | answered | AC-195 |
| 845 | Tenet Plinx magazine factor | answered | "multiplied by the magazine capacity … 10x and 2x higher" (`W:Tenet_Plinx` Notes): AC-75 |
| 856 | marks in §5; Vauban, Navigator | answered | OQ-404 |
| 916 | bucket of four buffs | partly | OQ-405 |
| 1035 | four stack timers | answered | OQ-427, AC-168 |
| 1132 | mean of decaying buffs = half the peak | partly | linear decay is stated for Metamorphosis; the mean is arithmetic. A modelling choice |
| 1254 | Piercing Navigator: does the target's own hit count | **open** | "after 5 hits" (L28) does not say; effect at most +0.50 crit chance on one hit |
| 1266 | Final Tap | not a question | Conclave mod: AC-25 |
| 1267 | Triple Tap | not a question | Conclave mod: AC-25 |
| 1270 | Dreadful Killshot: maximum health, whole steps | answered | **current** health, whole steps of 20 %, cap at 1,350: AC-165 |
| 1271 | Necrophagic Vigor: input and duration | partly | health spent is "proportional to the percentage of the magazine being replenished", based on **maximum** health, full effect at 720 health and an empty magazine (L42-46); additive with mods. How long it lasts is not stated. R3-OQ-15 |
| 1273 | Sentient Surge maximum | answered | "up to 240%" = 4 tendrils: AC-168 |
| 1274 | Pain Points timer | answered | "all stacks expiring once the most recent one expires": AC-168 |
| 1276 | Flux Overdrive waveform | partly | AC-38; the waveform itself is not described |
| 1279 | Hata-Satya bucket, cap | answered | AC-40 |
| 1281 | Unseen Dread bucket | answered | additive with crit damage mods (L29): AC-168 |
| 1285 | Sentient Barrage bucket | **open** | the page has no note; the additive default stays (mod text "increase … by 300%") |
| 1287 | Amanata Pressure types | partly | "random for each enemy"; "Cannot inflict Void or Tau" (L29-30). Equal odds are not stated |
| 1288 | Higasa Serration types | **open** | no note on the page; by analogy with Amanata |
| 1338 | Shotgun Vendetta additive | answered | general rule: sources of the same kind of percentage are added (`W:Calculating_Bonuses` §Additive Stacking) |
| 1353 | Cascadia Empowered rules | answered | AC-37 |
| 1364 | Exodia Force on the struck target | answered | AC-168; scales with combo, stance, base damage, elements, faction; no crit, no status (`W:Exodia_Force` L27-32) |
| 1421 | Theorem Demulcent raises DoT | partly | additive and combining is confirmed with an example (L36-39); DoT not named, the U38 rule applies |
| 1446 | Absorb unit | answered | a fraction: √(0.00025 × 1.3 × 20,000) = 2.55 = +255 % (`W:Absorb` L20): AC-140 |
| 1452 | Styanax whole steps | **open** | "1% per 40 Shield points … changes in real time"; steps not stated, effect below 1 % crit chance |
| 1453 | Mesa passive additive | answered | general rule, as for line 1338 |
| 1455 | Banshee passive uptime | partly | 5 Puncture "to all enemies within 20 meters" on every ability; the uptime is a scenario input |
| 1463 | Haste Mote additive | answered | "all attack speed bonus is additive unless otherwise stated" (`W:Attack_Speed` L85); fire rate by the general rule |
| 1465 | Redline curve | partly | OQ-418 |
| 1470 | Plunder combining | answered | Corrosive is already a combined type, nothing is left to combine; listed as a universal elemental bonus |
| 1474 | Neutralizer, Lizzie Strength form | answered | "Damage Multiplier is **subtracted by 1** before being added to the weapon's Weapon Damage bonus, thus … -0.85 at 12% Strength" (`W:Neutralizer` L28): A += m·Str − 1. Closes `01` OQ-109 for Neutralizer |
| 1493 | Mandonel Radiation bonus | answered | multiplicative with mods, IPS additive (`W:Mandonel` Notes, `W:Buffing_Fields`): R3-OQ-13 |
| 1544 | Splinter Storm on weapons | answered | AC-141 |
| 1625 | Temporal Shot | not a question | operator only: AC-48 |
| 1641 | Biting Frost condition | answered | "frozen by 10 Cold status effects"; not on capped or overguarded enemies (L3, L45): AC-140 |
| 1717 | extra hits on Incarnon forms, column | answered | the table of `W:Extra_Hit` lists each source for weapons, forms, melee and arch-guns |
| 1758 | non-mod elements in Xata + Blast | **open** | the page's example has mods only |
| 1917 | halved mods on finishers | partly | OQ-407, OQ-437 |
| 2052 | Strain total | answered | "160% … provided all set mods are equipped and [there are] 8 cysts"; "only lasts for one second, then … starts over from 0%" (`W:Strain_Infection` L28-29): R3-OQ-26 |
| 2204 | Strength floor 10 % | partly | "can be used in conjunction with Overextended to achieve 10%" and the fix of "true <0% Power Strength scenarios" (`W:Power_Donation` L38, L60): 1 − 0.6 − 0.3 = 0.1 is plain arithmetic, no floor is shown |
| 2240 | register row about the inspiration | not a question | R-E |

#### Document 05, lines without a question id

| Line | What is marked | Outcome | Answer or pointer |
|---|---|---|---|
| 259 | internal paths as override | **open** | data errors; the wiki shows no modifiers for them |
| 308 | flag rules for unnamed parts | partly | the page defines the three flags (weak point, headshot, headcrit) but its new revision must be parsed: OQ-530 |
| 323 | headcrit on other factions | partly | the page now names Anarchs, Dax Anarchs, Scaldra; for the new factions R3-EN-04 |
| 329 | Juggernaut maw takes status only while open | answered | "When open, it also allows players to apply Status Effects" (`W:Juggernaut` L33): a state of the scenario, default open |
| 336 | Eidolon body 2× | answered | OQ-524 |
| 339 | Isolator Bursa front | partly | stated as 60 % reduction from the front; the form as a part is ours |
| 345 | U44 parts: multiplier | **open** | no number on the page |
| 349 | Juggernaut weak points: flags | partly | pages still disagree ("weakpoints" against bodyshot flags). `W:Juggernaut` L54: Sonar works on it |
| 367 | first part with P = 1 for Dedicant and Screamer | **open** | aim model, no source |
| 439 | Archons: all abilities blocked | partly | "immune to **most** Warframe abilities"; no list |
| 453 | Choralyst 25 % | answered | "Innate 25% Damage Reduction" (`W:Enemy_Body_Parts` L762): one statement, none against it |
| 454 | Mimic, Ortholyst 15 % | answered | same table, L766, L770 |
| 455 | Screamer 20 % | answered | same table, L935 |
| 627 | armor floored after scaling | answered | by the gadget (`Math.floor`), the wiki's statement |
| 671 | position of the party factor | answered | gadget: after the Eximus step and Steel Path; only rounding |
| 726 | Warden "+1.2 base Health" | **open** | "+1.2 health" on both pages, unit unclear; no overguard is stated |
| 785 | Guardian aura as a scenario factor | not a question | a modelling choice; not for Demolishers, capture targets and bosses (`W:Eximus` L116) |
| 888 | growth of strips over time | not a question | a modelling choice |
| 908 | constant rate of external strips | not a question | a modelling choice |
| 983 | True damage on Hounds | **open** | page names Toxin only. The Treasurer page names both (OQ-514) |
| 1052 | Profit-Taker shield type set | partly | not researched further here; round3-archmelee-necramech has the arch-gun side |
| 1137 | Archons: `all` | partly | as line 439 |
| 1187 | MS_att for beams, DoT, extra hits | **open** | OQ-510. `W:Damage_Reduction` L250-256 gives the DPS form "(total multishot)" for all attacks |
| 1460 | override path | **open** | as line 259 |
| 1531 | Void resistance of Eidolons | answered | "not resisted by any faction" (`W:Damage/Void_Damage` L15, current) against a note of U29.1: not applied is right |
| 1537 | maw | answered | as line 329 |
| 1587 | maw and belly flags | partly | as line 349 |
| 1935 | Sisters and Coda caps | answered | stated for all adversaries (`W:Adversary_System` L157): R3-EN-08 |

#### Document 06, lines without a question id

| Line | What is marked | Outcome | Answer or pointer |
|---|---|---|---|
| 289 | Komorex zoom fire rate additive | **open** | the zoom table prints "-75% Fire Rate"; additive by the general rule |
| 304 | 10/s also bounds Duplex | **open** | OQ-012; only above FR 10 |
| 361 | Grit cost in the form | partly | OQ-605 |
| 388 | Cedo 5 s | **open** | OQ-626 |
| 435 | floor of battery delays | answered | OQ-608 |
| 439 | per-shell split | partly | formula stated ("Reload Start and End Delay" and time per shell); split only on some pages |
| 447 | `BurstReloadDelay` is the lead | answered | OQ-606: equals 1/FR0 on six of eight |
| 456 | lead kept with timed reload | **open** | follows from the reading above: it is the ordinary delay, which `W:Reload` L6 says can be skipped on magazines. R3-OQ-27 |
| 492 | when timing buffs are read | not a question | a modelling choice |
| 601 | Duplex release gap 0 | answered | "completely voluntary, i.e. player-determined" (`W:Fire_Rate` L8) |
| 660 | no interpolation between charge levels | partly | OQ-607; Phantasma, Angstrum and Bow damage do depend on charge |
| 721 | switch time in the metric | not a question | a modelling choice; time = reload time is stated |
| 736 | Onos magazine; bow form cadence | partly | Onos AC-79; cadence OQ-624 |
| 747 | gauge attacks | answered | AC-73, AC-195 |
| 826 | a miss costs one count | answered | "1 combo count removed on miss instead of all of them" (`W:Sniper_Rifle` L184) |
| 885 | Aksomati Prime spool | **open** | the page has no numbers; 11 shots from the module |
| 887 | Secura Dual Cestra spool | answered | E-6.17 with the printed start 60 % and step 8 % (L20) reaches the full rate at the 6th shot; the page's "5 shots" is not needed |
| 1050 | Quanta cubes | partly | mechanics are on the page: 15 m flight, explode on contact (0.5 m) or after 8 to 9 s; 6 m if damaged by a player (`W:Quanta` L12, L45-47). Enough to schedule the contact hit at the attack's fire rate |
| 1073 | hit fraction and children | not a question | a modelling choice |
| 1086 | one explosion per Ogris rocket | partly | OQ-610 |
| 1232 | spool reset at reload | **open** | OQ-603 |
| 1252 | what sustained means scale | not a question | a modelling choice |
| 1265 | window mean of the sniper combo | not a question | a modelling choice |
| 1311 | Lizzie infinite | answered | no: R3-OQ-06 |
| 1312 | Artemis Bow cycle | partly | charge is affected by fire rate (L29); nock time not stated |
| 1355 | crossbows not doubled | answered | they are: AC-77 |
| 1361 | Epitaph EFR | partly | OQ-614 |
| 1372 | Kohm cost | partly | OQ-604 |
| 1377 | magazine bursts | answered | OQ-606 |
| 1381 | rounding | answered | OQ-601 |
| 1397 | Angstrum charge time | answered | "0.50/1.50 sec single/3 rocket(s), scales with magazine size" (`W:Fire_Rate` list): 0.5 s per round; damage per rocket R3-NT-03 |
| 1400 | Primed Chamber in the form | partly | OQ-612 |
| 1405 | Grit, Mayhem | partly | OQ-605 |
| 1415 | lingering clouds | partly | OQ-611 |
| 1421 | accessibility option | answered | OQ-012: does not change the rate |
| 1427 | Dex Pixia, Lizzie | partly | OQ-608, R3-OQ-06 |
| 1437 | Athodai alt-fire with ammo efficiency | answered | "will **not function** under the effects of any ammo efficiency or infinite ammo buff …, instead firing only for few seconds or not firing at all" (`W:Athodai` L49): give 0 and a warning, not a normal burst. R3-OQ-28 |
| 1440 | Cedo return | **open** | OQ-626 |
| 1457 | semi cap | answered | OQ-012 |
| 1459 | oracle check of the Kohm family | not a question | R-E |
| 1472 | whole-magazine lead 1/FR | partly | `W:Reload` L6 is general; the Plinx prints its own 2 s delay after the alt-fire (L12) |
| 1475 | Dex Pixia delay | partly | OQ-608 |

- Verification: confirmed (2026-12-29) with limits: the lists rebuilt by script: 243 lines, 127 with a question (each pointer is an id that stands on the line), 116 without; no line missing, double or extra; outcomes counted 48 / 34 / 20 / 14. The rows marked answered that cite a page were read there; those that cite a cluster were compared with its row; the open ones were not searched again.

### 2.7 Wiki edits of 2026-12-28 and 29 that concern other documents

Found while comparing the cache; not worked out here.

| Page (revision) | Change | Concerns |
|---|---|---|
| `Enemy Body Parts` (2839221) | the critical headshot doubles the weapon's "**total** critical multiplier …, including mods and flat bonuses such as from Cold"; before: "base" | 02 E-2.10 (check that h multiplies the flat part) |
| `Damage/Calculation` (2839192) | weak point part = multiplier + k × weak point bonus, k = 1.5 on a head; headshot bonuses a separate factor (1 + Σ); Piercing Caliber and Maim examples at +180 %; armor form with faction modifier | 02 §4.10, AC-05, AC-185 |
| `Damage over Time` (2839193) | "Viral does not enlarge the proc. Instead, each tick to health is multiplied by the Viral stacks active when it deals damage"; Electricity and Gas: the 7th tick deals no damage | 03, AC-119 |
| `Finisher` (2839243) | finisher hits proc no elements, since all damage is converted; small area of effect | 07 §9.11 |
| `Damage/Puncture Damage` (2839199, 2839201) | sixth stack with four mods; the cap of 3 for VIPs with Overguard added and removed again after a test (corrected by verifier) | AC-20; 03 E-3.2, 05 §4.4: R3-QA-06 |
| Weapon modules (2839253 to 2839255; from R3-NT) | Zylok pair fire rate 1.5; Kuva Nukor 0.5 rounds per tick, "tested" | AC-160 |

- Verification: corrected (2026-12-29): the diffs of eight of these revisions read. The Puncture row was incomplete. `Enemy Body Parts` (2839221) and `Ammo` (2839222) are marked "tested in game" in their edit comments.

## 3. Findings

Severity: **major** = at least about 10 % on a weapon, enemy or option the user can select; **minor** = less, or a label. All are for the spec as of commit 0298af3.

### R3-OQ-01 (major) Sonar multiplies an extra hit a second time

- **Spec:** 04 §6.2 (text after E-4.13), EC-04-39, OQ-412; 00 E-14.
- **Evidence:** `W:Sonar` L22, stated: "Damage buffs which inflict an Extra Hit of damage (such as Xata's Whisper and Toxic Lash) will have the weak spot bonus applied once to the initial hit, and again to the extra hit, stacking
  multiplicatively." Added on 2026-10-29 with the comment "Added info about extra hit damage buffs and double dipping". Against it `W:Extra_Hit` §Notes (2026-09-30): Xata's Whisper is "the only extra hit that does not have a forced 1x weakpoint multiplier".
- **Ruling.** The Sonar sentence is about this effect, names Toxic Lash and is newer. The other line can stay true for the body part's own multiplier.
- **Proposed rule:** for every extra hit except Xata's Whisper, XH = H_w · p · (1 + F) · M_son(part hit). Xata's Whisper stays as it is: its Part in E-4.13 already contains M_son, so nothing must be added there. By analogy the same for Detect Vulnerability, flagged.
- **Size:** Sonar 5×, Toxic Lash 0.30, body spot, H = 100: 500 + 150 = 650 today, 500 + 750 = 1,250 by the page. The Toxin proc takes the extra hit as its base and grows by the same factor.
- **Confidence:** medium-high (one editor, no numbers). T28.
- Verification: confirmed as the default, flagged (2026-12-29): both pages and the three edits of 2026-10-29 read; 650 / 1,250 and, on melee, 800 / 2,000 recomputed. The spec knows the contradiction and chose `W:Extra_Hit`; the Sonar page is the newer and more specific one. The rule was reworded so that Xata's Whisper is not multiplied a third time. No page shows a number, so T28 should come before a release.

### R3-OQ-02 (major) Tenet Diplos fires two shots per lock, not one

- **Spec:** 06 EC-06-25, OQ-606 (BC = 1).
- **Evidence:** `W:Tenet_Diplos` L8-12, stated since 2021: "burst-fire **2 shots** of seeking projectiles per target", "consumes 4 ammo (2 per pistol) per target", "Lock-on has a ~0.5 second delay after the burst ends before being able to lock-on again (affected by fire rate)".
  Module: burst delay 0.06 s, cost 2, fire rate 1.
- **Proposed rule:** "Lock-on Mode": BC = 2, 2 rounds each, pause 0.5 s / (1 + ΣFR) by the page (module: 1 s; page is the default, flagged). One target, one lock.
- **Size:** 2 / (0.5 + 0.06) = 3.57 shots per second against 1; with the module's pause 1.89.
- **Confidence:** high for two shots and four rounds, medium for the pause. T29.
- Verification: confirmed (2026-12-29): `W:Tenet_Diplos` L8 to L12 and the module (fire rate 1, burst delay 0.06, cost 2, no burst count) read; 2 / 0.56 = 3.57 and 2 / 1.06 = 1.89 recomputed. The register does not have it. Lock-on ignores headshots by default ("targets the enemy's body", L9): the rule should set the body part.

### R3-OQ-03 (major) Phantasma's alternate fire depends on the rounds spent

- **Spec:** 06 EC-06-45, OQ-607. **Same as R3-NT-13** in round3-sheet-notes-crosscheck, which has the full rule; this finding adds nothing to it any more.
- **Evidence:** *tested:* PB22 r82 and PB23 r102, r104: the bomb's impact is **165** without mods and 701 with Serration and Galvanized Savvy (165 × 4.25 = 701), on both Phantasmas. 165 = 11 × 15, and the base magazine is 11.
  *Stated:* `W:Phantasma` L60-64: "Damage dealt by the plasma bomb is **directly proportional to the amount of ammo consumed** … not affected by fire rate mods … a set 11 ammo per second". L75: the cost of a charge rises as the magazine empties, "it may consume 2/2/2/3/3/4/6 ammo"; WF r181 says this of taps.
  Module: charge 1 s, cost **2**, 15 + 73 + 5 × (3 + 18). The bomblets do "not scale with charge level" (RA38 r154, r156).
- **Rule:** an input "rounds spent" a (default: the full modded magazine); charge time a / 11 s without fire-rate scaling; cost a; impact **15 · a**; explosion 73 · a, flagged (alternative 36.5 · a); bomblets unchanged. A tap costs 2 rounds and deals 30.
- **Confidence:** high for the impact, medium for the explosion. T22 = IGT-168.
- Verification: corrected (2026-12-29): the researcher called the reference charge unknown and proposed a = 11 for the printed numbers, which leaves the impact at 15. Three readings in the cached sheets exclude that. His "damage ∝ a" for the whole attack also included the bomblets, against two rows of RA38.

### R3-OQ-04 (major, only in the time-to-kill pass) A Void reset removes all of a Sentient's resistance

- **Spec:** 05 §15.4, E-5.23 ("ρ parts removed; the Sentient 40 % parts stay").
- **Evidence:** the sentence the rule quotes, "These resistances cannot be removed by any of the methods listed above", was deleted from `W:Sentient` §Damage Adaptation on 2026-12-10 (rev 2829270). The page now says Void sources "will remove and reset **all** their acquired damage resistances" (L308). Stated; the editor gave no reason.
- **Proposed rule:** a reset sets adapt_res to 0 for every type, 40 % part included.
- **Size:** after a reset the adapted type deals 100 % instead of 60 %.
- **Confidence:** medium (rule (c): the newer state wins). T30.
- Verification: confirmed as the default, flagged (2026-12-29): the diff of revision 2829270 read. The editor moved the 40 % sentence up and dropped "cannot be removed"; the page now says "all their acquired damage resistances". No comment and no test, so the deletion could be an oversight. The factor 1 / 0.6 = 1.67 recomputed.

### R3-OQ-05 (major) Techrot Babau in Temporal Archimedea has 19,000 base health

- **Spec:** 05 §7.2, EC-05-16, OQ-532 ("both records are used as the module gives them").
- **Evidence:** U40.0.3 note on `W:Techrot_Babau` L66, stated by the developer: "Increased the Techrot Babau's Base Health from 1,500 to 10,000, and increased the Temporal Archimedea base health **bonus** from 1,000 to 9,000." The module's separate record has `Health = 9000`, which is the bonus alone.
- **Proposed rule:** give `techrot:Techrot Babau` `archimedea_health_bonus = 9000` and drop the second record, or set that record to 19,000. "always non-Eximus" (L43).
- **Size:** level 100, one player: 17.9 million instead of 8.5 million.
- **Confidence:** medium-high. T18.
- Verification: confirmed (2026-12-29): the note on `W:Techrot_Babau` L66 and both module records read (10,000 and 9,000); 17.94 and 8.50 million recomputed with E-5.2 to E-5.4 (Empowered × 2.5). That the module's 9,000 is the bonus alone is the obvious reading, not stated.

### R3-OQ-06 (major) Lizzie's fuel is finite

- **Spec:** 06 §11.3, EC-06-74, OQ-614 ("Lizzie infinite").
- **Evidence:** `W:Lizzie` L26: "Requires timed Backbeat ability casts to charge **55** ammo. Exalted Solo cannot be used when the fuel gauge is empty"; `W:Exalted_Solo` L30-31: five casts fill it. Module: 275 rounds, 1 per tick, 8 ticks per second; a wave costs 2.
- **Proposed rule:** a gauge of 275 rounds, full at the start; input "timed casts per minute", each +55 rounds up to 275. Without casts the gun stops after 275 / 8 = 34.4 s (sooner with fire rate). One cast every 6.9 s sustains it without fire-rate mods.
  `dps_sustained` = burst DPS × min(1, 55 × casts per second / rounds per second).
- **Confidence:** high for the gauge; whether ammo efficiency applies is not stated.
- Verification: confirmed (2026-12-29): `W:Lizzie` L26, `W:Exalted_Solo` L30 (casts of Pyrotechnics, Overdrive and Ripper's Wail; "5 Backbeat casts is needed to fully charge") and the module (275, cost 1, 8 per second; waves cost 2) read; 34.4 s and 6.9 s recomputed.

### R3-OQ-07 (major) Peacemaker's fire rate ramps with the bursts, not with time

- **Spec:** 06 §7.5, E-6.19, OQ-615.
- **Evidence:** `W:Regulators` L16-21 (added 2026-08-07), stated: "Damage and fire rate ramp up **for each burst fired** … A fractional multiplier is applied to fire rate, with a minimum value of 0.25x, ramping up to 1.0x **after 20 bursts**"; L29-30 repeats it. `W:Peacemaker` L31 (2024-03-23): "from 25% to 100% over 3.5 seconds".
- **Proposed rule:** r_i = FR · (0.25 + 0.75 · min(1, (b − 1)/19)), b as in the damage ramp. Keep the time form as an alternative, flagged.
- **Size:** first 3.5 s: 21 shots instead of 32; first 10 s: −12 %. With fire-rate mods the difference shrinks, since the ramp then runs faster.
- **Confidence:** medium. The two forms are close enough that both pages may describe one ramp roughly. T24.
- Verification: confirmed as the default, flagged (2026-12-29): both pages and their edit dates (2026-08-07 and 2024-03-23) read; 10 / 21 / 113 against 14 / 32 / 128 shots recomputed. "After 20 bursts" is read as full rate at burst 20, like the damage ramp.

### R3-OQ-08 (major) Eroding Rapids doubles status chance

- **Spec:** 04 §5.7, OQ-415 ("meaning UNVERIFIED", no effect).
- **Evidence:** `W:Focus/Vazarin` L110: "Vortex applies 25 / 50 / 75 / 100% **status vulnerability** to all enemies within it." `W:Status_Effect` §Status Vulnerability: "a **multiplicative** bonus to Status Chance", example 108 % × 1.4 = 151.2 %; "Guaranteed status effects … have no interaction".
- **Proposed rule:** an entry v = 1.00 in M_sc,t of 02 E-2.11 (class (u)). How it combines with Tau and Pageflight is `02` OQ-207.
- **Confidence:** high for the meaning.
- Verification: confirmed (2026-12-29): the node, `W:Status_Effect` L455 to L465 and the spec row 04 L1538 read; 108 % × 1.4 = 151.2 %.

### R3-OQ-09 (minor) Eidolons take Void and Tau procs

- **Spec:** 05 §4.4, D-511, OQ-534 (decision ALL).
- **Evidence:** `W:Eidolon_Teralyst` L81: "immune to all Status Effects, except for Void and Tau"; the Gantulyst (L118) and Hydrolyst pages (L113) describe both: a Void proc by the player makes the Eidolon hit itself and take Tau procs from its own attack. The list against it is tagged UpdateMe. Rule (b).
- **Proposed rule:** status_immune = ALL except VOI and TAU for the three Eidolons; Vomvalysts stay ALL. For Condition Overload this gives n up to 2.
- **Confidence:** high.
- Verification: confirmed, narrowed (2026-12-29): the three pages read. On the Gantulyst Xaku is excluded: it "remains immune to Xaku's Void abilities" (L97), so Xata's Whisper gives no Void proc there. Tau comes from the Eidolon's own attacks or from Tau weapons.

### R3-OQ-10 (minor) The first beam tick is already one tick into the ramp

- **Spec:** 06 E-6.15 ("tick i is multiplied by L at h_i"), OQ-013, D-078; register AC-78.
- **Same as R3-AMP-12**, found independently.
- **Evidence, tested:** `W:Continuous_Weapon` rev 2839259 (2026-12-29, comment "tested with an unmodded Kuva Nukor"): "12 of 34 damage … which fits one tick into the ramp-up". WF r496: Klamora's "first tick is at 31.111% after ~0.11s of firing".
- **Proposed rule:** tick i takes L at the **end** of its interval: L_k = min(1, s + (1 − s)(k + 1)/(0.6 · FR)). Onos starts at 100 % (WF r269) and needs no separate start.
- **Conflict to settle:** AC-78 gives the Kuva Nukor a start of 0.30 from its page. The reading fits 0.20 (11.3) and not 0.30 (14.2). A tested value beats a printed one: set the Kuva Nukor to 0.20. The other "30 %" pages of that family (Nukor and others) become doubtful; keep them, flagged.
- **Size:** first tick +67 % at 10 ticks per second; +1.7 % over 5 seconds.
- **Confidence:** high for the shift, medium for the Kuva Nukor's start.
- Verification: corrected (2026-12-29): the edit and WF r496 read; 11.3, 14.2, 31.11 % and +1.4 to +2.1 % recomputed. 12 of 34 means 0.338 to 0.368; one tick gives 0.333 (11.3), so the reading is near the rule, not equal to it. For the other weapons of AC-78 the revised rule of R3-AMP-12 holds: take a page's value as the level of the **first tick** and do not add the offset to it. Set the Kuva Nukor to start 0.20 plus one tick.

### R3-OQ-11 (minor) Incarnon magazine perks come before the percentage mods

- **Spec:** 06 E-6.6 and §5.5 (Mag+), OQ-602; 04 §5.12.
- **Evidence:** `W:Burston_Incarnon_Genesis` L56, `W:Braton_Incarnon_Genesis` L125 and AC-190 show that "Increase Base X" is a base bonus for multishot, crit damage, crit chance, status and damage. The U36 note made the wording uniform for all evolutions (`W:Incarnon` §Patch History). Inferred for the magazine: no page prints a number.
- **Proposed rule:** Mag = max(1, round((Mag0 + inc) · (1 + ΣMag)) + Mag+). Only non-Incarnon flats such as Stinging Truth stay after (`W:Calculating_Bonuses` L76-77).
- **Size:** Furis 78 instead of 71 rounds with Slip Magazine; Kunai with +270 % 74 instead of 47. Below 3 % on sustained DPS. 17 weapons have such a perk.
- **Confidence:** medium-high. T3.
- Verification: confirmed as an inference (2026-12-29): 17 pages with such a perk counted by script; 78 / 71 and 74 / 47 recomputed from the module's 35 and 10 rounds. The Burston line is about multishot, the Braton line about crit damage. `W:Calculating_Bonuses` L76 says the opposite only for flat mods.

### R3-OQ-12 (major for this target) Warframe Specters take the Orokin modifiers

- **Spec:** 05 §5.2, EC-05-08, OQ-521 (neutral).
- **Evidence:** `W:Damage/Orokin` L2 names "Warframe Specters" among the units that "receive increased damage from Puncture and Viral" and resist Radiation. In the module 14 of the 16 Specter records have an empty override, the other two an internal path.
- **Proposed rule:** by "page before module" the Orokin column, flagged, with neutral as the alternative.
- **Confidence:** medium. T16.
- Verification: confirmed as the default, flagged, low to medium confidence (2026-12-29): the page (sentence of 2024-07-27) and the 16 records of the module (14 empty, Feyarch and Equinox with a path) read. The module had the empty field from its first revision (2024-07-12), so the page is the newer one. But the owner's rule "page before module" speaks of weapon pages, and the module looks like game data. Three of the 16 (Volt, Ember, Mesa) are filed under Anarchs. The manager should confirm this one.

### R3-OQ-13 (major, one weapon effect) Mandonel's field multiplies Radiation

- **Spec:** 04 §5.6 (row "Weapon-made buffing field"), OQ-415 (E[RAD] + 1.00).
- **Evidence:** `W:Mandonel` §Notes: "Radiation Damage increase is **multiplicative** to other sources of Radiation damage such as Containment Breach or combined elemental mods"; Impact, Puncture and Slash "are additive to bonuses such as Comet Blast". `W:Buffing_Fields` agrees.
- **Proposed rule:** multiply the finished Radiation component by 2; keep the rest. Nothing where a shot has no Radiation.
- **Size:** with Radiation mods of +180 % 5.6 instead of 3.8 parts (+47 % on that type).
- **Confidence:** high for the order, medium for shots whose Radiation comes from mods only.
- Verification: confirmed (2026-12-29): `W:Mandonel` L24 to L27 and `W:Buffing_Fields` L129 to L130 read; 5.6 / 3.8 = +47 % recomputed.

### R3-OQ-14 (minor) Shooting Gallery counts twice on glaive explosions

- **Spec:** 04 §3.4 (bucket W), OQ-405.
- **Evidence:** it "affects both melee and ranged weapons" (`W:Shooting_Gallery` L19), and all bonuses of that kind with a statement are applied twice (`W:Exodia_Contagion` L123, `W:Rift_Torrent` L35-36, `W:Vex_Armor` L30). Inferred for this one.
- **Proposed rule:** M and W. Metamorphosis stays W; Provoked needs no bucket here, because only a secondary can be used while downed.
- **Size:** +9 % with Primed Pressure Point. **Confidence:** medium. T7.
- Verification: confirmed as an inference (2026-12-29): `W:Shooting_Gallery` L17 to L19, `W:Exodia_Contagion` L123, `W:Rift_Torrent` L35 to L36, `W:Vex_Armor` L30 read; none of the lists names Shooting Gallery. 3.625 / 3.3125 = +9.4 %.

### R3-OQ-15 (minor) Necrophagic Vigor's input

- **Spec:** 04 §5.3, OQ-443.
- **Evidence:** `W:Necrophagic_Vigor` L42-48: full effect needs 720 maximum health and an empty magazine; health spent = half of maximum health × share of the magazine refilled; additive with mods. L51: as of 2026-07-30 it does not work for clients (bug).
- **Proposed rule:** v = min(3.60, 0.20 · floor(0.5 · H_max · share / 20)); inputs maximum health and share (default 1). Whole steps are assumed. Add the bug as a note.
- **Confidence:** medium-high.
- Verification: confirmed (2026-12-29): the page's lead ("up to half of the user's Health"), its rank table and L42 to L51 read; 0.20 × 360 / 20 = 3.60 at 720 health.

### R3-OQ-16 (refuted) Dread's Incarnon form: the general rule fits the testers' row

- Moved to section 6. The spec's default (`cond_flat_excluded`) stays.
- Verification: refuted (2026-12-29): WF r67 to r69 and `W:Dread_Incarnon_Genesis` L48 to L52 read. The finding rests on a note that is missing in a sheet row and did not mention the page's own sentence.

### R3-OQ-17 (minor) Melee rivens cannot roll negative Damage

- **Spec:** 04 §8.2, §8.3, TV-04-45; 09.
- **Evidence:** `W:Riven_Mods`, value tables: "Melee Damage … — | —" in both negative columns; guns do have a negative range. Footnote 1 "Positive values only" on Melee Damage.
- **Proposed rule:** reject a negative Damage trait on melee and zaw rivens; keep the clamp for guns. **Confidence:** high.
- Verification: confirmed (2026-12-29): the value tables read: Melee Damage has no negative range, rifle (−133.6 to −163.3 %) and shotgun (−133.4 to −163.1 %) have one; footnote 1 stands on "Melee Damage".

### R3-OQ-18 (minor) Which ability a Melee Duplicate copies depends on the ability slot

- **Spec:** 04 §6.4, E-4.15, OQ-419 ("first in the buff list").
- **Evidence:** `W:Melee_Duplicate` L42-43: "the arcane prioritizes the ability occupying the earlier ability slot", with Saryn as the example.
- **Proposed rule:** order by slot: Toxic Lash is Saryn's third ability; a Helminth ability takes the slot it replaces. Needs the replaced slot from the build (T-14, T-15). Unknown slot: Toxic Lash first. **Size:** 0.60 against 0.26 of the hit on yellow crits. **Confidence:** high.
- Verification: confirmed (2026-12-29): L41 to L43 read (added 2026-05-28).

### R3-OQ-19 (minor) Secondary Enervate counts at most two hits per game tick

- **Spec:** 04 §4.1 (hit units), E-4.21, OQ-436.
- **Evidence:** `W:Hit_Mechanic` §Tick Rate and §Game Tick, a page the spec does not cite: hits of one tick form at most **two** groups, the first hit alone and all others together; extra hits join the second; Secondary Enervate is judged per group, Cascadia Empowered per enemy. `W:Secondary_Enervate`: both counters "cannot trigger more than 30 times per second".
- **Proposed rule:** stacks per shot = min(2, main hits that count + extra hits). One bullet with Toxic Lash gives 2, a shotgun sidearm with Xata's Whisper 2, not 1 + 1 per pellet. Read the whole page for the other per-hit triggers of §4.1.
- **Confidence:** medium (the page is marked "community" and has open notes).
- Verification: confirmed, flagged (2026-12-29): the whole page read. Its Karak and Cernos Prime tables fit the rule: three pellets form one group, Xata's Whisper the second. The page adds that two groups form only when the hits come faster than the tick, so two is a maximum. Big crits count once per tick for the reset, which E-4.21 already has. Use min(2, (main hits > 0) + (extra hits > 0)) for hitscan pellets.

### R3-OQ-20 (minor, finisher mode only) Valence weapons: the halved finisher is gone

- **Spec:** 04 E-4.17 (M_valence = 0.5), OQ-407; 07 §9.11.
- **Evidence:** `W:Finisher` rev 2839243 (2026-12-29), comment: "Removed the bug about weapons with Valence Bonuses dealing half damage, as that bug seems to have been fixed." The same edit adds that finishers apply no elemental status.
- **Proposed rule:** M_valence = 1; no status rolls on finisher hits. The crit term of `W:Stealth` L49 (rewritten 2026-02-28) stays the default. **Size:** × 2. **Confidence:** medium-high.
- Verification: confirmed (2026-12-29): the diff of revision 2839243 read. "Seems to have been fixed" is no test. The crit formula of the Finisher page (2019) is still there after that edit, so the Stealth page's formula remains a choice by date.

### R3-OQ-21 (minor) A duplicated slam does not pass the shield gate

- **Spec:** 05 §17, E-5.25 (`g = 1` for every extra hit).
- **Evidence:** `W:Melee_Duplicate` L44: the instance made from area damage (slams, Exodia Contagion's explosion) "does not bypass enemy Shield Gating despite abilities such as Toxic Lash or Xata's Whisper bypassing them".
- **Proposed rule:** a Melee Duplicate takes the gate factor of the hit it copies; for the explosion of Exodia Contagion, 0. **Confidence:** medium-high.
- Verification: confirmed (2026-12-29): L44 read.

### R3-OQ-22 (minor) The Treasurer's shield also blocks True damage

- **Spec:** 05 §4.5, §10.2. **Evidence:** `W:Treasurer` L54: "Toxin and True damage do not bypass the Treasurer's shields and deal no damage."
- **Proposed rule:** `toxin_blocked = nullify` covers TOX and TRU for this unit. **Confidence:** high.
- Verification: confirmed (2026-12-29): L30 and L54 read.

### R3-OQ-23 (minor) Default layer mask of vulnerabilities

- **Spec:** 05 §13, OQ-523; 04 §5.7. **Evidence:** `W:Overguard` L19 "Damage Vulnerability applies normally to Overguard"; the U37 list names eight abilities (`W:Damage_Vulnerability` §Patch History), Petrify is not among them.
- **Proposed rule:** full mask for the eight; {HP} for older abilities without a statement stays, flagged. The Overguard sentence alone would make {OG, SH, HP} the default for all; the manager decides. **Confidence:** medium.
- Verification: confirmed (2026-12-29): the U37 list has eight abilities; Petrify is on `W:Damage_Vulnerability` as an ability but not in that list.

### R3-OQ-24 (minor) Torid's cloud does not tick at once

- **Spec:** 06 E-6.25 ("first tick immediate"), OQ-611.
- **Evidence:** `W:Torid` L38: "Clouds do not instantly do damage, so enemies that are quick may run through the cloud without taking any damage." Mutalist Cernos: the cloud appears 0.25 s after the arrow (L17). Stinger ticks at once (L24).
- **Proposed rule:** per-weapon field `first_tick_delay`: Torid one tick interval (1 s, assumed), Mutalist Cernos 0.25 s, others 0. Ten ticks in ten seconds either way. **Confidence:** medium.
- Verification: confirmed (2026-12-29): `W:Torid` L38, `W:Mutalist_Cernos` L17, `W:Stinger` L24 read. The length of Torid's delay is not stated.

### R3-OQ-25 (major) Zymos: base damage mods do not raise the spore explosions, and crit bonuses count twice on the spores

- **Spec:** 06 §9.2, EC-06-86; 04 §2.14 row 150. No rule today: the 333 explosion takes every mod, once.
- **Evidence:** `W:Zymos` L35-42, stated, for the "second-stage projectiles": "Base damage from mods like Hornet Strike and Magnum Force apply to the 23 contact damage, but **do not** apply to the 333 Toxin explosion"; "Elemental mods apply normally"; "Faction Damage applies normally"; Multishot raises the number of first
  projectiles, "but not the 6 spores"; "**Critical Damage mods and absolute critical chance bonuses are applied twice**"; the contact hit has 0 % natural status chance. `W:Secondary_Enervate` agrees ("absolute crit bonuses like enervate applied twice to its homing spores"), and WF r365: "Gain CC and CD bonuses twice (2x) currently, sometimes applies them twice (^2). Very volatile."
- **Proposed rule:** "Homing Spore Explosion": A = 0; elements, status and faction as before. Both spore attacks: ΣCD_rel and ΣCC_abs count double, flagged; no status roll on "Homing Spore Contact"; the count stays 6.
- **Size:** × 1/3.2 with Hornet Strike. The six spores "randomly select enemies within 20m of the host enemy"; that they hit the first target at all is an assumption of the spec, so consider 0 as the single-target default.
- **Confidence:** medium-high for the base damage, medium for the doubled crit bonuses (the section is tagged UpdateMe).
- Verification: corrected (2026-12-29): the researcher quoted one line of the list and wrote that faction bonuses are not mentioned; L40 says they apply. The crit, status and multishot lines were added.

### R3-OQ-26 (minor) Strain Infection's maximum lasts one second

- **Spec:** 04 §9 (row Strain), §5.3. **Evidence:** `W:Strain_Infection` L28-29: 160 % with 8 cysts, "This state only lasts for one second, then the process starts over from 0%"; `W:Strain_Set`: cysts erupt every 25 s.
- **Proposed rule:** `all_max` +1.60; `simulated` the mean of a staircase over the 25 s cycle. With cysts at 3, 6, … 24 s (2 per 6 s, the set's table read as a duration) that is +0.74 on average. **Confidence:** high for the second, medium for the spacing.
- Verification: confirmed (2026-12-29): both pages read; +0.736 recomputed for cysts at 3, 6, … 24 s.

### R3-OQ-27 (minor) `BurstReloadDelay` is the ordinary reload delay

- **Spec:** 06 §5.8 (E-6.10), OQ-606. **Evidence:** it equals 1/FR0 within rounding on Nagantaka, Nagantaka Prime, Kuva Kraken, Pandero, Pandero Prime and Cyanex (2.5), and `W:Reload` L6 defines the delay as "the reciprocal of the weapon's Fire Rate".
- **Proposed rule:** use 1/r (modded) on these six, so fire-rate mods shorten it and T-40 can skip it; keep the printed value for Corecracker (1 s) and Tenet Diplos. **Confidence:** medium-high.
- Verification: confirmed (2026-12-29): the module has the field on eight attacks (the spec counts seven); products 1.00, 1.00, 1.001, 1.001, 1.001, 0.981, 4.17 and 0.10. That it is the ordinary delay is an inference from the numbers.

### R3-OQ-28 (minor) Athodai's burst does not work with ammo efficiency

- **Spec:** 06 EC-06-84 (evaluated with AE := 0). **Evidence:** `W:Athodai` L49: "will not function under the effects of any ammo efficiency or infinite ammo buff …, instead firing only for few seconds or not firing at all."
- **Proposed rule:** no normal burst: mark the combination as not supported, with a warning. 0 is one of the two outcomes the page names. **Confidence:** high that it is broken, low for what is left of it.
- Verification: confirmed, softened (2026-12-29): L49 read; "firing only for few seconds" is not 0.

### R3-OQ-29 (major) Enemy Necramechs cannot be armor stripped and are capped at 4 stacks of every status

- **Spec:** 05 §4.4 (row "enemy Necramechs", RAD 4 only), §9.6 (strip immunity), EC-05-66, OQ-520; group "Enemy Necramechs" of §4.1 (8 records).
- **Evidence:** `W:Necramech_(Enemy)` L90-91, stated: "Can only receive up to 4 stacks of any status effect with the exception of Impact which can stack up to 6 times …" (since 2020-11); "They are completely **immune to any source of armor strips**, including Corrosive, Heat and Warframe abilities."
- **Proposed rule:** `armor_strip_immune = all` including status strips; cap 4 on every status (Impact as decided in R3-EN-08); Radiation raises only damage from allies.
- **Size:** a Rogue Voidrig (base 500) stands at 2,700 armor from about level 50 on and takes 10 % of the damage. Our model lets 10 Corrosive stacks and Heat bring that to 71 %, 7 times too much, and a full strip to 100 %.
- **Confidence:** high. The strip line dates from 2024-07-01, after U36 (June 2024), and the unit pages repeat it: `W:Rogue_Voidrig` L21, `W:Rogue_Bonewidow` L20 ("Immune to all forms of armor strips", 2025-01-08). The cap line is from 2020-11. T32.
- Verification: confirmed, strengthened (2026-12-29): the three pages, the eight records and the spec rows read; dates taken from the histories (the first version feared that the line was older than U36). 2,700 armor from level 50 for base 500; 0.715 at 270 armor, 7.2 times 0.10. The Demolisher and Descendia records have base armor 75 to 125 and reach the clamp later.

### R3-OQ-30 (major) Damage reduction missing for the H-09 Efervon Tank and two Index enemies

- **Spec:** 05 §4.5 (no row), §4.4 L422, OQ-515.
- **Evidence:** `W:H-09_Efervon_Tank`: "the Tank has an **innate 85% Damage Reduction in addition to its armor**" (Phase 1); second form "immune to Status Effects, in addition to retaining its 85% damage reduction"; L146-153: "immune to most sources of armor removal", except Shattering Impact,
  Amalgam Argonak Metal Auger, Latron's Flensing Spikes, a Banshee augment, and Heat and Corrosive in Phase 1 under "a status cap of 4". `W:H-09_Apex` transcludes the two phase texts (not the notes on strips and the cap). `W:Raptor_RX` L13: "innate 40% Damage Reduction in addition to its armor"; the module already has its real base values (2,500 shields, 1,000 health, 50 armor).
  `W:Auditor` L37-39: "innate 40% … While facing an enemy, Auditor gains another 50% … Stacks multiplicatively … for a total of 70%".
- **Proposed rule:** `innate_dr[HP]` 0.85 for the four records `scaldra:H-09 Efervon Tank`, `scaldra:H-09 Apex`, `techrot:H-09 Efervon Tank (Techrot)` and `techrot:H-09 Apex (Techrot)`; cap 4 on the first two, `status_immune = ALL` on the last two; ability strips off. Raptor RX 0.40; Auditor 0.40 only,
  because the module's part "Front: 0.5x" already is the other 50 %: adding a second part would count it twice.
- **Size:** × 0.15 and × 0.60.
- **How it was missed:** the spec's table was built from `W:Damage_Reduction` and `W:Enemy_Body_Parts`, which do not list these. The unit pages of the remaining bosses should be searched the same way.
- **Confidence:** high.
- Verification: corrected (2026-12-29): the four pages and six records read. The Apex's second form was missing; the Auditor's front bonus is already in the data; cap and strips of the Apex are carried over from the ordinary Tank by analogy.

### R3-OQ-31 (major) Two more enemies scale their damage reduction with the weapon's DPS, and ticks have their own formula

- **Spec:** 05 §15.3 (E-5.22, Orphix only), OQ-512.
- **Evidence:** `W:Deimos_Therid` L28-61 and `W:Undying_Flyer` L17-50, stated, the same numbers on both: with X the DPS without crits (damage after faction, armor and other reductions, quantized, × modded fire rate × multishot × body part):
  1 up to 1,000; 0.8 + 200/X to 2,500; 0.7 + 450/X to 5,000; 0.4 + 1,950/X to 10,000; 0.2 + 3,950/X to 20,000; 0.1 + 5,950/X above. "Critical Hits are applied after". For ticks: the same steps with X = tick damage **including crit** × fire rate × multishot; for Heat the accumulated tick.
  U40.0.2 lists the enemies that lost attenuation; neither is on it. The Amalgams, whose pages still print such formulas (Alkonost, Satyr, Heqet, MOA), are on it. Condrix and Optio have the text without numbers.
- **Proposed rule:** `dps_dr = therid` for `infestation:Deimos Therid`, `infestation:Undying Flyer`, `infestation:Deimos Undying Flyer` and `infestation:Ancient Undying Flyer` (one page for the three Flyers); E-5.22 with a table per enemy; a second X for ticks, also on the Orphix (by analogy, flagged).
- **Size:** × 0.40 at 20,000 DPS, × 0.16 at 100,000.
- **Confidence:** medium-high (formulas of 2020 and 2021, no later note). T33.
- Verification: corrected (2026-12-29): both pages, `W:Orphix`, the four Amalgam pages, Condrix and Optio and the U40.0.2 list read; the six steps are continuous and give 0.3975 at 20,000 and 0.16 at 100,000. Two Flyer records were missing. The formulas date from 2021-04-26 (Therid) and 2020-12-27 (Flyer). `W:Misery` has a formula of the same kind, which must not be used (see OQ-510).

### R3-OQ-32 (major) More unit pages state reductions, resistances and immunities that the spec lacks (added by verifier)

- **Spec:** 05 §4.4, §4.5, D-510. **How found:** a script fetched the pages of all enemy records (575 exist under the record's link) and searched them for reductions, immunities, caps and strip immunity; every hit was compared with the spec and with the module.
- **Evidence and proposed rows**, all stated, none tested:

| Record | Row | Source |
|---|---|---|
| `unaffiliated:Tomb Guardian` | `type_res` PUN, SLA 0.50 | `W:Tomb_Guardian` L11 (2026-01-08) |
| `sentient:Eidolon Vomvalyst` | `innate_dr` 0.50, both forms; the energy form takes only the Operator's Void damage | `W:Eidolon_Vomvalyst` L42, L45 |
| `infestation:Mutalist Alad V` | `type_res[TOX]` 0.70 | `W:Mutalist_Alad_V` L107 |
| `corpus:Azoth` | `innate_dr[HP]` 0.20 | `W:Azoth` L11 |
| `corpus:Derivator Crewman` | `innate_dr[HP]` 0.25, "but not shields" | `W:Derivator_Crewman` L13 |
| `grineer:Demolisher Heavy Gunner`, `grineer:Demolisher Kuva Guardian` | `innate_dr[HP]` 0.20 (the spec has it for the Demolisher Juggernaut and Bursa only) | `W:Heavy_Gunner` L22, `W:Kuva_Guardian` L35 |
| `grineer:Hyekka Master` | `type_res[SLA]` 0.80 beside the Heat value; variants by link | `W:Hyekka_Master` L28 |
| Kuva Guardian | Slash, Toxin and Gas status damage × 0.5; status durations 2 to 5 s; immune to a status for 10 s after receiving it | `W:Kuva_Guardian` L24-33 |
| `unaffiliated:Wolf of Saturn Six`, `unaffiliated:Follie` | `status_immune = ALL` | `W:Wolf_of_Saturn_Six` L33, L81; `W:Follie_(Enemy)` L17 |
| `corpus:Kyta Raknoid`; `corpus:Scyto Raknoid`; `corpus:Coolant Raknoid` | immune to VIR, MAG, IMP; to IMP; to VIR, MAG, COR, IMP | their pages L33; L15; L30 |
| `grineer:Kela De Thaym` | immune to VIR | `W:Kela_De_Thaym` L123 |
| `infestation:Infested Oni` | cap 4 on every status | `W:Infested_Oni` L16 |
| `grineer:Janus Captain Vor` | `armor_strip_immune = all`; health × 1.33 / 1.66 / 2 for 2 / 3 / 4 players | `W:Janus_Captain_Vor` L36-40 |

- **Contradiction with the spec:** D-510 leaves out the immunities of the Kyta and Scyto Raknoid and of the Wolf because "no per-type page or module record lists them". Their own pages do.
- **Not proposed:** states that depend on what the enemy is doing (Conculyst's whirlwind 50 %, Tarask Bursa's tethers, Deimos Saxum's shoulders) and vague lines (Mutalist Osprey "appear to be immune", Ratel, Corvette).
- **Size:** × 0.20 (Slash on the Hyekka Master) to × 0.80 on the named damage.
- **Confidence:** medium-high for each row (one page each).
- Verification: added by verifier (2026-12-29); one pass, nobody has checked it a second time. The search only finds these words; a page that says it in other words is missed.

## 4. In-game tests

Simulacrum unless stated. "Factor" is relative to the unmodded body hit. T28 to T30, T32 and T33 check findings; the others settle open parts. Order: size of the effect.

| Test | Settles | Set-up | Expected under each reading |
|---|---|---|---|
| T1 | OQ-402 | Koumei, arch-gun whose hits add, decree at level 1, target with 1 and then 5 Cold stacks, no damage mods | once: factor 1.8 and 1.8. Per stack: 1.8 and 5.0. Only on Frozen: 1.0 and 1.0 (10 stacks: 1.8) |
| T22 | R3-OQ-03 | = IGT-168. Phantasma, no mods, alternate fire on one target: a tap (note the rounds) and a full charge | impact 30 on a tap of 2 rounds and 165 at 11 (read in 2022 and 2023); explosion 146 and 803 at 73 per round, or 73 and 401.5 at 36.5 per round |
| T28 | R3-OQ-01 | Banshee's Sonar on the torso, subsumed or allied Toxic Lash, gun with hit H, non-crit | extra hit 0.3 × 5 × H (once) or 0.3 × 25 × H (twice), at 100 % Strength |
| T18 | R3-OQ-05 | Temporal Archimedea survival, solo, Hell-Scrub Babau at a known level | level 100: 17.9 million health, or 8.5 million |
| T4 | OQ-506 | Shattering Impact rank 5, level-200 Heavy Gunner, damage after 40 hits | factor 0.351 (proportional, 1,404 armor), 0.100 (recomputed, 2,700) or 0.141 (subtracted, 2,460) |
| T14 | OQ-510 | Archon, one sniper hit at two damage levels X1, X2 without multishot; readings A1, A2 | the limit C = X·A/(X − A) must come out equal from both; p = C / maximum health |
| T5 | OQ-507 | Polarize (100 % Strength) and Terrify (60 %) on a unit at 2,700 armor, both orders | percentages first: 680 armor, factor 0.548. Points first: 920 armor, factor 0.475 |
| T29 | R3-OQ-02 | Tenet Diplos, no mods, aim at one target, 10 bursts | 20 shots and 40 rounds in about 5.6 s (page), about 10.6 s (module) |
| T16 | R3-OQ-12 | Pure Puncture and pure Radiation weapon on an Excalibur Specter | Orokin: 1.5 and 0.5. Neutral: 1.0 and 1.0 |
| T9 | OQ-422 | Two players with Mecha Empowered, marked target | adding: 4.0. Multiplying: 6.25 |
| T30 | R3-OQ-04 | Battalyst after one adaptation, hit by the adapted type before and after a Xata's Whisper proc | before 0.06 of normal; after 1.00 (all removed) or 0.60 |
| T2 | OQ-438 | Magnus with Primed Pistol Gambit only, 40 headshots after dodges | ×5: 316 % crit chance, 84 % red tier 3 and 16 % tier 4. ×6: 379 %, 21 % and 79 % |
| T12 | OQ-503 | Health of a Narmer unit at level 100 | base × 107.8 (Default) or × 250.9 (Corrupted), base level 1 |
| T24 | R3-OQ-07 | Peacemaker, no fire-rate mods, count the hits in the first 3.5 s (video) | 32 by time, 21 by bursts |
| T7 | OQ-405 | Glaive explosion. (a) Primed Pressure Point and Shooting Gallery; (b) Condition Overload, 2 statuses, Arcane Arachne, no Pressure Point | (a) 3.31 once, 3.63 twice. (b) (1 + 1.6) × 2.5 = 6.5 or 2.5 + 1.6 = 4.1 |
| T20 | OQ-535 | Slash proc on a Juggernaut's open belly from a rifle and from a melee weapon with equal hits | equal ticks (only the 90 % applies), or the melee tick at half |
| T26 | OQ-625 | Zymos headshot on a Grineer, no mods; then with a Deadhead arcane | explosion 953 × 3 or × 2; with +30 % headshot damage unchanged or × 1.3 |
| T8 | OQ-414 | Primary Debilitate, 10 Corrosive stacks, gun with 100 base and +180 % Corrosive from two mods | Toxin tick 266 if the extra proc is seeded by the whole hit (280 × 1.9 × 0.5), 96 if by the base damage |
| T6 | OQ-403 | Slash tick, adding hitscan, 100 base, Serration, C = 0.8, Eclipse × 3 | 306.6 if Eclipse skips the CO part, 362.6 if not |
| T11 | OQ-441 | Melee Afflictions ticks with and without Condition Overload, same source proc count | ratio (1 + A + C)/(1 + A), or 1 |
| T21 | OQ-603 | Soma: empty the magazine, reload (3 s), film the first six shots; repeat with pauses of 0.5, 1 and 2 s | slow start after the reload, or full rate; the pause gives the spool-down time |
| T3 | OQ-602 | Furis with Extended Volley (+25) and Slip Magazine: arsenal value | 78 (before mods) or 71 (after) |
| T13 | OQ-509 | One body hit of D = 1,000 on a unit with 100 shields and no armor; then a rocket explosion | hit: 45 to health (5 % of the rest) or 50 (5 % of all). Rocket: the same, or 0 |
| T27 | OQ-627 | Arbucep, one trigger pull with 36 rounds | counter 30 or 35 |
| T25 | OQ-624 | Paris Incarnon form: time of the 20th shot | 35.0 s with 1/FR, 28.35 s with the nock time |
| T15 | OQ-517 | Weapon with three types below 10 damage each on 2,700 armor, with and without Molecular Prime (× 2) | the per-hit total 6 with Prime if the floor comes first, about 5 if it comes last |
| T19 | OQ-534 | Any status on a Choralyst and an Anu Pyrolyst | icon appears or not |
| T17 | OQ-525 | Corpus Crewman, level 30 and 100: time until the shield returns after a break and after half damage | 3 s after a break; the rest is unknown |
| T10 | OQ-435 | Ripper's Wail buff icon every second after the last timed cast | gives the decay |
| T23 | OQ-612 | Vectis Incarnon form with Primed Chamber: first and second shot of the form | first × 2, or both equal |
| T32 | R3-OQ-29 | Rogue Voidrig, level 100: 10 Corrosive procs and Heat, then the same hit again; read the stack counters | same number, counters stop at 4 (page); or about 7 times the damage |
| T33 | R3-OQ-31 | Deimos Therid in the Simulacrum, automatic rifle with and without a fire-rate mod, non-crit hits | the hit gets smaller when only the fire rate rises; or stays equal |
| T34 | OQ-442 (added by verifier) | Dread Incarnon form with Hitman's Opportunity, no damage mods, same body part above and below 50 % health | below ÷ above: 1.85 (870 against 470, the flat 70 left out) or 2.00 (general rule) |
| T35 | R3-OQ-25 (added by verifier) | Zymos headshot with a second enemy near, crit damage mod on and off; read a yellow crit of a spore explosion | crit multiplier with the mod counted once or twice; the 333 unchanged with Hornet Strike |
| T36 | R3-OQ-32 (added by verifier) | Tomb Guardian is quest-only; so Eidolon Vomvalyst and Hyekka Master: one hit of a known type against a neutral one | factor 0.5 on the Vomvalyst; Slash factor 0.2 on the Hyekka Master |
| T31 | OQ-508 | Rank-1 Sharpened Claws and one Corrosive Projection | 22 % of the armor left (adding) or 32.8 % (multiplying) |

- Verification: corrected (2026-12-29): the expected numbers recomputed (T1, T2, T3, T4, T5, T6, T7, T8, T9, T12, T13, T15, T16, T18, T22, T24, T25, T28, T29, T30, T31): no difference except T22, which was rewritten. T34 to T36 added. T10, T14, T17, T19 to T21, T23, T26, T27, T32 and T33 have no number to recompute or only a direction.

## 5. Open points

1. **Nine questions stay open** with nothing new in the sources: OQ-403, 438, 507, 510, 517, 533, 618, 624, 627. Of the 50 partly answered ones the open rest has a test above, except where the table says that the size is negligible or that an input covers it.
2. **OQ-510 weighs most.** Attenuation limits every boss number, and no source has given a fraction since U40 except for Hemocyte, Lephantis and the Eidolons.
3. **For the manager to decide, no source can:** OQ-421 (Covenant split), 432 and 628 (modelling), 437 (finisher mode), 527 (views), the default mask of R3-OQ-23, and (added by verifier) ×5 or ×6 for Deadly Maneuvers until T2 is done (OQ-438).
4. **`W:Hit_Mechanic` is not in the spec.** It describes how hits of one tick are grouped and how DoT of one tick merges into one number. I used it for OQ-436 only. It may bear on on-hit triggers and on the "+1" per group of AC-18; somebody should read it whole.
5. **Page starts of the beam ramp.** R3-AMP-12 has the working rule: a printed start is the level of the first visible hit. The Kuva Nukor reading (0.35) contradicts its own page (0.30) either way. One reading each on Nukor, Amprex and Ignis would show whether the other printed starts mean the first visible hit rather than the start of the ramp.
6. **Unit pages.** R3-OQ-29 and 30 came from pages that neither the spec nor the earlier rounds had read. The verifier ran the search over all 575 unit pages; the result is R3-OQ-32. Enemies whose record links to no page of its own, and wording the search does not know, remain unchecked.
7. **Weak evidence.** R3-OQ-01, 04, 07 and 12 rest on one page each without numbers. The rules of the owner decide them; a test should confirm them before a release. R3-OQ-12 also needs the manager's word on whether "page before module" covers enemy records.
8. **Rules on the shared pages are moving.** More than ten of the pages used here changed within 24 hours. Pin the revisions listed in 2.7 when the spec is edited, and compare again before SPEC-98.
- Verification: corrected (2026-12-29): points 3, 5, 6 and 7 updated. Point 4 checked: the page is not in docs/mechanics; only round3-flat-and-excluded-bonuses uses it too. I read it whole: besides R3-OQ-19 it says that Slash and Toxin ticks of one group are added into one number, which fits the "+1 per group" of AC-18, and that clones of Hall of Mirrors trigger no extra hits.

## 6. Refuted during verification

- **R3-OQ-16, "Dread's Incarnon form follows the general rule (+5.6 %)".** WF r69 says "Hitman's Opportunity Damage bonus ignores CO, effectively additive with it" and lacks the words "ignores base dmg evo" of rows 67 and 68. The researcher took the missing words as proof that the flat +70 counts. The perk's own page states the opposite in general
  (`W:Dread_Incarnon_Genesis` L52: "ignores the base damage increase from the same perk, the 2x damage from the charged shot (Primary Fire only) and Galvanized Aptitude's damage bonus"), and the spec cites it in 04 §2.4. A sentence beats a silence. `cond_flat_excluded` stays, flagged; T34 is the check.
- **R3-OQ-03, "Which a the printed numbers stand for is not stated; default a = 11".** Three readings show 165 = 11 × 15: the printed impact is one round's.
- **R3-OQ-03, "damage ∝ a" for the bomblets.** RA38 r154 and r156: they do not scale.
- **R3-OQ-25, "whether faction bonuses apply is not said".** `W:Zymos` L40: "Faction Damage applies normally".
- **R3-OQ-29, "the line may predate the armor changes of U36".** It was written on 2024-07-01, after U36.
- **R3-OQ-30, "Auditor … a front part × 0.5".** The module's part list already has "Front: 0.5x".
- **OQ-610, "each multishot rocket has its own explosion" as a statement of `W:Nightwatch_Napalm`.** The full sentence is about the blaze.
- **OQ-611, "Rule: floor(rate × duration) + 1".** The page subtracts a delay first.
- **2.7, "`Damage/Puncture Damage`: sixth stack with four mods".** The edit also removed the cap of 3 for VIPs, after a test.

## 7. Verification

One verifier pass, 2026-12-29. Nothing was tested in the game by us. "Tested" in this file means a reading in a sheet or a test named in a wiki edit: OQ-013, OQ-410, OQ-411, OQ-531, OQ-601 and OQ-607 (impact); the rest is stated or inferred.

**Rebuilt by script**

| What | Rows | Differed |
|---|---|---|
| Question tables against the `OQ-` rows of 04, 05 and 06 | 112 | 0; outcomes 33 / 50 / 9 / 20 as in section 1 |
| Lines marked UNVERIFIED | 243 | 0 missing, 0 double, 0 extra; 127 pointers right; 48 / 34 / 20 / 14 |
| Pages cited or related, live text against the cache | 188 | 0 of the cited pages out of date (one other, `Melee Doughty`, was edited today; saved) |
| Quotes against the live pages and the sheets | all strings of 6 characters or more | 1 cut short in a misleading way (OQ-610), 1 out of context (Phantasma's ammo row); the ones a script cannot match were read by hand |
| Sheet rows cited (WF, RA38, PB23) | 23 | 0 wrong; 1 interpretation rejected (r69), 3 relevant rows missed (Phantasma) |
| `BurstReloadDelay`, magazine perks, Specters, Necramechs, H-09, Babau, Flyers from the modules | 8, 17, 16, 8, 4, 2, 3 | 1 H-09 record and 2 Flyer records missing; the Auditor's front part overlooked |
| Calculations of 2.5, the findings and the tests | all | 2 times of the 40th Peacemaker shot (0.1 s); T22 |
| Dates of statements in the page histories | 21 | 0 wrong; 1 assumption about a date wrong (R3-OQ-29) |
| Unit pages searched for reductions, immunities and caps | 575 | new: R3-OQ-32 |

**By hand:** the cited lines of every answered and partly answered question and of all findings; the diffs of 18 edits; the gadget's code for Eximus, Steel Path, Empowered, armor and Overguard; the U40.0.2 list; `W:Hit_Mechanic` in full; the spec sections and register rows named in the findings; R3-NT-01 to 14, R3-AMP-12 and 18, R3-EN-08, R3-QA-01, 02 and 06 where they touch the same point.

**Verdicts on the findings:** 25 confirmed (three of them as inferences: 11, 14, 27; five only as flagged defaults: 01, 04, 07, 12, 19), 5 corrected (03, 10, 25, 30, 31), 1 refuted (16), 1 added (32). Of the 112 questions the outcome changed in none; the conclusion was reversed in one (OQ-442) and corrected or extended in 13 (411, 438, 507, 510, 515, 531, 532, 013, 607, 610, 611, 624, 625).

**Not checked**
- The dates given for older statements that do not decide anything (for example "since 2022-10" in OQ-508).
- The 20 lines of section 2.6 left open: I did not search for new sources.
- Rows that only refer to another round 3 file or to a register cluster: compared with that text, not worked out again.
- Forum, Reddit and semlar.com (network policy); cell notes of the sheets, except where round3-sheet-notes-crosscheck quotes them.
- R3-OQ-32 and T34 to T36 have been seen by one agent only.
