Status: cross-checked register (2026-12-28; one verifier pass per source finding; revised the same day after the owner's two rules on sources (R-F, R-G) and research round two; the revisions had no second reviewer)

# Audit 2026-12-28: register of open problems in the damage specification

This register merges the findings of eight verified audits of the spec, and of the four files of research round two, into one
list of distinct problems ("clusters").
Use it to write tickets, and to see every open problem against a spec section without reading the eight files. The audits
hold the evidence, the tables of values and the worked numbers; the register holds the position to act on.

**Rule for implementers.** Before implementing or editing a spec section, read the rows for that section in
[Index by spec document](#3-index-by-spec-document). An open row means that the section must not be implemented as
written. A row is open until its correction has landed in the spec; the Ticket column of section 2 names the ticket. A row whose
Ticket cell says "out of scope" is not open: nothing in it is to be done (section 4.3). Every other cluster has a ticket, also
AC-171 to AC-198, which were added on 2026-12-28.

Conventions: `AC-nn` is a cluster here, `AUD-XX-nn` a finding in an audit file, `IGT-nn` a test in
[in-game-tests-2026-12.md](../../research/test-cases/in-game-tests-2026-12.md), which also holds the round-two tests T-A to T-10, R2-T1 to
R2-T12 and CS-T01 to CS-T15, and SH-T1 to SH-T3 from the spreadsheets. Symbols, `D-`, `OQ-`, `EC-`, `TV-` and `E-` numbers are
those of the spec. "UNVERIFIED" means that no source settles the point. **R-F** is the owner's rule that the wiki has the final say
(section 5); a sentence after "**R-F:**" in a row is its outcome and beats anything before it in the row. **R-G** is the owner's later rule
that recent tested data in a reputable spreadsheet beats untested statements; a sentence after "**R-G:**" beats everything before it, R-F
included. "Flagged" means that a value rests on no test and no clear statement, or that sources still conflict, so it keeps a default and the UI
warns; everything else is settled. "Check only" marks a test whose question is answered. Evidence words such as `listed`, `wiki_assumed`, `reading` and `verdict` are defined in document 10 §3.2. `R2-..-nn`
is a finding of round two. Toggle proposals are in section 5 of each audit
and are not merged here.

| Code | Audit file (`research/findings/`) | Findings |
|---|---|---|
| CO | `audit-2026-12-co-family.md` | 19 |
| DP | `audit-2026-12-direct-pipeline.md` | 20 |
| DE | `audit-2026-12-dot-enemy.md` | 21 |
| FB | `audit-2026-12-frame-buffs.md` | 30 |
| GC | `audit-2026-12-game-changes.md` | 32 |
| ML | `audit-2026-12-melee.md` | 34 |
| RG | `audit-2026-12-ranged.md` | 33 |
| WB | `audit-2026-12-weapon-bonuses.md` | 24 |
| R2-CO | `round2-2026-12-co-per-attack.md` (one row per gun attack) | 9 |
| R2-IN | `round2-2026-12-incarnon-catalogue.md` (one record per Incarnon weapon) | 18 |
| R2-CS | `round2-2026-12-case-studies.md` (Stahlta and Acceltra) | 13 |
| SH §n | `round2-2026-12-community-sheets.md`, section n (the spreadsheets the wiki cites; its results have no finding ids). It defines the sheet codes used here: PB22 and PB23 (readings of Prof_Blocks_007), RA31.1 to RA38 (Rainy), WF (the WFCD list), AM22; "r21" is a row of the tab named, of the WF tab *CO sheet* when none is named | – |

## 1. Summary

**The game.** The spec targets Hotfix 44.1.4 (2026-10-27). Update 45 "Tau" shipped on 2026-12-09, and the latest hotfix is
45.0.5.1 (2026-12-17). For damage it brought:

- moddable Tau, and the combined types Bind, Marrow and Rend with their statuses;
- new values on 40 physical mods, some with a second stat, and higher physical riven coefficients;
- the factions Fornax Drowners and Sump Dazannah, the Hokra Brothers, and working Sentient adaptation;
- new arcanes, weak-point, Caustic and Kinbound mods, the warframe Brysko, and new weapons;
- fixes to Primary Compression, the Mecha set and others.

It did not change the base damage, critical or status values of any existing primary, secondary or arch-gun. The wiki
data modules already hold Update 45 values, so data built today does not match the spec.

**The wiki.** It also corrected or rewrote pages the spec cites: the DoT tick formula, level scaling (Eximus base level),
Primary Compression, the parent links and triggers of the weapon modules, and the CO page's labels.

**The inspiration.** It published a rewritten bundle on 2026-12-28. The owner decided the same day that the site is no longer a
reference for this project, so nothing follows from that (ruling R-E, section 4.3).

**The spec itself.** For the version it targets, the formula structure and the recomputed test vectors hold, with a few
exceptions listed below. The largest flaws not caused by the update are missing weapon passives, the kitgun
explosions and the ability combo of pseudo-exalted weapons.

**Round two and the owner's rule.** Two more things happened on 2026-12-28. A second research round, organised by weapon, added 40
findings: 20 of them became the clusters AC-171 to AC-190, 20 joined existing ones. And the owner decided that the wiki has the final
say (R-F). That reversed eleven defaults that had been kept or set out of caution: Scourge's primary fire multiplies CO (AC-69), all beams start
their ramp at the value of their own page (AC-78; since R-H that value is the level of the first tick), Phage and Phantasma scale from one beam less (AC-89), Destreza's flat is off (AC-35),
Beguiling Lantern does not reach overguard (AC-51), Paralysis, Sea Snares and Sentient Wrath do (AC-129), the Gladiator set counts the full combo
multiplier (AC-169), Redeemer and its Prime have their own combo gain (AC-149), Azothane's shockwave counts (AC-100), the Kinbound pair
gives +0.70 (AC-13) and headshot bonuses count twice on Electricity and Gas procs (AC-119).

**The community spreadsheets (R-G).** Later on 2026-12-28 the spreadsheets that the wiki's tables were filled from were read, and the owner
decided that recent tested data from a reputable sheet is relied on until proven false. Defaults that changed:

- Scourge and Scourge Prime throw: `adding` (was `multiplying`); Alternox pair, pulses: `adding` on the stuck enemy (was `none`); Mutalist Quanta
  orb: `none`; Gammacor pair, Incarnon form, and Lizzie's waves: `multiplying`; Corvas in space: `multiplying`; Cortege (Atmosphere) grenade:
  `adding` (AC-63, AC-69).
- Opticor pair charged shot and Daikyu: CO on the full charged damage, flagged as a conflict (AC-61, AC-172).
- Genesis melee weapons: the stance multiplier no longer multiplies the Evolution II flat (AC-94). Wolf Sledge's throw has two damage buckets
  (AC-93). Orvius' levitation ticks deal 10, not 75, with CO on 215 (AC-151). Desert Wind's waves take CO without the stance ratio, some take none
  (AC-196).
- New hits and factors: the contact hit of the Ferrox throws (AC-191), five times the listed damage on gauge-fed alternate fires (AC-195), CO per
  single melee hit and on finishers (AC-192, AC-193).
- No longer flagged: the eight attacks that were open, and Zenistar's disc (AC-69). Newly flagged: Caustacyst's wave (AC-66), Zylok's blast (AC-65),
  Vondar and the Gorgon and Vectis forms (AC-68, AC-114), Scyotid's listed hit (AC-69), Thalys' shards (AC-194).

**Counts.** 253 findings: 252 in 190 clusters, 1 in section 4; 8 more clusters (AC-191 to AC-198) come from the spreadsheets.

**Kinds.** `rebaseline-U45`: Update 45 changed the game. `flaw`: the spec is wrong. `gap`: the spec is silent or an open item can be
updated. `contradiction`: sources, or two spec documents, disagree with each other or with the current wiki text. `data-pipeline`: a
problem of the imported data. `inspiration-compat`: comparison with the inspiration, out of scope since 2026-12-28. `needs-in-game-test`: no source can settle it.

| Kind | critical | major | minor | total |
|---|---|---|---|---|
| rebaseline-U45 | 7 | 15 | 5 | 27 |
| flaw | 2 | 35 | 10 | 47 |
| gap | 1 | 42 | 31 | 74 |
| contradiction | 0 | 18 | 17 | 35 |
| data-pipeline | 0 | 4 | 7 | 11 |
| inspiration-compat | 0 | 1 | 0 | 1 |
| needs-in-game-test | 0 | 1 | 2 | 3 |
| **total** | **10** | **116** | **72** | **198** |

## 2. Clusters

One row per distinct problem. AC-01 to AC-170 are ordered by severity (only AC-114 was raised later); AC-171 to AC-190 come from
round two, again most severe first; AC-191 to AC-198 from the community spreadsheets, in no order. The correction is the verified form; for tables of values follow the member
findings. Section numbers are those of the spec document named before them; `domain-model.md`, `engine.md` and similar are in
`docs/architecture/`. "Test" names the in-game tests that would settle an open part.

| Cluster | Title | Severity | Kind | Members | Affects | Correction | Confidence | Ticket |
|---|---|---|---|---|---|---|---|---|
| AC-01 | The game baseline is one mainline update behind | critical | rebaseline-U45 | AUD-GC-01, AUD-DP-02, AUD-FB-01, AUD-ML-20 | 00 §1.1; pipeline.md §3.3 (v1.1276.51); domain-model.md §8 (game_baseline) | Move the baseline to Hotfix 45.0.5.1 (2026-12-17), WFCD `v1.1276.74`, snapshot date 2026-12-28, and re-check every register row and open question that cites a patch number, as 00 §1.1 requires. Land it together with the other rebaseline-U45 clusters, because the live data modules already hold Update 45 values and a build against today's spec mixes two versions. | high | SPEC-00 #1; SPEC-00, closed 2026-12-30 |
| AC-02 | Tau mods and the combined types Bind, Marrow and Rend have no place in damage composition | critical | rebaseline-U45 | AUD-GC-05, AUD-GC-06, AUD-DP-01 | 00 §2.2 (DamageType), §3.2 (E-2); 01 §4.1, §4.10.1, §4.10.3 (Table 4.10-B), §4.11 (E-1.8), §4.12 (E-1.9); 02 §4.7.1 (E-2.13), §4.7.2; 04 §5.1; domain-model.md §3, §13 | Add BIN, MAR and REN to `DamageType`, a Tau mod term `T` on the total base (Sensate mods +0.90, arch weapons +1.20), and a step E-1.16 between E-1.6 and E-1.9, evaluated per attack: with T > 0, the first physical type in mod order that has an active physical mod or riven row, B'_p > 0 and 1 + P_p > 0 becomes `r_comb = phys_p + B'_TAU/B' + T` with r_p = r_TAU = 0; otherwise `r_TAU = B'_TAU/B' + T`. At most one combined type per attack; valence and stance bonuses do not trigger it, Tau never pairs with elements, and inside one mod the last listed line counts first. Test: IGT-05, IGT-07, IGT-08. **R-F:** settled by the wiki: only a total above −100 % combines (`W:Damage/Bind_Damage` §Tips), and inside one mod the last line counts first (example on `W:Damage/Tau_Damage`). Inside a riven, and when the first type is ineligible, the wiki is silent: flagged. | high for the rule and the sum; medium for the order inside one mod or riven; UNVERIFIED: a later type taking over from an ineligible first one, innate Tau joining the sum, the exilus slot | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-03 | Statuses Bind, Marrow and Rend are missing; the distinct-status maximum is 20, not 17 | critical | rebaseline-U45 | AUD-DE-01, AUD-GC-09, AUD-CO-08 | 00 §2.2 (StatusType); 02 §4.7.2, §4.7.3; 03 §4.1, §4.2, §8.4, §14 (E-3.12); 04 §2.2, §12 (EC-04-28), §14 (OQ-408); pipeline.md §7 (18 modifiers); domain-model.md §3 (StatusType) | Add the three rows to table 4.1 (Bind cap 10, Marrow cap 8, Rend cap 10; 8 s, Bind 7 s; no damage effect on a single target) and use 21 status types with n ≤ 20 (Knockdown and Lifted exclude each other); this closes OQ-408. They count for Condition Overload, take proc weight and scale with status duration; a forced physical proc stays physical; the status "Glue" is ignored. An Impact or Slash share merged into Bind or Rend gives no Impact-triggered procs and no Bleed. Test: IGT-06, IGT-11. **R-F:** the Bind duration stays flagged: its own page says 7 s, the `W:Status_Effect` table 8 s, both edited on 22 and 23 December 2026. | high for existence, caps and count; low for the Bind duration (7 s on its page, 8 s in the status table) and for the Marrow timer rule (refresh or independent) | SPEC-03 #4, closed 2026-12-30 |
| AC-04 | Factions Fornax Drowners and Sump Dazannah are missing, and Tau now has a faction modifier | critical | rebaseline-U45 | AUD-GC-10, AUD-DE-07 | 00 §2.2 (Enemy faction); 01 §4.10.4 (Table 4.10-A); 05 §4.2, §5.1, §21 (EC-05-11); pipeline.md §5.2 (faction_modifiers), §7; domain-model.md §5 (Faction) | Add to table 5.1: Fornax Drowners COL ×1.5, ELE ×1.5, TOX ×0.5; Sump Dazannah IMP ×1.5, TAU ×1.5, RAD ×0.5; and a TAU column that is 1.0 for every other faction. Accept both strings in §4.2, or the import rejects or neutralises 40 records. Bind, Marrow and Rend are ×1.0 against everything (assumption: the module has no active data). Weakness map: Sentient Incision gives Electricity against Drowners and Impact against Dazannah. Test: IGT-05, IGT-17. **R-F:** the modifiers are stated; ×1.0 for Bind, Marrow and Rend and the choice of Reactive Storm against the two factions are not, and stay flagged. | high for the modifiers; UNVERIFIED for what Reactive Storm picks against the two factions (use the Sentient Incision values) | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-05 | Forty physical mods have new values; the spec hard-codes the old ones | critical | rebaseline-U45 | AUD-GC-02, AUD-DP-04 | 01 §4.9 (E-1.6), §8 (TV-01-03, TV-01-12, TV-01-13, TV-01-20, TV-01-21, TV-01-26, TV-01-30); 02 §4.3, §9 (TV-02-14); 03 §5; 09 §16 (EC-09-24) | Refresh the data (common +90 % → +150 %, rare +120 % → +180 % with a second stat, Primed Heavy Trauma +275 %, the full table is in member finding GC-02) and keep the old vectors only as formula vectors with literal inputs, adding data-driven vectors with the recomputed results of member finding DP-04. Of the Flawed variants only Heavy Trauma and Jagged Edge changed; filter WFCD's unreleased +275 % "Expert" copies; take values from the module, not the patch note, which prints Impact for the four Puncture mods. **R-F:** settled by the module data; the patch note prints Impact for the four Puncture mods by mistake. | high | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-06 | Riven Impact, Puncture and Slash coefficients are too low | critical | rebaseline-U45 | AUD-GC-04, AUD-WB-03 | 01 §6 (EC-01-08); 04 §8.3; 09 §12.2 | Use b = 0.02 for Impact, Puncture and Slash in all five weapon columns (180 % at rank 8), for positive and negative traits. The 3+1 physical curse range becomes −145.8 % to −178.2 % and the 2+1 range −96.2 % to −117.6 %. With the old value the legality check rejects ordinary physical rolls and the optimizer generates rivens a third too weak. **R-F:** settled: the wiki's riven table and the exported data agree on 0.02 against the note's ×1.5. | high for all columns (WFCD `upgradeEntries` and the wiki table agree; arch-gun doubled, although the patch note says ×1.5) | SPEC-04c #7, closed 2026-12-30 |
| AC-07 | Primary Compression: stale attack table, wrong radius term, no ammo efficiency, no default rule | critical | rebaseline-U45 | AUD-GC-15, AUD-CO-13, AUD-WB-13, R2-CS-02, R2-CS-03, R2-CS-06, SH §6 | 01 §4.8 (Table 4.8-A), §6 (EC-01-45); 04 §3.1, §5.4, §12 (EC-04-32), §15; 06 §5.6 (E-6.7), §13 (EC-06-39); 09 §5.3; domain-model.md §4 (compression); 06 §9.2 (which radius a direct hit reads) | Re-import the page table: Trumna and Trumna Prime (both fire modes), Shedu, and the Bubonico and Coda Bubonico alt-fires are "Bugged" (no damage bonus); Stahlta alt-fire, Komorex and the listed arch-gun attacks now work. Accept the cell words Additive, Multiplicative, Bugged and N/A. The bonus is 80 % per metre of the radius the arcane *reads* (`R_read`, default the attack's own modded radius, with a hand table for exceptions), not `R_mod·eff_a`; ammo efficiency (0.055 per metre lost at rank 5) goes into 06's ΣAE on every attack with a radius, also where the damage bonus is 0. Unlisted attacks: AoE child of a Hit-Scan parent adds (A), of a Projectile parent multiplies (G_F), beams, cluster bomblets and lingering fields none. Test: IGT-19, IGT-20. **Round two:** a direct hit has no radius of its own; it reads the modded radius of its explosion child and takes the child's mode, on listed and unlisted attacks (rows read "Alt-Fire + AoE", "Primary Fire + AoE"). A fire mode without an explosion child, such as Stahlta's automatic fire, gets nothing (assumed, CS-T09). On an `adding` attack the bonus skips the CO part (CO page §Math): Acceltra impact 452, not 652. **R-F:** every table row decides, also the rows entered without a test (`listed`), and arch-gun rows beat the page's older sentence that arch-guns gain nothing. The bugged rows stand as `known_bug`. Beams get no ammo efficiency: the page says that the arcane "does not work on Continuous Weapons". **R-G:** in the *Compression* tab of the WFCD list 19 rows are ticked "retested" beside the note "Last checked: u45.0": tested, without a published number (`verdict`). Among them are Stahlta alt-fire (r78: 100 %, multiplies, Snapshot), Acceltra (r3), Komorex (r64), Torid (r82), Ferrox (r7) and Morgha primary fire in both modes (r32, r40). Trumna (r83, r84), Shedu (r74) and the Bubonico alt-fire (r54) work in the sheet, but the wiki's edits of 2026-12-21 (revisions 2836597, 2836731) mention testing and are newer: they stay `known_bug`. Arbucep, Kuva Ayanga, Cortege, Grattler, Larkspur and Morgha alt-fire are empty in the sheet, so no test after Update 45 is known and the wiki's row decides. The keeper's document supports the two rules for direct hits: the bonus "applies to both the radial and the direct hit that generated the radial" and "only applies to hits that have a radial attached to them as far as I can tell". | high for the table text, the parent rule and the ammo efficiency; medium-high that both hits profit (the wiki's row label and the sheet keeper's document); no row has a published reading | SPEC-04c #7, closed 2026-12-30 |
| AC-08 | Innate passives of ranged weapons are almost entirely missing from the effects catalogue | critical | gap | AUD-RG-01 | 04 §5.12, §5.7; 06 §6.7, §7.2; pipeline.md §7 | Add the rows of Table 3.A of the ranged audit to 04 §5.12, keyed by weapon and attack filter, each with a T-02 class; largest cases are Dread's consecutive-hit ×2 / ×3 and Dual Toxocyst's Frenzy (fire rate ×2.5, +100 % Toxin, infinite ammo). Battacor's charge multiplier and Arca Scisco's Target Analysis are delegated to 04, which has neither. Add a data-build check that every weapon page matching the corrected pattern P-12 has a reviewed record. Test: IGT-64. **R-F:** Dread's hit counter stands on the weapon page alone and decides the default: ×2 from the third consecutive hit, ×3 after 90, not in the Incarnon form. | high that they are missing; medium on single buckets; Dread: one uncited page note, which decides | SPEC-04g #11, closed 2026-12-30 |
| AC-09 | Kitgun Tombfinger and Sporelacer lose their explosion | critical | flaw | AUD-RG-02 | 01 §4.2; 04 §2.14; 06 §4.1, §11.1 (E-6.30), §14 (D-604), §15 (OQ-617); pipeline.md §5.3 | Assemble these chambers as a direct attack plus a radial child, with the structure of `Module:Weapons/data/modular`: Sporelacer Impact direct and Toxin explosion; Tombfinger secondary Radiation split 0.75·R − 3.25 explosion and 0.25·R + 3.25 direct; Tombfinger primary a quick-shot and a charged variant with the per-grip explosion values of `W:Tombfinger` L44-48. Radial rules (no headshot, no CO) apply to the explosion only. Test: IGT-63. **R-F:** settled by `W:Tombfinger`; IGT-63 is a check only. | high for the split and the Tombfinger primary numbers; medium for the secondary split formula; unknown: the Sporelacer bomblet explosion value | SPEC-06c #110 |
| AC-10 | Pseudo-exalted melee weapons are evaluated at combo 1x | critical | flaw | AUD-ML-01 | 00 §6.1 (T-11); 07 §6.10 (E-7.44), §8.1 (cycle_loop), §9.8, §11; domain-model.md §9.3 (T-11) | Give the eight `POWER_WEAPON_LITE` records an ordinary combo state: start at Initial Combo, add 20 plus the combo-chance term per cast after its damage, timer from E-7.12 with a base of 5 s, M_ab = clamp(floor(c/20) + 1, 1, 12). T-11 becomes an override whose default is `simulated`. Test: IGT-45. **R-F:** the Initial Combo is stated on four weapon pages. Blade Storm stays open: `W:Shadow_Clones` says 3 per enemy hit, `W:Blade_Storm` 20 per recast, both current pages; keep 20, flagged. | high that Initial Combo applies and that the spec contradicts itself; medium for the combo a player reaches; open: 20 or 3 combo per hit on Shadow Clones | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-11 | Eximus units scale from base level 1 and their step factor uses the absolute level | major | contradiction | AUD-DE-02, AUD-DE-21 | 00 §2.4, §5.2 (D-043), §8 (OQ-009, OQ-010); 05 §3, §6.5, §7.1 (E-5.4), §7.3 (E-5.5), §8, §20, §21 (EC-05-01, EC-05-18), §22 (D-043), §23 (OQ-501), §24 (TV-05-05, TV-05-07, TV-05-19, TV-05-30) | For an Eximus use L0_eff = 1 in q for health, shield and armor and in the level-domain check, and k_exi of the absolute level L; overguard stays q = L − 1. Closes OQ-501, OQ-010 and the Eximus half of OQ-009; the new vector values are in the dot-enemy audit. Test: IGT-13. **R-F:** settled by the wiki's level-scaling gadget (revision 2825620). | high under R-F (the gadget is the wiki's only statement); no in-game readout | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-12 | Faction-bonus groups: Drowners take Sentient bonuses, the table cannot express two older cases, Kinbound mods are missing | major | rebaseline-U45 | AUD-GC-11, AUD-DP-09 | 01 §4.15 (Tables 4.15-A, 4.15-B, 4.15-C), §9 (OQ-113); 04 §9; domain-model.md §5 (bane_of) | Set faction_group(Fornax Drowners) = Sentient and Sump Dazannah = none, and add a per-enemy `faction_mod_group` override with Wolf of Saturn Six and Shadow Stalker = Sentient, which 01 today excludes wrongly. Add Kinbound Hornet Strike and Kinbound Gunslinger (+0.33 Sentient each) to F and the Kinbound set to the set table, with membership from WFCD `modSet`; the two-piece value is AC-13. Test: IGT-17, IGT-48. **R-F:** settled by `W:Faction_Damage_Bonus` and `W:Fornax_Drowners`. | high for the groups; low for the two-mod sum | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-13 | Sentient bonus of the Sacrificial and Kinbound sets: a melee-damage value was read as the Sentient value | major | contradiction | AUD-WB-11 | 04 §5.13, §9, §14 (OQ-415); 09 §5.3 | F is +0.33 per mod at rank 10 (0.03·(r + 1)); delete "rank 5: +0.75 alone". Two-piece value, **R-F:** the Kinbound pair gives F = +0.70 **in total**, because `W:Kinbound_Set` says the bonus rises "to x1.70 when both are equipped together"; the former default of +0.4125 per mod had only the inspiration behind it. The Sacrificial pair keeps +0.4125 per mod (the page's notes: "+41.3%"), against ×1.65 in the same page's table. Both stay flagged with their alternatives: Kinbound +0.70 per mod (each mod's own page also prints ×1.70) and +0.4125 per mod; Sacrificial +0.65 per mod or in total. Kinbound first stats rise with the set from 2.20 to 2.75 (damage) and 1.32 to 1.65 (fire rate). Test: IGT-48. | high that +0.75 is a misreading; low on the two-piece value (the pages do not say per mod or total) | SPEC-04c #7, closed 2026-12-30 |
| AC-14 | Level-scaling class of the two new factions is unknown | major | needs-in-game-test | AUD-GC-12 | 05 §6.1, §6.2 (scaling_class) | Use `Default` for health and shield of both factions, marked UNVERIFIED and flagged in the data and the UI, until tested: at level 100 Default and Orokin differ by a factor of 2.33. Test: IGT-14. **R-F:** unchanged, the wiki is silent; flagged. | low | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-15 | Damage adaptation: three more exempt types, and the Hokra Brothers have their own table | major | rebaseline-U45 | AUD-GC-13, AUD-GC-14, AUD-DE-10 | 05 §4.1 (adaptation), §4.5, §15.4 (E-5.23), §24; domain-model.md §7 (adaptation) | Extend the non-adaptable set to {TRU, FIN, CIN, BIN, MAR, REN} and add an adaptation row for Hokra-Ruuv, -Skoth, -Sten, -Vekk, -Zef and Hokra-Zef's Drone: gates (health lost) 0.10, 0.25, 0.35, 0.55; resistances 0.95, 0.95, 0.90, 0.90; per-hit caps 0.10, 0.15, 0.10, 0.20, then none; no extra 40 % layer. Other Drowners do not adapt. Keep T-28 on by default: Update 45 fixed a bug that had kept adaptation from working. Test: IGT-18. **R-F:** settled by `W:Hokra_Brothers` and `W:Sentient`. | high for the Hokra numbers; medium for "no extra 40 %" (silence) and for the three exempt types (one editor, one weapon) | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-16 | `EximusHealth` in the new enemy modules already contains the Eximus increase | major | data-pipeline | AUD-DE-09 | 05 §4.1 (eximus_health), §7.1 (E-5.4); pipeline.md §7 | In the data build, when `EximusHealth` is within 1 of max(1.1·H, c·(H + 900)) and differs from `Health`, use `Health` and log a warning (17 records); treat Sump Cataphract and Sump Grenadier the same way by hand. Test: IGT-16. **R-F:** the wiki does not say how the field is meant; flagged. | medium-high (arithmetic pattern) | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-17 | Damage that breaks enemy overguard should carry over, not be discarded | major | contradiction | AUD-DE-03 | 00 §3.7 (CD-08), §5.2 (D-049), §8 (OQ-011); 05 §17 (E-5.25), §22 (D-049), §24 (TV-05-24); engine.md §6 (CD-08) | On an overguard break route the remaining fraction 1 − OG/Z of the instance to shields, or to health without shields, with the next layer's own multipliers; there is no gate on that step. Keep it marked UNVERIFIED (the 33.6 patch note implies it) with a toggle. Test: IGT-15. **R-F:** not decided: `W:Overguard` implies the carry-over (no gate on enemies; the 33.6 note limits the protection to players) and the data module's text speaks against "damage spillover"; neither says what happens to the excess. Keep the carry-over as default, flagged. | medium-high | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-18 | DoT tick formula: status damage belongs in the seed, a floor of 1 exists, and the "+1" is per group | major | contradiction | AUD-DE-05, AUD-DP-15, AUD-GC-18 | 00 §3.5 (E-13), §5.2 (D-025); 03 §9.1 (E-3.4), §9.5 (E-3.5), §9.6, §15, §17 (D-025), §18 (OQ-301, OQ-328), §19 (TV-03-03, TV-03-36); 08 §5.7 | Move (1 + A_sd + A_sd,s) from X_p into the seed and use tick = max(1, (Σ S_p + 1)·K_s)·(1 + E^dot_s)·(1 + F_tick)·V_sd·M_tick. One "+1" per group: same target, status and source, and the same shared pulse (ELE, GAS) or the same of 10 timing slots (SLA, TOX); Heat stays one pool. Keep E-3.6's tick times. Test: IGT-35, IGT-36, IGT-38. **R-F:** the formula, the floor of 1, the shared pulse and the 10 slots are the wiki's and are settled. Only the meaning of "source" and the place of V_sd stay flagged (IGT-35). | high for the formula under R-F; UNVERIFIED: what "source" means, all procs of one shot sharing a group, the place of V_sd | SPEC-03 #4, closed 2026-12-30 |
| AC-19 | Health damage is rounded to whole numbers when it is deducted | major | contradiction | AUD-DE-06, AUD-DP-14 | 00 §2.1 (U-5); 03 §9.5; 05 §6.4; 08 §6.4, §8.12; engine.md §12 | In the depleting (TTK) pass round each instance's health damage with floor(x + 0.5) just before the deduction, after attenuation; leave expected-value and DPS outputs, shields and overguard unrounded. The page states it for damage over time; for direct hits it is a reading, marked UNVERIFIED. Test: IGT-37. **R-F:** settled by `W:Damage/Calculation`, whose sentence speaks of "raw Health damage" in general; that it stands in the damage-over-time section is recorded. | high under R-F | SPEC-08 #18; SPEC-08, closed 2026-12-30 |
| AC-20 | Four common mods raise the Puncture stack cap by one | major | rebaseline-U45 | AUD-GC-08, AUD-DP-05, AUD-DE-08 | 00 §2.4 (punc_cc), §3.7 (CD-07); 02 §4.2 (E-2.4); 03 §4.1, §6.1 (E-3.2), §8.3 | In E-3.2 add β_PUN = 1 while the weapon that applies the proc carries Piercing Caliber, Breach Loader, Bore or Auger Strike: cap 6 on normal enemies, so punc_cc reaches +0.30 (the value formula 0.05·n is already general). Evensong's radial stays at 7, and at 5 on capped or overguarded enemies; do not apply a Marrow bonus yet. Test: IGT-31, IGT-32. **R-F:** 6 on normal enemies is stated; for capped enemies and another weapon the wiki is silent, so 5 stays, flagged. | high for normal enemies; UNVERIFIED: capped enemies with another weapon (5 by the inspiration only) and whether Evensong's direct hit gains the +1 | SPEC-03 #4, closed 2026-12-30 |
| AC-21 | Side effects of the combined types on existing mechanics are not stated | major | rebaseline-U45 | AUD-GC-07 | 01 §4.9 (E-1.7), §4.10.4, §4.12 (E-1.9); 04 §5.4 (Melee Influence), §12 (EC-04-89); 05 §5.1, §9.4 | Add the interaction rows: Bind does not trigger Shattering Impact; Phoenix Talons has no interaction with Bind, Marrow or Rend; Reactive Storm does not convert Bind (so E-1.16 runs before it); Melee Influence spreads none of Tau, Bind, Marrow and Rend; forced physical procs never combine; the physical part's faction modifier is lost. Test: IGT-09. | high; open: the exact Phoenix Talons arithmetic when its type is merged | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-22 | The inspiration was rewritten (v5.07); many register rows and the compat profile describe code that no longer exists | major | inspiration-compat | AUD-GC-27, AUD-DP-16, AUD-DE-11, AUD-CO-17, AUD-ML-31, AUD-DE-15 | 00 §4.6, §5.1, §5.2 (D-001, D-026, D-054, D-056); 01 §7; 02 §7; 03 §13, §17; 04 §13; 05 §22; 06 §14; 07 §12; 08 §8.8, §11.1, §15; 09 §17; domain-model.md §9.5; engine.md §10; testing.md §5; work-breakdown.md §T36 | Re-derive the inspiration rows against v5.07 (the November bundle can no longer be fetched), pin the oracle to a stored copy of one bundle version, and drop the Compat switch from rows where the site now follows the game (grid 1/32, Heat strip ramp, level scaling, shield gate and others); rows listed in no audit are unchecked and must be re-verified before use. New behaviour to record: the CO count is live in the per-hit simulation but static in the arsenal numbers; Magnetic break has an extra packet with no game source; unique melee combos and Tennokai are modelled. Test: IGT-39. | high for the rows listed (code read, not run) | out of scope (owner decision 2026-12-28) |
| AC-23 | The wiki weapon modules changed after the review: parent links, triggers, cluster counts, key names | major | data-pipeline | AUD-RG-03, AUD-GC-17 | 04 §2.5 (D5a), §2.6, §2.14 (row 202); 06 §4.1, §4.2, §4.3, §9.1, §9.2; pipeline.md §3.3, §5.3, §7 | Pin a module revision per slot, regenerate the tables of 06 §4.2, §4.3 and §9.1 against it, and fail the build when an override contradicts or repeats the data. Battacor, Onos and Stug "Blob Explosion" overrides are redundant now; do not delete the cluster overrides, because the data now links cluster contacts to the explosion, which breaks D5a and `co_ref = parent` unless both are reworded to "nearest non-AoE ancestor". | high | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-24 | Lanka: the "infinite fire rate" marker is gone from the data, which would halve its rate | major | data-pipeline | AUD-GC-16, AUD-RG-04 | 06 §3, §4.1, §4.3, §5.8, §6.4 (E-6.12), §10.1, §13 (EC-06-06), §15 (OQ-614), §16 (TV-06-22) | Read the new weapon keys: `CalcIgnoresFireRate = true` (Lanka only) sets the 1/FR term to 0 on CHARGE attacks while FR0 = 1 stays for anything that needs a number; `CalcIgnoresReload = true` (Epitaph, Epitaph Prime) replaces the hand list of no-reload weapons. | high | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-25 | Eleven catalogue mods are Conclave-exclusive and no rule removes them | major | flaw | AUD-WB-12 | 00 §1.3; 04 §5.3, §14 (OQ-443); 09 §3.1, §3.3 | Delete Final Tap, Triple Tap, Measured Burst, Sudden Justice, Gorgon Frenzy, Lie In Wait, Soaring Strike, Plan B, Kill Switch, Emergent Aftermath and Secondary Wind, and add a build rule: a mod whose `InternalName` contains `/PvPMods/` is not selectable unless it is on the PvE allow list of 23 mods (Shrapnel Rounds, Double Tap, Spring-Loaded Broadhead and others, listed in the finding). | high | SPEC-09 #19; SPEC-09, closed 2026-12-30 |
| AC-26 | New arcanes of Update 45 are missing from the catalogue | major | rebaseline-U45 | AUD-GC-21, AUD-WB-02 | 04 §5.4, §5.5, §5.11 | Add Primary Darkshot (CC_rel +3.00, 24 s), Shotgun Chipflip in its 45.0.4 form (CC_rel +1.50 and CD_rel +1.50 on separate 5 s timers, threshold 8 − rank pellets), Secondary Dauntless (flat +36, see AC-30), Melee Scourge (0.15 per hit for rank + 2 random statuses while M(c) ≤ 5, never Tau, Bind, Marrow or Rend; the first upper combo gate) and Arcane Rapport for companion robotic weapons. Record Secondary Targe and the other listed arcanes as "no weapon damage"; Chipflip's data `Type` "Primary" is wrong, it is shotgun-only. Test: IGT-47. | high for values; medium for Secondary Dauntless | SPEC-04d #8, closed 2026-12-30 |
| AC-27 | Arcane Thermodynamic and the aura Elemental Focus are missing | major | rebaseline-U45 | AUD-FB-05 | 01 §4.10.3, §4.10.5 (Table 4.10-B); 03 §9.3; 04 §5.5, §5.8 | Thermodynamic: E[HEA] and E[COL] +0.24 per stack, 10 stacks each, non-combining, independent 20 s timers, `dot_scaling` true, class (c), all weapons including exalted. Elemental Focus: SC_rel +0.12, additive, all weapon types, scaled by Coaction Drift. Test: IGT-29. | high; UNVERIFIED: several Elemental Focus auras in one squad | SPEC-04d #8, closed 2026-12-30 |
| AC-28 | New weak-point mods: the mercy-kill trio would be applied unconditionally | major | rebaseline-U45 | AUD-GC-20, AUD-DP-20 | 03 §8.5, §16 (EC-03-50); 04 §5.1, §5.3; 05 §4.1, §15.4 | Add "to enemies …" to the trigger wordings, accept "Weakpoint" and "Weak Point", and catalogue Exploitation, Death Sender and Final Mercy (ΣWP +3.00) as class (a) on "target open to a Mercy Kill": health share ≤ 40 % (Corpus without shields 60 %, Eximus 80 %), +8 % per Impact stack, only on units that show the prompt, never with active overguard. Focus Fire, Overkill and Crack Shot (+1.80) follow the generic text rows; Point Attraction holds a Void status for 2 s, counts for CO, ignores status duration and does not reset Sentient adaptation. Test: IGT-78. **R-F:** the wiki is silent on the head weight and on adding to Primary Acuity; both stay flagged. | high for values and the wording gap; medium for the bucket; UNVERIFIED: whether the 1.5 head weight applies | SPEC-04d #8, closed 2026-12-30 |
| AC-29 | The bucket member lists of 02 do not name the Update 45 crit, status and weak-point sources | major | rebaseline-U45 | AUD-DP-06 | 02 §4.2, §4.3, §4.5, §4.6 | Add the members: ΣWP the six weak-point mods; ΣCC_rel Caustic Fortuity, Primary Darkshot, Chipflip; ΣCD_rel Caustic Ruinate, Chipflip; ΣSC_rel Elemental Focus; the random-status roll of Melee Scourge over 13 types. Values and conditions belong in 04 (AC-26, AC-27, AC-28, AC-31); the unconditional mod lines are already mapped by the text table of 04 §5.1. | high for values and buckets | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-30 | Secondary Dauntless adds flat base damage, which only Incarnon perks can do today | major | rebaseline-U45 | AUD-DP-07 | 00 §2.4 (incarnon_flat); 01 §4.6 (E-1.3), §9 (OQ-120); domain-model.md §10 (incarnon_flat) | Let X be a sum of flat sources with Secondary Dauntless (+36 at rank 5, 6·(r + 1)) as a member while the player has overguard. Whether it is a true base addition, applies per pellet, is split proportionally and stays out of the CO base is UNVERIFIED. Test: IGT-47. **R-F:** settled that it is a base addition ("increase the weapon's base damage by 200% of the consumed Overguard"); per pellet, the split and the CO base stay flagged. | high for the base addition; low for the rest | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-31 | Caustic mods, Umbra polarity on secondaries and an equip rule are missing | major | rebaseline-U45 | AUD-GC-22 | 04 §5.1; 09 §3.3, §6.1 (UMB), §16 (EC-09-04) | Add the seven Caustic mods (+0.60 non-pairing Corrosive plus a second stat; Caustic Induction's fire rate is not doubled for bows because its text lacks "(x2 for Bows)"), allow Umbra Forma on secondary weapons, and forbid Primary Plated Round on battery weapons. | high | SPEC-09 #19; SPEC-09, closed 2026-12-30 |
| AC-32 | Conditional mods and Tektolyst artifacts with weapon effects have no catalogue row | major | gap | AUD-WB-14, AUD-FB-30 | 04 §5.3, §5.8, §5.11; 09 §8, §18 (OQ-925) | Add rows for Ambush (A +2.40, 3 s), Fired Up (combining Heat +0.05 per hit, 20 stacks, robotic weapons), Zid-An Uskos (non-combining Heat up to +2.50 on secondaries), Zid-An Haras (ammo efficiency +0.48 for 30 s, additive), Zid-An Asheir (status chance +0.06 per hit up to +3.00) and Lohk Canticle (fire rate +0.30). Today the build excludes and reports these lines. Test: IGT-28. **R-F:** Zid-An Asheir stays flagged, the pages are silent. | high that they are missing; UNVERIFIED: relative or absolute status chance and the trigger of Zid-An Asheir | SPEC-04d #8, closed 2026-12-30 |
| AC-33 | Conditional Incarnon perks have no bucket catalogue | major | gap | AUD-WB-01, R2-IN-08, R2-IN-12 | 00 §1.5; 01 §4.6; 04 §5.12, §5.13, §5.3; 09 §13; work-breakdown.md §T20-T29 | Promote the 84 rows of section 3.2 of the weapon-bonuses audit to 04 §5.12 as the bucket source of curation tasks T26 to T28, keyed by (weapon line, evolution, perk name) because names repeat with different effects, and extend the exclusion rule of 04 §5.3 to perk lines. Test: IGT-79. **Round two:** the source for tasks T26 to T28 is now the round-two Incarnon catalogue §3 (all 456 perks of 53 lines, with condition, bucket and basis), not the 84-row table; 36 of the 348 perks that matter are named in no document (list in R2-IN-08). Ready Retaliation does nothing on Dual Toxocyst and Miter (value 0, `known_bug`), as Lex' Executioner's Dawn. 06 needs a rule for instant reload and ammo refund by chance (Furis, Phenmor, Lato, Strun). Eight perks have a bucket in no source and stay flagged, among them Steadfast Grit, Neurotoxin, Stormburst and Final Fusillade. | high that the rows are missing; medium on single buckets where the page only says "+X % Damage" | SPEC-04h #12 |
| AC-34 | "None in current data" claims that Incarnon perks disprove, and missing members of the CO family | major | flaw | AUD-WB-05, AUD-CO-19 | 00 §5.2 (D-009); 01 §4.4, §4.10.1, §6 (EC-01-27), §7 (D-009); 04 §2.1 | Remove both "none" statements: Dual Toxocyst Neurotoxin adds +70 % Toxin on headshot for 3 s and Ruvox's form converts 100 % of Impact to Puncture. Add Burston and Burston Prime Fatal Affliction (0.40·n) and Sicarus Feigned Retreat (+0.40 below half health, adding form) to 04 §2.1, plus the hidden conditions maximum energy ≥ 200 (Dual Toxocyst) and sprint speed ≥ 1.1 (Latron). Test: IGT-82. **R-F:** whether Neurotoxin combines is stated nowhere; flagged. | high that the perks exist; low on whether Neurotoxin combines with modded elements | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-35 | Which attacks receive an Incarnon perk's flat base damage is never stated | major | gap | AUD-WB-15, AUD-ML-33, SH §7 | 01 §4.6; 04 §5.13; 07 §9.7, §9.10 | Add a per-attack flag `x_applies`, default true, with exceptions: not on the spectral projectiles of Ack & Brunt, Ceramic Dagger (except the +80 of Breacher's Opportunity) and Hate; on Okina only on the daggers; Obex off with a warning; **Destreza and Destreza Prime off** (melee strikes and rapiers); Stug once whatever the stack count. Hate's blade and explosion also scale with the stance multiplier of the launching strike. Test: IGT-40, IGT-44. **R-F:** the Destreza page, a note of 2026-10-28, says the bonus "is not applied to the melee or the spectral rapiers"; it beats the older DE note of 43.0.7 (`known_bug`, intended: applies). Obex off for the same reason. Evidence per Incarnon weapon: round-two Incarnon catalogue §2.4 and §3 (line "Flat damage of Evolution II reaches"). **R-G:** the WFCD list agrees first-hand: Destreza Prime "Evo 2 doesn't apply to the melee. It was not a 'UI-only' issue, DE." (r377), Prisma Obex (r387), Okina Prime "only the spectral daggers" (r388); its rows on Destreza's rapiers (r378) and Ceramic Dagger's daggers (r376: +100 and +120 not, +80 yes) say the same second-hand. | high for Okina, Ack & Brunt, Ceramic Dagger, Hate, Stug, Obex and Destreza under R-F; where no page names the attack, the perk text speaks for the whole weapon (`wiki_assumed`, check R2-T11) | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-36 | Felarx's Devastating Attrition is missing | major | gap | AUD-WB-16 | 01 §4.8; 02 §4.9; 04 §3.2, §5.12 | Add Felarx to the Devouring Attrition rows: 50 % chance of ×21 on non-critical hits in both forms (expected factor 11), multiplicative to base damage. | high | SPEC-04h #12 |
| AC-37 | Cascadia Empowered: open rules are answered and 02 describes it wrongly | major | flaw | AUD-WB-17 | 02 §6; 04 §5.4 | Use 750·(1 + F)·V·(type modifier, armor)·Part(body centre) per delivered proc of any status type (physical included) except Xata's Whisper's Void, outside G_F, G, crit and falloff; it does not trigger on Dual Coda Torxica's Cold spores. | high; that it is outside all of G is an inference | SPEC-04d #8, closed 2026-12-30 |
| AC-38 | Flux Overdrive has the wrong bucket and condition class | major | flaw | AUD-WB-08 | 04 §5.3, §14 (OQ-443) | SC_rel +1.50 unconditional plus a multiplicative status factor 1 + u, u oscillating between 0 and 1.008 while firing (class (b)), both proportional to rank. Test: IGT-80. **R-F:** settled by `W:Flux_Overdrive`. | medium (one page note; the card values fit) | SPEC-04d #8, closed 2026-12-30 |
| AC-39 | Volatile Variant's status bonus belongs to the explosion, not to the barb | major | flaw | AUD-WB-09 | 04 §5.3; 09 §5.3 | Put SC_rel +0.50 on the AoE child of a barb that hit an enemy directly and none on the impact; its +4 m radius is not read by Firestorm or Primary Compression. Test: IGT-81. **R-F:** settled by `W:Volatile_Variant`. | high | SPEC-04d #8, closed 2026-12-30 |
| AC-40 | Hata-Satya has a cap and a known bucket | major | flaw | AUD-WB-10 | 02 §4.2; 04 §4.3, §5.3, §13 (D-423), §14 (OQ-443); 08 §11.4 | CC_rel, +0.012 per hit, cap +5.00 at every rank; `all_max` gives +5.00. Drop its no-maximum special case (Secondary Enervate keeps it) and close its part of OQ-443 and D-423; the reset rules are on the page. | high | SPEC-04d #8, closed 2026-12-30 |
| AC-41 | Mecha Empowered now counts towards the Mecha set | major | rebaseline-U45 | AUD-GC-24, AUD-WB-07, AUD-FB-23 | 04 §9, §14 (OQ-439); 09 §11 (set_noncounting), §16 (EC-09-70), §19 | Count the aura: empty `set_noncounting` in E-9.40, update EC-09-70 and the set-count vector, close OQ-439. N = 4 is reachable, with uptime 0.80; the uptime model stays. **R-F:** settled: the Update 45 note is newer than the bug line on `W:Mecha_Empowered`, and `W:Mecha_Set` dropped its bug line. | high (patch note; the bug note on the aura's page is stale) | SPEC-09 #19; SPEC-09, closed 2026-12-30 |
| AC-42 | `T-33 = derive` cannot derive Strength: no Strength mod is in the catalogue | major | gap | AUD-FB-02 | 00 §6.1 (T-33); 04 §4.4 (E-4.10), §9; domain-model.md §6 | Add a "Strength sources" table to 04 §5 with the mods and non-mod sources of the finding and a `scope` field (all abilities, 4th ability only, next cast, named frame); find mods by `AVATAR_ABILITY_STRENGTH`, excluding Archwing, Necramech and Conclave mods. The Umbral set needs a Strength exception. | high | SPEC-04c #7, closed 2026-12-30 |
| AC-43 | Helminth Invigorations are missing | major | gap | AUD-FB-03 | 04 §5.6; 09 §10; domain-model.md §9.1 | Add a warframe-level field with one offense and one utility choice: A +2.50 or CC_rel +2.00 for primary, secondary or melee (exalted weapons of the class included), Strength +2.00, reload speed +0.75; class (u), no Strength scaling, additive with the same stat. | high | SPEC-04e #9, closed 2026-12-30 |
| AC-44 | Self buffs from abilities, passives and augments that the catalogue does not contain | major | gap | AUD-FB-04, AUD-GC-23 | 04 §5.6, §5.10, §5.11 | Add the rows of the frame-buffs finding (among them Blood Gambit, Cathode Grace, Penance, Speed, Thrall Pact, Airburst Rounds, Undying Rampage, Critical Surge, Teeming Virulence, Tharros Lethality, Blazing Glory, Magus Aggress, Void Fuel) as class (u). Primal Forces, Koumei's passive and Zid-An Asheir go in with "form UNVERIFIED". Test: IGT-28. | high for rows with a formula on the page; low for the three named; UNVERIFIED: whether Blazing Glory's Heat combines | SPEC-04e #9, closed 2026-12-30 |
| AC-45 | "Melee strikes have no multishot" is no longer true (Brysko's Blood Gambit) | major | rebaseline-U45 | AUD-FB-06 | 07 §1, §4.3 (FollowThrough), §11 (EC-07-76), §12 (D-707) | Keep MS ≡ 1 as the default and add an external melee multishot m = min(2.00, 0.75·Str): floor(m) copies plus one with probability frac(m), copy i dealing FollowThrough^i of the hit with its own crit and status rolls; not on glaive throws or Exodia Contagion. No copies on slams until tested. Test: IGT-23. | high that the rule is wrong for Brysko; UNVERIFIED for m > 1 and for slams | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-46 | Extra-hit ammo buffs override each other; the spec adds them up | major | gap | AUD-FB-07 | 04 §6.1 | Put Silken Stride, Resupply, the Demonium rune and Reconifex Active Reload in one slot `magazine_element` with one active entry: Silken Stride beats the others, and between Resupply and Demonium the latest applied wins (a running Demonium buff returns after a reload clears Resupply). Xata's Whisper, Toxic Lash and Gastroparesis stay independent. Test: IGT-27. **R-F:** unchanged: named pairs settled, Reconifex and Sangodae flagged. | high for the named pairs; UNVERIFIED: Reconifex against Resupply or Demonium, and Sangodae sharing the slot | SPEC-04f #10, closed 2026-12-30 |
| AC-47 | Narin's Sangodae extra hit lands after its parent's procs, the spec evaluates it before them | major | contradiction | AUD-FB-08 | 03 §7.1; 04 §6.2 | Add a per-source flag `xh_sees_parent_procs`: on for Sangodae, whose page says so; every other extra hit keeps the spec's rule, marked UNVERIFIED (R-B), until tested. Test: IGT-21. **R-F:** unchanged: `W:Extra_Hit` is silent on the order, so every source but Sangodae stays flagged. | high for Sangodae; the general rule is open | SPEC-04f #10, closed 2026-12-30 |
| AC-48 | Two operator-only effects are listed as weapon buffs | major | flaw | AUD-FB-09 | 04 §5.7, §5.10, §12, §14 (OQ-415) | Delete Temporal Shot and Contamination Wave from the catalogue: both pages say they raise operator damage only, which is out of scope, and 02 already says so for Temporal Shot. | high | SPEC-04e #9, closed 2026-12-30 |
| AC-49 | Vulnerability values recorded as "not researched" are documented; Demonium is in the wrong group | major | gap | AUD-FB-10 | 04 §5.7, §14 (OQ-417) | Fill in: Demonium +0.50·Str (additive group), Jade's Judgments +0.50, Prey of Dynar +0.50·Str, Atomi-Barrage +2.00 (all additive); Beguiling Lantern +1.00·Str, and for finishers Lull +1.00, Sling Stun +0.30, Savage Silence and Radiant Finish +3.00·Str each (multiplicative by default); add Stinkbrain. Closes the matching part of OQ-417. Test: IGT-22. | high; the group of the finisher rows is the default, not sourced | SPEC-04e #9, closed 2026-12-30 |
| AC-50 | Dual Coda Torxica's spore debuff is a weapon-side factor that applies twice to DoT | major | flaw | AUD-FB-11 | 03 §9.4 (M_dot); 04 §3.2, §5.7, §14 (OQ-417) | Move it from V to G with factor 1.5 against spore-affected targets, only for this weapon's damage, and add a second factor 1.5 in M_tick (as Mecha Empowered), so a DoT tick carries 2.25; class (c), 20 s. | high | SPEC-04e #9, closed 2026-12-30 |
| AC-51 | Beguiling Lantern does not raise DoT; its overguard behaviour is disputed | major | flaw | AUD-FB-12 | 04 §5.7; 05 §13 | Add a field `dot_mask` to vulnerability records (default: applies to ticks) and set it to Blast only here. Overguard, **R-F:** the page's own §Bugs line ("Does not work on Overguard") beats the older U37 patch line on the same page, so the mask becomes SH, HP (`known_bug`, intended: OG too), not flagged. Test: IGT-22 (check only). | high under R-F | SPEC-04e #9, closed 2026-12-30 |
| AC-52 | The spec does not say when Ability Strength is read | major | gap | AUD-FB-14 | 04 §4.4 (E-4.10), §5.6; domain-model.md §9.1 (BuffPick) | Add `str_read` = snapshot, dynamic or unknown per buff. Snapshot: exalted weapons, Cathode Grace, Silken Stride, Penance, Vex Armor (only partly), Peacemaker, Noctua, Elusive Retribution, Razorwing Blitz, Blazing Glory; dynamic: Wrathful Advance, Shock Trooper. Unlisted buffs keep today's single build Strength, marked as a guess (R-B). For snapshot entries define `Str_cast`, to which next-cast sources contribute only when the user marks them as used. **R-F:** unchanged: the Snapshotting page defines the term, names both kinds and says that its list is not comprehensive, so it is silent on an unlisted buff. | high for the named entries; low for unlisted buffs | SPEC-04c #7, closed 2026-12-30 |
| AC-53 | Toxic Lash hits twice on Spore-infected targets | major | gap | AUD-FB-16 | 00 §6.1 (T-16); 04 §5.6, §6.1 | Add a T-16 sub-option "target has Spores": the direct extra hit counts twice, the forced Toxin proc once. | high for the statement; the page gives no numbers | SPEC-04f #10, closed 2026-12-30 |
| AC-54 | Damage echoes on the same target (Takedown, Marked for Death) have no stage | major | rebaseline-U45 | AUD-FB-17 | 00 §1.2; 04 §6 | Add a class "echo": Takedown deals min(1, 0.50·Str) of the damage of each second again to a lifted target as True or Shield Drain damage, without armor or status, never on overguard; Marked for Death (0.75·Str, cap 1.50) is one event per cast and belongs at most in the burst metric. Test: IGT-26. **R-F:** the stage of the damage is stated nowhere; flagged. | high that the effect exists; UNVERIFIED: damage before or after mitigation | SPEC-04f #10, closed 2026-12-30 |
| AC-55 | Corecracker (Brysko's exalted revolver) is missing from the Strength table | major | rebaseline-U45 | AUD-DP-08 | 01 §4.3 (Table 4.3-A), §9 (OQ-109) | Add the row as model 2 with m = 1 / 1.08 / 1.15 / 1.25 and base 550, "additive with damage bonuses like Hornet Strike"; the module has 36 exalted entries and the table names 35. Its overspheres are ability damage, out of scope. | high for the model; the form m·Str − 1 stays open (OQ-109) | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-56 | Negative physical damage is now an ordinary riven outcome, and 00 and 02 treat its proc weights differently | major | contradiction | AUD-DP-10 | 00 §3.2 (E-9); 01 §6 (EC-01-08), §9 (OQ-106); 02 §4.7.1 (E-2.13) | Give 00 E-9 the clamp q⁺ = max(0, q) and the exclusion of TRU, FIN and CIN that 02 has, and raise the priority of OQ-106: whether a negative type subtracts from the hit total is unknown (today it subtracts). Test: IGT-33. **R-F:** the wiki is silent on the hit total; subtracting stays, flagged. | high for the contradiction; the hit total is UNVERIFIED | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-57 | Melee Doughty has no rule for negative types | major | gap | AUD-DP-11 | 02 §4.3 (E-2.5a), §8.2 (OQ-209); 04 §5.4 | Compute the Puncture share as max(0, r_PUN) / Σ max(0, r_t), and 0 when the sum is 0. Stance physical bonuses count in the composition, which answers part of OQ-209. Test: IGT-10. | medium (two patch notes say the problem was fixed; the exact fix is not published) | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-58 | Ignis Wraith is no longer a 1×-headshot weapon | major | contradiction | AUD-DP-12 | 02 §4.5 (E-2.10), §6 (EC-02-40, EC-02-41) | Remove Ignis Wraith from the 1× list, add Athodai Prime, and add a per-attack flag `radial_can_headshot`, default false. **R-F:** plain Ignis is 1× (the list of `W:Enemy_Body_Parts`, changed 2026-12-23, is newer than `W:Ignis`), not flagged; `radial_can_headshot` is true for Ignis Wraith as a `known_bug` (`W:Ignis_Wraith`: "Area of effect can headshot (bug)" beats the general sentence on radial parts) and has an effect only once that area attack is authored (AC-117). Test: IGT-75 (check only). | high under R-F | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-59 | T-04 cannot represent a per-attack CO behaviour or say which values are guesses | major | gap | AUD-CO-10 | 00 §6.1 (T-04); 04 §2.5 (co_tested), §2.10; domain-model.md §9.3 (co_multiplicative); server-api.md §4 (co_multiplicative); frontend.md §6 (T-04) | Replace the global switch by a per-attack override (auto, adding, multiplying, none, optional ratio) with an evidence level instead of the `co_tested` bit (user, measured, conflict, reported, rule, guess); keep T-04 as a link-import alias. Proposal TG-1 in section 5 of the CO audit. | high | SPEC-04a #5, closed 2026-12-30 |
| AC-60 | The CO default for attacks without an entry is the wiki's own rule, and the evidence level must say so | major | gap | AUD-CO-11, R2-CO-03, SH §8 | 04 §2.5; pipeline.md §5.2 | Keep D6, `adding` at 100 %, for every primary and secondary attack without a row or entry, **R-F:** because the CO page states it ("Anything not listed should be assumed to be Additive with +100% bonus"). It is the wiki's value, not our guess: level `wiki_assumed`, shown but not flagged. The same rule gives the ratio 1.0 to unlisted hitscan explosions and clouds; the parent ratio of listed relatives is only the alternative. The family rule R2 applies only where the page has no such sentence (arch-guns, exalted, robotic and melee attacks), level `inferred`, flagged; R3 (charge ratio) is dropped; R6 (robotic projectiles multiply) stays a flagged guess. Eight attacks are self-contradictory and flagged (AC-69). Per attack: round-two CO table. **R-G:** the readings of 2022 and 2023 list projectile hits whether they behave normally or not, so they are the best sample there is: of 190 direct projectile hits on which CO does something, 135 add and 55 multiply (29 %; primaries 30 %, secondaries 27 %). The default stays; the UI may quote this share with its date, and no longer the 44 % and 52 % of round two. | high that this is the wiki's default; the default itself is an assumption of the page, not a test | SPEC-04a #5, closed 2026-12-30 |
| AC-61 | Multiplying variants are missing from the CO catalogue and fall to `adding` | major | gap | AUD-CO-03, R2-CO-07, R2-CO-08, SH §4.2, §10 | 04 §2.5 (D6), §2.14 | Add rows: multiplying for Coda Bubonico Auto and Burst, Fulmin Prime Semi-Auto, Trumna Prime Grenade Impact, Epitaph Prime (both shots), Akarius, Coda Catabolyst (both impacts), Latron Wraith and Mk1-Paris Incarnon, Onos Normal Attack; adding for Daikyu Charged Shot (ratio: see R-G). Copy the 0.4 / 0.2 ratios and `no_combo` for Quassus from the Prime rows. Test: IGT-59. **Round two:** all rows confirmed; Steflos Prime (row 74) was never measured (320 is Steflos' damage, the Prime has 480), so its level is `stated`. **R-F:** levels `listed` for Latron Wraith and Mk1-Paris, `stated` for Steflos Prime; the others by R-G. **R-G:** **Daikyu Charged Shot is `adding` at ratio 1.0**, by readings of February 2022 (PB22 Primaries r28: 755 → 3,207) and April 2023 (PB23 Primaries r40: 755 → 6,416, a critical hit of 2×) and the WFCD list (r117, 100 %). The checklist's "only applies to uncharged (base) damage" is later but names no test: alternative 0.5, `conflict`, flagged. Fulmin Prime (PB23 r57) and Akarius (PB23 Secondaries r4) multiply by a reading; Coda Bubonico (r95, r96), Trumna Prime (r213), Epitaph Prime (r328, r329), Coda Catabolyst (r308) and Onos (r268) by a first-hand verdict of the WFCD list, which also confirms Quassus at 0.4 and 0.2 (r402, r403). The list does not own Steflos Prime (r199). | high; Daikyu: high for the reading (2023), open against the later checklist text | SPEC-04b #6, closed 2026-12-30 |
| AC-62 | Vadarya Prime's main shot gets no CO because its lightning row is mapped onto it | major | flaw | AUD-CO-02 | 04 §2.14 (row 82) | Make row 82 `no_data_attack` and let "Normal Attack" be adding 1.0, tested. Data-build check: a `none` row may not resolve to a weapon's only firing attack without review. Test: IGT-04. **R-F:** settled by the checklist tick and `W:Vadarya_Prime`. | high | SPEC-04a #5, closed 2026-12-30 |
| AC-63 | Atmospheric arch-guns match no CO catalogue row | major | gap | AUD-CO-04, SH §4.2 | 04 §2.11, §2.14 (rows 170 to 183); pipeline.md §5.2 | Apply arch-gun rows to both records of a weapon by stripping " (Atmosphere)" before matching, but only when both records give the attack the same `ShotType` (seven weapons differ, among them Corvas). **Round two:** confirmed; 14 of the 22 misses of D1 to D6 are these attacks. The rows give percentages without damage numbers, so their level is `listed`; the record used in Archwing missions stays `inferred`, because the checklist's heading is "Archgun (Atmosphere)". **R-G:** the WFCD list has first-hand verdicts for the atmosphere records (r444: "Results for atmosphere mode unless stated otherwise") and one pair for space. **Corvas in space multiplies** on both shots (r451, r452); in atmosphere it adds (r449, r450). **Cortege (Atmosphere) "Grenade Impact" adds** at 100 % (r448; the checklist's "alt-fire Multiplicative" is not ticked). Cortege beam, Kuva Grattler, Kuva Ayanga, Larkspur Prime, Mausolon and Morgha agree with the wiki. The space records of the other arch-guns stay `inferred`, Cortege's grenade included. | high that the spec mis-resolves; high for the listed atmosphere records and Corvas; medium that the other weapons behave alike in space | SPEC-04b #6, closed 2026-12-30 |
| AC-64 | Tenet Detron: extra multishot pellets are plain Detron pellets, not pellets with weaker CO | major | flaw | AUD-CO-05, SH §7 | 00 §2.4 (co_ms_factor), §3.3 (E-11); 02 §4.1, §6, §8.2 (OQ-212); 04 §2.4 (E-4.3), §2.14 (row 114), §15 (TV-04-35) | Delete κ. Pellets beyond the innate 10 use Detron's record: damage 40, crit 4 % at 1.5×, status chance 9 % per pellet (not 12.86 %), with B_co = 26; pellets 0 to 9 are normal. "Burst Shot" is unaffected. Offer a bug switch, default on. Test: IGT-57. **R-F:** settled by `W:Tenet_Detron` (edit of 2026-08-03). **R-G:** the WFCD list (r320) gives the same line, 40 damage, 4 % crit, 1.5x, 9 % status, "including Valence%": the progenitor bonus reaches the extra pellets (`verdict`). | high for the mechanism; the progenitor bonus by a verdict without a number | SPEC-04a #5, closed 2026-12-30 |
| AC-65 | Three Incarnon radial CO rows carry a ratio measured against flat-inflated damage | major | flaw | AUD-CO-06, SH §4.2 | 04 §2.6, §2.9, §2.14 (rows 11, 14, 148) | For the Braton, Burston and Zylok families set `co_ref = self`, ρ_co = 1, flags `direct_target_only, flat_excluded`, state that "B listed" of an Incarnon row may include the flat, and check it in the build. Today §2.6, §2.14's text and its column disagree. Test: IGT-58. **R-F:** the catalogue rows give the radial's own flat-free base as the bonus. Settled for Braton and Burston, where own base and parent base are equal. **R-G:** on the **Zylok pair** the sheets contradict the row: the test guide of the WFCD list (tab *How to test for CO values*, r48 to r51) says that the blast "scales off 500 damage", the direct hit's base, and Rainy's list says 400 for the plain Zylok (RA38 r213). The wiki's 776 → 700 has numbers, but they mix the Prime's blast with the plain Zylok's flat, and neither side can be dated against the other. Keep the row (own base, ratio 1.0), `conflict`, flagged; alternative: parent base, ratio 0.714 (Zylok Prime) and 0.667 (Zylok). | high for the arithmetic and for Braton and Burston; open for the Zylok pair | SPEC-04a #5, closed 2026-12-30 |
| AC-66 | CO is multiplying on six families of melee projectiles; the spec gives `adding` | major | gap | AUD-CO-07, SH §7 | 04 §2.14, §3.4 (M3, M4); 07 §9.7 (Tatsu, Caustacyst) | Set `multiplying`, ρ = 1, for the direct hits of Okina and Ceramic Dagger "Spectral Dagger", Ack & Brunt "Spectral Axe", Tatsu "Soul Swarm Projectile" and Caustacyst "Corrosive Wave", and for Hate "Spectral Blade" untested; explosions and "Corrosive Pool" get none. Their damage bucket is AC-93, the Evolution flat AC-35. Test: IGT-41. **R-F:** Ack & Brunt's axe multiplies: the Genesis page names the axe, the checklist's "No Effect" only the weapon. Hate stays `adding`, flagged: the page says that CO applies, not how, and the checklist is empty. **R-G:** the WFCD list confirms at 100 %: Okina's daggers (r389: universal damage "is multiplicative with CO", Pressure Point does not work, Evolution II counts), Ack & Brunt's axes (r372), Tatsu's souls (r440, r441) and, second-hand, Ceramic Dagger (r376); for Hate it says 100 % with the math "Unknown" (r382), so Hate stays flagged. **Caustacyst is new in conflict:** the list has "Caustacyst Sludge Trail" at **850 %**, Pressure Point not working, math unknown (r406; Rainy's first tab: 800 % ± 100, "seems to respect falloff"). Pressure Point and falloff fit the wave, not the pool. The wiki has only a whole-weapon tick "Multiplicative" and a page note copied from a gun ("Galvanized Shot is multiplicative ... on direct hits from alt-fire"). Keep `multiplying` 1.0, `conflict`, flagged; alternative ratio 8.5. Test: SH-T1. | medium-high for Okina, Ceramic Dagger, Ack & Brunt and Tatsu; Hate's behaviour is not stated; low for Caustacyst | SPEC-04i #109 |
| AC-67 | Tenet Agendus disk: the CO term must not take the combo multiplier | major | flaw | AUD-CO-01 | 04 §2.4 (E-4.3), §2.14 (rows 165, 166), §15 (TV-04-34); 07 §9.7 | Allow `co_omit` on multiplying rows: Y·G = B'·max(0, 1 + A_w)·G'·(O + ρ_co·C) with O the omitted factors, and flag rows 165 and 166 `co_omit = {combo}` (not the stance: the 5× is already in the data value and in ρ = 0.2). TV-04-34 stays valid only at combo 1x with its A read as A_w. The bucket part is AC-93. Test: IGT-42. **R-F:** settled by the CO page and `W:Tenet_Agendus`. | medium for the combo part (one page, one editor) | SPEC-04a #5, closed 2026-12-30 |
| AC-68 | Attacks with a stated CO behaviour that the catalogue does not have | major | gap | AUD-CO-09, SH §4.2, §10 | 04 §2.10, §2.14, §13 | Add rows: Corecracker "Alt-Fire" multiplying 1.0 and "Normal Attack" adding 1.0; none for Vondar "Alternate Fire", Grimoire "Active Attack" and its radials, Artemis Bow "Concentrated Arrow …" and Vitrica Prime "Glass Explosion"; Grimoire "Normal Attack" adding 1.0; Embolist with Vile Discharge multiplying. Test: IGT-60. **R-F:** settled; each page names the fire mode. Artemis Bow's Concentrated Arrow has a ticked checklist entry "No Effect". Grimoire needs no test. **R-G:** first-hand verdicts agree on Corecracker (r282, r283), Grimoire (r331, r332), the Concentrated Arrow (r31; readings PB23 r14, PB22 r6) and Embolist (r324, r325; the Vile Discharge projectile has a base damage of about 10). **Vondar** rests on second-hand rows only: "Alternate Fire" adds 100 % (r216) against the page's line of 2026-12-25 (none): the value stays `none`, `conflict`, flagged; "Primary" adds (r215), as the page's rule for unlisted attacks: `second_hand`, flagged. | high for all but Vondar (one informal page note against a second-hand row) | SPEC-04b #6, closed 2026-12-30 |
| AC-69 | Wiki pages contradict each other on some catalogued CO attacks | major | contradiction | AUD-CO-15, R2-CO-04, R2-CS-05, R2-CS-13, SH §4.2, §5 | 00 §8 (OQ-001); 04 §2.4, §2.14 (rows 1, 68, 69, 99, 102 to 104, 156, 169, 180, 181); 04 §2.5 (D5b, the Alternox pulses) | **R-F:** most of them are decided. Scourge and Scourge Prime primary fire: **`multiplying`** 1.0 (both weapon pages name the primary fire; the rule for unlisted attacks is general). Castanas pair: `none` (rows 102 to 104 name the attacks, the tick only the weapon). Mausolon radials: `adding` 2.5 and 0.33 (rows 180, 181). Innodem dagger: `adding`, ratio 2.0 (row 156 has the numbers; "sometimes doubled" agrees); its page also gives a formula in which body part and stance do not multiply the CO term, so Innodem gets `co_omit = {body part, stance}`, while OQ-001 stays open for every other weapon. Acceltra: `adding` on 26 of 35 (row 1, the page's current text). Ballistica and Rakta Ballistica Incarnon: `multiplying`, because the edit that added the Prime's row says "ballistica incarnon is multico"; the page's rule for unlisted attacks says adding. **R-G** (rows of the WFCD list unless another sheet is named): (1) **Scourge and Scourge Prime throw: `adding` 1.0, rows 68 and 69 are wrong.** PB23 Primaries r115 145 → 618 and r113 194 → 823, PB22 r92 291 → 1,235, and every list (r21, r23). The wiki's row came with an edit "Porting info" and looks like the label of the line above it. The primary fire multiplies by readings too (PB23 r114 70 → 482, r112 80 → 551). (2) **The eight attacks that were open add at 1.0**, no longer flagged. By a reading: Alternox "Alt-Fire Contact" (PB23 r8 52 → 219), Javlok "Spear Throw Impact" (r62 157 → 667), Nataruk "Quick Shot" (r84 464 → 1,972), Phantasma and Phantasma Prime "Plasma Bomb Impact" (r102, r104 165 → 701). By a verdict: Alternox Prime "Alt-Fire Contact" (r27), Nunchasa "Charged Shot" (r130), Onos "Incarnon Form Held Damage" (r269). (3) **Alternox pair "Alt-Fire Damage over Time" (the pulses): `adding` 1.0 on their own 50, only on the enemy the orb sticks to** (PB23 r9 50 → 212; r25, r27). They need a row: the module gives them no `ShotType`, only `Trigger = "DoT"`, so 04 D5b does not name them and D6 would give every target in the 6 m the bonus; our round-two table had assumed `none`. (4) **Mutalist Quanta "Infested Orb": `none`** (PB23 r79 10 → 27; adding would read 43). (5) **Gammacor and Synoid Gammacor Incarnon form: `multiplying`** (r257, first-hand; the checklist speaks for the weapon and names "Hitscan"). (6) **Lizzie's four waves: `multiplying`** (r33; the checklist's "Likely Additive" is not ticked). (7) Acceltra's 26 by a reading (PB22 and PB23 r2: 35 → 134; 28 would give 137.6); the multiplying second rocket has no reading and is dropped as an alternative. Acceltra Prime: `adding` 1.0 on its full 44 (r7), alternatives dropped. (8) Zenistar disc: row 169 is confirmed first-hand (r443 1,040 %; 832 % before the retest of Update 32.2.10) against an undated sentence that names no test: no longer flagged. Innodem's 200 % (r383) and all four Mausolon hits (r464, r465) are confirmed. (9) Simulor and Synoid Simulor "Orb Launch": `none` (r192, r193 "No contact damage"); the module lists 0 damage, so no number changes. **Still flagged:** the Ballistica pair (the sheet's r242 and r245 say multiplies, second-hand: "courtesy of jake") and Scyotid's listed 40-damage hit (r301 adds, first-hand; the weapon page: "Damage is not affected by mods"; value stays `none`). The wiki's 320-damage grab is `none` in both. Test: IGT-01, IGT-03 (control), IGT-59. | high for the decided rows under R-F and R-G; the readings are of February 2022 and April 2023; open for the flagged ones | SPEC-04b #6, closed 2026-12-30 |
| AC-70 | Child count is squared when the data repeats the parent's pellet count | major | flaw | AUD-RG-05 | 06 §9.2 (E-6.24) | Let f(a) = m_a only when m_a > 1 and the firing attack's own data `Multishot` differs from m_a; when equal, f(a) = 1. Corrects Kompressa, Kompressa Prime, Coda Catabolyst and Cortege (both records) and keeps every cluster weapon right. | high | SPEC-06c #110 |
| AC-71 | Larkspur alt-fire and Lizzie waves are classified as beams | major | flaw | AUD-RG-07 | 06 §4.2, §7.1 | Test `ChargeTime` before a simple weapon trigger is inherited, and require `ShotType = Hit-Scan` (or an own `Trigger = Held`) for an inherited HELD class. Lizzie waves get a hand entry "ability-triggered", scheduled like a gauge-gated attack. | high | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-72 | Scyotid's alternate fire becomes a child of its primary | major | flaw | AUD-RG-08 | 06 §9.1 (E-6.23) | An attack with its own firing `Trigger` (anything but `DoT`) and no `AttackParentIndex` is always a firing attack; before removing the implicit-parent rule give Simulor "Orb Merging Damage" a hand record. Scyotid alt: ammo cost 4, damage not moddable. | high | SPEC-06c #110 |
| AC-73 | Five attack modes with a time or hit gauge are scheduled as continuous fire | major | gap | AUD-RG-09 | 00 §6.1 (T-42); 06 §4.3, §6.7 (E-6.14a), §11.3 | Add a fill model gauge = {size, per_hit, per_weak_point_hit, per_second} and compute uses per second from the player's own hits: Noctua 60 (1 per second, 1 per hit), Grimoire 45, Nunchasa 5 (0.5 per hit, 1 per weak-point hit), Vondar 18 (1 per hit); Glory's alt-fire detonates Judgments applied at 10 % per shot. When T-42 is 0, offer the computed rate as the default. Test: IGT-65. **R-F:** unchanged: no page says what counts as a Vondar hit; flagged. | high that they are gated; UNVERIFIED: what counts as a Vondar hit | SPEC-06b #15; SPEC-06b, closed 2026-12-30 |
| AC-74 | Noctua's four seeking fragments are not modelled | major | gap | AUD-RG-10 | 06 §9.2, §11.3 | Add a hand child "Fragment", 4 per parent projectile with the parent's stats and a user hit count; count 0 on a single target when the modded punch through is above 0. Test: IGT-62. **R-F:** the page says that several fragments may seek the same enemy and is silent on the enemy that was struck: 0 on the struck target, alternative 4, flagged. | high that they exist; low on whether they can hit the struck enemy | SPEC-06c #110 |
| AC-75 | Tenet Plinx alt-fire is ten times too low | major | contradiction | AUD-RG-11 | 04 §2.14 (row 129), §3.2; 06 §6.4, §16 (TV-06-21) | Relative to the module damage of 100 + 100 the G factor is Mag_mod itself (10 at the base magazine), on both the impact and the AoE; it replaces 1 + x·(Mag_mod − Mag_base), which only fits a base of 1000. The alt-fire fires only from a full magazine. | high | SPEC-06b #15; SPEC-06b, closed 2026-12-30 |
| AC-76 | Phenmor's Incarnon form spools down | major | gap | AUD-RG-12 | 06 §6.6, §7.3 | Allow a falling spool curve: r_k = FR·max(0.60, 1 − 0.40·k/50), reset when firing stops. Test: IGT-69. **R-F:** settled by `W:Phenmor` (100 % to 60 % over 51 shots); only the linear shape is ours. | medium-high; the linear shape is an assumption | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-77 | Crossbows do get the doubled fire rate | major | flaw | AUD-RG-13 | 06 §5.1, §13 (EC-06-02), §15 (OQ-613) | Use w_src = 2 when `Slot = Primary` and `Class` is Bow or Crossbow (or on the bow hand list); magazine and nock rules stay limited to `Bow`, and the Ballistica family (secondary) is unaffected. Test: IGT-70. **R-F:** settled by five weapon pages. | high (five identical page statements, no measurement cited) | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-78 | Beam ramp start values differ from the weapon pages on 21 weapons | major | contradiction | AUD-RG-14 | 00 §8 (OQ-013), §1.5; 06 §7.1 (E-6.15), §13 (EC-06-16), §15, §4.3 | **R-F:** **all 21 weapons take the value of their own page** (ranged audit Table 3.B): Phantasma pair 0.15; Flux Rifle, Gammacor, Spectra, Spectra Vandal 0.25; Amprex, Cycron, Tenet Cycron, Glaxion Vandal, Kuva Nukor, Nukor, Quanta, Quanta Vandal, Tenet Quanta, Synoid Gammacor 0.30; Cortege 0.33; Atomos, Ignis, Ignis Wraith 0.35; Embolist 0.45. A current weapon page beats the U22.14 patch note, so ruling R-C is replaced and no value is marked UNVERIFIED. Beams whose page is silent keep the start 0.20 from `W:Continuous_Weapon`. Add a per-weapon ramp time (0.6 s, Basmu 0.5 s; it replaces 0.6 in both formulas). **R-H:** the value that a page prints is the level of the **first tick**, not the start of a ramp: do not add a ramp interval on top of it. With a printed value p tick k has the level min(1, p + (1 − p)·k/(0.6·FR)). A beam whose page prints nothing follows the ramp formula with the start s = 0.20, so its first tick already lies one interval into the ramp: min(1, s + (1 − s)·(k + 1)/(0.6·FR)), tested on Klamora (31.11 %). Exception by R-G: Kuva Nukor follows the formula and not its printed 0.30, because a dated reading of 2026-12-29 (12 of 34) fits 0.20 plus one tick. Findings: R3-AMP-12, R3-QA-08, R3-OQ-10. Test: IGT-77 (check only; SPEC-11a rewords it). | high for the values and for the formula without a page value; medium that a printed value means the first tick (inferred, three files agree); the effect is below 0.5 % of window DPS for the page values, up to 12.5 % in the first 0.6 s | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-79 | Onos: the held beam ramps up to 2.5×, not from 20 % to 100 % | major | flaw | AUD-RG-15 | 06 §6.6, §7.1, §15 (OQ-616) | Use the factor 1 + 1.5·t/T_charge, capped at 2.5, instead of E-6.15, and combine beam and charged shot into one cycle that spends one round per tick plus 50 on release. Test: IGT-68. **R-F:** the ramp to 2.5× is settled by `W:Onos`; the charge time and a separate 20 % start stay flagged. | medium; UNVERIFIED: the 4 s charge time and whether a separate 20 % ramp exists | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-80 | Coda Bubonico's spool is missing | major | gap | AUD-RG-16 | 06 §4.2, §7.3, §15 (OQ-603) | Override "Auto" to SPOOL with 7 shots, start 0.30, step 0.1167; cite the Kuva Kohm page for the Kohm-family step, which closes that part of OQ-603. | high | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-81 | Battery delays when emptied: Bubonico family and Haalvu | major | gap | AUD-RG-17 | 06 §5.7 (E-6.9), §13 (EC-06-32) | Hand `ReloadDelayEmpty` = 0.1 s for Bubonico and Coda Bubonico, and a from-empty reload of 2 s for Haalvu. Test: IGT-72. | high for the Bubonicos; medium for Haalvu (whether the 2 s replace the recharge is not stated) | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-82 | Deployed fields overlap although only one can exist | major | flaw | AUD-RG-18 | 06 §6.4, §9.4 (E-6.25) | Add child fields `max_active`, `no_crit`, `sc_fixed`, `tick_rate_scales_with_FR`; `max_active = 1` for the Ferrox, Afentis, Scourge and Alternox fields. Exceptions: Tenet Ferrox spears embedded in a body are not removed, and a second Alternox alt-fire detonates the sphere. The field has a fixed 50 % status chance. | high; UNVERIFIED by analogy: no crits and fire-rate scaling on the plain Ferrox | SPEC-06c #110 |
| AC-83 | Spear throws ignore the magazine | major | flaw | AUD-RG-19 | 04 §3.2; 06 §6.4, §13 (EC-06-65) | Javlok "Spear Throw Explosion" gets a G factor 1 + 0.20·Mag_mod, spends the whole magazine and cycles at the weapon reload (1.9 s, not 0.6 s); Ferrox, Scourge, Scourge Prime, Afentis and Afentis Prime throws cost 1 round, Tenet Ferrox none. | high for the Javlok factor; medium for its cycle; low for the other cycles | SPEC-06b #15; SPEC-06b, closed 2026-12-30 |
| AC-84 | Vadarya Prime lightning strikes have no trigger rule | major | gap | AUD-RG-20 | 04 §2.14 (row 82), §5.12; 06 §9.2, §13 (EC-06-79) | Add a hand child "Lightning Strike": probability 0.7 per parent hit with a guaranteed strike after 3 failures (0.706 per hit on average on one target), full modded parent stats, no CO, no Primed Chamber. Add the second-zoom CD_rel +0.50; first-zoom shots do not build combo. | high | SPEC-06c #110 |
| AC-85 | Vectis Incarnon form: wrong number of orb hits | major | flaw | AUD-RG-21 | 06 §9.2, §9.3 | Head hit: direct, one embed hit at once, and two headshot AoE hits after 0.4 s; body hit: direct, one embed hit at once and two more ticks over 2.5 s. The forced Cold procs scale the same way. **R-F:** plain Vectis takes the page's 150 / 25 / 150 (the page does not limit them to the Prime; the module's 5 / 5 / 5 is a placeholder). | high; the page does not name the variant; the headshot falloff (page to 30 %, module none) does not matter on one target | SPEC-06c #110 |
| AC-86 | Reload-recall damage of Riot-848 and Cantare is wrong or missing | major | flaw | AUD-RG-22 | 06 §9.2, §9.3, §9.5, §13 (EC-06-77) | Add a `recall` child class: one instance per round fired since the last reload (× multishot for Cantare), all at reload start, times a user hit fraction; Cantare's recall has crit chance set to 3.00, and on Riot-848 each round beyond 32 embedded detonates the oldest without a reload. Test: IGT-71. **R-F:** the timing is settled; whether rounds lodged in an enemy explode is not stated, flagged. | high on the timing; the hit fraction cannot be known | SPEC-06c #110 |
| AC-87 | Knell's status bonus is in the wrong bucket | major | flaw | AUD-RG-23 | 02 §4.3, §4.6 | Death Knell adds ΣSC_abs +0.20 per stack (not ΣSC_rel), 3 stacks, 2 s, `shared_lose_one`, on weak-point hits, with infinite ammo while active; applies to Knell and Knell Prime. Test: IGT-67. **R-F:** settled by `W:Knell` ("final status chance"). | high; "final" read as absolute by analogy with the crit formula on the page | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-88 | Stug: the stacking model is missing | major | gap | AUD-RG-24, R2-IN-13 | 06 §6.6, §9.1, §13 (EC-06-73); 09 §13 | Model a stack counter per target: multishot adds stacks, not blobs; the blob explodes at 10 stacks (5 in the Incarnon form) or 1.5 s after the last stack for 75 per stack; the embed damage scales with the stacks. Add the charged alt-fire by hand. **Round two:** installing the Incarnon adapter removes the charged alt-fire (`W:Stug`): build rule `genesis_installed` → no alternate fire. | medium | SPEC-06b #15; SPEC-06b, closed 2026-12-30 |
| AC-89 | Phage and Phantasma multishot scales from one beam less | major | contradiction | AUD-RG-25 | 02 §4.1 (E-2.1) | **R-F:** use MS = MS0 + (MS0 − 1)·ΣMS for **Phage and Phantasma**: their own pages state it with numbers (7.0 to 14.2; 6.0 to 12.0) and beat the general formula of `W:Multishot`. Per-weapon field `ms_scaling_base`. Phantasma Prime's page is silent: it keeps MS0, flagged, alternative MS0 − 1. Test: IGT-74 (check only, except Phantasma Prime). | high for the two under R-F (the pages say "appear to"); low for the Prime | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-90 | New Update 45 weapons Vondar, Corecracker and Rauta Prime need rules the spec does not have | major | rebaseline-U45 | AUD-RG-26 | 06 §6.8, §11.3; 07 §6.3, §11 (EC-07-08) | Add the three weapons; make `ms_as_damage` a data flag (both Arbucep records and Vondar); state that an exalted weapon with `Magazine` > 0 and `Reload` > 0 uses both, instead of "the one exalted weapon"; Rauta Prime's combo cap is 36 per shot (Rauta 28). Test: IGT-65. | high; unknown: Vondar's falloff | SPEC-06b #15; SPEC-06b, closed 2026-12-30 |
| AC-91 | Aim-only and hip-only fire modes are not tied to T-38 | major | gap | AUD-RG-27 | 00 §6.1 (T-38); 06 §5.9; domain-model.md §4 (while_aiming) | Add an attack field `aim_state` (any, aim_only, hip_only) from the hand list of the finding; it overrides T-38 for that attack. Not needed for Regulators, where 09 already forbids the on-aim mods. | high | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-92 | Glory's alternate fire ignores base damage mods, multishot and fire rate | major | gap | AUD-RG-33 | 01 §4.3; 04 §5.8; 06 §11.3 | Attack flags on Glory "Alternate Fire": A = 0, MS = MS0, fire rate locked, and Cascadia Empowered and Secondary Irradiate, Shiver and Surge excluded; crit, elemental, faction and status bonuses apply. | high (explicit page list, no measurement) | SPEC-06c #110 |
| AC-93 | Melee projectile attacks get melee damage mods that do not apply to them | major | flaw | AUD-ML-04, AUD-WB-04, SH §7 | 04 §3.4 (M3, M4); 07 §9.7 | Set to `universal_only` (1 + A_w): Tenet Agendus "Energy Disk", the spectral projectiles and explosions of Ack & Brunt, Ceramic Dagger, Hate and Okina, Caustacyst and Coda Caustacyst "Corrosive Wave", Tatsu and Tatsu Prime "Soul Swarm Projectile". "Corrosive Pool" is the reverse: 1 + A_m, no universal damage, status chance locked. Exodia Epidemic stays `single_bucket` (no statement found). Test: IGT-41, IGT-42. **R-F:** settled by the weapon pages. **R-G:** a first-hand verdict of the WFCD list decides one more: **Wolf Sledge's throw is `two_bucket`** (r442: "Weapon Damage is multiplicative to Melee Damage and CO"). Destreza's rapiers: "Melee damage works as expected, weapon damage does not apply" (r378), but second-hand, so today's `standard` stays, flagged, with `melee_only` as the alternative (the Genesis page confirms the melee half and is silent on the other). For Tenet Agendus, Tenet Grigori, Tatsu and the spectral projectiles it agrees that Pressure Point does not work (r372, r376, r382, r389, r393, r434, r440). Corufell's heavy projectile takes Pressure Point and the combo multiplier (r423). | high | SPEC-04c #7, closed 2026-12-30 |
| AC-94 | The light stance multiplier does not multiply the Incarnon flat damage | major | contradiction | AUD-ML-02, SH §7 | 00 §3.3; 01 §4.6; 07 §7.2 (E-7.20), §13 (OQ-725), §14 (TV-07-04) | Use B'_j,t = S_j·(Bw_t + V_t) + X_t for Ack & Brunt, whose page states it. For the other Genesis melee weapons the wiki is silent on light strikes, so under R-B the default stays S_j·(Bw + V + X), marked as a guess, with a global toggle for the new form; keep OQ-725 open. Test: IGT-40. **R-F:** unchanged: only the Ack & Brunt page speaks about light strikes; on the other Genesis weapons the wiki is silent, so the spec's form stays, flagged. **R-G:** decided for all of them. The WFCD list says of Genesis melee weapons in general that the damage added by Evolution II "also ignores stance multipliers" (r369, first-hand, no number): **the new form S_j·(Bw + V) + X is the default for every Genesis melee weapon**, `verdict`; the old form is the alternative. The first half of OQ-725 (light strikes) closes; TV-07-04 becomes 1,669.5. Test: IGT-40 (worth running: no number is published). | medium-high (one wiki page, listed there as a bug, and one general statement of a tester) | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-95 | Sarpa fires one bullet per shot instead of five | major | flaw | AUD-ML-03 | 07 §9.5 (E-7.45) | One Ranged strike fires `BurstCount` (default 1) sequential bullets at t + i·BurstDelay, each with its own multishot roll and combo gain; a Tennokai event stays one per shot. Test: IGT-46. | high | SPEC-07c #111 |
| AC-96 | Verdilac's energy waves ignore the stance multiplier | major | flaw | AUD-ML-05 | 07 §9.7 (table 9-C) | Mark the row `scaled`: waves of 852, 426 and 1,065 instead of 213 each. Test: IGT-50. **R-F:** settled by `W:Verdilac`. | high | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-97 | Argo & Vel's heavy glaive is missing its 3x multiplier | major | flaw | AUD-ML-06 | 04 §2.14, §15 (TV-04-30); 07 §9.7 (table 9-C) | Mark the row `scaled` with s = 3 for the glaive and its AoE child (600 and 300 before the combo multiplier); the CO ratio 1/3 then applies to 600, and TV-04-30 changes from B' = 200 to 600. Test: IGT-51. **R-F:** settled by `W:Argo_&_Vel` and the CO row of 600. | high | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-98 | The wiki changed the Machete first heavy from 6x to 5x | major | contradiction | AUD-ML-07 | 07 §9.1 (table 9-A), §11 (EC-07-32), §14 (TV-07-10) | Table 9-A Machete heavy 1 = 5x (4 × 125 %), σ = 1; update TV-07-10. The module's `HeavyAttack` field still says 6x but is unreliable for multi-strike heavies. Add the page's new Bayonet and Gunblade rows, which equal the spec's stance data. Test: IGT-54. **R-F:** settled by the current `W:Melee` table. | high under R-F (the edit cites no test) | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-99 | Four heavy blades have combo "mini-slams" that scale with mods and the combo multiplier | major | gap | AUD-ML-08 | 07 §7.1, §11 (EC-07-36), §13 (OQ-710) | For Gram Prime, Masseter, Masseter Prime and Paracesis add the flag `combo_slam_scaled`: `Slam` entries of light combos become radial instances with base S_j·B, times M(c), able to crit, with a per-weapon toggle; elsewhere they stay excluded. Test: IGT-49. **R-F:** the scaling is stated, and so is that the struck target does not take the slam part: the stance module says "a combo with a slam attack will only produce one damage instance on direct hit of a target; the radial slam is not applied on direct hit". So the flag changes the hits on other enemies; on the single target the default is off and **not** flagged. The user switch stays. | high for the struck target under R-F; which entries are mini-slams is in no source | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-100 | Weapon-unique combo shockwaves with known damage are dropped on a single target | major | flaw | AUD-ML-09 | 07 §7.1, §8.1, §9.7 (table 9-C), §11 (EC-07-69) | Add a kind `flat_slam` (slam bonuses and faction only, no A, no elements, status locked, no CO): Korumm Block 1,040 Electricity with forced Impact, Azothane Block 85 Heat with forced Impact and 4 combo, Jat Kusar 218 Blast on each heavy. Test: IGT-52. **R-F:** Korumm: its input also has a direct strike, so the stance module's sentence quoted in AC-99 keeps the shockwave off the struck target: default off, not flagged. **Azothane: on.** Its Block input 1 has no direct strike and the page gives the shockwave damage and combo "for each enemy hit": `flat_slam`, 85 Heat; the value stays flagged because the same page also gives 50 % of the slam damage (170). Jat Kusar on, as stated. | high for the rule under R-F; the Azothane value is contradictory | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-101 | One heavy-bonus default does not fit the heavy projectiles | major | contradiction | AUD-ML-10 | 07 §7.5, §9.7, §11 (EC-07-33), §13 (OQ-717) | Split `heavy_bonus` into `heavy_A`, `heavy_crit2` and `tennokai_bonus` per row: Arum Spinosa, Quassus, Argo & Vel and Corufell yes/yes; Syam no/yes; Destreza no/no and `heavy_combo` no; Edun and unlisted rows no/no with a per-weapon toggle. Test: IGT-55. **R-F:** the pages of the named weapons decide; the crit half of the first group stays `inferred`, because they say "heavy attack related mods" without naming True Steel. | high that one default is wrong; medium for the "probably yes" cells | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-102 | Most damage-relevant melee weapon passives are in no document | major | gap | AUD-ML-11 | 04 §5.12; 07 §6.9 | Add table A in section 3 of the melee audit to 04 §5.12 as catalogue entries (25 rows, from Lesion and Sibear to Tonkkatt and Pennant, whose 04 entries 07 already refers to). | high that they are missing; per row see the source column | SPEC-04g #11, closed 2026-12-30 |
| AC-103 | Melee Incarnon forms and evolution perks are not modelled | major | gap | AUD-ML-12, R2-IN-14, R2-IN-17 | 04 §5.12; 07 §9.10, §13 (OQ-720); 09 §13 | Add a form row per weapon and a perk table for the 14 Genesis and 4 native weapons. Settled: "+40" is +40 % attack speed; +100 % melee damage is additive with Pressure Point; Ruvox's form is −35 % attack speed (multiplicative) with Impact converted to Puncture; Thalys shards deal nothing to the main target; Obex and Prisma Obex last 90 s, not the module's 180 s. **Round two:** the form rows and all 160 melee perks are in the round-two Incarnon catalogue §2.4 and §3.3; take them from there. Other bonuses of the forms: Bo +4 range and +50 % heavy efficiency; Magistar +30 initial combo and +50 % wind-up speed; Sibear +50 % wind-up speed; Nami Solo +3 range; Anku +3 range and a forced Slash on every hit for 6 s after a slide hit; Furax +90 % efficiency on heavy slams; Destreza +10 % Puncture per heavy kill up to +300 %. Bo's Swordsman's Flourish gives no combo chance (both Bo pages); on Stalwart Oak the pages disagree, flagged, outside our schedules. Praedos forms at 5x for 90 s (its own page beats `W:Incarnon`). Damage sources that exist only on the pages: AC-178. | high | SPEC-07c #111 |
| AC-104 | Attack speed has multiplicative sources | major | flaw | AUD-ML-13 | 07 §5.2 (E-7.2) | Use AS = max(0.05, FR_w·(1 + ΣAS)·Π(1 + as_k)) with as_k = +0.15 for Lesion and −0.35 for the Ruvox Incarnon form. Test: IGT-12. **R-F:** settled by `W:Lesion` and `W:Ruvox`. | high | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-105 | Attack speed does not affect Landslide Fists, Shattered Lash and Whipclaw | major | flaw | AUD-ML-14 | 07 §8.1 (cycle_loop); 09 §3.2 | With the tag `NO_ATTACK_SPEED` the cycle time is a user value (default 1.0 s, UNVERIFIED), scaled by Casting Speed for Shattered Lash and Whipclaw but not for Landslide Fists; Shadow Clones cap the attack-speed factor at 1.5. | high for the exclusion; no source gives the cast cadence | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-106 | Warfan slams hit twice | major | gap | AUD-ML-15 | 07 §9.2 | Class rule for Warfan: a normal slam is 2 × `Slam Attack`, a heavy slam is `Heavy Slam Attack` + `Slam Attack`, the second hit without the heavy combo multiplier. Test: IGT-53. **R-F:** settled: "The second hit of a heavy slam will use the stats of a normal slam". | high under R-F | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-107 | Wolf Sledge's throw explosions are innate, and it has no `Charged Throw` | major | flaw | AUD-ML-16 | 07 §9.4, §11 (EC-07-22) | Wolf Sledge row: bounce explosion weight 1 per outward strike, throw = `Throw` with charge 0.75 s scaled by wind-up speed as EC-07-22 says (not by attack speed). | high | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-108 | Some weapons use another stance's combos when no stance is equipped | major | gap | AUD-ML-17 | 07 §4.2 (E-7.0b) | Add a hand map `default_stance`: Paracesis and Galatine Prime Tempo Royale, Broken War Vengeful Revenant, Sarpa the Block combo of Bullet Dance for every input, Tatsu and Tatsu Prime Wise Razor. **R-F:** Tatsu's page says "default stance is Wise Razor" and decides; "unranked" for Galatine Prime stays flagged. | high for Paracesis, Broken War and Sarpa; low for Tatsu; UNVERIFIED: which combos "unranked" gives Galatine Prime | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-109 | Zenistar: deploying the disc weakens the blade and adds a damage aura | major | gap | AUD-ML-18 | 07 §9.7 | Add a two-state schedule (disc in, disc out) with a per-weapon toggle: 298 or 130 per light strike, aura 50 Heat at 1.2 per second (module) or every 0.8 s (page) for 10 s × M; default "disc in" for light plans and "disc out after the first heavy" for heavy plans. **R-F:** the module's 130 per strike and the page's "physical damage of the same amount" disagree and nothing dates them; keep the module value, flagged. | medium for the profile switch; low for the aura hitting a single target | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-110 | Zenistar's disc ignores the combo multiplier and Killing Blow | major | contradiction | AUD-ML-32 | 04 §2.14 (row 169); 07 §9.7 | Set the Zenistar row to `heavy_combo` = no and `heavy_bonus` = no. The page also says CO does not affect the disc, against row 169: record it as a conflict and keep the row (AC-69). Test: IGT-43. **R-F:** combo multiplier and Killing Blow settled by `W:Zenistar`; the CO conflict stays flagged (AC-69). **R-G:** the conflict is decided: CO applies at ratio 10.4 (AC-69). | high for combo and Killing Blow (added by the verifier, not checked by a second agent) | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-111 | Tatsu slides always release five projectiles | major | flaw | AUD-ML-19 | 07 §9.7 | Make the Soul Swarm charges a class (c) stack count, 0 to 5 (9 with Revenant), consumed by the first slide and not regained on one living target; default 0 under `simulated`, 5 under `all_max`. | high | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-112 | 01's rule for `UpgradeTypes` misreads the reworked mods; the pipeline and 04 already map lines by text | minor | flaw | AUD-GC-03, AUD-DP-03, AUD-WB-06 | 01 §4.8 (R2, R3, R4); 04 §5.1; pipeline.md §6.2, §7 | Reword 01 R2 to R4: classify every stat line by its text (04 §5.1, `docs/data/pipeline.md` §6.2) and use `UpgradeTypes` only as a cross-check that writes a report line. As written, 01 alone drops the +60 % damage of Crash Course, Full Contact, Pummel and Collision Force. | high | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-113 | CO default rules D3 and D5 overlap, and D5 has no data predicate | minor | flaw | AUD-CO-12 | 04 §2.5 | Test D5 before D3 but after D2, limited to guns, with the predicate `EffectDuration` present, `ShotType = AoE`, parent Projectile; `co_ref = parent`; the two Ferrox "Attraction Field"s stay `none` by row. **R-F:** the CO page states the mode ("Embedded Cloud, only on directly-embedded target"), so it is `stated`. The ratio of a cloud without a row (Coda Pox) is 1.0 by the page's rule for unlisted attacks; the parent ratio is the alternative (Pox has 2.5 by its row). | medium | SPEC-04a #5, closed 2026-12-30 |
| AC-114 | The checklist of the CO page must be imported with its own weight, not as "tested" | major | gap | AUD-CO-14, R2-CO-01, R2-CO-05, R2-CO-09, R2-IN-03, SH §4, §5, §10 | 04 §2.5, §12 (EC-04-29), §14 (OQ-409); pipeline.md §5.2; pipeline.md §6.1 (hand records) | Import the CO page's `/Testing` subpage, one level per kind, never `measured` and never as a `tested` flag: a ticked entry, for one attack or the whole weapon, is `listed`; an entry marked "Likely" is `wiki_assumed`. **R-F:** both decide the default and are not flagged; the UI says "a tick, no numbers". Rules: (1) compare the page's "Projectile Types" column with the module's `ShotType`: when the entry does not list the attack's kind, the value stays but the level is `wiki_assumed`. That concerned 18 attacks before R-G: the Incarnon forms of Gorgon (3), Strun (3 of 4), Vectis (2), Gammacor (2) and Lex, Dera and Dera Vandal, the Ferrox and Tenet Ferrox throws, and three on unticked guns; the Torid beam is treated the same way. (2) "only applies to uncharged (base) damage" says something about the charged shot only; the twelve uncharged shots are `wiki_assumed` (Paris: `stated`). (3) An entry that names only another attack: AC-69. (4) Results with their own source keep their level: 15 deleted catalogue rows with numbers `measured`, 27 results per attack without numbers `listed`. Close OQ-409: an attack without an entry follows the wiki's rule for unlisted attacks (AC-60). **R-G:** the checklist is not the last word any more. Import the results of the community sheets as hand records, from sections 4.3 and 10 of `round2-2026-12-community-sheets.md` (251 rows: 111 readings, 100 verdicts, 35 second-hand, 5 conflicts), with three levels of their own (document 10 §3.2): `reading` (numbers, with sheet, row, date and game version), `verdict` (first-hand, or ticked "retested"; no number), `second_hand`. A reading or verdict for an attack beats a tick, a whole-weapon entry, "Likely" and the rule for unlisted attacks. What this does to the ticks: of the 24 primary projectile hits that rested on a tick alone 18 add by a reading and 4 by a verdict, and 2 (the Simulors) have no contact damage. Of the 18 attacks of rule (1), Strun and Strun Prime, Lex and the Torid beam add by a verdict, Dera and Dera Vandal by a reading, the Gammacor pair multiplies (AC-69), the Ferrox throws are AC-191. **Gorgon (3) and Vectis (2) keep `adding` but rest on second-hand rows** (r73, r92): `second_hand`, flagged. Strun Wraith and Mk1-Strun are named nowhere: `wiki_assumed`. Percentages the list computed as base / (base + flat) for the normal fire of Genesis guns are no tests and change no level. Readings that a later fix made wrong are not used: Artemis Bow (Update 36), and the PB22 numbers of additive Kuva and Tenet weapons (progenitor bonus, fixed in Updates 31.2 and 31.5). | high for what the page and the sheets hold; whether a tick means a measurement is not stated on the page | SPEC-04a #5, closed 2026-12-30 |
| AC-115 | The CO page changed its attack labels and column order | minor | data-pipeline | AUD-CO-16, AUD-GC-31, R2-CO-06 | 04 §2.14; pipeline.md §5.2 | Key any importer on column titles, match by the new attack names first (they follow the data module) and keep a hand map only for the remainder listed in the finding. No existing row changed its values; the two new Corecracker rows are in AC-68. **Round two:** take an attack's kind from the module's `ShotType`, never from the page's "Projectile Type" column: it calls six hitscan forms projectiles (Bronco Prime, Dual Toxocyst, Furis, Lato Vandal, Vasto Prime, Zylok Prime). | high; the join count and the Scyotid label were only partly rechecked | SPEC-04b #6, closed 2026-12-30 |
| AC-116 | "Cull the Weak" belongs to the CO family and is not mentioned | minor | gap | AUD-CO-18 | 04 §2.1 | Add one line to 04 §2.1: beast-claw mods are out of scope. | high | SPEC-04a #5, closed 2026-12-30 |
| AC-117 | Beam explosions named by the multishot rule do not exist as attacks in the data | minor | gap | AUD-DP-13, SH §7 | 02 §4.1, §6 (EC-02-05) | State that the blasts of Ignis, Ignis Wraith, Glaxion Vandal and Embolist are not modelled, or author them by hand; Catabolyst's and Cortege's children belong to their grenades. Whether beam and blast both hit one target is unknown. Test: IGT-76. **R-F:** unchanged, the wiki is silent. **R-G:** the WFCD list says of every beam (Ignis pair, Glaxion Vandal, Gaze, Lizzie, Embolist, Torid's form, Cortege) that its explosion "always gets CO, even when not directly hitting an enemy" (r32, r90, r100, r153, r160, r161, r324, r447). That supports 04 D4a for beams; explosions of other hitscan shots give it only to the enemy the shot hit. | high for the data | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-118 | E-2 in the master document omits terms that 01 adds | minor | contradiction | AUD-DP-17 | 00 §3.2 (E-2); 01 §4.10.1 | Write r_t = (…)(…) + PT_t + η_t in 00 E-2, add CIN to the last set and add the Tau step E-1.16 (AC-02); correct 01's quote of OQ-024 to "after slot 7 (position 8)". | high | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-119 | Direct-hit open questions that the wiki now helps to settle | minor | gap | AUD-DP-18 | 00 §5.2 (D-033), §8 (OQ-007, OQ-025); 02 §8.2 (OQ-205, OQ-206, OQ-209); 03 §9.3, §12 | Update the rows: D-033 Impact lasts 6 s (settled); OQ-007 no; OQ-205 weakly supports the spec; OQ-206 the proposed test is impossible; OQ-025 the Deadhead page gives 1.69x, so headshot bonuses count twice on Electricity and Gas, which needs a decision in 03. **R-F:** OQ-025 is decided: `W:Primary_Deadhead` states with a number (1.69x = 1.3²) that headshot bonuses count twice on Electricity and Gas procs; 03 §9.3 and §12 take it. OQ-205 stays weak support, OQ-206 open. | high for the quotes; OQ-025 decided under R-F | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-120 | Two mods have the wrong class in the data, and the 1×-headshot list moved to its own section | minor | data-pipeline | AUD-DP-19 | 01 §4.8; 02 §4.5; 09 §3.1; pipeline.md §7 | Take the class of Crack Shot (pistol) and Overkill (shotgun) from the `InternalName` folder or WFCD `compatName`, not from `Type`, and report differences; key any parser of `W:Enemy_Body_Parts` on the new section. | high | SPEC-09 #19; SPEC-09, closed 2026-12-30 |
| AC-121 | Blast detonation: the wiki conflict is resolved in favour of the spec | minor | contradiction | AUD-DE-12, AUD-GC-19 | 03 §11, §16 (EC-03-21), §17 (D-306), §18 (OQ-306), §19 (TV-03-12, TV-03-23) | No change of behaviour: the host takes max(1, 0.3·H) per cleared stack. Remove the UNVERIFIED mark and the "alternative 0" values, mark D-306 settled and close OQ-306 (1), (3) and (4); (2) stays open. | high | SPEC-03 #4, closed 2026-12-30 |
| AC-122 | Level-scaling arithmetic order changed (visible on overguard only); Anarchs scaling is sourced | minor | contradiction | AUD-DE-13, AUD-GC-30 | 00 §5.2 (D-044, D-045); 05 §6.1, §6.3 (E-5.2), §21 (EC-05-13), §22 (D-044, D-045), §23 (OQ-503), §24 (TV-05-07) | Blend the growth terms without the 1 and add it last, in the page's order, without pre-grouping s: overguard moves by at most 0.06 %, everything else in the last bits; TV-05-07 changes. Drop the UNVERIFIED mark for Anarchs. | medium for the order (archive the current page text); high for Anarchs | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-123 | Status open questions the wiki now answers in the spec's favour | minor | gap | AUD-DE-14 | 03 §8.4, §8.6, §8.8, §18 (OQ-305, OQ-311) | Settle: the 3 thaw stacks get fresh 6 s timers, 10 Cold stacks while Frozen, Void is one instance. Tau self-application is supported but its own page still contradicts it, so keep it on the test list. Test: IGT-06. **R-F:** the first three are settled. Tau self-application stays flagged: `W:Status_Effect` (rewritten 2026-12-23) speaks for it, the Tau page says "from all other status sources"; keep `on`. | medium-high | SPEC-03 #4, closed 2026-12-30 |
| AC-124 | Attenuation parameters exist only as estimates for enemies the spec flags unknown | minor | gap | AUD-DE-16 | 00 §8 (OQ-022); 05 §4.5, §15.1, §15.2, §23 (OQ-510) | Do not adopt the inspiration's numbers; make the per-hit and per-second fractions editable per enemy, with "unknown" as the default. | high that the values exist; their origin is unknown | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-125 | New bosses and vehicles need hand rows for flags, immunities and health gates | minor | gap | AUD-DE-17 | 05 §4.1, §4.4, §4.5 | Add the six Hokra ids to the `boss` override list, a status-immunity row for Salvaged Bolkor (only Heat, Electricity and Corrosive land), and an optional `health_gates` list with Ancient Thumper as first user, or a result flag "phase gates not modelled". | high; UNVERIFIED: Cold and Blast caps of 4 on the Hokra | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-126 | Two faction strings have no mapping, and no rule covers unknown ones | minor | data-pipeline | AUD-DE-18 | 05 §4.2, §6.2; pipeline.md §7 | Map "Bladeswarm" and "Bloodfrenzy" (37 records), and any unknown string, to Neutral with scaling class Default, reported by the data build. | medium; the real modifiers are UNVERIFIED | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-127 | Unrecorded wiki conflict on Heat armor recovery (2 s or 6 s) | minor | contradiction | AUD-DE-19 | 03 §10.4, §17 | Keep 6 s in four steps (per-mechanic page and module) and record the conflict in the register. **R-F:** settled: the Heat page and the module (2026-12-27, newer than the general page's edit of 2026-12-23) agree on 6 s. | high | SPEC-03 #4, closed 2026-12-30 |
| AC-128 | Line citations and record counts in 03 and 05 are stale | minor | data-pipeline | AUD-DE-20 | 03 §10.4, §11; 05 §4.1, §4.2, §4.3, §5.2, §6.1; pipeline.md §3.3 | Throughout 03 and 05 cite section names with a revision id instead of line numbers, update the counts (14 enemy modules, 1,101 records, 15 `Overguard` entries, 154 `FactionDamageOverride` entries, 128 empty) and pin the data build to a module revision. | high | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-129 | Three debuffs reach overguarded targets, the spec masks them to health | minor | contradiction | AUD-FB-13 | 04 §5.7 | **R-F:** set the mask of **Paralysis, Sea Snares and Sentient Wrath** to OG, SH, HP. `W:Paralysis`: "Enemies with Overguard are affected by the Melee Vulnerability"; `W:Sea_Snares`: it "inflicts all of its effects except crowd control immobilization" on enemies protected by overguard; `W:Sentient_Wrath`: overguard prevents the raising, "but its other ability effects persist". Not flagged; the per-debuff switch stays. No statement exists for Webbed Embrace, Demonium and Narin's debuffs: they keep HP, flagged. Test: IGT-22. | high for Paralysis under R-F; medium for the other two, whose pages speak of "effects" without naming the vulnerability | SPEC-04e #9, closed 2026-12-30 |
| AC-130 | G_F lists two effects that do not change the player's weapon, and Furious Javelin has a value | minor | flaw | AUD-FB-15 | 00 §2.4, §3.1a; 01 §4.8; 03 §9.2; 04 §3.1 | Furious Javelin: factor 1 + 0.15·Str·N (N enemies hit, user count), melee only, 16 s, omitted by additive CO. Remove Duality and Hall of Mirrors: they are specter and clone damage. | high | SPEC-04c #7, closed 2026-12-30 |
| AC-131 | T-13 to T-17 accept only a finished number | minor | gap | AUD-FB-18 | 00 §6.1 (T-13, T-14, T-15, T-16, T-17); 04 §4.4; domain-model.md §9.1 (BuffPick) | Give each a value mode: `auto` = listed value (native when the frame owns the ability, else subsumed) × cast Strength; `manual` stays for link import. | high | SPEC-00 #1; SPEC-00, closed 2026-12-30 |
| AC-132 | T-18 adds melee-only crit chance to guns | minor | flaw | AUD-FB-19 | 00 §6.1 (T-18); 02 §4.2; 04 §5.6; domain-model.md §9.3 | Split T-18 into `covenant` (all weapons), `wrathful_advance` (melee and exalted melee, 2.00·Str native, 1.00·Str subsumed) and `custom flat` with a user-chosen scope. | high | SPEC-00 #1; SPEC-00, closed 2026-12-30 |
| AC-133 | Resupply has no toggle | minor | gap | AUD-FB-20 | 00 §6.1; 04 §6.1 | Add a toggle with element, value mode (as AC-131) and "recast as reload"; nothing on arch-guns and battery weapons, ×2 on sniper rifles and on Neutralizer. | high | SPEC-00 #1; SPEC-00, closed 2026-12-30 |
| AC-134 | E-4.16 disagrees with the overview on rank-40 weapons | minor | contradiction | AUD-FB-21 | 04 §7.1 (E-4.16), §14 (OQ-407) | Copy the overview's two-case formula into E-4.16 (1 + 0.15·rank for weapons with maximum rank 40) and close that part of OQ-407. | high | SPEC-04c #7, closed 2026-12-30 |
| AC-135 | Four armor strips are missing from the list | minor | gap | AUD-FB-22 | 04 §5.7 | Add Vicious Bond (0.15 per companion melee hit, not Strength-scaled), Gravitic Slash and Wrecking Wall (0.50·Str armor and shields each) and Nurinarim (0.05·Str of maximum armor per Cold status, before each slash deals damage). | high | SPEC-04e #9, closed 2026-12-30 |
| AC-136 | Garuda Talons receive the elemental augments | minor | rebaseline-U45 | AUD-FB-24 | 01 §6 (EC-01-62); 04 §5.6; 09 §8 | State the scope of the six augments as "every weapon whose `Class` is not `Exalted Weapon`" and add a test for Garuda Talons. | high | SPEC-04e #9, closed 2026-12-30 |
| AC-137 | Brysko is missing from the Helminth host list | minor | rebaseline-U45 | AUD-FB-25 | 09 §10 (E-9.32), §16 (EC-09-37) | Add `Brysko: Blood Gambit` as the tenth host. | high | SPEC-09 #19; SPEC-09, closed 2026-12-30 |
| AC-138 | Allies can carry Sangodae and Demonium; Gastroparesis has a cap | minor | gap | AUD-FB-26 | 04 §6.1 | Allow `caster = ally` for Sangodae and Demonium (the latter with the caster's Strength) and cap Gastroparesis at 0.75 (5 enemies). | high | SPEC-04f #10, closed 2026-12-30 |
| AC-139 | External statuses (T-43) have no presets | minor | gap | AUD-FB-27 | 00 §6.1 (T-06, T-43) | Add an editable preset list that fills T-43 from the selected frame, augment or arcane: Arcane Truculence and Nourish 10 Viral (1 subsumed), Piercing Roar 5 Puncture, Neote maximum Cold and Puncture, Fangs of Raksh 5 random statuses at 10. | high for the counts | SPEC-00 #1; SPEC-00, closed 2026-12-30 |
| AC-140 | Small buff corrections that close open questions | minor | gap | AUD-FB-28 | 02 §4.5; 04 §5.6, §5.7, §5.10, §5.11, §14 (OQ-415, OQ-417) | Absorb is a fraction capped at 4.00; Biting Frost needs a target frozen by 10 Cold; Lethal Levitation covers arch-guns and exalted weapons; Provoked works only in bleedout (default off, secondary only); Seek is +0.75·Str. Magnetize stays open: 2·Str or 1 + Str. Test: IGT-24. **R-F:** Magnetize stays flagged: the page puts the Strength icon before "2x Damage Vulnerability" and gives no example. | high, except Magnetize | SPEC-04e #9, closed 2026-12-30 |
| AC-141 | Splinter Storm as a weapon vulnerability rests on conflicting pages | minor | contradiction | AUD-FB-29 | 04 §5.7, §14 (OQ-417) | Keep the current decision (it raises weapon damage), marked UNVERIFIED, and expose it as a switch until tested. Test: IGT-25. **R-F:** settled: `W:Damage_Vulnerability` lists it among the general vulnerabilities; the ability page ("affects Splinter Storm's damage per second") does not say that weapons are excluded. Applies, not flagged; IGT-25 is a check only. | medium-high under R-F | SPEC-04e #9, closed 2026-12-30 |
| AC-142 | Ground-finisher multipliers corrected for Fist and Sparring; the comparison table is stale | minor | contradiction | AUD-GC-25 | 07 §9.11 (table 9-E) | Take ground values from the page's Ground Finisher section: Fist, Sparring and Claws 13.5×, Tonfa 10×, Gunblade 11×, Dual Nikanas 16×. Affects the finisher mode only. | high for the tested classes; medium for Tonfa | SPEC-07c #111 |
| AC-143 | "No recursive status" was added in 45.0.3 and reverted in 45.0.4 | minor | rebaseline-U45 | AUD-GC-26 | 04 §6, §6.4 | No rule change; record the revert so that nobody implements 45.0.3. The older restriction on Blast stays. | high | SPEC-04f #10, closed 2026-12-30 |
| AC-144 | Patch-note, wiki and WFCD errors that a data refresh must not copy | minor | data-pipeline | AUD-GC-28 | 04 §9; 09 §2.1; pipeline.md §7 | Assert ranges on imported damage (WFCD zaw and kitgun parts hold garbage) and report a mod that vanishes from one source instead of deleting it (Range Advantage, Eximus Advantage, Combat Reload, Metamorphic Magazine). | high | DES-5 #38 |
| AC-145 | Arbucep's multishot factor now includes stacking arcanes | minor | rebaseline-U45 | AUD-GC-29 | 06 §6.8 (E-6.14b) | State that the damage factor of a volley group uses the full modded multishot, conditional sources included. | high | SPEC-06b #15; SPEC-06b, closed 2026-12-30 |
| AC-146 | Status-count passives and Melee Doughty with the combined types | minor | rebaseline-U45 | AUD-GC-32 | 02 §4.3 (E-2.5a); 04 §5.4, §5.12 | Give the status-count function a per-consumer exclusion set (Galariak Prime does not count Bind, Marrow and Rend) and add the Galariak Prime and Venato Prime passives; let Melee Doughty read r_PUN after the Tau combination, which makes it 0 under Marrow. Test: IGT-10. | high for the passives; UNVERIFIED for Melee Doughty | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-147 | Projectiles of light combos would add combo that the game does not give | minor | flaw | AUD-ML-21 | 07 §6.3 (E-7.13), §9.7 | g = 0 for every mapped table 9-C attack except gunblade shots, exalted waves and thrown hits; add Nepheri's guaranteed Impact proc within 10 m. | high | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-148 | Flat extra combo points per hit are missing | minor | gap | AUD-ML-22 | 07 §6.3 (E-7.13) | g_i = floor(Dmg/100 + 0.5) + g_flat(i), with g_flat from the perk table under a target-state condition (Skana 9, Dual Ichor 5, Okina 5, Sibear 10, Praedos and Ruvox 4 per slam hit, Thalys 5 per slide hit). | high for the values; not stated: per strike or per input | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-149 | Combo gain of shotgun gunblades is contradicted by their own pages | minor | contradiction | AUD-ML-23 | 07 §6.3, §13 (OQ-704) | **R-F:** the weapon's own page decides: **Redeemer 1 point per shot** ("Multiple pellets striking a single target will only count as 1 hit"), **Redeemer Prime 5 per enemy hit** "regardless of how many pellets"; Vastilok per pellet and Sarpa per bullet as their pages say; Stropha 1 per pellet (07 §6.3). The 10 points on `W:True_Punishment` lose, because that page is about the stance. Make the gain a per-weapon field and close OQ-704 for these guns. Test: IGT-46 (check only for this part). | high under R-F; the three pages are not dated in the audit | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-150 | Signature bonuses: one is wrong, four are missing | minor | flaw | AUD-ML-24 | 04 §5.12; 07 §11 (EC-07-17) | Corufell with Citrine is +20 % heavy wind-up speed, not efficiency (Dual Keres stays efficiency). Add with a frame gate: Tekko (Prime) with Atlas +6 % base status chance, Volnus with Gara +100 % radial slam damage, Venato with Caliban 50 % extra combo point. | high for Corufell and Tekko; unknown: the bucket of Volnus's bonus | SPEC-04g #11, closed 2026-12-30 |
| AC-151 | Orvius' quick throw is not a quick glaive throw | minor | gap | AUD-ML-25, SH §7 | 07 §9.4, §9.7; 04 §2.14 (new row) | Quick-throw cycle: throw hit, 3 `Hover Attack` ticks at 1 s spacing, then the explosion; cycle time at least 3 s. **R-F:** three ticks before the explosion are stated. **R-G:** the tick damage is the page's 10, not the module's 75 Cold: the WFCD list reads "3 hits of ~10 damage" (r416, first-hand). Condition Overload adds on the quick throw's 215 damage, ratio 21.5, on each of the three hits. The type of the 10 (Slash on the page, Cold in the module) stays flagged. | medium-high for the damage and the CO base; the damage type is open | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-152 | Quoted melee module values are no longer true | minor | data-pipeline | AUD-ML-26 | 07 §4.3, §9.1, §9.3 | Remove the exception lists of `HeavyAttack`, `SlideAttack` and `ComboDur` from the text and compute them at data-build time (253 melee records today). | high | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-153 | Throw data errors in the melee module | minor | data-pipeline | AUD-ML-27 | 07 §9.4; pipeline.md §7 | Pipeline checks "bounce explosion = 0.5 × recall explosion ± 2 %" and "equal crit chance within one throw type"; override Halikar's uncharged `Throw Bounce Explosion` to 225. | high for Halikar; medium for the 0.12 crit chances | SPEC-07b #17; SPEC-07b, closed 2026-12-30 |
| AC-154 | Sources that answer open questions about gunblades | minor | gap | AUD-ML-28 | 07 §9.5, §13 (OQ-717, OQ-723, OQ-730, OQ-731, OQ-733) | Close OQ-731 and the gunblade part of OQ-723: heavies are 4× the shot damage, and Sarpa and Vastilok shots, heavies included, take +25 % physical (S^phys = +0.25). Charged shots take heavy and stealth bonuses. | high | SPEC-07c #111 |
| AC-155 | Azothane's second heavy strikes once, not twice | minor | gap | AUD-ML-29 | 07 §9.1 | Weapon row: heavy 2 = 1 × 300 %, marked as a bug of unknown current state. **R-F:** the page's bug note decides (`known_bug`, last renewed 2025-10-04). | medium (old bug note) | SPEC-07a #16; SPEC-07a, closed 2026-12-30 |
| AC-156 | Exalted Blade heavy: two waves or four | minor | needs-in-game-test | AUD-ML-30 | 07 §9.8, §13 (OQ-736) | Keep 2 (ability page), record 4 (weapon page) in OQ-736 and expose the number of waves that hit as a per-weapon input from 0 to 4. **R-F:** not decided: two current pages, no dates; keep 2, flagged. | low which is right | SPEC-07c #111 |
| AC-157 | Sarpa's ten-bullet stance attacks: full or half damage per bullet | minor | needs-in-game-test | AUD-ML-34 | 07 §9.5 | Keep the stance data (two shots of five bullets at full damage) and record the conflict with the page introduction. Test: IGT-46. **R-F:** not decided: `W:Sarpa` says ten rounds at half damage without naming the attack, the stance module gives full damage; keep the module, flagged. | low which is right | SPEC-07c #111 |
| AC-158 | Child count is undefined for parents without a `ShotType` | minor | gap | AUD-RG-06 | 06 §9.2 (E-6.24) | Hand value `Projectile` for the six grenade and mortar attacks of Trumna, Trumna Prime, Cortege ×2 and Morgha ×2, and a build error for any new parent without `ShotType`. | high on the data; UNVERIFIED: whether multishot multiplies these grenades | SPEC-06c #110 |
| AC-159 | Charge and burst timings that fire rate does not change | minor | gap | AUD-RG-28 | 06 §4.3, §5.3 (E-6.4), §5.4 (E-6.5) | Fixed charge time for Aeolak "Alt-Fire"; fixed burst delay for Burst Laser and, by analogy, Prisma Burst Laser and Burst Laser Prime. | high for Aeolak; medium for Burst Laser; UNVERIFIED for its two variants | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-160 | Ammo costs where page and module disagree | minor | contradiction | AUD-RG-29 | 06 §4.1, §5.6, §15 (OQ-605) | Hand overrides, flagged: Kuva Nukor 0.5 per tick, Enkaus "Alt-Fire" 15; close the Bubonico part of OQ-605 (9 rounds per burst). Test: IGT-73. **R-F:** Enkaus and Bubonico settled. Kuva Nukor: page 0.5, module 1; (a) to (c) do not rank a page against a data field, so the page value stays by 00 §1.4, flagged. | medium for Kuva Nukor; high for Enkaus and Bubonico | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-161 | Headshot-only and 1×-headshot lists need new entries | minor | gap | AUD-RG-30 | 02 §4.5; 06 §9.2 | Detect headshot-only children by the name pattern `Headshot` (adds the Artemis Bow explosions); add Nunchasa alt-fire, both Sporelacer direct hits and Coda Bassocyst alt-fire to the 1× list. Ignis is AC-58. Test: IGT-75. **R-F:** settled by the list of `W:Enemy_Body_Parts` and the weapon pages. | high | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-162 | Incarnon gauge fill can now be computed | minor | gap | AUD-RG-31, R2-IN-11 | 06 §4.1, §6.6 (E-6.29) | Map `IncarnonChargeGain`; hits to fill = ceil(IncarnonCharges / IncarnonChargeGain); offer an optional "Incarnon cycle" metric beside the form DPS. Torid, Angstrum and Stug charge on direct hits. **Round two:** store the gain of the three Gorgons as 2/3, not 0.66 (30 hits, not 31); with "Headshots Build +50% more" (Felarx, Phenmor, Laetum, Onos) hits = ceil(IncarnonCharges / (gain · 1.5)). | high for the field meaning | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-163 | Falloff without a `Reduction`, and zero placeholders | minor | gap | AUD-RG-32 | 06 §8.1 (E-6.20) | Absent `Reduction`, or 0 on a non-AoE attack with EndRange > StartRange: no falloff, flagged "falloff unknown" when T-27 exceeds StartRange. | high on the data | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-164 | Cascadia Flare gains one stack per damage instance; some buffs are shared between weapons | minor | contradiction | AUD-WB-18 | 04 §4.1, §5.4 | `hit_unit` = instance for Cascadia Flare; add a field `stack_scope` (weapon or loadout), loadout for Frostbite, Blight, Voltage and Flare. | high for Flare; UNVERIFIED: the one-stack rule for the other three | SPEC-04c #7, closed 2026-12-30 |
| AC-165 | Eximus Advantage triggers on weak points; Dreadful Killshot reads current health | minor | flaw | AUD-WB-19 | 04 §5.3 | Trigger `on_weak_point_hit` on an Eximus; label the health input "current health" and keep whole steps. | high for the first; medium for the second (anonymous edit) | SPEC-04d #8, closed 2026-12-30 |
| AC-166 | Primary Bulwark's rate per armor point depends on rank | minor | flaw | AUD-WB-20 | 04 §5.4; 09 §5.3 | Rate 0.005 + 0.001·r per armor point. | high | SPEC-04d #8, closed 2026-12-30 |
| AC-167 | Melee Exposure's stack count holds only at rank 5 | minor | contradiction | AUD-WB-21 | 04 §5.4 | Store the cap +2.40 instead of the count; 0.10·(r + 1) per cast; all stacks expire at once. | high | SPEC-04d #8, closed 2026-12-30 |
| AC-168 | UNVERIFIED weapon-bonus items the current pages settle | minor | gap | AUD-WB-22 | 02 §8.2 (OQ-220); 04 §4.2, §5.3, §5.4, §9; 07 §13 (OQ-720) | Replace the UNVERIFIED marks of the ten rows in the finding: timers of Primary Crux, Conjunction Voltage, Split Flights and Pain Points (all stacks expire together), Sentient Surge at 4 tendrils, Unseen Dread additive, the five cross-stat perks, Tek zone uptime 0.67, Exodia Force. **R-F:** settled by the pages named in the finding. | high | SPEC-04d #8, closed 2026-12-30 |
| AC-169 | Gladiator set: the wiki table now counts the full combo multiplier, the spec one tier less | minor | contradiction | AUD-WB-23 | 04 §9 (E-4.19), §12 (EC-04-71, EC-04-76) | **R-F:** the current table of `W:Gladiator_Set` (120 % to 720 % at 12× for one to six mods) decides: ΣCC_rel **+0.10·N·M(c)** in E-4.19 instead of 0.10·N·(M − 1). It was changed on 2026-12-23 by an anonymous edit without a comment; by the owner's rule such an entry still decides. Record the old table (110 % to 660 %, revision of 2026-01-16) as the alternative and change EC-04-71 and EC-04-76. `W:Blood_Rush` states (M − 1) for Blood Rush only; it keeps that form. The value at 1× (0.10·N or 0) is not in the table quoted by the audit: read it from the page when editing. Test: IGT-83 (check only). | high for what the page says now; the edit cites nothing | SPEC-04c #7, closed 2026-12-30 |
| AC-170 | Perks that change reload, magazine or ammo use are only partly listed | minor | gap | AUD-WB-24 | 04 §5.12 | Add the finding's rows to the perk catalogue of AC-33, together with Ruvox Permanent Perforation (5 Puncture while impaled) and Thalys Chain Shatter (heavy attacks detonate shards for 200 % of base damage). Not exhaustive for combo and heavy-efficiency perks. | high on values | SPEC-04h #12 |
| AC-171 | Shots per magazine: the closed formula contradicts the schedule, and sustained DPS can exceed burst DPS | major | flaw | R2-CS-01 | 06 §10.2 (E-6.27, E-6.28), §10.3 (E-6.29); 00 §2.4 (shots_per_mag); 08 §8.5 (dmg_per_mag) | N_mag = the mean number of shots per magazine of the walked schedule E-6.11, always; Mag / c only as a shortcut when it is a whole number. Add a check that the shooting share ρ never exceeds 1 (today 1.194 on Stahlta's alt-fire with Primary Compression, 1.060 with Magazine Warp). It overrates magazine mods and Primary Compression by up to 46 % on every fire mode that costs several rounds; EFV-5 Jupiter "Buckshot" is 8 % off without mods. **R-F:** whole shots are settled by `W:Ammo` ("either the Floor or the Ceiling of this value") and `W:Quellor`; the quotient on `W:Damage/Calculation` is an average. Test: CS-T10 (check only). | high for the contradiction; medium that a third shot never fires | SPEC-06b #15; SPEC-06b, closed 2026-12-30 |
| AC-172 | Opticor and Opticor Vandal: the CO base of the charged direct hit | major | gap | R2-CO-02, SH §4.2, §5.5 | 04 §2.5 (D6), §2.7, §2.14 (new rows beside 56 and 57) | Add rows "Charged Shot": `adding`, **ratio 1.0**. **R-G:** the readings of February 2022 give the full charged damage: PB22 Hitscan r5 (Opticor 1,078 → 4,582; half the base would read 3,719) and r6 (Vandal 419 → 1,780), "Appears to work normally, unlike other charged weapons"; the WFCD list agrees (r167: "CO respects charge bonus"). Both weapon pages say since 2023-08-23 that the bonus "scales from the quick shot damage even if using the charged shot", without naming a test; that was the state before Update 31.1 (AM22: 50 %). Alternative 0.5, `conflict`, flagged. The rows 56 and 57 of the charged **explosion** (1,000 and 400) stay; both now follow the parent's full base. Test: T-6. | high for the reading (2022); open against the later page text | SPEC-04b #6, closed 2026-12-30 |
| AC-173 | Latron Prime's Incarnon form: extra multishot projectiles use the plain Latron's stats | major | gap | R2-IN-01 | 02 §4.1; 04 §2.14 (row 49) | Projectiles beyond the innate one use the plain Latron record (50 + 80 damage, crit 32 % at 3.0×, status 24 % instead of 50 + 140, 44 % at 3.4×, 30 %). The same field as AC-64 (`donor`), `known_bug`, on by default. The spec is 26 to 41 % too high at 1.9 to 3.0 multishot. Whether the extra projectiles carry Latron's own flat (+48) or the Prime's (+6) is not stated: use +6, flagged. **R-F:** settled by `W:Latron_Prime` and `W:Latron_Incarnon_Genesis` §Bugs. Test: R2-T1. | high under R-F (one player report on two pages, added 2026-10-01); unknown: the flat | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-174 | The status bonus of an Incarnon perk is one total, divided by the pellets of the attack | major | flaw | R2-IN-02 | 02 §4.6 (SC0+), §6 (EC-02-21) | SC0+ per pellet = T / MS0(attack), T stored per weapon variant; the same for Felarx' ΣSC_abs perks. It replaces the first half of NF-5 and the sentence "needs no rule" of EC-02-21. Vasto Prime's form with Survivor's Edge has 8.3 % per pellet, not 16.7 %; Kunai's 22 %, not 28 %. **R-F:** stated for Kunai, Vasto and Felarx, and the printed values of Boar, Strun (4) and Ballistica Prime fit; on Boar and Strun the page values are already per projectile. For Lato and Boltor the pages are silent: dividing is assumed, flagged. Test: R2-T3. | high for the listed weapons; low to medium for Lato and Boltor | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-175 | Lato's flat damage: the catalogue number contradicts the "per pellet" rule it is cited for | major | contradiction | R2-IN-05 | 01 §4.6 | Remove Lato Vandal's 174 from the evidence of the per-pellet rule; Bronco Prime (448) and Vasto Prime (564) carry it. **R-F:** the catalogue row names the attack with numbers (152 to 174 with a +22 perk), so on **Lato Vandal's form the flat counts once per shot** (11 per pellet, not 22), alternative per pellet. Lato and Lato Prime have no number and their page does not say "per pellet": take the Vandal's behaviour, `inferred`, flagged (plain Lato 168 or 208 per shot). Test: R2-T4. | high for the arithmetic; the row may be a slip, but it decides | SPEC-01 #2; SPEC-01, closed 2026-12-30 |
| AC-176 | Double Tap does not raise the direct hit of Latron's Incarnon form | major | flaw | R2-IN-06 | 04 §3.2, §5.3 | Attack filter on the factor: explosion only for "Incarnon Form" of the Latron line, `known_bug`. **R-F:** `W:Double_Tap` §Bugs names the part ("Only the AoE benefits, not the direct damage") and beats the Genesis page's "Double Tap affects Incarnon Form". At full stacks on Latron Prime 786 instead of 1,010 per shot. Test: R2-T5 (check only). | high under R-F; the note already stood on the page in 2023 | SPEC-04d #8, closed 2026-12-30 |
| AC-177 | The module lacks the forced Impact proc of the Lex, Latron and Latron Wraith forms | major | data-pipeline | R2-IN-07 | 02 §4.7.2; pipeline.md §7 | Override the three records with `ForcedProcs = Impact`, and add a pipeline check that the variants of one line have the same forced procs on the form. For Lex the page also gives falloff from 10 to 18 m and a 28 m range, present only on Lex Prime. **R-F:** stated on both Genesis pages for all variants; the module field is absent, not different. One more status from the first hit raises Latron's multiplying CO factor by up to 44 %. Test: R2-T12 (check only). | high under R-F | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-178 | Six damage sources of melee Incarnon forms exist only on the wiki pages | major | gap | R2-IN-04 | 07 §9.7 (table 9-C), §9.10; 06 §9.4 | Write attack records by hand with the values of the round-two Incarnon catalogue §3.3: Destreza's 5 rapiers per heavy (711 / 765 each, forced Slash and Impact, CO `adding` at ratio 2.0, no combo multiplier, no Evolution II flat, AC-35), Dual Ichor's cloud (350 Toxin, 440 with the flat, 7 s), Furax' field (50 Heat per second, 7 s), Obex' finisher radial, Thalys' shards (225) and their detonation (600 × combo multiplier). Cloud and field: melee, elemental and faction bonuses, no CO, crit 0 %, status 50 %; shards: base damage bonuses only. On one target Destreza, Furax and Thalys with Chain Shatter count. **R-F:** values stated. Whether Dual Ichor's 440 is before or after the form's +100 % is not: use 880 in the form, flagged (R2-T6). **R-G:** the rapiers' bucket is AC-93; the wiki and the testers' document disagree on Thalys: AC-194. | high for the values; medium for how the form's +100 % acts | SPEC-07c #111 |
| AC-179 | Boar's Incarnon form fires up to three beams; nobody says how many hit one enemy | major | gap | R2-IN-09 | 02 §4.1 (E-2.3); 06 §7.1 | One beam on a lone target as default, alternative 3, flagged: `W:Boar_Incarnon_Genesis` says "up to 3 beams that automatically target enemies", the module has one beam with multishot 1. A factor of up to 3. **R-F:** the wiki is silent on the point. Test: R2-T8. | low on the answer | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-180 | Incarnon forms: values that differ between page and data module | minor | contradiction | R2-IN-10 | 06 §8.1; pipeline.md §7 | Add table 4.2 of the round-two Incarnon catalogue (16 rows) to the data report's list of known conflicts. On one target only two rows matter: Furis' falloff (page to 80 %, module to 52 % at 16 m; Mk1-Furis 78.3 %) and Despair's blast (page 150 and 4.9 m, module 160 and 4 m). **R-F:** (a) to (c) do not rank a page against a data field and nothing dates them: take the page value (00 §1.4) and flag it. Gammacor keeps the module value, because the page's own patch list agrees with it; Praedos its own page. Test: R2-T7. | high that they differ; low which is right | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-181 | A second number shows that multiplying CO includes the Incarnon flat | minor | gap | R2-IN-18 | 04 §2.4, §2.14 (row 99) | Ballistica Prime: module 830, Evolution II +3, catalogue 833 to 833. Add the flag `flat_included` to row 99 and cite it beside Kunai. | high | SPEC-04b #6, closed 2026-12-30 |
| AC-182 | Arming distance: the Acceltra pair's explosion does not happen within 7 m | minor | gap | R2-CS-04 | 06 §8.2, §9.2 (E-6.24) | A per-attack field `arming_distance`, 7 m for Acceltra and Acceltra Prime: explosion off when 0 < T-27 < 7 m, on when T-27 is 0 ("not given"); the direct hit stays. Not affected by projectile speed; Akarius has none. **R-F:** stated on both weapon pages. | high | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-183 | Primary Compression shrinks the explosion, but the falloff formula does not know it | minor | gap | R2-CS-07 | 06 §8.1 (E-6.20), §8.2 | Multiply the falloff end by 0.2 while the arcane is active and reduces that attack's radius: d_e · (1 + ΣRadius) · 0.2. No effect while the explosion is centred on the target; half a metre away the Stahlta's explosion keeps 76 % instead of 95 %. The smaller radius is stated; that the falloff shrinks with it is a reading, flagged. | high for the radius; UNVERIFIED for the falloff | SPEC-06a #14; SPEC-06a, closed 2026-12-30 |
| AC-184 | The spec does not output the arsenal's damage number | minor | gap | R2-CS-08 | 08 §8, §8.5; 00 §4.5 | A display-only output per attack by `W:Damage/Calculation` §Total Damage: multishot included, no rounding to 32nds, no faction, labelled as the arsenal value; it is the one number a player can compare without a test. Ten reference values are in the case studies §5.5. Which conditional bonuses the arsenal shows is not on the page: flagged. | high that it is missing | SPEC-08 #18; SPEC-08, closed 2026-12-30 |
| AC-185 | The page's armor formula leaves out the damage-type modifier | minor | contradiction | R2-CS-09 | 05 §12 (E-5.18); 00 §3.4 (E-12) | No change of the formula. Record the conflict and cite `W:Damage_Reduction` §With Damage Type Modifiers and `W:Damage_Type_Modifier`, which state the product. **R-F:** the pages about the point beat the simplification on `W:Damage/Calculation`. Test: CS-T13 (check only). | high | SPEC-05 #13; SPEC-05, closed 2026-12-30 |
| AC-186 | The page's shot formulas use the critical multiplier without rounding | minor | contradiction | R2-CS-10 | 02 §4.3 (E-2.5); 00 §3.2 (E-4) | No change. Record at E-2.5 that `W:Critical_Hit` §Quantization, and the damage-over-time part of `W:Damage/Calculation`, round the base multiplier to steps of 32/4095 while the shot formulas of the latter do not (−0.15 % to +0.02 %). **R-F:** the mechanic's own page decides. Test: CS-T12 (check only). | high | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-187 | Multishot on explosions of hitscan shots: page and spec disagree and nobody wrote it down | minor | contradiction | R2-CS-11 | 06 §9.2 (E-6.24) | No change. Name `W:Damage/Calculation` ("same average shot formulas") as the losing side in E-6.24's sources. **R-F:** the statements of the weapon pages (Opticor, Ambassador, Trumna) beat the general one. | high | SPEC-06c #110 |
| AC-188 | One magazine, two fire modes: tell the user that they are evaluated separately | minor | gap | R2-CS-12 | 06 §13 (EC-06-89), §15 (OQ-628) | Keep the decision; say in the interface that each fire mode is calculated as if fired alone. A mixed fire pattern would be a later feature. | high | SPEC-06b #15; SPEC-06b, closed 2026-12-30 |
| AC-189 | Flashing Bleed rolls once per hit and never together with another Slash proc | minor | gap | R2-IN-15 | 02 §4.7.3; 04 §5.12 | Chance × P(at least one Impact proc and no Slash proc on the hit). **R-F:** stated on `W:Magistar_Incarnon_Genesis`; the pages of Bo and Furax are silent: same rule, `inferred`, flagged. | high for Magistar; assumed for Bo and Furax | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-190 | Evolution perks without the word "Base" are base bonuses too | minor | flaw | R2-IN-16 | 02 §4.2, §4.6 | In an evolution table "Increase ... by +X" is always a base bonus; only the native weapons' "+X %" without "Increase" is added after mods. Concerns Despair (four perks), Kunai Swift Conclusion and Sybaris Survivor's Edge. **R-F:** settled by the totals on the pages (Sybaris Prime 30 % + 10 % = 40 %; Despair 60 + 60 = 120). | high | SPEC-02 #3; SPEC-02, closed 2026-12-30 |
| AC-191 | Ferrox and Tenet Ferrox: the throw's contact hit is missing, and the listed hit takes no CO | major | gap | SH §7 | 04 §2.14 (new rows); 06 §4.3, §9.2; pipeline.md §7 | The throw makes **two** direct hits on the enemy it strikes, and the data module lists only one. Listed "Spear Throw" (35 / 5 / 10 = 50, the hit the sheet calls "Embed Hit"): CO `none` (PB23 Primaries r52 52 → 139; Tenet r54 81 → 214). Unlisted contact hit: add it by hand as a child of the throw, Ferrox 150 (Impact 105, Puncture 22.5, Slash 22.5), Tenet Ferrox 200 (140 / 30 / 30), CO `adding` 1.0 (r53 145 → 618; r55 343 → 1,459, with the progenitor bonus on it). The WFCD list says the same ("Contact deals 3x the listed damage", r15; 4x, r17). The spec today misses three quarters of the throw's direct damage (four fifths on the Tenet) and gives CO to the wrong hit. Crit and status of the contact hit are not published: take the listed attack's (`inferred`, flagged); the sheet uses a crit multiplier of 2, which is the listed one. **R-G:** settled by readings of April 2023 (PB22 r36, February 2022, has the contact hit too); the weapon pages are silent. | high for the two hits, their damage and CO; unknown: crit and status chance of the contact hit | SPEC-06c #110 |
| AC-192 | Condition Overload on multi-hit melee inputs is known hit by hit; the spec spreads one average over the combo | major | gap | SH §7 | 04 §2.12 (E-4.6), §14 (OQ-401); 07 §7.6 (E-7.21, table 9-D), §13 (OQ-716) | Replace r_in by a CO multiplier **per hit**: CO part of hit j = m_j · B_co · C, where m_j is the hit's own CO multiplier. It equals the stance multiplier S_j on single-hit inputs; on multi-hit inputs it is often 1 ("CO on those hits will mostly use a 100% stance multiplier rather than the actual stance multiplier", WFCD list, *How to test* r18) or a third value (Coiling Viper Forward 3 hit 1: stance 100 %, CO 400 %; Crimson Dervish Neutral 3: 200 % and 400 %, CO 100 % each). Source: PB23 *Melee Stances sheet v2* with readings for 63 stances (533 inputs use S_j, 294 ignore it, 297 have S_j = 1), the irregular hits in *Irregular Stance CO Mults*, a short form in the WFCD list's *Stance CO*. The wiki's table is the average of these per combo (393 of 394 cells equal; Ravenous Wraith's heavy value stands one column too far left), so **the total of a whole combo stays right**; wrong are the single hits, the Slash procs forced by particular hits, and combos of which only a part is played. Combos the sheet does not have keep r_in. **R-G:** settled by readings of April 2023; Update 35.5 changed slams since. Closes OQ-401. | high for the listed stances at that date; the readings were not checked one by one | SPEC-04i #109 |
| AC-193 | Condition Overload on a multi-hit finisher counts the whole finisher on every hit | minor | flaw | SH §7 | 04 §7.2 (E-4.17); 07 §9.11 (table 9-E) | In finisher mode use for hit j: Y_j = M_j · Y0 + M_CO · B_co · C with M_CO = the sum of the finisher's hit multipliers, not M_j · (Y0 + B_co · C). Destreza Prime's hits of 0.5, 1.5 and 6 each get CO as if 8 (PB23 *Finishers* r21 to r23: 255 → 3,519, 765 → 4,029, 3,061 → 6,325); Venka Prime, Tekko, Gram, Fragor, Korrudo and Hespar behave the same (r6 to r47). Exception Ghoulsaw: 2 on every hit, except the finisher of r60 and r61 (8). Dark Dagger r9, r10: 6 for hits of 2 and 4, the sum again. A two-hit finisher gains twice the CO of the present formula. The mode is optional (T-34), so no default number changes. **R-G:** settled by readings of April 2023; `W:Finisher` and the CO page are silent. | high for the nine weapons tested; the general rule is read from them | SPEC-04i #109 |
| AC-194 | Thalys: the wiki and the testers' document disagree on what scales the shards and the Chain Shatter detonation | major | contradiction | SH §7 | 04 §5.12; 07 §9.7 (table 9-C), §9.10 | (a) *Shards.* `W:Thalys`: "affected by base damage bonuses such as Pressure Point and Vex Armor, but not Condition Overload", nor by physical, elemental or faction bonuses. The document linked from the WFCD list (r392) agrees except that shards ignore "weapon damage", the universal bucket (Vex Armor); it says "Uses normal base damage as expected", so melee damage mods do count. (b) *Chain Shatter.* Wiki: 200 % of base (600) times the combo multiplier on the host. Document: eight times the shard damage, once for each hit of the heavy (the first heavy has three), and "Ignores combo multiplier". The WFCD list adds that the detonation "Benefits from the 300% CO scaling on heavy scythe first heavy". Keep the wiki's rules (AC-178), `conflict`, flagged, with the document as the alternative: it has no numbers and names no date beyond "as of U40.0". On one lone target only (b) counts. Test: SH-T3. **R-G:** not decided: neither side publishes a number. | low on which is right; it changes one perk of one weapon by a large factor | SPEC-07c #111 |
| AC-195 | Gauge-fed alternate fires hit for five times their listed damage | major | gap | SH §7 | 04 §2.14 (rows 81, 181, flag `ui_5x_UNVERIFIED`), §3.2; 06 §4.1, §6.7; pipeline.md §7 | Factor 5 on the attack's damage relative to the module value. **Trumna "Grenade Impact"**: the module and row 81 say 100, the reading's unmodded hit is **500** (PB22 Primaries r114: 500 → 3,445). **Trumna Prime** (WFCD list r213): "Despite what UI says, it's 500 contact damage. Though the AOE itself is also 5x higher than arsenal says"; the module has 100. **Mausolon** "Charged Shot Laser" and its explosion (r465), **Cortege** "Grenade Impact" and its explosion (r448), **Morgha** "Charged Shot" and its explosion (r467): "Contact and AOE do 5x listed damage"; for Mausolon's explosion the CO page says it too ("Actual damage is 5x higher than UI displays"). Both hits of an attack scale alike, so CO ratios do not change. Known relatives: Tenet Plinx alternate fire (AC-75, 10 and 2 times the arsenal's values, reading PB23 r57). Whether the module holds the arsenal's number is shown for the Trumna contact hits only; for the other three guns, the Trumna explosions and the space records it is assumed: flagged, alternative 1. Test: SH-T2. **R-G:** settled for Trumna's contact by a reading of February 2022, for Trumna Prime's by a verdict. | high for the Trumna contact hits; medium for the others | SPEC-06b #15; SPEC-06b, closed 2026-12-30 |
| AC-196 | Thrown and projected melee attacks: CO results the catalogue lacks or has incomplete | major | gap | SH §7 | 04 §2.12 (E-4.6), §2.14 (rows 162, 188, 189, new rows), §14 (OQ-444); 07 §7.6, §9.4, §9.5, §9.7, §9.8, §13 (OQ-741) | First-hand verdicts of the WFCD list. **Desert Wind waves** (r432): `adding` 1.0 of the wave's own damage, not times r_in, and `none` on the waves of the first heavy, slide and forward block inputs (older tabs said none for all). **Exalted Blade family waves** (r426 to r431): rows 188 and 189 hold for Exalted Blade and Exalted Prime Blade too; closes OQ-444 (a) and OQ-741 (a). **Stropha** heavy shot (r437): row 162 also needs `co_omit = {combo}`; normal shots (r438): the CO part does not take the stance multiplier. **Glaives** (r407 to r422): contact adds 1.0 thrown quickly or charged; Pathocyst maggots and Coda Pathocyst miasmites `none`. **Shield throws** (r396 to r399): Cobra & Crane, its Prime, Sigma & Octantis and Tak & Lug add 1.0, the last with the combo multiplier; their listed damage (10, 20, 375) is missing from the module or differs (Sigma & Octantis "Shield Throw" 116), so the damage is flagged. Edun, Argo & Vel, Corufell, Syam, Nepheri, Verdilac, Tenet Grigori and Exodia Contagion agree with their rows. Orvius: AC-151; Caustacyst: AC-66; Wolf Sledge: AC-93. **R-G:** settled except the shield damage. | medium-high (one keeper, no numbers) | SPEC-04i #109 |
| AC-197 | Half of OQ-001 is answered: a critical hit multiplies the CO part of an adding attack | minor | gap | SH §2, §4.3 | 00 §3.4 (E-12), §8 (OQ-001); 04 §2.4 | No change of the formula. Record the evidence: readings of April 2023 on critical hits equal (base part + CO part) × crit multiplier. Daikyu PB23 r40: 755 × 4.25 × 2 = 6,418, read 6,416 (5,210 if the crit left the CO part out); Kuva Bramma r66: 234 × 4.25 × 2.1 = 2,088, read 2,090 (1,677 otherwise); Dread's uncharged shot r47: 213 × 4.25 × 2 = 1,811, read 1,808. The enemy's damage-type modifier multiplies it too, since the unmodded number already contains it. Whether the **body part** multiplies it stays open (IGT-01). | high | SPEC-00 #1; SPEC-00, closed 2026-12-30 |
| AC-198 | Small results of the sheets that no rule holds yet | minor | gap | SH §7 | 06 §5.7, §9.3, §11.1; 04 §2.14 (Embolist) | (a) Ungilded kitguns scale base damage mods and CO "off of the gilded damage" (PB22 Primaries r110, Secondaries r13; readings of February 2022): state that the kitgun model assumes a gilded weapon, or add the rule. (b) Embolist's Vile Discharge projectile has a base damage of about 10 (WFCD list r325); the module has no such attack. (c) Tenet Plinx alternate fire: 0.9 s embed delay (its page says 0.8 s) and 3 s reload delay, neither shown in the arsenal (r345). None matters for a default build. | medium (single rows) | SPEC-06c #110 |

### 2.1 Reconciliation notes

Every Verification line carries the same date, so the date alone does not order them. The order used is:

0. The owner's rules R-G and R-F (section 5) decide over everything below, then the other manager rulings. The last column says what they
   make of each row; where it differs from "Taken", the last column and the row in section 2 hold.
1. A verifier who explicitly changed a severity or a claim on the exact point.
2. A verifier who examined the exact point, over one who only passed it.
3. Otherwise the highest severity that a verifier left standing.

| Clusters | Disagreement | Taken | Why | Under R-F and R-G |
|---|---|---|---|---|
| AC-01 | Severity: critical (GC, DP) against major (FB, WB, ML). Date of 45.0.5.1: 17 December (update page) against 18 December (version module). | Critical; 17 December. | Rule 3; the hotfix entry of the update page is DE's text. | Stands; no disputed rule. |
| AC-02 | Whether any non-zero negative physical bonus still combines (first text of the DP finding) or only a total above −100 %; order inside one mod: wiki example Marrow, inspiration Rend. | Total bonus above −100 %; the last listed line counts first (Marrow). | The DP verifier corrected the condition after reading the Bind page, and GC has the same rule; the wiki outranks the inspiration (IGT-05, IGT-07, IGT-08). | Settled by the Bind and Tau pages (IGT-07, half of IGT-08). |
| AC-03 | Severity: critical (DE) against major (GC, CO). Bind lasts 7 s (GC takes its own page) or stays a conflict (DE). | Critical; 7 s, marked UNVERIFIED. | Rule 3: the DE finding covers the whole status side and AC-02 cannot be built without these enum members. A per-mechanic page beats a summary table (00 §1.4). | 7 s kept, flagged: both pages were edited on 22 and 23 December. |
| AC-04 | Severity: critical (GC) against major (DE, DP). Reactive Storm against the two factions: a proposed value (GC) against "page has no entry" (DP). | Critical; the Sentient Incision values, marked UNVERIFIED. | Rule 3: the import breaks on 40 records. Both verifiers call the Reactive Storm choice unsourced. | Modifiers settled; Reactive Storm's choice flagged (its page has no entry). |
| AC-112 | Severity: critical (GC) against minor (DP and WB, both lowered from major). The counts of mismatching mods differ (89 of 567, 77 of 557, 112 of 773). | Minor. | Rule 1: two verifiers examined exactly this point and found that 04 §5.1 and the pipeline document already map lines by text, so only 01's wording is wrong; the GC verifier noted the same but left the severity. The counts use different mod classes. | Stands; a question about our text, not the wiki. |
| AC-05, AC-06 | Severity: critical (GC) against major (DP, WB). Arch-gun riven coefficient: ×1.5 per the patch note against ×2 in the data. | Critical for both; 0.02 on arch-guns. | Rule 3; the WB verifier read 0.02 in the exported riven data of every class. | Settled by the module data and the riven table. |
| AC-07 | Severity: critical (GC) against major (CO, WB). The WB finding first multiplied the bonus by "Compression Effectiveness"; the CO finding first said thrown spearguns never work; GC warns that eight of the nine new rows were entered untested. | Critical; the bonus uses the radius the arcane reads; Javlok and Scourge throws multiply; the arch-gun gains are medium confidence. | The WB and CO verifiers refuted the two claims; the GC verifier found the edit comment ("only ag i tested was morgha"). | Settled by the table rows, tested or not; Stahlta, Komorex and 17 more rows tested (R-G). |
| AC-41 | Severity: major (GC, WB) against minor (FB). | Major. | Rule 3; the content is identical. | Settled: the December note is newer than the bug line. |
| AC-20 | Cap on enemies limited to 4: 5 (GC, medium), UNVERIFIED (DP), 5 by the inspiration only (DE). Whether the mods raise Evensong: no (GC, DE) against open (DP). | 6 on normal enemies; 5 on capped ones marked UNVERIFIED; nothing on Evensong's radial, open for its direct hit. | The DE verifier checked that the Evensong sentence is about Evensong only and that no page states the general case. | 6 settled; 5 on capped enemies flagged (wiki silent). |
| AC-18 | Severity: major (DE) against minor (DP, GC). DE first read "source" as the same attack and all procs of one shot as one group. | Major; grouping readings marked UNVERIFIED. | Rule 3; the DE verifier found that the page never defines "source". | Formula settled; "source" flagged. |
| AC-19 | Severity: major (DE) against minor (DP). DE also rounds expected values per crit tier; DP and GC round only when health is depleted; DP notes that the sentence stands in the DoT section. | Major; rounding in the depleting pass only; direct hits marked UNVERIFIED. | The DP verification narrowed the scope to what the page says; nothing supports rounding an expected value. | Settled for every health deduction. |
| AC-11 | Severity: major (scaling) against minor (level domain, added by the verifier). | One major cluster. | One change, L0_eff = 1 for Eximus, resolves both. | Settled by the gadget. |
| AC-122 | TV-05-07 changes "from 1,048,576 to 1,048,577" (GC) or "from 12,582,912 to 12,582,924" (DE). | Both are right. | The first is the multiplier, the second the overguard value (× 12). | Stands. |
| AC-12, AC-13 | Two-piece Sentient bonus: ×1.70 for each mod (GC), ambiguous (DP), +0.4125 per mod as default (WB). | +0.4125 per mod, UNVERIFIED, user-overridable. | All three verifiers call the page ambiguous; WB is the only finding with a usable default (IGT-48). | **Changed** for Kinbound: +0.70 for the pair, as `W:Kinbound_Set` says. Sacrificial +0.4125 per mod. Both flagged. |
| AC-26 | Arcane Rapport: out of scope (FB) against in scope for companion robotic weapons (GC). | In scope for robotic weapons. | The GC verifier corrected it against 00 §1.2. | Stands. |
| AC-44, AC-45, AC-54 | Blood Gambit's second melee hit: out of scope with a note (GC) or modelled (FB). Takedown: a target-side multiplier (GC) or its own echo stage (FB). | Modelled; echo stage. | The FB findings examined both in depth and were confirmed; the pulse ignores armor and status, which a multiplier cannot express. | Blood Gambit settled up to one copy; Takedown's stage flagged. |
| AC-32 | Zid-An Asheir: relative status chance (WB) against "form not stated, trigger unclear" (FB). | UNVERIFIED. | The FB verifier read both the record and the empty page notes (IGT-28). | Flagged, wiki silent. |
| AC-94 | The ML verifier calls "the stance multiplier never touches the flat" the better default for every Genesis weapon; the WB verifier wants a second weapon tested before the Decision is changed for all. | New form for Ack & Brunt only; the others keep the spec's form as a marked guess. | Ruling R-B: the wiki is silent on light strikes of the other weapons (IGT-40). | R-F: unchanged. **R-G: reversed**, the new form for all Genesis melee weapons, by a tester's general statement. |
| AC-35 | Destreza's Evolution II flat: X = 0 (ML) against on by default (WB, changed by its verifier). | On, with a user toggle. | DE's 43.0.7 note calls the missing number a UI-only issue; patch notes outrank page notes. | **Reversed:** off. The current page beats the older patch note. |
| AC-66, AC-67, AC-93 | Four findings in three audits cover one group of attacks, and their verifiers suggest one ticket; the CO findings also change the CO term. | Three clusters: damage bucket, CO behaviour, Agendus' combo term. | Fixing the bucket does not fix the CO behaviour. The ticket stage may still bundle them. For Agendus `co_omit` is {combo}, not {combo, stance} (CO verifier). | Settled by the weapon pages; Ack & Brunt's axe multiplies; Hate flagged. R-G: Caustacyst's ratio flagged. |
| AC-69, AC-110 | Zenistar's disc and CO: row 169 with ratio 10.4 (CO page) against "does not affect" (weapon page). | Row kept, marked disputed; combo multiplier and Killing Blow off. | No verifier could decide it; R-B keeps today's behaviour (IGT-43). | R-F: flagged. **R-G: decided** for row 169 by two keepers' tests. |
| AC-08, AC-50 | Dual Coda Torxica's spores: a vulnerability of +0.50 (ranged Table 3.A) against a weapon-side factor (FB). | Weapon-side factor in G, twice on DoT. | The page says it acts like a faction mod and applies twice to status effects; V does not double-dip. | Settled by the page. |
| AC-23 | Cluster parent links: "the parents do not change, overrides can become assertions" (GC) against "cluster contacts now point to the explosion, keep the overrides" (RG). | Keep the cluster overrides; only Battacor, Onos and Stug "Blob Explosion" are redundant. | The RG verifier re-parsed both revisions; the GC verifier did not recheck the parent links. | Stands: the newest module revision. |
| AC-22 (out of scope, see 4.3) | Freeze the compat profile to the November bundle or drop it (GC), or re-derive on v5.07 (DP, DE). D-044 "no difference in form" (GC) against remaining differences on Techrot and Orokin shields (DE); D-056 "live count" (GC) against live only in the per-hit simulation (CO). | Re-derive on v5.07; the narrower statements of DE and CO. | The November bundle can no longer be fetched; DE and CO read the exact functions. | Out of scope. |
| AC-78 | The finding proposes the page values for all 21 weapons; its verifier asks for an explicit decision. | Page values for eight weapons, patch-note value for 13. | Ruling R-C. | **Reversed:** all 21 weapons take their page value. **R-H:** as the level of the first tick, not as the start of the ramp; Kuva Nukor excepted (row AC-78). |
| AC-51 | The finding would switch Beguiling Lantern off on overguard; a patch line says it applies, a bug line says it does not. | Keeps applying, marked as a conflict with an override. | Ruling R-B, and patch notes outrank page notes. | **Reversed:** does not apply to overguard. The page's bug line beats the older patch line. |
| AC-52 | The finding evaluates unlisted buffs as cast-time snapshots and asks for a decision. | Unlisted buffs keep the build's single Strength, marked as a guess. | Ruling R-B. | Unchanged, flagged (wiki silent on unlisted buffs). |
| AC-47, AC-89 | Both findings propose a new general rule on one page statement (every extra hit sees its parent's procs; Phage scales from 6 beams). | New rule only for Sangodae; Phage and Phantasma keep the spec until tested. | Ruling R-B; the Phage verifier says to test before changing E-2.1. | AC-47 unchanged, flagged except Sangodae. AC-89 **reversed** for Phage and Phantasma; the Prime flagged. |
| AC-58, AC-161 | Confidence that Ignis Wraith left the 1× list: medium (DP) against low (RG). | Medium: Ignis Wraith off the list, Ignis on it and disputed. | The DP verifier checked the page revisions and applied 00 §1.4 rule 3. | Settled; the area damage of Ignis Wraith can headshot (`known_bug`). |
| AC-55, AC-68, AC-90 | Corecracker is in five audits. Its primary fire is hitscan on the ability page and a projectile in the module and on the CO page; the number of exalted entries is 34, 35 or 36. | Projectile; 36 entries in the module, 35 named in the table. | Data and CO page agree; the DP verifier counted the entries. | Settled: CO page row and module agree. |
| AC-28, AC-29 | Head weight of the new weak-point mods: the DP examples use 1.5 (5.7 and 7.5 on a 3× head); GC marks the weight UNVERIFIED. | Bucket ΣWP; the weight stays UNVERIFIED. | The pages give only the wording "weak point damage". | Head weight flagged, wiki silent. |

### 2.2 Findings with parts in more than one cluster

Each finding is a member of exactly one cluster. The parts below are covered by another cluster, so do not raise them again and
do not close a finding before these are done.

| Finding | Part | Covered by |
|---|---|---|
| AUD-CO-01 | damage bucket of the disk | AC-93 |
| AUD-CO-07 | damage bucket; Evolution II flat on the projectiles | AC-35, AC-93 |
| AUD-CO-09, AUD-GC-31, AUD-DP-08, AUD-RG-26 | CO behaviour of Corecracker's two fire modes | AC-68 |
| AUD-CO-19, AUD-WB-05 | Ruvox attack-speed penalty and form | AC-103, AC-104 |
| AUD-DE-01 | Tau in damage composition | AC-02 |
| AUD-DE-07 | scaling class; faction-bonus group | AC-12, AC-14 |
| AUD-DP-01, AUD-GC-05, AUD-GC-06 | status types and CO count of the combined types; their neutral faction modifier | AC-03, AC-04 |
| AUD-DP-04 | riven coefficients; +1 Puncture stack | AC-06, AC-20 |
| AUD-DP-06 | catalogue rows of the same items | AC-26, AC-27, AC-28, AC-31 |
| AUD-DP-09 | damage-type table and weakness map of the new factions; two-piece Kinbound value | AC-04, AC-13 |
| AUD-DP-11, AUD-GC-32 | Melee Doughty with negative types; Melee Doughty with Marrow | AC-57, AC-146 |
| AUD-DP-15, AUD-GC-18 | Blast sentence; rounding of health damage | AC-19, AC-121 |
| AUD-DP-16 | Phoenix Talons and status durations of the combined types | AC-03, AC-21 |
| AUD-FB-01 | the frame-side items of Update 45 | AC-27, AC-41, AC-44, AC-45, AC-54, AC-55, AC-136 |
| AUD-FB-04, AUD-GC-23 | melee copies of Blood Gambit; Takedown; Corecracker; Zid-An Asheir | AC-32, AC-45, AC-54, AC-55 |
| AUD-GC-02 | +1 Puncture stack of the four mods | AC-20 |
| AUD-GC-07 | Tau exemption of Sentient adaptation | AC-15 |
| AUD-GC-11 | two-piece Kinbound value | AC-13 |
| AUD-GC-17 | Lanka key; stale melee values quoted in 07 | AC-24, AC-152 |
| AUD-GC-20 | wrong mod class of Crack Shot and Overkill; Point Attraction and adaptation | AC-15, AC-120 |
| AUD-GC-21, AUD-WB-02 | baseline (WB only); Arcane Thermodynamic; form of Secondary Dauntless | AC-01, AC-27, AC-30 |
| AUD-GC-22 | Elemental Focus | AC-27 |
| AUD-GC-28 | Gladiator set edit; Impact misprint of the Puncture mods | AC-05, AC-169 |
| AUD-ML-04, AUD-WB-04 | CO on the same projectiles | AC-66 |
| AUD-ML-10 | Tenet Agendus takes no melee damage mods | AC-93 |
| AUD-ML-32 | CO on the disc against row 169 | AC-69 |
| AUD-ML-11 | signature-frame rows of table A; Galariak Prime and Venato Prime; Lesion's attack speed | AC-104, AC-146, AC-150 |
| AUD-ML-12 | multiplicative attack speed; flat damage of Obex, Destreza and Okina | AC-35, AC-104 |
| AUD-ML-20 | physical mods and rivens; combined types; Melee Scourge; Garuda Talons | AC-02, AC-05, AC-06, AC-26, AC-136 |
| AUD-RG-01 | rows of Table 3.A with their own cluster: Knell, Javlok, Tenet Plinx, Dual Coda Torxica, Glory's Judgments; Cestra's form ramp is also a perk row (implement it once) | AC-33, AC-49, AC-50, AC-75, AC-83, AC-87 |
| AUD-RG-03 | new keys for Lanka and Epitaph | AC-24 |
| AUD-RG-09 | what scales Glory's alternate fire; CO on Vondar's and Grimoire's alternate fires | AC-68, AC-92 |
| AUD-RG-26 | Vondar's gauge; Corecracker's Strength model; Arbucep and dynamic multishot | AC-55, AC-73, AC-145 |
| AUD-RG-30 | Ignis and Ignis Wraith | AC-58 |
| AUD-WB-01 | Felarx Devastating Attrition; perks left out of section 3.2 | AC-36, AC-170 |
| AUD-WB-14 | Exploitation trio and Point Attraction; Elemental Focus; Sensate mods | AC-02, AC-27, AC-28 |
| AUD-WB-22 | the five cross-stat perks; bucket of the melee form's +100 % | AC-33, AC-103 |
| R2-CO-05 | Akarius' level; Evensong's quick shot stays `adding` (listed as multiplying for six days in July 2025) | AC-61 |
| R2-CS-05, R2-CO-04 | test CS-T14 takes the place of IGT-61 | in the test list |
| R2-IN-01 | the field for borrowed stats, shared with Tenet Detron | AC-64 |
| R2-IN-03 | Ballistica and Rakta Ballistica; the Gammacor pair | AC-69 |
| R2-IN-04 | Destreza's flat on the rapiers; bonuses of the forms | AC-35, AC-103 |
| R2-IN-08 | the 26 melee perks among the 36 | AC-103 |
| R2-IN-10 | plain Vectis' values; Obex' duration; forced Impact; Gorgon's gauge | AC-85, AC-103, AC-162, AC-177 |

### 2.3 Behaviour recorded without a finding

Section 3 of the audits also holds verified exceptions that no finding covers, so they have no cluster and no severity. They are
listed here, and in the index as `NF-n`, so that they are not lost; the ticket stage decides what to do with them.

| Id | Behaviour | Source | Affects |
|---|---|---|---|
| NF-1 | Extra damage events without a data attack: the emptied batteries of Basmu and Shedu, Quatz and Aksondol on reload, the Cortege flame puddle, Mausolon against Lifted enemies, Grimoire orb bolts, the full-magazine charge of Angstrum | ranged Table 3.C | 04 §5.12; 06 §9.2, §13 (EC-06-44) |
| NF-2 | Children whose number of hits depends on geometry: bouncing or re-hitting shots (Trumna, Latron and Miter forms, Sporelacer, Tenet Arca Plasmor, Cedo, Vondar) and explosions that need travel or a surface (Corinth, Morgha, Mutalist Cernos, Kuva Grattler in space); on Corinth the direct hit and the explosion exclude each other, the spec adds them | ranged Table 3.D; toggles TG-RG-03 and TG-RG-05; test IGT-66 | 06 §9.2 |
| NF-3 | Bonuses of signature weapons that depend on the equipped warframe: Alternox, Knell, Phantasma, Velox, Acceltra, Akarius, Hystrix, Tenora, Pandero | ranged, paragraph after Table 3.A | 04 §5.12 (SPEC-04g, closed 2026-12-30) |
| NF-4 | Arcane exceptions: weapons that cannot equip or trigger Shotgun Chipflip and how their hits count, Shotgun Vendetta on arch-guns, Primary Overcharge on Hildryn and Lavos, Melee Careen on Shadow Clones, no Synth Charge on the Riot-848 recall | weapon-bonuses §3.1 | 04 §5.3, §5.4; 09 §8 (SPEC-04d, closed 2026-12-30) |
| NF-5 | Base status bonuses divided by the innate multishot: now AC-174, which covers all lines. Still here: absolute critical bonuses applied twice on Zymos spores | weapon-bonuses §3.1 | 02 §4.2, §4.6 (SPEC-02, closed 2026-12-30) |
| NF-6 | Trumna's radius can now be raised by Firestorm according to its page, while the Trumna Prime page still says it cannot; no effect at distance 0, but Primary Compression reads the radius | game-changes §3 | 06 §13 (EC-06-38) |
| NF-7 | Vitrica Prime has the 10 s combo duration of Vitrica; the "Glass Explosion" excludes physical and elemental mods on the Prime page, while the Vitrica page partly disagrees | game-changes §3; melee Table B | 07 §9.7, §11 (EC-07-13) (SPEC-07b, closed 2026-12-30) |
| NF-8 | Heavy slides: Tenet Grigori also releases its disk, Edun and Corufell perform the normal class heavy; Caustacyst's "Corrosive Pool" has no tick rule (page 8 s, module 4 s) | melee Table B | 07 §9.3, §9.7 (SPEC-07b, closed 2026-12-30) |
| NF-9 | Rain & Shine adds +150 % finisher damage with 3 or more enemies within 5 m; Dabormu's slide orbs apply Knockdown and Tau and are not in the data | game-changes §3; melee Tables A and B | 04 §7.2; 07 §9.3 |
| NF-10 | Styanax's speargun bonus applies to the class `Speargun`, so also to Scourge and Scourge Prime, which the spec's list omits | frame-buffs §3 | 04 §5.6 (SPEC-04e, closed 2026-12-30) |
| NF-11 | Round-two records that say how CO treats the stance on single melee weapons: `W:Magistar_Incarnon_Genesis` ("Condition Overload ignores damage bonuses of Crushing Verdict and Edge Of Justice as well as Stance multipliers") against the per-input stance table of the CO page (07 E-7.21). Under R-F the row for the stance input beats the entry for the weapon, so nothing changes; record the page as the losing side. The readings per hit (AC-192) agree with the table | round-two Incarnon catalogue §3.3.9 | 07 §7.6 |

### 2.4 Findings on the open questions of 00 to 03 (round three)

The third research round checked the open questions of documents 00 to 03 against the wiki
(`research/findings/round3-open-questions-00-03.md`). Its 16 findings have no cluster number, because other tickets numbered clusters at
the same time. The outcome of every question stands in the question tables of the four documents.

| Id | Finding | Spec section | Outcome | Ticket |
|---|---|---|---|---|
| R3-QA-01 | Detect Vulnerability must not enter DoTs | 03 §9.1 (E-3.4), §9.2; 00 E-13, D-095; 02 §4.5 | applied, flagged; alternative `Part_dot = Part`; IGT-200 (a) | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-02 | Electricity and Gas ticks take a Sonar spot a second time | 03 §9.3 (SP_p), §9.4, §12; 00 E-13, D-095 | applied; the headshot half was there (AC-119, SPEC-03); IGT-200 (b) | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-03 | The 20 % of Prototype Shock Coils scales with status chance (also R3-AU-08) | 02 §4.7.2 (E-2.20), TV-02-30 | applied; the row in 04 §5.3 is left to SPEC-98b | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-04 | Extra tick of Electricity and Gas at a fractional duration | 03 §5, §7.3; 00 CD-06, §3.5, D-036 | applied: 03 by SPEC-03 (ruling R-H (a)), 00 CD-06, E-13 and D-036 here; 00 §2.4 `dot_ticks` and T-44 `tick_count` are left to SPEC-98a; IGT-34 reworded | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-05 | An inactive conditional element keeps its place in the combine order | 01 §4.10.1, E-1.8, EC-01-53, TV-01-70 | applied | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-06 | No Puncture cap of 3 on VIP enemies | 03 §6.1 (E-3.2), EC-03-16, TV-03-28; 02 EC-02-76; 00 CD-07, §4.1 | applied, flagged for a VIP with overguard; IGT-208 (b); 05 §4.1, §4.4 and 08 §4.5 are left to SPEC-98c | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-07 | Two more enemies whose shields stop Toxin | 00 D-050, OQ-029; 05 §10.2 | applied in 00; the records of 05 are left to SPEC-13c | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-08 | The first hit of a beam lies above the start value | 06 §7.1; 00 D-078, OQ-013 | already covered by AC-78 (ruling R-H (b), SPEC-06a); IGT-77 reworded | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-09 | Bubonico's explosion adds 9 s to its statuses (also R3-FL-20, the part on the Bubonico) | 03 §5 (E-3.1), EC-03-56, TV-03-51; 02 §4.10 | applied | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-10 | Primary Debilitate reaches Bind, Rend and Slash | 02 §4.7.5 (E-2.17b), TV-02-20; 03 §9.8; 00 D-073 | applied; the wording in 04 §6.5 is left to SPEC-98b; the odds: HUMAN-1 no. 9 | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-11 | Proton Snap's status chance is flat | 02 §4.6 (E-2.11), EC-02-53, TV-02-07; 00 E-8; 04 §5.3; 07 §4.1, OQ-714 | applied in 02 and 00, with the factor M_sc,st of a stance hit, which does not multiply the flat bonus; the row in 04 is left to SPEC-98b, the values per stance hit in 07 to SPEC-11c (R3-QD-05) | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-12 | Meticulous Aim lowers DoTs twice (also R3-AU-13) | 03 §9.4 (BS_p), EC-03-86, TV-03-52; 00 E-13; 02 EC-02-43 | applied; the headshot case is UNVERIFIED | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-13 | The test proposed for OQ-004 cannot work | 00 OQ-004 | applied: IGT-210 replaces it | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-14 | The Void status of Point Attraction has a fixed duration | 03 §5, §8.8, EC-03-85 | applied for this mod only; the mod is AC-28 | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-15 | Marks that can go, and sentences that are no longer true | 00, 01, 02, 03 (review notes of each) | applied; E-6.5 and the magazine rounding of 06 §5.5 are left to SPEC-98c, and so is the level of BP-10 in 10 | SPEC-11a #120, closed 2026-12-30 |
| R3-QA-16 | The form `m·Str − 1` of exalted model 2 is stated | 01 §4.3, D-104, TV-01-24, OQ-109 | applied: the rule stands, the mark is gone (AC-55) | SPEC-11a #120, closed 2026-12-30 |

## 3. Index by spec document

Sections in document order; critical clusters are in bold. A row covers its subsections. The words in brackets are the
equations, tables, rows or ids that the cluster touches there. `NF-n` is an entry of section 2.3.

For one weapon, do not search this index but the round-two files: `round2-2026-12-co-per-attack.md` §2 has one row for every attack of
every gun with its CO result and evidence; `round2-2026-12-community-sheets.md` §4.3 and §10 hold the spreadsheet results for 428 of them, which
beat the first file where they differ (ruling R-G); `round2-2026-12-incarnon-catalogue.md` §2.2, §2.4 and §3 have every Incarnon weapon;
`round2-2026-12-case-studies.md` §3 to §5 work out Stahlta and Acceltra. Section 6 lists the exceptions of the first round.

### 00-overview.md

| Section | Clusters |
|---|---|
| §1.1 Target game version | **AC-01** |
| §1.2 In scope | AC-54 |
| §1.3 Out of scope | AC-25 |
| §1.4 Source precedence | rulings R-F and R-G (section 5); text to use: `docs/project/decisions.md` |
| §1.5 Data limits that bound the model | AC-33; AC-78 |
| §2.1 Units and numeric conventions | AC-19 (U-5) |
| §2.2 Index sets and enumerations | **AC-02** (DamageType); **AC-03** (StatusType); **AC-04** (Enemy faction) |
| §2.4 Symbol table | AC-11; AC-20 (punc_cc); AC-30 (incarnon_flat); AC-64 (co_ms_factor); AC-130; AC-171 (shots_per_mag) |
| §3.1a Buckets | AC-130 |
| §3.2 Weapon-side stats (E-1 to E-10) | **AC-02** (E-2); AC-56 (E-9); AC-118 (E-2); AC-186 (E-4) |
| §3.3 The base scalar Y and the Condition-Overload family (ST-4) | AC-64 (E-11); AC-94 |
| §3.4 Direct hit (E-12) | AC-185 (E-12); AC-197 (E-12) |
| §3.5 Status DoT tick (E-13) | AC-18 (E-13) |
| §3.7 Cross-cutting decisions | AC-17 (CD-08); AC-20 (CD-07) |
| §4.5 Outputs: inspiration parity and our additions | AC-184 |
| §4.6 The inspiration as test oracle | AC-22 |
| §5.1 Policy | AC-22 |
| §5.2 Register | AC-11 (D-043); AC-17 (D-049); AC-18 (D-025); AC-22 (D-001, D-026, D-054, D-056); AC-34 (D-009); AC-119 (D-033); AC-122 (D-044, D-045) |
| §6.1 Toggle definitions | **AC-10** (T-11); AC-42 (T-33); AC-53 (T-16); AC-59 (T-04); AC-73 (T-42); AC-91 (T-38); AC-131 (T-13, T-14, T-15, T-16, T-17); AC-132 (T-18); AC-133; AC-139 (T-06, T-43) |
| §8. Open questions that block exact accuracy | AC-11 (OQ-009, OQ-010); AC-17 (OQ-011); AC-69 (OQ-001); AC-78 (OQ-013); AC-119 (OQ-007, OQ-025); AC-124 (OQ-022); AC-197 (OQ-001) |

### 01-damage-composition.md

| Section | Clusters |
|---|---|
| §4.1 Order of operations | **AC-02** |
| §4.2 Per-attack base damage per pellet | **AC-09** |
| §4.3 Exalted base scaling by Strength | AC-55 (Table 4.3-A); AC-92 |
| §4.4 Base conversions | AC-34 |
| §4.6 Incarnon flat damage | AC-30 (E-1.3); AC-33; AC-35; AC-94; AC-175 |
| §4.8 Base-damage bucket A | **AC-07** (Table 4.8-A); AC-36; AC-112 (R2, R3, R4); AC-120; AC-130 |
| §4.9 Physical bonuses, stance physical, Phoenix Talons | **AC-05** (E-1.6); AC-21 (E-1.7) |
| §4.10.1 Combining contributions (take part in the pairing) | **AC-02**; AC-34; AC-118 |
| §4.10.3 Non-combining contributions (added to their type after combination) | **AC-02** (Table 4.10-B); AC-27 |
| §4.10.4 Weakness-element map (Reactive Storm, Sentient Incision) | **AC-04** (Table 4.10-A); AC-21 |
| §4.10.5 Elemental DoT hand-off | AC-27 (Table 4.10-B) |
| §4.11 Element combination algorithm | **AC-02** (E-1.8) |
| §4.12 Composition ratios | **AC-02** (E-1.9); AC-21 (E-1.9) |
| §4.15 Faction bucket F | AC-12 (Tables 4.15-A, 4.15-B, 4.15-C) |
| §6. Edge cases | **AC-06** (EC-01-08); **AC-07** (EC-01-45); AC-34 (EC-01-27); AC-56 (EC-01-08); AC-136 (EC-01-62) |
| §7. Inspiration differences | AC-22; AC-34 (D-009) |
| §8. Test vectors | **AC-05** (TV-01-03, TV-01-12, TV-01-13, TV-01-20, TV-01-21, TV-01-26, TV-01-30) |
| §9. Open questions | AC-12 (OQ-113); AC-30 (OQ-120); AC-55 (OQ-109); AC-56 (OQ-106) |

### 02-crit-status-multishot.md

| Section | Clusters |
|---|---|
| §4.1 Multishot (E-10) | AC-64; AC-89 (E-2.1); AC-117; AC-173; AC-179 (E-2.3) |
| §4.2 Crit chance (E-5) | AC-20 (E-2.4); AC-29; AC-40; AC-132; NF-5; AC-190 |
| §4.3 Crit multiplier (E-4) | **AC-05**; AC-29; AC-57 (E-2.5a); AC-87; AC-146 (E-2.5a); AC-186 (E-2.5) |
| §4.5 Body part (E-7) | AC-29; AC-58 (E-2.10); AC-120; AC-140; AC-161 |
| §4.6 Status chance (E-8) | AC-29; AC-87; NF-5; AC-174; AC-190 |
| §4.7.1 Rolled procs | **AC-02** (E-2.13); AC-56 (E-2.13) |
| §4.7.2 Forced procs | **AC-02**; **AC-03**; AC-177 |
| §4.7.3 Impact-triggered procs: Internal Bleeding, Hemorrhage, Magnetic Welt | **AC-03**; AC-189 |
| §4.9 Summary of what the EV evaluator uses | AC-36 |
| §6. Edge cases | AC-37; AC-58 (EC-02-40, EC-02-41); AC-64; AC-117 (EC-02-05); AC-174 (EC-02-21) |
| §7. Inspiration differences | AC-22 |
| §8.2 Open questions of this document | AC-57 (OQ-209); AC-64 (OQ-212); AC-119 (OQ-205, OQ-206, OQ-209); AC-168 (OQ-220) |
| §9. Test vectors | **AC-05** (TV-02-14) |

### 03-status-effects.md

| Section | Clusters |
|---|---|
| §4.1 Summary table (normative; the engine transcribes this) | **AC-03**; AC-20 |
| §4.2 Proc names in game data | **AC-03** |
| §5. Status duration | **AC-05** |
| §6.1 Cap resolution | AC-20 (E-3.2) |
| §7.1 Processing order at one time τ | AC-47 |
| §8.3 Puncture | AC-20 |
| §8.4 Tau | **AC-03**; AC-123 |
| §8.5 Radiation and Impact | AC-28 |
| §8.6 Cold and Frozen | AC-123 |
| §8.8 Void | AC-123 |
| §9.1 Proc snapshot | AC-18 (E-3.4) |
| §9.2 Inheritance list | AC-130 |
| §9.3 Elemental scaling E^dot_s | AC-27; AC-119 |
| §9.4 Status damage, status-damage vulnerability and M_dot | AC-50 (M_dot) |
| §9.5 Tick groups and the "+1" accumulator | AC-18 (E-3.5); AC-19 |
| §9.6 Per-proc totals | AC-18 |
| §10.4 Heat armor strip | AC-127; AC-128 |
| §11. Blast | AC-121; AC-128 |
| §12. Gas and Electricity | AC-119 |
| §13. Magnetic break proc | AC-22 |
| §14. Distinct-status count n | **AC-03** (E-3.12) |
| §15. Worked example | AC-18 |
| §16. Edge cases | AC-28 (EC-03-50); AC-121 (EC-03-21) |
| §17. Inspiration differences | AC-18 (D-025); AC-22; AC-121 (D-306); AC-127 |
| §18. Open questions | AC-18 (OQ-301, OQ-328); AC-121 (OQ-306); AC-123 (OQ-305, OQ-311) |
| §19. Test vectors | AC-18 (TV-03-03, TV-03-36); AC-121 (TV-03-12, TV-03-23) |

### 04-conditional-bonuses-and-buffs.md

| Section | Clusters |
|---|---|
| §2.1 Sources | AC-34; AC-116 |
| §2.2 The sum C | **AC-03** |
| §2.4 The three behaviours (refines overview E-11) | AC-64 (E-4.3); AC-67 (E-4.3); AC-69; AC-181; AC-197 |
| §2.5 Per-attack data and the default rule | AC-23 (D5a); AC-59 (co_tested); AC-60; AC-61 (D6); AC-113; AC-114; AC-172 (D6); AC-69 (D5b) |
| §2.6 CO base reference | AC-23; AC-65 |
| §2.7 Bows and charge weapons | AC-172 |
| §2.9 Hitscan AoE (hitscan explosions) | AC-65 |
| §2.10 Attacks where CO does nothing | AC-59; AC-68 |
| §2.11 Archguns | AC-63 |
| §2.12 Melee: stances, heavy attacks, melee projectiles | AC-192 (E-4.6); AC-196 (E-4.6) |
| §2.14 Per-attack catalogue (ingestable) | **AC-09**; AC-23 (row 202); AC-61; AC-62 (row 82); AC-63 (rows 170 to 183); AC-64 (row 114); AC-65 (rows 11, 14, 148); AC-66; AC-67 (rows 165, 166); AC-68; AC-69 (rows 1, 68, 69, 99, 102 to 104, 156, 169, 180, 181); AC-75 (row 129); AC-84 (row 82); AC-97; AC-110 (row 169); AC-115; AC-172 (new rows beside 56 and 57); AC-173 (row 49); AC-181 (row 99); AC-151 (new row); AC-191 (new rows); AC-195 (rows 81, 181); AC-196 (rows 162, 188, 189, new rows); AC-198 (Embolist) |
| §3.1 G_F: final multipliers omitted by the adding CO term | **AC-07**; AC-130 |
| §3.2 G: every other weapon-side multiplier | AC-36; AC-50; AC-75; AC-83; AC-176; AC-195 |
| §3.4 Melee projectiles: two weapon-damage buckets | AC-66 (M3, M4); AC-93 (M3, M4) |
| §4.1 Classes and triggers | AC-164 |
| §4.2 Effect state machine | AC-168 |
| §4.3 Evaluation per T-02 mode | AC-40 |
| §4.4 Strength at the caster | AC-42 (E-4.10); AC-52 (E-4.10); AC-131 |
| §5.1 Unconditional weapon-mod stat lines | **AC-02**; AC-28; AC-31; AC-112 |
| §5.3 Other conditional and special weapon mods | AC-25; AC-28; AC-32; AC-33; AC-38; AC-39; AC-40; AC-165; AC-168; NF-4; AC-176 |
| §5.4 Weapon arcanes | **AC-07**; AC-21 (Melee Influence); AC-26; AC-37; AC-57; AC-146; AC-164; AC-166; AC-167; AC-168; NF-4 |
| §5.5 Warframe arcanes | AC-26; AC-27 |
| §5.6 Warframe ability buffs and Helminth values | AC-43; AC-44; AC-52; AC-53; AC-132; AC-136; AC-140; NF-10 |
| §5.7 Target vulnerabilities, debuff abilities and armor strips | **AC-08**; AC-48; AC-49; AC-50; AC-51; AC-129; AC-135; AC-140; AC-141 |
| §5.8 Auras and Coaction Drift | AC-27; AC-32; AC-92 |
| §5.10 Focus | AC-44; AC-48; AC-140 |
| §5.11 Companion, squad and environment buffs | AC-26; AC-32; AC-44; AC-140 |
| §5.12 Weapon passives and Incarnon perks owned here | **AC-08**; AC-33; AC-36; AC-84; AC-102; AC-103; AC-146; AC-150; AC-170; NF-1; NF-3; AC-189; AC-194 |
| §5.13 Values other documents delegate to this catalogue | AC-13; AC-33; AC-35 |
| §6. Extra hits (E-14) and Melee Duplicate | AC-54; AC-143 |
| §6.1 Sources | AC-46; AC-53; AC-133; AC-138 |
| §6.2 Damage | AC-47 |
| §6.4 Melee Duplicate | AC-143 |
| §7.1 Stealth damage bonus on melee hits (T-08) | AC-134 (E-4.16) |
| §7.2 Finishers (optional mode) | NF-9; AC-193 (E-4.17) |
| §8.3 Coefficients b | **AC-06** |
| §9. Set bonus effects | AC-12; AC-13; AC-41; AC-42; AC-144; AC-168; AC-169 (E-4.19) |
| §12. Edge cases | **AC-03** (EC-04-28); **AC-07** (EC-04-32); AC-21 (EC-04-89); AC-48; AC-114 (EC-04-29); AC-169 (EC-04-71, EC-04-76) |
| §13. Inspiration differences | AC-22; AC-40 (D-423); AC-68 |
| §14. Open questions | **AC-03** (OQ-408); AC-13 (OQ-415); AC-25 (OQ-443); AC-38 (OQ-443); AC-40 (OQ-443); AC-41 (OQ-439); AC-48 (OQ-415); AC-49 (OQ-417); AC-50 (OQ-417); AC-114 (OQ-409); AC-134 (OQ-407); AC-140 (OQ-415, OQ-417); AC-141 (OQ-417); AC-192 (OQ-401); AC-196 (OQ-444) |
| §15. Test vectors | **AC-07**; AC-64 (TV-04-35); AC-67 (TV-04-34); AC-97 (TV-04-30) |

### 05-enemies.md

| Section | Clusters |
|---|---|
| §3. Outputs and symbols added | AC-11 |
| §4.1 Enemy record | AC-15 (adaptation); AC-16 (eximus_health); AC-28; AC-125; AC-128 |
| §4.2 Faction strings and normalisation | **AC-04**; AC-126; AC-128 |
| §4.3 Body parts and head-crit capability (supplied to `02`) | AC-128 |
| §4.4 Status immunities and per-enemy status caps (supplied to `02` and `03`) | AC-125 |
| §4.5 Special damage-reduction data (hand-authored) | AC-15; AC-124; AC-125 |
| §5.1 Table (post-U36) | **AC-04**; AC-21 |
| §5.2 Resolution | AC-128 |
| §6.1 Curve coefficients | AC-14; AC-122; AC-128 |
| §6.2 Scaling class | AC-14 (scaling_class); AC-126 |
| §6.3 Exact binary32 algorithm | AC-122 (E-5.2) |
| §6.4 Rounding and precision of pools | AC-19 |
| §6.5 Domain | AC-11 |
| §7.1 Order | AC-11 (E-5.4); AC-16 (E-5.4) |
| §7.3 Eximus | AC-11 (E-5.5) |
| §8. Overguard pool | AC-11 |
| §9.4 Flat base-armor strips | AC-21 |
| §12. Health layer and the Viral stage | AC-185 (E-5.18) |
| §13. Vulnerability stage | AC-51 |
| §15.1 Attenuation (max damage per instance) | AC-124 |
| §15.2 Max damage per second | AC-124 |
| §15.4 Adaptation (Sentients, Shadow Stalker) | AC-15 (E-5.23); AC-28 |
| §17. Layer routing, overflow and shield gate (ST-9) | AC-17 (E-5.25) |
| §20. Worked example | AC-11 |
| §21. Edge cases | **AC-04** (EC-05-11); AC-11 (EC-05-01, EC-05-18); AC-122 (EC-05-13) |
| §22. Inspiration differences | AC-11 (D-043); AC-17 (D-049); AC-22; AC-122 (D-044, D-045) |
| §23. Open questions | AC-11 (OQ-501); AC-122 (OQ-503); AC-124 (OQ-510) |
| §24. Test vectors | AC-11 (TV-05-05, TV-05-07, TV-05-19, TV-05-30); AC-15; AC-17 (TV-05-24); AC-122 (TV-05-07) |

### 06-ranged-firing-model.md

| Section | Clusters |
|---|---|
| §3. Outputs and symbols added | AC-24 |
| §4.1 Field map | **AC-09**; AC-23; AC-24; AC-160; AC-162; AC-195 |
| §4.2 Trigger normalisation | AC-23; AC-71; AC-80 |
| §4.3 Hand-authored tables the data pipeline must supply | AC-23; AC-24; AC-73; AC-78; AC-159; AC-191 |
| §5.1 Fire rate | AC-77 |
| §5.3 Charge time | AC-159 (E-6.4) |
| §5.4 Burst delay | AC-159 (E-6.5) |
| §5.6 Ammo cost, ammo efficiency, infinite ammo | **AC-07** (E-6.7); AC-160 |
| §5.7 Reload time | AC-81 (E-6.9); AC-198 |
| §5.8 Reload lead (delay between the last shot and the reload) | AC-24 |
| §5.9 Timing stats under conditional buffs | AC-91 |
| §6.4 Rules per trigger class | AC-24 (E-6.12); AC-75; AC-82; AC-83 |
| §6.6 Incarnon form | AC-76; AC-79; AC-88; AC-162 (E-6.29) |
| §6.7 Gauge-gated attacks | **AC-08**; AC-73 (E-6.14a); AC-195 |
| §6.8 Volley groups | AC-90; AC-145 (E-6.14b) |
| §7.1 Beam damage ramp (HELD attacks) | AC-71; AC-78 (E-6.15); AC-79; AC-179 |
| §7.2 Sniper combo | **AC-08** |
| §7.3 Auto-spool fire rate | AC-76; AC-80 |
| §8.1 Falloff curve | AC-163 (E-6.20); AC-180; AC-183 (E-6.20) |
| §8.2 The single-target AoE distance | AC-182; AC-183 |
| §9.1 Resolving links | AC-23; AC-72 (E-6.23); AC-88 |
| §9.2 Children per parent shot | AC-23; AC-70 (E-6.24); AC-74; AC-84; AC-85; AC-86; AC-158 (E-6.24); AC-161; NF-1; NF-2; **AC-07** (radius a direct hit reads); AC-182 (E-6.24); AC-187 (E-6.24); AC-191 |
| §9.3 Child timing | AC-85; AC-86; AC-198 |
| §9.4 Lingering effects | AC-82 (E-6.25); AC-178 |
| §9.5 Reload-triggered attacks | AC-86 |
| §10.1 Effective fire rate (burst rate) | AC-24 |
| §10.2 Shots per magazine and cycle time | AC-171 (E-6.27, E-6.28) |
| §10.3 Duty | AC-171 (E-6.29) |
| §11.1 Kitguns | **AC-09** (E-6.30); AC-198 |
| §11.3 Exalted ranged weapons | AC-73; AC-74; AC-90; AC-92 |
| §13. Edge cases | **AC-07** (EC-06-39); AC-24 (EC-06-06); AC-77 (EC-06-02); AC-78 (EC-06-16); AC-81 (EC-06-32); AC-83 (EC-06-65); AC-84 (EC-06-79); AC-86 (EC-06-77); AC-88 (EC-06-73); NF-1 (EC-06-44); NF-6 (EC-06-38); AC-188 (EC-06-89) |
| §14. Inspiration differences | **AC-09** (D-604); AC-22 |
| §15. Open questions | **AC-09** (OQ-617); AC-24 (OQ-614); AC-77 (OQ-613); AC-78; AC-79 (OQ-616); AC-80 (OQ-603); AC-160 (OQ-605); AC-188 (OQ-628) |
| §16. Test vectors | AC-24 (TV-06-22); AC-75 (TV-06-21) |

### 07-melee.md

| Section | Clusters |
|---|---|
| §1. Scope and stages | AC-45 |
| §4.2 Resolving the combo tables of a weapon | AC-108 (E-7.0b) |
| §4.3 Melee weapon fields used | AC-45 (FollowThrough); AC-152 |
| §5.2 Attack speed and light-loop timing | AC-104 (E-7.2) |
| §6.3 Gain | AC-90; AC-147 (E-7.13); AC-148 (E-7.13); AC-149 |
| §6.9 Expected path and the Monte Carlo count | AC-102 |
| §6.10 Ability combo counter (Blade Storm, Landslide, Shattered Lash, Whipclaw) | **AC-10** (E-7.44) |
| §7.1 Instance kinds | AC-99; AC-100 |
| §7.2 Base vector of a melee instance | AC-94 (E-7.20) |
| §7.5 Instance flags that gate other documents | AC-101 |
| §7.6 Stance CO ratios r_in | NF-11; AC-192 (E-7.21, table 9-D); AC-196 (E-7.21) |
| §8.1 Plans | **AC-10** (cycle_loop); AC-100; AC-105 (cycle_loop) |
| §9.1 Heavy attacks: the synthesized attack and its hit table | AC-98 (table 9-A); AC-152; AC-155 |
| §9.2 Slams and heavy slams | AC-106 |
| §9.3 Slide, aerial and wall attacks | AC-152; NF-8; NF-9 |
| §9.4 Glaives and thrown weapons | AC-107; AC-151; AC-153; AC-196 |
| §9.5 Gunblades | AC-95 (E-7.45); AC-154; AC-157; AC-196 |
| §9.7 Weapon-unique melee attacks (table 9-C) | AC-35; AC-66 (Tatsu, Caustacyst); AC-67; AC-93; AC-96 (table 9-C); AC-97 (table 9-C); AC-100 (table 9-C); AC-101; AC-109; AC-110; AC-111; AC-147; AC-151; NF-7; NF-8; AC-178 (table 9-C); AC-194 (table 9-C); AC-196 |
| §9.8 Exalted melee weapons | **AC-10**; AC-156; AC-196 |
| §9.10 Incarnon melee form | AC-35; AC-103; AC-178; AC-194 |
| §9.11 Finishers (optional mode) | AC-142 (table 9-E); AC-193 (table 9-E) |
| §11. Edge cases | **AC-10**; AC-45 (EC-07-76); AC-90 (EC-07-08); AC-98 (EC-07-32); AC-99 (EC-07-36); AC-100 (EC-07-69); AC-101 (EC-07-33); AC-107 (EC-07-22); AC-150 (EC-07-17); NF-7 (EC-07-13) |
| §12. Inspiration differences | AC-22; AC-45 (D-707) |
| §13. Open questions | AC-94 (OQ-725); AC-99 (OQ-710); AC-101 (OQ-717); AC-103 (OQ-720); AC-149 (OQ-704); AC-154 (OQ-717, OQ-723, OQ-730, OQ-731, OQ-733); AC-156 (OQ-736); AC-168 (OQ-720); AC-192 (OQ-716); AC-196 (OQ-741) |
| §14. Test vectors | AC-94 (TV-07-04); AC-98 (TV-07-10) |

### 08-evaluation-and-outputs.md

| Section | Clusters |
|---|---|
| §5.7 DoT: per-proc expected landed damage | AC-18 |
| §6.4 Passes | AC-19 |
| §8.5 Damage per shot and per magazine | AC-171 (dmg_per_mag); AC-184 |
| §8.8 Parity outputs (the inspiration's result rows) | AC-22 |
| §8.12 Display rounding | AC-19 |
| §11.1 Compat flags owned by this document | AC-22 |
| §11.4 Touched rows and oracle-safe scenarios | AC-40 (falls away: SPEC-08 deletes §11, ruling R-E) |
| §15. Inspiration differences | AC-22 |

### 09-build-rules.md

| Section | Clusters |
|---|---|
| §2.1 Items and slots | AC-144 |
| §3.1 Compatibility tree | AC-25; AC-120 |
| §3.2 Compatibility and incompatibility tags | AC-105 |
| §3.3 Special equip requirements | AC-25; AC-31 |
| §5.3 Per-rank effect values | **AC-07**; AC-13; AC-39; AC-166 |
| §6.1 Polarities and Forma types | AC-31 (UMB) |
| §8. Arcane slots | AC-32; AC-136; NF-4 |
| §10. Helminth damage-buff restriction | AC-43; AC-137 (E-9.32) |
| §11. Set-bonus counting | AC-41 (set_noncounting) |
| §12.2 Traits, layout and signs | **AC-06** |
| §13. Incarnon evolutions | AC-33; AC-103; AC-88 (Stug) |
| §16. Edge cases | **AC-05** (EC-09-24); AC-31 (EC-09-04); AC-41 (EC-09-70); AC-137 (EC-09-37) |
| §17. Inspiration differences | AC-22 |
| §18. Open questions | AC-32 (OQ-925) |
| §19. Test vectors | AC-41 |

### docs/data/pipeline.md

| Section | Clusters |
|---|---|
| §3.3 Cache layout and lock file | **AC-01** (v1.1276.51); AC-23; AC-128 |
| §5.2 Spec-table ingestion | **AC-04** (faction_modifiers); AC-60; AC-63; AC-115; AC-114 |
| §5.3 Derive | **AC-09**; AC-23 |
| §6.1 Curated directory layout | AC-114 (hand records from the community sheets) |
| §6.2 The three tiers | AC-112 |
| §7. Validation and auto-patching | **AC-03** (18 modifiers); **AC-04**; **AC-08**; AC-16; AC-23; AC-112; AC-120; AC-126; AC-144; AC-153; AC-177; AC-180; AC-191; AC-195 |

### docs/architecture/overview.md

No finding names a section of this document.

### docs/architecture/domain-model.md

| Section | Clusters |
|---|---|
| §3. Enumerations | **AC-02**; **AC-03** (StatusType) |
| §4. Weapons, attacks, stances, modular parts | **AC-07** (compression); AC-91 (while_aiming) |
| §5. Enemies and factions | **AC-04** (Faction); AC-12 (bane_of) |
| §6. Items, sets, Incarnon lines, rivens | AC-42 |
| §7. Rules tables | AC-15 (adaptation) |
| §8. Bundle | **AC-01** (game_baseline) |
| §9.1 Document form (API, share codes, local storage) | AC-43; AC-52 (BuffPick); AC-131 (BuffPick) |
| §9.3 Toggles | **AC-10** (T-11); AC-59 (co_multiplicative); AC-132 |
| §9.5 Compatibility flags | AC-22 |
| §10. The stat registry | AC-30 (incarnon_flat) |
| §13. Element ordering | **AC-02** |

### docs/architecture/engine.md

| Section | Clusters |
|---|---|
| §6. Enemy side | AC-17 (CD-08) |
| §10. Compatibility profile | AC-22 |
| §12. Numerics and determinism | AC-19 |

### docs/architecture/optimizer.md

No finding names a section of this document.

### docs/architecture/server-api.md

| Section | Clusters |
|---|---|
| §4. Shared document shapes | AC-59 (co_multiplicative) |

### docs/architecture/frontend.md

| Section | Clusters |
|---|---|
| §6. Feature-parity mapping | AC-59 (T-04) |

### docs/architecture/testing.md

| Section | Clusters |
|---|---|
| §5. Oracle golden tests | AC-22 |

### docs/architecture/work-breakdown.md

| Section | Clusters |
|---|---|
| §T20-T29 Curation batches | AC-33 |
| §T36 Oracle harness and golden recordings | AC-22 |

## 4. Not to be acted on

### 4.1 Unverifiable findings

Under ruling R-D these are not spec fixes. The column "Under R-F" says what the owner's rule makes of them.

| Finding or claim | Why it cannot be acted on | Under R-F | Test |
|---|---|---|---|
| AUD-DE-04 Electricity and Gas may gain a tick at fractional status duration (03 §5, §7.3; OQ-307; CD-06) | **Can be acted on since 2026-12-29 (R-H).** Until then the same wiki page supported 8 and 9 ticks at 8.7 s and `Lasting_Sting` supported floor. | **R-H (a):** Electricity **and Gas** get the extra tick: `ceil(6·(1 + SD) − ε)`, flagged; `floor` is the alternative (T-44, `tick_count`). A sentence on `W:Damage_over_Time` of 2026-12-28 names both statuses; the note on `W:Lasting_Sting`, which had decided Gas for `floor`, is about five years older. The Magnetic break proc follows Electricity. Slash, Toxin and Heat keep `floor`. Finding R3-QA-04; SPEC-03 writes the rule. | IGT-34 (Electricity and Gas) |
| Vinquibus "Gunshot" in the Harrowing Spire Block combo is scaled by the stance to 780 (melee audit, Table B) | Inferred only from the data match 260 = 260; no page says it. It stays unmapped (OQ-727). | The wiki is silent: unmapped, flagged. | none proposed |

### 4.2 Refuted claims

Single claims that the verifiers refuted (section 8 of each audit). None refutes a whole finding. Do not raise them again.

| Audit | Refuted claim | Reason | Cluster it belonged to |
|---|---|---|---|
| co-family | Tenet Detron's extra pellets use Detron's own status chance of 12.86 %. | The page says the status chance gets slightly worse than Tenet's 10 %; an edit comment gives 9 % (0.90 / 10). | AC-64 |
| co-family | Tenet Agendus needs `co_omit = {combo, stance}`. | The heavy factor 5 is inside the data value and already removed by the ratio 0.2; only the combo multiplier is omitted. | AC-67 |
| co-family | Ceramic Dagger's CO factor needs an exclusion of the Evolution flat. | The +100 and +120 flats never reach the spectral daggers; the +80 does reach them. | AC-35, AC-66 |
| co-family | Grimoire's primary projectile is uncertain for CO. | The page says it "works at the expected value". | AC-68 |
| co-family | Vitrica Prime's explosion has no data attack. | It is "Glass Explosion" and already gets no CO by rule D2. | AC-68 |
| co-family | Primary Compression never works on thrown spearguns. | Javlok and Scourge throws are listed as 100 % multiplicative. | AC-07 |
| co-family | The wiki contradicts itself on Ballistica and Rakta Ballistica Incarnon. | The Testing page has no Incarnon remark for Ballistica Prime either, whose form is catalogued as multiplying, so its silence proves nothing. | AC-69 |
| co-family | The old CO catalogue had 199 rows. | It had 201, as 04 §2.14 says. | AC-115 |
| weapon-bonuses | Primary Compression's "effectiveness" multiplies the bonus and depends on multishot (Simulor) and Volatile Variant. | The percentage compares radii; the bonus is 80 % per metre of the radius the arcane reads. | AC-07 |
| weapon-bonuses | Only Double Tap and Spring-Loaded Broadhead are PvE-usable among the `/PvPMods/` mods. | There are 23, Shrapnel Rounds among them. | AC-25 |
| weapon-bonuses | The importer loses the second line of the reworked mods. | `docs/data/pipeline.md` maps lines by text; only 01 R2 to R4 need rewording. | AC-112 |
| weapon-bonuses | Destreza's Evolution II flat damage should default to off. | DE's 43.0.7 note calls the missing number a UI-only issue. **No longer refuted:** under R-F the current page beats the older note, so off is the default. | AC-35 |
| weapon-bonuses | The `Type` field of the arcane module gives the weapon scope of every arcane. | It is wrong for Shotgun Chipflip ("Primary"). | AC-26 |
| weapon-bonuses | Uncatalogued conditional lines are left out silently. | 04 §5.3 requires them in the data-build report. | AC-32 |
| frame-buffs | Final Act is a Strength source. | It is a Conclave-only mod. | AC-42 |
| frame-buffs | Every Strength-scaled buff keeps the Strength it was cast with. | The Snapshotting page says weapon buffs like Wrathful Advance and Shock Trooper are updated dynamically. | AC-52 |
| frame-buffs | Among the extra-hit ammo buffs the latest applied wins, Reconifex Active Reload included. | The pages say this only for Resupply and Demonium. | AC-46 |
| frame-buffs | Styanax's passive on Scourge is UNVERIFIED. | The page's rule is the speargun class; its weapon names are examples. | — |
| ranged | Only the inspiration gives Tombfinger primary's explosion damage, so an arsenal reading per grip is needed. | The wiki page lists quick and charged explosion damage and charge time for all five grips. | AC-09 |
| ranged | Most rows of the parent override table are now redundant. | 3 of 12 are; 5 differ from the data and 4 still have no data link. | AC-23 |
| ranged | Both Bubonico pages repeat the plain 1.5 s delay without the exception. | Both repeat it with the 0.1 s exception. | AC-81 |
| ranged | Regulators receive on-aim bonuses in the spec. | 09 already forbids those mods with the `NO_AIM` tag. | AC-91 |
| ranged | Pattern P-12 finds all rows of Table 3.A except Dread. | The original pattern missed 19 of the 44 pages tested; it was replaced. | AC-08 |
| melee | Wolf Sledge's throw charge scales with attack speed when a stance is equipped. | A DE patch note and the clarified Attack Speed page say only wind-up speed scales it; 07 §9.4 and EC-07-22 are right, do not change them. | AC-107 |
| direct-pipeline | The wiki lets any non-zero physical curse combine with Tau, unlike the inspiration. | The Bind page sets the same limit as the inspiration: a total above −100 %. | AC-02 |
| direct-pipeline | The spec loses the +60 % line of Collision Force, Crash Course, Full Contact and Pummel. | 04 §5.1 puts it in A; only the rule list in 01 §4.8 is incomplete. | AC-112 |
| direct-pipeline | Focus Fire, Overkill, Crack Shot, Caustic Fortuity and Caustic Ruinate are in no bucket. | The generic text rows of 04 §5.1 cover them. | AC-29 |
| dot-enemy | Electricity and Gas should tick ceil(duration) times. | The wiki text allows both counts and `Lasting_Sting` names Gas in the note that supports floor. This is the unverifiable finding of table 4.1. | — |
| game-changes | Flawed variants moved from +60 % to +100 %. | Only Flawed Heavy Trauma and Flawed Jagged Edge did. | AC-05 |
| game-changes | Set detection from data fails for the Kinbound mods. | WFCD `modSet` has the link. | AC-12 |
| game-changes | Arcane Rapport must be excluded. | It raises companion weapon damage, which is in scope for robotic weapons. | AC-26 |
| game-changes | The new blend order of level scaling affects the last bits only. | Overguard moves by up to 0.06 %. | AC-122 |
| game-changes | The spec lists Komorex as not working with Primary Compression. | The spec has no such entry; it imports the table. | AC-07 |
| round two, CO | "219 of 225 tested projectile attacks" get CO; "18 of 18" projectile explosions do not. | 207 of 213 and 17 of 17: twelve uncharged shots were not tested, and Scyotid's alternate fire is no explosion. | AC-114 |
| round two, CO | Alternox alt-fire, Javlok throw, Nataruk quick shot, Nunchasa charged shot, the Phantasma bombs and Onos' held beam are additive. | The only wiki entry that covers them says "Multiplicative". **No longer refuted:** the spreadsheets show that all of them add (R-G). | AC-69 |
| round two, CO | Acceltra is the only change of substance on the CO page since 2023. | Artemis Bow, Telos Boltor, Torid, Regulators and Noctua changed too. | AC-69 |
| round two, Incarnon | Fourteen forms are computed as adding without any evidence. | The evidence is weak, not absent. | AC-114 |
| round two, Incarnon | No hitscan form can multiply; no page says anything about the other blasts. | Onos' charged shot was open (it adds, R-G); the CO page states the general rule for explosions. | AC-69, AC-114 |
| round two, case studies | Synth Charge applies to the Stahlta. | It is a pistol mod. | — |
| round two, case studies | The Stahlta's Compression row is not a measurement. | The sheet behind the row ticks it as retested, beside the note "Last checked: u45.0", and the edit comment says "short retest post u45 release": it was tested; only the number is not published. | AC-07 |
| round two, case studies | No page shows armor and type modifier together. | `W:Damage_Reduction` does. | AC-185 |

Refuted in the community-sheets file (its last section lists eight); the two that could come back:

| File | Refuted claim | Reason | Cluster |
|---|---|---|---|
| community sheets | The Ballistica, Gorgon, Prisma Gorgon and Vectis forms have first-hand verdicts. | The file itself says they came from another person or are not owned. The same holds for Destreza's rapiers and Ceramic Dagger's daggers (gold rows). | AC-69, AC-93, AC-114 |
| community sheets | Scyotid: sheet and wiki disagree on the 320-damage grab. | Both say no CO; the sheet's other row is the listed 40-damage hit. | AC-69 |

### 4.3 Out of scope by owner decision

The owner decided on 2026-12-28 that the inspiration site is no longer a reference (ruling R-E). These clusters have no ticket.

| Cluster | Reason |
|---|---|
| AC-22 The inspiration was rewritten; many register rows and the compat profile describe code that no longer exists | It concerns only how well we describe and reproduce the site. No part of it corrects a rule of the game: the game rule for Magnetic breaks (`03` E-3.10) stands and `W:Damage/Magnetic_Damage` states it. The spec tickets delete the `Compat` switches instead of re-checking them. |

Clusters whose correction names the inspiration beside a game source (AC-02, AC-11) stay as they are: the game source carries
them. Where the inspiration is the only source (the cap of 5 in AC-20 on capped enemies) the value stays UNVERIFIED and is tested
in the game (IGT-31, IGT-32). In AC-131 the value mode `manual` stays as the user's own input, not for link import.

## 5. Manager rulings

- R-A. The spec baseline moves to Hotfix 45.0.5.1 (WFCD warframe-items v1.1276.74). Applying that to the spec is ticketed work, not yours.
- R-B. (**Narrowed by R-F** to cases where the wiki is silent, or still contradicts itself after R-F (a) to (c). The Scourge example is decided by R-F.) Where sources are evenly split or silent on a behaviour (examples: Scourge primary fire adding or multiplying CO; whether a buff the Snapshotting page does not list reads Ability Strength at cast or live), the automatic default keeps what the spec does today, is marked as a conflict or guess, and the user can override it.
- R-C. (**Replaced by R-F.**) Beam ramp start values (AUD-RG-14): the source ranking of 00 section 1.4 stands. The weapons released after the patch note take their page values; the others keep the patch-note value, marked UNVERIFIED, until tested in game.
- R-D. A finding whose verdict is "unverifiable" (for example AUD-DE-04, until R-H reopened it) is not a spec fix; it goes to the in-game test list.
- R-E. (Owner's decision of 2026-12-28.) The game is the only standard: the wiki, patch notes, the data modules and in-game tests. The inspiration is background reading. Agreeing with it proves nothing and disagreeing with it is no defect. `Compat` switches, the compatibility profile, the comparison with recorded results and the import of its links go. A rule whose only source is the inspiration is kept, marked UNVERIFIED and put on the in-game test list.

- R-F. (Owner's rule of 2026-12-28.) "The Wiki has final say on everything. It is almost always very up to date. Also including the most indepth correct information. The Wiki is the 'golden truth'". How conflicts inside the wiki are read (told to the owner, who did not object):
  - (a) a row for the specific attack beats an entry for the whole weapon;
  - (b) an entry for the weapon beats general prose such as "most" or "tend to";
  - (c) between two wiki statements on the same point the more recently maintained one wins, so a current mechanic or weapon page
    beats an old patch note;
  - (d) only if that still leaves a conflict, or the wiki is silent, is the value uncertain: it keeps a default, is flagged in the
    UI, and may go on the in-game test list.

  **R-G below adds to R-F:** tested data with a date now comes before an untested wiki entry.

  R-F replaces R-C and narrows R-B. In-game tests are only for what the wiki leaves open, and nothing waits for them. The kind of
  evidence stays recorded (published numbers, a tick or a whole-weapon entry, a statement in prose, an assumption): a weak entry
  decides the default all the same, and it is neither presented as strong nor overridden because it looks weak.

  Three points of reading that (a) to (d) do not cover:
  - *Page against data field.* When a page and the wiki's own data module give different numbers for one attack and nothing dates
    them, the page value is the default (00 §1.4) and the row is flagged (AC-160 Kuva Nukor, AC-180). A field that is only missing
    is not a contradiction: the page decides (AC-177). **This point is still with the owner.**
  - *Weapon entry "Multiplicative", page naming another attack.* Decided by R-G: the eight open attacks of AC-69 add.
  - *A result of our own test that contradicts the wiki* is reported to the owner and changes nothing by itself. One that contradicts a
    spreadsheet reading or verdict replaces it (R-G: "until proven false").

- R-G. (Owner's rule of 2026-12-28, given after he allowed access to the community spreadsheets the wiki cites.) "If there is a known spreadsheet with
  up to date tested data we should rely on the more recent data finding until proven false." and "So long as it seems reputable." The
  manager's reading, which the owner has seen:
  - Tested data with a date beats an undated or untested entry, wherever it sits: a spreadsheet reading (expected and observed damage) outranks
    a wiki entry that is only a tick, a filled-in word or a copied label.
  - Between two tested results the more recent decides; a wiki statement whose edit says it was tested and which is newer than the
    reading wins.
  - It holds until proven false by a later test on the wiki, in a sheet or in the game.
  - Where there is no newer tested data, the wiki decides as in R-F.
  - A sheet counts as reputable when the wiki cites it for that table, it records how results were obtained, it is maintained, and it agrees
    with itself and the others.

  Verdict per sheet (codes: `SH §2`; what each one is: `SH §3`):

  | Sheet | Verdict |
  |---|---|
  | PB22, PB23 (Prof_Blocks_007) | Reputable tested data, of its age: readings of Update 31.1.0 (February 2022) and of April 2023 |
  | WF (the WFCD list, maintained to Update 43 to 45) | Reputable for its first-hand verdicts and for the rows ticked "retested", which count as tested without numbers. Rows it marks second-hand, "courtesy of", untested or not owned are supporting evidence only |
  | RA31.1 to RA38 (Rainy's list) | Superseded by the WFCD list; supporting evidence only |
  | AM22 (the 2022 list) | History only |

  How it was applied here. A wiki catalogue row counts as tested when its numbers come from a test; a row that arrived with "Porting info" is a copy
  of a list. Percentages that a sheet computed from base damage are no tests. A reading that a later patch made wrong is not used (`SH §2`,
  "Age"). A prose sentence on a weapon page that names the attack and is not contradicted by numbers keeps its value, and the row is a
  `conflict` (Scyotid, Vondar). A value taken from a reading of 2022 or 2023 carries that date in its evidence, so the UI can show its age.

- R-H. (Ruling of the manager, 2026-12-29, after research round three.) Two earlier rulings are reopened. In a register row the text after "R-H:" beats all other text.
  - (a) **Gas follows Electricity in getting the extra tick at a fractional status duration.** `W:Damage_over_Time` says since 2026-12-28: "At their base duration of 6 seconds, the last tick of Electricity
    and Gas falls on the very end and deals no damage, so 6 of their 7 ticks do". This sentence is newer than the text on which section 4.1 had decided Gas for rounding down (`W:Lasting_Sting`), and it names both statuses, so
    R-F (c) applies. Changed: section 4.1, row AUD-DE-04; the in-game test IGT-34, which now counts Gas too (ticket SPEC-11a). The rule stays flagged. The sentence is stated, not tested, and it was written by the
    unregistered account of `docs/project/decisions.md` §2.5: SPEC-03 opens the page and its history again before it writes the rule.
  - (b) **The "start" value that a beam weapon's page prints is the level of the first tick, not the start of the ramp.** Nothing is added on top of it. Where a weapon has no printed value the ramp formula applies.
    Three files of round three agree on this: R3-AMP-12, R3-QA-08, R3-OQ-10. Changed: row AC-78. That a printed value means the first tick is an inference from the numbers; IGT-77 can check it.
    The Kuva Nukor in that row is no part of this ruling: R-G puts a dated reading (12 of 34) before its printed value.

## 6. Per-weapon exception index

**For the CO behaviour of a gun attack go to `round2-2026-12-co-per-attack.md` §2 first** (tables 2.1 primaries, 2.2 secondaries, 2.3
arch-guns; search the weapon name): it covers all 412 guns and replaces the CO rows named below. Then look the attack up in
`round2-2026-12-community-sheets.md` §4.3: a reading or first-hand verdict there beats it (R-G). The list below shows where the other
exceptional behaviour of each weapon is recorded, in section 3 of the audit files, and adds the round-two records. A quoted text is the first cell of
the row; for the Incarnon perk table (weapon-bonuses §3.2) it is the perk name with its evolution. "(named in)" marks a weapon
that the row mentions without being about it. Enemy exceptions are in the second table of dot-enemy §3.

- **Acceltra**: co-family §3.2 ratio table, row 1 / ranged Table 3.A "Acceltra, Prime / Akarius, Prime"; signature-bonus paragraph after Table 3.A / round-two case studies §4
- **Acceltra Prime**: ranged Table 3.A "Acceltra, Prime / Akarius, Prime" / round-two case studies §4 (CS-T14); AC-69
- **Ack & Brunt**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / melee Table A "Ack & Brunt" / weapon-bonuses §3.1 "Ack & Brunt "Spectral Axe", Ceramic Dagger and Okina "Spectral Dagger", Hate "Spectral Blade", and their "... Explosion" children" / round-two Incarnon catalogue §3.3.1
- **Aegrit**: co-family §3.2 mismatch list, row 92
- **Aeolak**: co-family §3.2 mismatch list, rows 2, 3
- **Afentis**: frame-buffs (named in) §3 "Spearguns with Styanax's passive" / ranged Table 3.A "Afentis, Prime" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Afentis Prime**: ranged Table 3.A "Afentis, Prime"
- **Akarius**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon" / ranged Table 3.A "Acceltra, Prime / Akarius, Prime"; signature-bonus paragraph after Table 3.A
- **Akarius Prime**: co-family §3.2 mismatch list, row 89 / ranged Table 3.A "Acceltra, Prime / Akarius, Prime"
- **Akmagnus Prime**: ranged Table 3.A "Akmagnus Prime, Magnus Prime"
- **Aksondol**: ranged Table 3.C "Aksondol"
- **Alternox**: co-family §3.2 mismatch list, row 4 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon" / ranged signature-bonus paragraph after Table 3.A / community sheets §5.2 (alt-fire adds, AC-69)
- **Alternox Prime**: co-family §3.2 mismatch list, row 5 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon" / community sheets §5.2 (alt-fire adds, AC-69)
- **Amanata**: melee Table A "Amanata"
- **Amprex**: ranged Table 3.B, start "0.30"
- **Angstrum**: co-family §3.2 mismatch list, row 93 / ranged Table 3.C "Angstrum, Prisma" / weapon-bonuses §3.2 Haven Foray (2); §3.2 Paladin Virtue (2) / round-two Incarnon catalogue §3.2.1
- **Anku**: weapon-bonuses §3.2 Edge of Justice (2) / round-two Incarnon catalogue §3.3.2
- **Arbucep**: co-family §3.2 mismatch list, row 170 / game-changes (named in) §3 "Vondar, primary"
- **Arca Plasmor**: co-family §3.2 mismatch list, row 7 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon"
- **Arca Scisco**: ranged Table 3.A "Arca Scisco"
- **Argo & Vel**: co-family §3.2 ratio table, row 151 / melee Table B "Argo & Vel heavy glaive"
- **Artax**: ranged Table 3.B, start "no statement on the page (not re-checked)"
- **Artemis Bow**: co-family §3.1 "Vondar "Alternate Fire", Grimoire "Active Attack", Artemis Bow "Concentrated Arrow ...""; §3.2 ratio table, row 187
- **Arum Spinosa**: co-family §3.2 ratio table, rows 158, 159 / melee Table B "Arum Spinosa, Quassus (Prime)"
- **Astilla**: weapon-bonuses §3.1 "Astilla"
- **Athodai**: direct-pipeline §3 "Athodai, Athodai Prime alt-fire" / ranged Table 3.A "Athodai, Prime"
- **Athodai Prime**: direct-pipeline §3 "Athodai, Athodai Prime alt-fire" / ranged Table 3.A "Athodai, Prime"
- **Atomos**: ranged Table 3.B, start "0.35" / weapon-bonuses §3.2 Paladin Virtue (2); §3.2 Hoplite Virtue (2) / round-two Incarnon catalogue §3.2.2
- **AX-52**: ranged Table 3.A "AX-52"
- **Azothane**: melee Table B "Korumm Block, Azothane Block, Jat Kusar heavy"
- **Balefire Charger**: frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries"
- **Ballistica**: co-family §3.2 ratio table, row 97 / weapon-bonuses §3.2 Headcracker (2); §3.2 Prolific Perforation (2) / round-two Incarnon catalogue §3.2.3
- **Ballistica Prime**: co-family §3.1 "Ballistica Prime "Charged Shot""; §3.2 mismatch list, row 99; §3.2 ratio table, row 98 / weapon-bonuses §3.1 "Strun, Boar, Ballistica Prime" / round-two Incarnon catalogue §3.2.3
- **Basmu**: co-family §3.2 mismatch list, row 9 / ranged Table 3.B, start "0.20, as in the spec"; Table 3.C "Basmu"
- **Battacor**: co-family §3.2 mismatch list, row 10 / ranged Table 3.A "Battacor alt"
- **Bo**: weapon-bonuses §3.2 Flashing Bleed (4) / round-two Incarnon catalogue §3.3.3
- **Bo Prime**: round-two Incarnon catalogue §3.3.3
- **Boar**: ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Strun, Boar, Ballistica Prime"; §3.2 Reified Bane (2); §3.2 Ready Retaliation (3); note after the §3.1 table / round-two Incarnon catalogue §3.1.1
- **Boar Prime**: round-two Incarnon catalogue §3.1.1
- **Boltor**: weapon-bonuses §3.2 Crimson Overture (2) / round-two Incarnon catalogue §3.1.2
- **Boltor Prime**: round-two Incarnon catalogue §3.1.2
- **Braton**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 11 / weapon-bonuses §3.2 Daring Reverie (2); §3.2 Munitions Grit (2); paragraph after the §3.2 table / round-two Incarnon catalogue §3.1.3
- **Braton Prime**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 11 / round-two Incarnon catalogue §3.1.3
- **Braton Vandal**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 11 / round-two Incarnon catalogue §3.1.3
- **Bronco**: weapon-bonuses §3.2 Infused Shots (2); §3.2 Rain of Lead (4) / round-two Incarnon catalogue §3.2.4
- **Bronco Prime**: round-two Incarnon catalogue §3.2.4
- **Bubonico**: co-family §3.2 mismatch list, rows 12, 13 / game-changes §3 "Trumna, Shedu, Bubonico" / ranged Table 3.A "Bubonico, Coda alt explosion" / weapon-bonuses §3.1 "Trumna, Shedu, Bubonico alt-fire"
- **Burst Laser**: co-family §3.2 mismatch list, row 190
- **Burst Laser Prime**: co-family §3.2 mismatch list, row 190
- **Burston**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.1 "Burston, Burston Prime "Fatal Affliction" (Evo 4)"; §3.2 ratio table, row 14 / weapon-bonuses §3.2 Ready Retaliation (3); §3.2 Forceful Finality (2); §3.2 Reaver's Rapture (4); §3.2 Fatal Affliction (4) / round-two Incarnon catalogue §3.1.4
- **Burston Prime**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.1 "Burston, Burston Prime "Fatal Affliction" (Evo 4)"; §3.2 ratio table, row 14 / round-two Incarnon catalogue §3.1.4
- **Buzlok**: co-family §3.2 mismatch list, rows 15, 16 / ranged Table 3.A "Buzlok"
- **Cantare**: ranged (named in) Table 3.A "Evensong"; Table 3.A "Cantare"; Table 3.C "Cantare" / weapon-bonuses (named in) §3.1 "Riot-848 reload recall"
- **Castanas**: co-family §3.2 mismatch list, row 102
- **Catabolyst**: co-family §3.2 mismatch list, rows 105, 106 / ranged Table 3.B, start "0.20, as in the spec"
- **Catchmoon**: direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon"
- **Catchmoon (Primary)**: co-family §3.2 mismatch list, row 17
- **Catchmoon (Secondary)**: co-family §3.2 mismatch list, row 107
- **Caustacyst**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / melee Table B "Caustacyst Corrosive Wave"; Table B "Caustacyst Corrosive Pool" / community sheets §7 (850 %, AC-66)
- **Cedo**: co-family §3.2 mismatch list, row 18 / ranged Table 3.A "Cedo, Gotva Prime, Sagek Prime"; Table 3.D "Cedo glaive"
- **Cedo Prime**: co-family §3.2 mismatch list, row 18
- **Ceramic Dagger**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / weapon-bonuses §3.1 "Ack & Brunt "Spectral Axe", Ceramic Dagger and Okina "Spectral Dagger", Hate "Spectral Blade", and their "... Explosion" children"; §3.2 Breacher's Opportunity (2); §3.2 Red Right Hand (4) / round-two Incarnon catalogue §3.3.4
- **Cernos**: co-family §3.2 ratio table, row 19
- **Cernos Prime**: co-family §3.2 ratio table, row 20 / direct-pipeline §3 "Cernos Prime, both shots"
- **Cestra**: ranged Table 3.A "Cestra Incarnon form" / weapon-bonuses §3.2 Incarnon Form (1); §3.2 Steadfast Grit (2); §3.2 Fortress Salvo (2); §3.2 Wiseman's Regard (4) / round-two Incarnon catalogue §3.2.5
- **Cinta**: co-family §3.2 mismatch list, rows 29, 30, 31
- **Cobra & Crane**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)" / community sheets §7 (shield throw, AC-196)
- **Cobra & Crane Prime**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)" / community sheets §7 (shield throw, AC-196)
- **Coda Bassocyst**: co-family §3.2 mismatch list, rows 21, 22 / game-changes §3 "Coda Bassocyst, Phantasma alt-fires" / ranged Table 3.A "Coda Bassocyst" / weapon-bonuses §3.1 "Phantasma alt-fire sparks, Coda Bassocyst mites"
- **Coda Bubonico**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon" / ranged Table 3.A "Bubonico, Coda alt explosion"
- **Coda Catabolyst**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon" / ranged Table 3.B, start "0.20, as in the spec"
- **Coda Caustacyst**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles"
- **Coda Hema**: co-family §3.2 mismatch list, row 23
- **Coda Motovore**: melee Table A "Coda Motovore"
- **Coda Pox**: co-family §3.1 "Coda Pox "Poison Cloud""
- **Coda Sporothrix**: weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Coda Synapse**: direct-pipeline §3 "Synapse, Coda Synapse +0.2; Kuva Chakkhurr +0.5" / ranged Table 3.B, start "0.20, as in the spec"
- **Convectrix**: game-changes (named in) §3 "Coda Bassocyst, Phantasma alt-fires" / ranged Table 3.B, start "as in the spec"
- **Corecracker**: co-family §3.1 "Corecracker "Alt-Fire"" / direct-pipeline §3 "Corecracker"; §3 "Corecracker alt-fire, direct hit" / frame-buffs §3 "Corecracker"; §3 "Corecracker alt-fire direct hit"; (named in) §3 "Airburst Rounds on exalted secondaries" / game-changes §3 "Corecracker, primary"; §3 "Corecracker, alt-fire (Fan the Hammer)" / ranged Table 3.C "Corecracker"
- **Corinth**: ranged Table 3.D "Corinth air burst"
- **Cortege**: ranged Table 3.B, start "0.33"; Table 3.C "Cortege" / community sheets §4.2, §7 (grenade adds, AC-63; five times the listed damage, AC-195)
- **Corufell**: co-family §3.2 mismatch list, row 152 / melee (named in) Table A "Corufell Prime"; Table B "Edun, Corufell"
- **Corufell Prime**: melee Table A "Corufell Prime"
- **Corvas**: weapon-bonuses (named in) §3.1 "Archguns" / community sheets §4.2 (space record multiplies, AC-63)
- **Corvas Prime**: co-family §3.2 mismatch list, rows 173, 174
- **Cryotra**: co-family §3.2 mismatch list, row 191
- **Cyanex**: co-family §3.2 mismatch list, rows 110, 111
- **Cycron**: ranged Table 3.B, start "0.30"
- **Dabormu**: dot-enemy §3 "Venato Prime; Dabormu slide" / game-changes §3 "Dabormu, slide" / melee Table B "Dabormu slide"
- **Daikyu**: co-family §3.1 "Daikyu "Charged Shot"" / community sheets §4.2 (AC-61, test T-5)
- **Daikyu Prime**: co-family (named in) §3.1 "Daikyu "Charged Shot""; §3.2 ratio table, row 32 / ranged Table 3.A "Daikyu Prime"
- **Deconstructor**: game-changes §3 "Deconstructor (added by verifier)"
- **Dera**: weapon-bonuses §3.2 Crimson Overture (2); §3.2 High Ground (4); §3.2 Paragon Essence (2) / round-two Incarnon catalogue §3.1.5
- **Dera Vandal**: round-two Incarnon catalogue §3.1.5
- **Desert Wind**: direct-pipeline §3 "Desert Wind with Reactive Storm" / community sheets §7 (waves, AC-196)
- **Despair**: weapon-bonuses §3.2 Stalker's Vendetta (2) / round-two Incarnon catalogue §3.2.6
- **Destreza**: weapon-bonuses §3.1 "Obex, Okina (melee hits); Destreza disputed"; §3.2 Decisive Stature (4); §3.2 Incarnon Form (1); §3.2 Piercing Stature (2) / round-two Incarnon catalogue §3.3.5
- **Destreza Prime**: round-two Incarnon catalogue §3.3.5
- **Detron**: co-family (named in) §3.1 "Tenet Detron pellets j ≥ 10"
- **Dex Pixia**: frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries"
- **Dex Sybaris**: round-two Incarnon catalogue §3.1.13
- **Dorrclave**: melee Table A "Dorrclave"
- **Drakgoon**: co-family §3.2 ratio table, row 33
- **Dread**: co-family §3.2 mismatch list, row 36; §3.2 ratio table, row 35 / ranged Table 3.A "Dread, normal form" / weapon-bonuses §3.2 Stalker's Resentment (2); paragraph after the §3.2 table / round-two Incarnon catalogue §3.1.6
- **Dual Coda Torxica**: frame-buffs §3 "Dual Coda Torxica" / ranged Table 3.A "Dual Coda Torxica"
- **Dual Ichor**: weapon-bonuses §3.2 Ronin's Rush (2) / round-two Incarnon catalogue §3.3.6
- **Dual Toxocyst**: ranged Table 3.A "Dual Toxocyst" / weapon-bonuses §3.2 Carnage Reign (2); §3.2 Fevered Frenzy (2); §3.2 Neurotoxin (4) / round-two Incarnon catalogue §3.2.7
- **Dual Viciss**: melee Table A "Dual Viciss"
- **Edun**: co-family §3.2 ratio table, row 154 / melee Table B "Syam, Nepheri, Edun projectiles"; Table B "Edun, Corufell"
- **EFV-5 Jupiter**: weapon-bonuses §3.1 "Fulmin, EFV-5 Jupiter" / round-two case studies §7 (R2-CS-01)
- **Ekhein**: melee Table A "Ekhein"
- **Embolist**: ranged Table 3.B, start "0.45"
- **Enkaus**: ranged Table 3.A "Enkaus"; Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Epitaph**: co-family §3.2 mismatch list, rows 117, 118 / ranged signature-bonus paragraph after Table 3.A
- **Epitaph Prime**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon"
- **Evensong**: co-family §3.2 ratio table, row 37 / dot-enemy §3 "Evensong, direct hit and radial" / game-changes §3 "Evensong" / ranged Table 3.A "Evensong"; (named in) Table 3.A "Cantare" / round-two CO table §4.2 (quick shot)
- **Exergis**: co-family §3.2 mismatch list, row 39
- **Exodia Contagion**: direct-pipeline §3 "Glaive thrown explosion, Exodia Contagion direct hit" / frame-buffs §3 "Glaive throws, Exodia Contagion with Blood Gambit"
- **Felarx**: co-family §3.2 mismatch list, rows 40, 41 / weapon-bonuses §3.1 "Kunai form, Vasto form, Felarx"; §3.2 Devastating Attrition (5); §3.2 Mounting Momentum (3); §3.2 Brutal Edge, Racking Wrath (4) / round-two Incarnon catalogue §3.1.16
- **Ferrox**: frame-buffs (named in) §3 "Spearguns with Styanax's passive" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie" / community sheets §7 (two hits of the throw, AC-191)
- **Flux Rifle**: ranged Table 3.B, start "0.25"
- **Fragor**: melee Table A "Brokk skin (Fragor), Manticore skin (Scindo)"
- **Fulmin**: co-family §3.2 mismatch list, row 44 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon" / weapon-bonuses §3.1 "Fulmin, EFV-5 Jupiter"
- **Fulmin Prime**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon" / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon"
- **Furax**: weapon-bonuses §3.2 Flashing Bleed (4); §3.2 Kill Joy (2); §3.2 Kinetic Killer (4) / round-two Incarnon catalogue §3.3.7
- **Furax Wraith**: round-two Incarnon catalogue §3.3.7
- **Furis**: ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.2 Stormburst (2); §3.2 Headcracker (4); paragraph after the §3.2 table / round-two Incarnon catalogue §3.2.8
- **Galariak Prime**: melee Table A "Galariak Prime"
- **Gammacor**: ranged Table 3.B, start "0.25" / weapon-bonuses §3.2 Infused Shots (2); §3.2 Sage's Resolve (2) / round-two Incarnon catalogue §3.2.9 / community sheets §5.3 (form multiplies, AC-69)
- **Garuda Talons**: frame-buffs §3 "Garuda Talons" / game-changes §3 "Garuda Talons" / melee Table A "Garuda Talons + Blending Talons"
- **Gaze**: ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Ghoulsaw**: frame-buffs (named in) §3 "Heavy blades and hammers"
- **Glaxion**: ranged Table 3.B, start "0.20, as in the spec"
- **Glaxion Vandal**: ranged Table 3.B, start "0.30" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Glory**: frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries" / ranged Table 3.A "Glory"
- **Gorgon**: weapon-bonuses §3.2 Hoplite Virtue (2) / round-two Incarnon catalogue §3.1.7 / community sheets §5.3 (form, second-hand, AC-114)
- **Gorgon Wraith**: round-two Incarnon catalogue §3.1.7
- **Gotva Prime**: ranged Table 3.A "Cedo, Gotva Prime, Sagek Prime"
- **Grattler**: co-family §3.2 mismatch list, row 176
- **Grimoire**: co-family §3.1 "Vondar "Alternate Fire", Grimoire "Active Attack", Artemis Bow "Concentrated Arrow ..."" / direct-pipeline (named in) §3 "Haalvu" / dot-enemy §3 "Haalvu, Grimoire" / ranged Table 3.C "Grimoire"
- **Haalvu**: direct-pipeline §3 "Haalvu" / dot-enemy §3 "Haalvu, Grimoire"
- **Harmony**: dot-enemy §3 "Harmony heavy attack" / melee Table B "Harmony heavy" / ranged (named in) Table 3.A "Evensong"; (named in) Table 3.A "Cantare"
- **Harpak**: co-family §3.2 mismatch list, row 46
- **Hate**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / weapon-bonuses §3.1 "Ack & Brunt "Spectral Axe", Ceramic Dagger and Okina "Spectral Dagger", Hate "Spectral Blade", and their "... Explosion" children" / round-two Incarnon catalogue §3.3.8
- **Helstrum**: co-family §3.2 mismatch list, row 192
- **Hema**: co-family §3.2 mismatch list, row 47
- **Hystrix**: ranged signature-bonus paragraph after Table 3.A
- **Ignis**: direct-pipeline §3 "Ignis" / game-changes §3 "Ignis (not Ignis Wraith)" / ranged Table 3.B, start "0.35" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Ignis Wraith**: direct-pipeline §3 "Ignis Wraith" / game-changes §3 "Ignis (not Ignis Wraith)" / ranged Table 3.B, start "0.35"
- **Innodem**: co-family §3.2 ratio table, row 156 / weapon-bonuses §3.2 Swooping Lunge (4) / round-two Incarnon catalogue §3.3.16
- **Jat Kusar**: melee Table B "Korumm Block, Azothane Block, Jat Kusar heavy"
- **Javlok**: co-family §3.2 mismatch list, row 48 / frame-buffs (named in) §3 "Spearguns with Styanax's passive" / ranged Table 3.A "Javlok throw explosion" / community sheets §5.2 (throw adds, AC-69)
- **Knell**: ranged Table 3.A "Knell, Prime"; (named in) Table 3.A "Arca Scisco"; signature-bonus paragraph after Table 3.A
- **Knell Prime**: ranged Table 3.A "Knell, Prime"
- **Komorex**: game-changes §3 "Komorex, 3.5× zoom explosion"
- **Korumm**: melee Table B "Korumm Block, Azothane Block, Jat Kusar heavy"
- **Kunai**: co-family §3.2 mismatch list, row 123 / weapon-bonuses §3.1 "Kunai form, Vasto form, Felarx"; §3.2 Sage's Resolve (2); §3.2 Deathtrap Trigger (4; Vasto 2); §3.2 Accelerating Volley (4); paragraph after the §3.2 table / round-two Incarnon catalogue §3.2.10
- **Kuva Ayanga**: co-family §3.2 mismatch list, row 171
- **Kuva Bramma**: weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Kuva Chakkhurr**: direct-pipeline §3 "Synapse, Coda Synapse +0.2; Kuva Chakkhurr +0.5"; §3 "Kuva Chakkhurr and others with a forced physical proc"
- **Kuva Drakgoon**: co-family §3.2 ratio table, row 34
- **Kuva Grattler**: ranged Table 3.D "Kuva Grattler, atmosphere"
- **Kuva Nukor**: direct-pipeline §3 "Adversary weapon with Impact valence, no innate Impact (Tenet Detron, Kuva Nukor, ...)" / ranged Table 3.B, start "0.30"
- **Kuva Seer**: co-family §3.2 mismatch list, row 132
- **Laetum**: weapon-bonuses §3.2 Caput Mortuum (4); paragraph after the §3.2 table / round-two Incarnon catalogue §3.2.17
- **Lanka**: co-family §3.2 ratio table, row 50 / game-changes §3 "Lanka"
- **Larkspur**: ranged Table 3.B, start "0.20, as in the spec"
- **Larkspur Prime**: co-family §3.2 mismatch list, row 177 / ranged Table 3.B, start "0.20, as in the spec"
- **Laser Rifle**: co-family §3.2 mismatch list, row 194
- **Lato**: weapon-bonuses §3.2 Reified Bane (2); §3.2 Deathtrap Trigger (4; Vasto 2) / round-two Incarnon catalogue §3.2.11
- **Lato Prime**: round-two Incarnon catalogue §3.2.11
- **Lato Vandal**: round-two Incarnon catalogue §3.2.11
- **Latron**: co-family §3.2 mismatch list, row 49 / ranged Table 3.D "Latron Incarnon forms" / weapon-bonuses §3.2 Riddled Target (2); §3.2 Swift Punishment (2); §3.2 Flensing Spikes (4); §3.2 Deadhead (4) / round-two Incarnon catalogue §3.1.8
- **Latron Prime**: co-family §3.2 mismatch list, row 49 / round-two Incarnon catalogue §3.1.8
- **Latron Wraith**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon" / round-two Incarnon catalogue §3.1.8
- **Lesion**: melee Table A "Lesion"
- **Lex**: weapon-bonuses §3.2 Hoplite Virtue (2); §3.2 Ready Retaliation (3); §3.2 Executioner's Dawn (4) / round-two Incarnon catalogue §3.2.12
- **Lex Prime**: round-two Incarnon catalogue §3.2.12
- **Lizzie**: frame-buffs (named in) §3 "Corecracker" / ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie" / community sheets §4.2 (waves multiply, AC-69)
- **Magistar**: weapon-bonuses §3.2 Edge of Justice (2); §3.2 Flashing Bleed (4) / round-two Incarnon catalogue §3.3.9
- **Magnus Prime**: ranged Table 3.A "Akmagnus Prime, Magnus Prime"
- **Mandonel**: co-family §3.2 mismatch list, row 178 / weapon-bonuses (named in) §3.1 "Archguns"
- **Mausolon**: ranged Table 3.C "Mausolon" / weapon-bonuses §3.1 "Mausolon primary while aiming during alt-fire" / community sheets §7 (alternate fire five times the listed damage, AC-195)
- **Miter**: co-family §3.1 "Miter "Charged Shot""; §3.2 mismatch list, row 52; §3.2 ratio table, row 51 / ranged Table 3.D "Miter Incarnon form" / weapon-bonuses §3.2 Ready Retaliation (3); §3.2 Swift Sawblades (2); §3.2 Plentiful Mayhem (2) / round-two Incarnon catalogue §3.1.9
- **Mk1-Bo**: round-two Incarnon catalogue §3.3.3
- **Mk1-Braton**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 11 / round-two Incarnon catalogue §3.1.3
- **Mk1-Furax**: round-two Incarnon catalogue §3.3.7
- **Mk1-Furis**: round-two Incarnon catalogue §3.2.8
- **Mk1-Kunai**: co-family §3.2 mismatch list, row 124 / round-two Incarnon catalogue §3.2.10
- **Mk1-Paris**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon"; §3.2 ratio table, row 61 / round-two Incarnon catalogue §3.1.10
- **Mk1-Strun**: round-two Incarnon catalogue §3.1.12
- **Morgha**: ranged Table 3.D "Morgha mortar" / community sheets §7 (alternate fire five times the listed damage, AC-195)
- **Multron**: co-family §3.2 mismatch list, row 195
- **Mutalist Cernos**: co-family §3.2 mismatch list, rows 25, 28; §3.2 ratio table, row 26 / ranged Table 3.D "Mutalist Cernos cloud" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Mutalist Quanta**: community sheets §4.2 (infested orb: no CO, AC-69)
- **Nagantaka**: direct-pipeline §3 "Nagantaka, Nagantaka Prime" / ranged Table 3.A "Nagantaka, Prime"
- **Nagantaka Prime**: direct-pipeline §3 "Nagantaka, Nagantaka Prime" / ranged Table 3.A "Nagantaka, Prime"
- **Nami Solo**: weapon-bonuses §3.2 Brigand's Frenzy (2) / round-two Incarnon catalogue §3.3.10
- **Nataruk**: co-family §3.2 mismatch list, rows 53, 54 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon" / community sheets §5.2 (quick shot adds, AC-69)
- **Nepheri**: co-family §3.2 mismatch list, row 157 / melee Table B "Syam, Nepheri, Edun projectiles"
- **Neutralizer**: frame-buffs (named in) §3 "Corecracker"; §3 "Neutralizer" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Nightwatch Napalm**: dot-enemy §3 "Nightwatch Napalm Heat procs"
- **Noctua**: co-family §3.2 ratio table, rows 184, 185 / frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries" / ranged Table 3.C "Noctua"
- **Nukor**: ranged Table 3.B, start "0.30"
- **Nunchasa**: co-family §3.2 mismatch list, row 55 / community sheets §5.2 (charged shot adds, AC-69)
- **Obex**: weapon-bonuses §3.1 "Obex, Okina (melee hits); Destreza disputed"; §3.2 Armored Finisher (2); §3.2 Critical Coefficient (4) / round-two Incarnon catalogue §3.3.11
- **Ocucor**: ranged Table 3.B, start "0.20, as in the spec"
- **Okina**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / weapon-bonuses §3.1 "Ack & Brunt "Spectral Axe", Ceramic Dagger and Okina "Spectral Dagger", Hate "Spectral Blade", and their "... Explosion" children"; §3.1 "Obex, Okina (melee hits); Destreza disputed"; §3.2 Synergist Surety (2) / round-two Incarnon catalogue §3.3.12
- **Okina Prime**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / round-two Incarnon catalogue §3.3.12
- **Onos**: co-family §3.1 "Onos "Normal Attack"" / ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.2 Sequential Skullbuster (5); §3.2 Impaler's Ferocity (5); §3.2 Devastation Cascade (5) / round-two Incarnon catalogue §3.2.18; community sheets §5.2 (held form adds, AC-69)
- **Orvius**: melee audit AUD-ML-25 / community sheets §7 (levitation, AC-151)
- **Opticor**: community sheets §5.5 (charged shot, AC-172)
- **Opticor Vandal**: community sheets §5.5 (charged shot, AC-172)
- **Pandero**: ranged signature-bonus paragraph after Table 3.A
- **Panthera**: ranged Table 3.B, start "no statement on the page (not re-checked)"
- **Paracyst**: co-family §3.2 mismatch list, row 58
- **Paris**: co-family §3.2 mismatch list, row 62; §3.2 ratio table, row 59 / weapon-bonuses §3.2 Deadly Pace (2); §3.2 Guardian's Might (2); §3.2 Ardent Trigger (3); §3.2 Vicious Promise (4); §3.2 Striking Succession (4) / round-two Incarnon catalogue §3.1.10
- **Paris Prime**: co-family §3.2 mismatch list, row 62; §3.2 ratio table, row 60 / round-two Incarnon catalogue §3.1.10
- **Pennant**: melee Table A "Pennant"
- **Penta**: weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Perigale**: ranged Table 3.A "Perigale, Prime"
- **Perigale Prime**: ranged Table 3.A "Perigale, Prime"
- **Phage**: ranged Table 3.B, start "as in the spec"
- **Phahd Scaffold**: co-family §3.2 mismatch list, row 200
- **Phantasma**: co-family §3.2 mismatch list, row 63 / game-changes §3 "Coda Bassocyst, Phantasma alt-fires" / ranged Table 3.B, start "0.15"; signature-bonus paragraph after Table 3.A / weapon-bonuses §3.1 "Phantasma alt-fire sparks, Coda Bassocyst mites" / community sheets §5.2 (plasma bomb adds, AC-69)
- **Phantasma Prime**: co-family §3.2 mismatch list, row 64 / ranged Table 3.B, start "0.15" / community sheets §5.2 (plasma bomb adds, AC-69)
- **Phenmor**: weapon-bonuses §3.2 Ready Retaliation (3); paragraph after the §3.2 table / round-two Incarnon catalogue §3.1.17
- **Pox**: co-family (named in) §3.1 "Coda Pox "Poison Cloud""; §3.2 mismatch list, row 130
- **Praedos**: round-two Incarnon catalogue §3.3.15
- **Pride**: melee Table A "Pride"
- **Prime Laser Rifle**: co-family §3.2 mismatch list, row 193
- **Prisma Angstrum**: co-family §3.2 mismatch list, row 93 / ranged Table 3.C "Angstrum, Prisma" / round-two Incarnon catalogue §3.2.1
- **Prisma Burst Laser**: co-family §3.2 mismatch list, row 190
- **Prisma Gorgon**: round-two Incarnon catalogue §3.1.7 / community sheets §5.3 (form, second-hand, AC-114)
- **Prisma Obex**: round-two Incarnon catalogue §3.3.11
- **Prisma Skana**: round-two Incarnon catalogue §3.3.14
- **Purgator 1**: ranged Table 3.A "Purgator 1"
- **Pyrana Prime**: ranged Table 3.A "Pyrana Prime"
- **Quanta**: ranged Table 3.B, start "0.30" / weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Quanta Vandal**: ranged Table 3.B, start "0.30" / weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Quassus**: melee Table B "Arum Spinosa, Quassus (Prime)"
- **Quassus Prime**: co-family §3.2 ratio table, rows 160, 161 / melee Table B "Arum Spinosa, Quassus (Prime)"
- **Quatz**: ranged Table 3.C "Quatz"
- **Quellor**: co-family §3.2 mismatch list, row 67 / round-two case studies §7 (R2-CS-01)
- **Rain & Shine**: game-changes §3 "Rain & Shine" / melee Table A "Rain & Shine"
- **Rakta Ballistica**: co-family §3.2 ratio table, row 100 / round-two Incarnon catalogue §3.2.3
- **Rakta Cernos**: co-family §3.2 ratio table, row 24
- **Rauta**: game-changes (named in) §3 "Rauta Prime"
- **Rauta Prime**: game-changes §3 "Rauta Prime"
- **Reconifex**: ranged Table 3.A "Reconifex"
- **Regulators**: direct-pipeline §3 "Regulators" / frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries"
- **Riot-848**: weapon-bonuses §3.1 "Riot-848 reload recall"
- **Ruvox**: weapon-bonuses §3.2 Incarnon Form (1); §3.2 Lethal Impetus (2); §3.2 Vulnerability Serum (5) / round-two Incarnon catalogue §3.3.17
- **Sagek Prime**: ranged Table 3.A "Cedo, Gotva Prime, Sagek Prime"
- **Sampotes**: melee Table B "Sampotes heavy slam shockwaves"
- **Sancti Castanas**: co-family §3.2 mismatch list, row 103
- **Sancti Magistar**: round-two Incarnon catalogue §3.3.9
- **Sarpa**: melee Table B "Sarpa Ranged Attack"
- **Scindo**: melee Table A "Brokk skin (Fragor), Manticore skin (Scindo)"
- **Scourge**: co-family §3.2 mismatch list, row 68 / frame-buffs (named in) §3 "Spearguns with Styanax's passive" / community sheets §4.2 (throw adds, AC-69)
- **Scourge Prime**: co-family §3.2 mismatch list, row 69 / frame-buffs (named in) §3 "Spearguns with Styanax's passive" / community sheets §4.2 (throw adds, AC-69)
- **Scyotid**: ranged audit AUD-RG-08 / community sheets §4.2 (listed 40-damage hit, AC-69)
- **Seer**: co-family §3.2 mismatch list, row 131
- **Sepulcrum**: co-family §3.2 mismatch list, rows 133, 134
- **Shadow Clones**: weapon-bonuses §3.1 "Shadow Clones and other non-channelled exalted melee"
- **Shedu**: co-family §3.2 mismatch list, row 70 / game-changes §3 "Trumna, Shedu, Bubonico" / ranged Table 3.C "Shedu" / weapon-bonuses §3.1 "Trumna, Shedu, Bubonico alt-fire"
- **Shraksun Scaffold**: co-family §3.2 mismatch list, row 201
- **Shwaak Prism**: co-family §3.2 mismatch list, row 199
- **Sibear**: melee Table A "Sibear" / weapon-bonuses §3.2 Red Right Hand (4); §3.2 Thane's Wrath (2) / round-two Incarnon catalogue §3.3.13
- **Sicarus**: weapon-bonuses §3.2 Wiseman's Regard (4); §3.2 Feigned Retreat (2); §3.2 King's Gambit (2) / round-two Incarnon catalogue §3.2.13
- **Sicarus Prime**: round-two Incarnon catalogue §3.2.13
- **Sigma & Octantis**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)" / community sheets §7 (shield throw, AC-196)
- **Silva & Aegis**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)"
- **Silva & Aegis Prime**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)"
- **Simulor**: weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Skana**: round-two Incarnon catalogue §3.3.14
- **Skana Prime**: round-two Incarnon catalogue §3.3.14
- **Slaytra**: melee Table A "Slaytra"
- **Soma**: weapon-bonuses §3.2 Fresh Havoc (4) / round-two Incarnon catalogue §3.1.11
- **Soma Prime**: round-two Incarnon catalogue §3.1.11
- **Sonicor**: co-family §3.2 mismatch list, row 135
- **Spectra**: ranged Table 3.B, start "0.25"
- **Spectra Vandal**: ranged Table 3.B, start "0.25"
- **Sporelacer**: game-changes (named in) §3 "Coda Bassocyst, Phantasma alt-fires" / ranged Table 3.D "Sporelacer primary" / weapon-bonuses §3.1 "Sporelacer bounces"
- **Sporelacer (Primary)**: co-family §3.2 mismatch list, row 71
- **Sporelacer (Secondary)**: co-family §3.2 ratio table, rows 136, 137
- **Sporothrix**: weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Stahlta**: co-family §3.2 mismatch list, rows 72, 73 / round-two case studies §3
- **Steflos**: co-family §3.2 mismatch list, row 74
- **Steflos Prime**: co-family §3.2 mismatch list, row 74 / round-two CO table (not measured, AC-61)
- **Stropha**: co-family §3.2 ratio table, row 162 / community sheets §7 (AC-196)
- **Strun**: weapon-bonuses §3.1 "Strun, Boar, Ballistica Prime"; paragraph after the §3.2 table / round-two Incarnon catalogue §3.1.12
- **Strun Prime**: weapon-bonuses (named in) §3.1 "Strun, Boar, Ballistica Prime" / round-two Incarnon catalogue §3.1.12
- **Strun Wraith**: round-two Incarnon catalogue §3.1.12
- **Stug**: ranged Table 3.C "Stug" / weapon-bonuses §3.1 "Stug"; §3.2 Blazing Barrel (2); §3.2 Elemental Dominance (4) / round-two Incarnon catalogue §3.2.14
- **Syam**: co-family §3.2 mismatch list, rows 163, 164 / melee Table B "Syam, Nepheri, Edun projectiles"
- **Sybaris**: weapon-bonuses §3.2 Ready Retaliation (3); §3.2 Reaver's Rapture (4); §3.2 Blazing Barrel (2); §3.2 Elemental Dominance (4); §3.2 Well Rehearsed (2) / round-two Incarnon catalogue §3.1.13
- **Sybaris Prime**: round-two Incarnon catalogue §3.1.13
- **Synapse**: direct-pipeline §3 "Synapse, Coda Synapse +0.2; Kuva Chakkhurr +0.5" / ranged Table 3.B, start "0.20, as in the spec"
- **Synoid Gammacor**: ranged Table 3.B, start "0.30" / round-two Incarnon catalogue §3.2.9 / community sheets §5.3 (form multiplies, AC-69)
- **Synoid Simulor**: weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Tatsu**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles"
- **Tatsu Prime**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles"
- **Tazicor**: ranged Table 3.B, start "no statement on the page (not re-checked)"
- **Tekko**: melee Table A "Tekko (Prime) + Atlas"
- **Tekko Prime**: melee Table A "Tekko (Prime) + Atlas"
- **Telos Boltor**: round-two Incarnon catalogue §3.1.2
- **Tenet Agendus**: co-family §3.1 "Tenet Agendus "Energy Disk""; §3.2 mismatch list, row 166 / melee Table B "Tenet Agendus, Tenet Grigori disk"
- **Tenet Arca Plasmor**: co-family §3.2 mismatch list, row 8 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon" / ranged Table 3.D "Tenet Arca Plasmor"
- **Tenet Cycron**: ranged Table 3.B, start "0.30"
- **Tenet Detron**: co-family §3.1 "Tenet Detron pellets j ≥ 10" / direct-pipeline §3 "Adversary weapon with Impact valence, no innate Impact (Tenet Detron, Kuva Nukor, ...)"
- **Tenet Diplos**: co-family §3.2 mismatch list, row 142
- **Tenet Envoy**: co-family §3.2 mismatch list, row 75
- **Tenet Exec**: melee Table B "Tenet Exec heavy slam shockwaves"
- **Tenet Ferrox**: community sheets §7 (two hits of the throw, AC-191)
- **Tenet Glaxion**: ranged Table 3.B, start "0.20, as in the spec"
- **Tenet Grigori**: co-family §3.2 mismatch list, row 167 / melee Table B "Tenet Agendus, Tenet Grigori disk"; Table B "Tenet Grigori disk"
- **Tenet Plinx**: co-family §3.2 mismatch list, row 129 / ranged Table 3.A "Tenet Plinx alt"
- **Tenet Quanta**: ranged Table 3.B, start "0.30" / weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Tenet Spirex**: co-family §3.2 mismatch list, row 143 / ranged Table 3.A "Tenet Spirex"
- **Tenora**: ranged signature-bonus paragraph after Table 3.A
- **Thalys**: weapon-bonuses §3.2 Void Splinters (5) / round-two Incarnon catalogue §3.3.18 / community sheets §7 (AC-194)
- **Tombfinger (Primary)**: co-family §3.2 mismatch list, row 77
- **Tombfinger (Secondary)**: co-family §3.2 mismatch list, row 144
- **Tonkkatt**: melee Table A "Tonkkatt"
- **Torid**: co-family §3.2 mismatch list, rows 78, 79 / ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"; §3.2 Final Fusillade (2); paragraph after the §3.2 table / round-two Incarnon catalogue §3.1.14
- **Trumna**: co-family §3.2 mismatch list, row 81 / game-changes §3 "Trumna, Shedu, Bubonico"; §3 "Trumna radial" / ranged Table 3.D "Trumna, Prime grenade" / weapon-bonuses §3.1 "Trumna, Shedu, Bubonico alt-fire" / community sheets §7 (alternate fire five times the listed damage, AC-195)
- **Trumna Prime**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon" / ranged Table 3.D "Trumna, Prime grenade" / community sheets §7 (alternate fire five times the listed damage, AC-195)
- **Vadarya Prime**: co-family §3.1 "Vadarya Prime "Normal Attack""; §3.2 mismatch list, row 82 / ranged Table 3.C "Vadarya Prime"
- **Vasto**: weapon-bonuses §3.1 "Kunai form, Vasto form, Felarx"; §3.2 Deathtrap Trigger (4; Vasto 2); §3.2 Lone Gun (2) / round-two Incarnon catalogue §3.2.15
- **Vasto Prime**: round-two Incarnon catalogue §3.2.15
- **Vectis**: weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"; §3.2 Survivor's Edge (4); §3.2 Deadhead (4); §3.2 Lone Enforcer (2) / round-two Incarnon catalogue §3.1.15 / community sheets §5.3 (form, second-hand, AC-114)
- **Vectis Prime**: round-two Incarnon catalogue §3.1.15 / community sheets §5.3 (form, second-hand, AC-114)
- **Velocitus**: co-family §3.2 mismatch list, rows 182, 183
- **Velox**: ranged Table 3.A "Velox, Prime"; signature-bonus paragraph after Table 3.A
- **Velox Prime**: ranged Table 3.A "Velox, Prime"
- **Venato**: melee Table A "Venato (Prime) + Caliban"
- **Venato Prime**: dot-enemy §3 "Venato Prime; Dabormu slide" / melee Table A "Venato Prime"; Table A "Venato (Prime) + Caliban"
- **Verdilac**: co-family §3.2 mismatch list, row 168 / melee Table B "Verdilac Energy Wave"; (named in) Table B "Vinquibus Gunshot (Harrowing Spire Block, 300 %)"
- **Verglas**: ranged Table 3.B, start "no statement on the page (not re-checked)"
- **Vermisplicer**: ranged Table 3.B, start "no statement on the page (not re-checked)"
- **Vesper 77**: ranged Table 3.A "Vesper 77"
- **Vinquibus (Melee)**: melee Table A "Vinquibus (Melee)"
- **Vitrica**: game-changes (named in) §3 "Vitrica Prime" / melee Table B "Vitrica, Vitrica Prime Glass Explosion"
- **Vitrica Prime**: game-changes §3 "Vitrica Prime" / melee Table B "Vitrica, Vitrica Prime Glass Explosion"
- **Volnus**: melee Table A "Volnus (Prime) + Gara"
- **Volnus Prime**: melee Table A "Volnus (Prime) + Gara"
- **Vondar**: co-family §3.1 "Vondar "Alternate Fire", Grimoire "Active Attack", Artemis Bow "Concentrated Arrow ..."" / game-changes §3 "Vondar, primary"; §3 "Vondar, alternate fire"; §3 "Vondar, falloff" / ranged Table 3.D "Vondar alt" / community sheets §4.2 (second-hand, AC-68)
- **Vulcax**: co-family §3.2 ratio table, row 197
- **Vulklok**: co-family §3.2 mismatch list, row 198
- **War**: melee Table A "War, War Prime"
- **War Prime**: melee Table A "War, War Prime"
- **Wolf Sledge**: community sheets §7 (damage buckets, AC-93); melee audit AUD-ML-16
- **Wrath**: melee Table A "Wrath"
- **Zakti**: co-family §3.2 mismatch list, row 147
- **Zakti Prime**: co-family §3.2 mismatch list, row 147
- **Zarr**: weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Zenistar**: co-family §3.2 ratio table, row 169
- **Zhuge Prime**: ranged Table 3.A "Zhuge Prime"
- **Zylok**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 148 / weapon-bonuses §3.2 Precision's Payoff (2); §3.2 Mauler's Magazine (2) / round-two Incarnon catalogue §3.2.16 / community sheets §4.2 (base of the blast, AC-65)
- **Zylok Prime**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 148 / round-two Incarnon catalogue §3.2.16 / community sheets §4.2 (base of the blast, AC-65)
- **Zymos**: co-family §3.2 mismatch list, row 150 / weapon-bonuses §3.1 "Zymos homing spores"

Classes and groups with a row of their own:

- **Adversary weapons with an Impact progenitor**: direct-pipeline §3; dot-enemy §3
- **Any attack with a forced Impact, Puncture or Slash proc**: direct-pipeline §3; dot-enemy §3
- **Arch-guns**: frame-buffs §3 "Archguns"; weapon-bonuses §3.1 "Archguns"
- **Arch-guns, atmospheric records**: co-family §3.1 "14 attacks of "(Atmosphere)" archguns"
- **Battery weapons and bows**: frame-buffs §3 "Battery weapons"; weapon-bonuses §3.1 "Battery weapons, bows"
- **Exalted secondaries**: frame-buffs §3 "Airburst Rounds on exalted secondaries"; weapon-bonuses §3.1 "Exalted secondaries"
- **Glaives, thrown**: direct-pipeline §3 "Glaive thrown explosion, Exodia Contagion direct hit"; frame-buffs §3 "Glaive throws, Exodia Contagion with Blood Gambit"
- **Heavy blades and hammers**: frame-buffs §3 "Heavy blades and hammers"
- **Hildryn's and Lavos' weapons**: weapon-bonuses §3.1 "Hildryn, Lavos"
- **Incarnon forms**: frame-buffs §3 "Incarnon forms"; weapon-bonuses §3.1 "Incarnon forms"
- **Melee strikes with Blood Gambit**: frame-buffs §3 "Melee strikes with Blood Gambit"
- **Pseudo-exalted (non-channelled) melee**: weapon-bonuses §3.1 "Shadow Clones and other non-channelled exalted melee"
- **Spearguns**: frame-buffs §3 "Spearguns with Tharros Lethality", "Spearguns with Styanax's passive"
- **Warfans**: melee Table B "Warfan slams"
- **Weapons with Fanged Fusillade, Sweeping Serration, Maim or Buzz Kill**: dot-enemy §3
- **Weapons with Piercing Caliber, Breach Loader, Bore or Auger Strike**: dot-enemy §3
