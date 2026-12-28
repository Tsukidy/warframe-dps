Status: cross-checked (2026-12-28, one verifier pass)

# Audit 2026-12-28: weapon-side conditional bonuses (arcanes, conditional mods, Incarnon perks, sets, rivens)

## 1. Scope and method

**Read.** Spec 04 §3, §4.1-4.3, §5.1-5.5, §5.8, §5.12, §5.13, §8, §9; 01 §4.6, §4.8, §4.10.5; 02 §4.2, §4.3, §4.6, §4.7.3;
09 §5.3 (X-RANK), §13; 00 §1.1, §1.3, §6.1, §6.2. Earlier research: `wiki-mods-arcanes-rivens.md` §6, §9, §11.

**Sources.** Citation keys used below:

- `W:<Page>`: raw wiki text fetched 2026-12-28, cached in `research/external/cache/wiki/<Page>.wiki`.
- `U45`: `W:Update_45:_Tau` (Update 45 and hotfixes 45.0.1 to 45.0.5.1, newest 2026-12-17).
- `M:Mods`, `M:Arcane`, `M:Weapons`: `research/external/cache/wiki-modules/raw/Module_*.lua`, parsed with a script.
- `JS(v5.07)`: `research/external/inspiration/min.pretty.js`.
- `WFCD74`, `WFCD51` (used by the verifier): npm package `@wfcd/items` 1.1276.74 (2026-12-19, after Update 45) and
  1.1276.51 (game 44.1.4). They carry DE Public Export values, `levelStats` and riven `upgradeEntries`.

**Method.**

1. Parsed `M:Arcane` (179 entries) and listed the 67 weapon arcanes (Primary 16, Secondary 20, Melee 13, Zaw 8, Kitgun 8,
   Bow 1, Shotgun 1). Searched each name in all nine spec documents. 62 are covered, some through combined rows such as
   "Primary / Secondary Merciless". 5 are not.
2. Parsed `M:Mods` (1,583 mods). Listed every non-Warframe mod whose description has a trigger word and a damage word and
   whose name is not in 04, then sorted the list by hand.
3. Fetched all 67 weapon-arcane pages and compared bucket, rank table, stacks, timer and trigger for the damage-relevant
   ones. Did the same for about 45 conditional-mod and set pages.
4. Fetched the evolution tables of all 53 Incarnon lines (45 Genesis, 8 native) and extracted every perk.
5. For a claim that rests on one wiki page, looked at the page's recent edit history when the claim contradicts the spec.

**Not covered.**

- The Condition Overload family (another auditor). Perk rows that belong to it are listed only where the spec has no entry.
- Warframe arcanes, auras and abilities, except the new Arcane Thermodynamic and items that touch weapon sets.
- Beast-claw mods (companion AI is out of scope, 00 §1.3).
- Riven splice values were read but only the physical traits differ from the spec.
- DE Public Export was not available in this container, so per-rank claims rest on wiki rank tables.
- No in-game test was possible.

## 2. Findings

### AUD-WB-01 Conditional Incarnon perks have no bucket catalogue
- Severity: major (was critical; lowered by the verifier)
- Kind: gap
- Spec location: 04 §5.12 (lines 1654-1671), §5.13 (line 1681); 09 §13 (line 1142); 00 §1.5 (line 156); 01 §4.6 (line 286)
- Spec says: 00: "hand-authored perk table (owner `09` for selection, the bucket owner for effects)". 09 defines
  `perks(W, t)` and points to "04 §5.12" for effects. 04 §5.12 has rows for about a dozen perks and otherwise points to
  "perk tables (`F:mods` §9, `DS:wiki` §3)". Those research sections hold a handful of examples, not a table.
- Evidence: the 53 evolution tables contain the 84 perk rows of section 3.2 (105 weapon-perk pairs) whose effect on damage
  needs a condition, a non-default bucket or a per-attack filter. The spec holds about seven of these rows at least in part (for
  example Braton Munitions Grit, Latron Swift Punishment, Torid Final Fusillade, Laetum Caput Mortuum). Searching all nine documents, names such as Vicious
  Promise, Riddled Target, Reaver's Rapture, Infused Shots, Paladin Virtue, Deathtrap Trigger, King's Gambit, Red Right
  Hand, Flashing Bleed, Flensing Spikes, Mauler's Magazine, Impaler's Ferocity and Steadfast Grit return zero hits. The
  exclusion rule for uncatalogued conditional lines (04 line 1305) covers `Module:Mods/data` and PE texts only, so for
  perks the mechanics spec states neither "apply" nor "exclude". The pipeline document does: perks are tier 3 curated
  data, uncurated families are counted as a warning (`docs/data/pipeline.md` §6.2, line 368), and tasks T26-T28
  (`docs/architecture/work-breakdown.md` lines 923-925) are to author them. What is missing is the bucket and trigger decision per perk.
- Proposed correction: make section 3.2 of this file (after promotion to 04 §5.12) the bucket source for T26-T28. Key each record by (weapon line, evolution,
  perk name), never by perk name alone, because names repeat with different effects (section 4, rule D6). Extend the
  exclusion rule of 04 line 1305 to perk lines.
- Confidence: high that the rows are missing; medium on single buckets where the page only says "+X% Damage" (marked).
- Verification: corrected (2026-12-28): re-read the evolution tables of all 53 lines with a script (478 perk cells) and
  compared every one of the 84 rows of 3.2 with its page; values, stacks, timers and variant order match. Grep of
  docs/mechanics confirms that 13 of the named perks have no hit. Severity lowered and the correction reworded, because
  the pipeline and work-breakdown documents already plan the perk data (T26-T28) and an uncurated perk is reported, not
  silently wrong. Perks left out of 3.2: AUD-WB-24.

### AUD-WB-02 The spec baseline predates Update 45; five weapon arcanes and one warframe arcane are missing
- Severity: major
- Kind: outdated
- Spec location: 00 §1.1 (line 89); 04 §5.4, §5.5
- Spec says: "The spec targets Warframe Hotfix 44.1.4 / 44.1.4.1". No document mentions Update 45.
- Evidence: `U45` lists Hotfix 45.0.5.1, December 17, 2026. New arcanes that the module (`Introduced` 45) and pages describe:

  | Arcane | Effect at rank 5 | Proposed record |
  |---|---|---|
  | Primary Darkshot | "+300% Critical Chance for 24 seconds"; "additive to mods such as Point Strike"; "Cannot be equipped on Archguns" (`W:Primary_Darkshot`) | CC_rel +3.00; (c) invisible and hitting Overguard, 24 s; rank: +0.50·(r+1), 4·(r+1) s. A projectile whose shot breaks invisibility does not trigger it |
  | Shotgun Chipflip (reworked in 45.0.4) | weak-point hits with 3 pellets: +150 % CC, 5 s; other hits with 3 pellets: +150 % CD, 5 s; "additive to mods such as Blunderbuss and Ravage"; separate timers | CC_rel +1.50 and CD_rel +1.50; (b) `hits_within` one shot, `hit_unit` pellet, threshold 8 − r pellets; values do not depend on rank. Extra hits do not count. No effect on archguns |
  | Secondary Dauntless | "Consume 18 Overguard per hit to increase weapon's base damage by 200% of consumed Overguard"; table "Maximum Base Damage bonus" +36 | X +36 (rank: 6·(r+1)); (c) player overguard > 0. The bucket X is inferred from "base damage" and from `JS(v5.07)` L6772-6778 `flat_change_dmg: 36`; per pellet or per shot is not stated |
  | Melee Scourge | 15 % per melee hit for 7 random statuses while combo is below 6× ("being at 5x combo ... does not prevent triggering"; the card says "less than 5x") | (b) on_hit, p 0.15, rank + 2 procs; gate M(c) ≤ 5; no Tau, Bind, Marrow or Rend; rolls belong to 02 |
  | Secondary Targe | shields only | no weapon damage |
  | Arcane Thermodynamic (warframe) | +24 % Cold per energy orb and +24 % Heat per health orb, 10 stacks each, 20 s; "do not combine"; "additive to elemental mods"; each stack has its own timer; raises Heat status damage | E[COL], E[HEA] +0.24 per stack, `combines` false, `independent`, `dot_scaling` true for HEA; class (c) |

  Update 45 also changed values the spec holds: findings 03, 06, 07, 13, 14.
- Proposed correction: move the baseline in 00 §1.1 to 45.0.5.1 and run the re-check that 00 line 103 requires; add the six
  records.
- Confidence: high; medium for Secondary Dauntless (bucket and hit unit).
- Verification: confirmed (2026-12-28): all six arcane pages, the module entries and the Update 45 text (45.0.5.1 of 17
  December; Chipflip rework in 45.0.4) say what the table says; no file in docs/ mentions Update 45 or these arcanes.
  The Dauntless bucket stays an inference (`JS(v5.07)` L6777). Note for the importer: Chipflip has `Type` "Primary" in
  `M:Arcane`, not "Shotgun" (rule D8).

### AUD-WB-03 Riven Impact, Puncture and Slash coefficients are too low
- Severity: major
- Kind: outdated
- Spec location: 04 §8.3 (lines 2010-2011)
- Spec says: b = 0.013333 / 0.01333 (rifle, shotgun, pistol), 0.01 (archgun), 0.0133 (melee).
- Evidence: `U45`: "Riven Mods with IPS bonuses will also receive a x1.5 increase on those damage bonuses."
  `W:Riven_Mods` §Base Values: Impact, Puncture and Slash are 180 % at rank 8 in every column, archgun included. The page's
  range for 2 positives and 1 negative is "240.6% — 294.0%". Calculation with E-4.18, L = 1.2375, D = 1.2, rank 8:

  | b | W = 0.9 | W = 1.1 |
  |---|---|---|
  | 0.013333 (spec) | 160.4 % | 196.0 % |
  | 0.02 | 240.6 % | 294.0 % |

  Only b = 0.02 reproduces the page. The rank-8 value is b × 10 × 9, so 180 % gives b = 0.02.
- Proposed correction: b = 0.02 for Impact, Puncture and Slash in all five columns. Without it 09's range check marks every
  normal physical riven roll as illegal and the optimizer generates rivens a third too weak.
- Confidence: high for all five columns. Archgun goes from 0.01 to 0.02 (×2, not the announced ×1.5), but the exported data says 0.02.
- Verification: confirmed (2026-12-28): reran E-4.18 (160.4 / 196.0 % and 240.6 / 294.0 %). Independent source: riven
  `upgradeEntries` for Impact, Puncture and Slash are 0.02 in `WFCD74` for every class (rifle, shotgun, pistol, kitgun,
  archgun, melee, Zaw) and 0.01-0.0133 in `WFCD51`. No other riven coefficient changed between the two. Archgun
  confidence raised to high.

### AUD-WB-04 Spectral projectiles of melee Incarnons are given melee damage mods they do not receive
- Severity: major
- Kind: flaw
- Spec location: 04 §3.4 (line 880, table; line 893, rule M3; line 894, rule M4)
- Spec says: Ceramic Dagger, Ack & Brunt and Hate Incarnon projectiles are `single_bucket`, factor `max(0, 1 + A_m + A_w)`.
  Okina's daggers are not named, so rule M4 makes them `standard`.
- Evidence: the Genesis pages contradict this.
  - `W:Ceramic_Dagger_Incarnon_Genesis` and `W:Hate_Incarnon_Genesis`, EVO1 notes: "Direct hits ... and explosions are
    affected by universal base damage sources like Vigorous Swap, Holster Amp, Arcane Arachne, Vex Armor and Amp" and
    "Damage is not affected by ... Incarnon form's innate +100% melee damage, or melee damage bonuses like Pressure Point."
  - `W:Ack_&_Brunt_Incarnon_Genesis` §Known Bugs: axes and explosions "do not benefit from base damage sources like Primed
    Pressure Point, Spoiled Strike, Killing Blow and Arcane Fury."
  - `W:Okina_Incarnon_Genesis`, EVO1 notes: daggers "are not affected by melee damage bonuses ... However, direct hits and
    explosions are affected by universal base damage sources".
  - The source of rule M3, `W:Arcane_Arachne`, lists these under "Additively". That says how Arachne combines, not that
    Pressure Point applies. It lists Tenet Grigori in the same group, which the spec already treats as `universal_only`.
  - Size: Ceramic Dagger "Spectral Dagger" 350 base (`M:Weapons`), Primed Pressure Point 1.65 and the form's +1.00:
    spec 350 × 3.65 = 1,277.5; page 350.
- Proposed correction: move the Incarnon projectiles and their explosions of Ack & Brunt, Ceramic Dagger, Hate and Okina
  to `universal_only`. On all four, Condition Overload applies to the direct hit only, never to the explosion. The pages
  also say the combo multiplier and the stance multiplier do not apply to Ack & Brunt axes, while on Hate "All hits are affected by
  the stance multiplier of the attack that launched the blade".
- Confidence: high (four independent pages).
- Verification: confirmed (2026-12-28): read the EVO1 notes and bug sections of all four pages, `W:Arcane_Arachne` and
  the five module records; the quotes are exact and 350 × 3.65 = 1,277.5. Arachne's "Additively" group includes Tenet
  Grigori, so it cannot be evidence for `single_bucket`. Exodia Epidemic, Tenet Agendus and Wolf Sledge were not
  checked.

### AUD-WB-05 "None in current data" claims that Incarnon perks disprove, and missing CO-type perks
- Severity: major
- Kind: flaw
- Spec location: 01 §4.10.1 (line 433); 01 §4.4 (lines 242-249) and D-009; 04 §2.1 (lines 158-182)
- Spec says: "primary-element effects of a weapon arcane or an Incarnon perk (none in current data)"; "No in-scope PvE mod
  converts one physical type into another"; CO-type perks are listed for Dual Toxocyst, Lato, Latron, Angstrum, Despair,
  Zylok, Soma, Kunai and Dread.
- Evidence:
  - `W:Dual_Toxocyst_Incarnon_Genesis`, EVO4 Neurotoxin: "On Headshot: +70% Toxin for 3s."
  - `W:Ruvox`, EVO1: "+100% of Impact Damage converted to Puncture Damage" and "-35% Max Melee Attack Speed" ("multiplicative
    to all other attack speed buffs"). Ruvox's base is 170 Impact only (`M:Weapons`), so in its form the weapon is all Puncture.
  - `W:Burston_Incarnon_Genesis`, EVO4 Fatal Affliction: "+40% Direct Damage per Status Type affecting the target". Burston
    is absent from the spec list and from the source list of `W:Condition_Overload_(Mechanic)`.
  - `W:Sicarus_Incarnon_Genesis`, EVO2 Feigned Retreat: "+40% Damage to enemies below half Health", "additive with mods such
    as Hornet Strike but does not take into account the Base Damage increase from this perk". That is the adding CO form.
  - Hidden conditions: Latron Swift Punishment needs sprint speed ("Despite the description, the effect only requires 1.1 or
    higher"); Dual Toxocyst Carnage Reign has "an unlisted requirement of 'With Energy Max ≥ 200.'"
- Proposed correction: remove both "none" statements; use the existing conversion hook for Ruvox (replace, since the base
  holds no Puncture); add Neurotoxin as a class (b) element with `position` 9; add Burston and Sicarus to §2.1; add the two
  hidden conditions. The CO auditor owns the behaviour of the last three per attack.
- Confidence: high that the perks exist; low on whether Neurotoxin's Toxin combines with modded elements.
- Verification: confirmed (2026-12-28): all six perk texts are on their pages; Burston is in the Condition Overload page
  only as an attack row, not as a source. The 01 statement on conversion speaks of *mods* and is literally true; the gap
  is that no document names the Ruvox perk. Ruvox's heavy slam is Blast in the data and is not converted.

### AUD-WB-06 The A-membership rule for mod lines drops "+60% Damage" on the reworked Impact mods
- Severity: minor (was major; lowered by the verifier)
- Kind: contradiction (01 §4.8 against `docs/data/pipeline.md` §6.2)
- Spec location: 01 §4.8 R2-R4 (lines 325-351)
- Spec says: R2: a line is in A when its `UpgradeTypes` entry is `WEAPON_DAMAGE_AMOUNT` or `WEAPON_MELEE_DAMAGE`; "The n-th
  `UpgradeTypes` entry belongs to the n-th line of the description". R4 handles mods with no `UpgradeTypes` at all.
- Evidence: in `M:Mods` 80 of 574 weapon mods have a different number of `UpgradeTypes` entries and description lines, and
  64 have no entry. No rule covers a line without an entry on a mod that has some. Current cases with an unconditional damage line:

  | Mods | Description (line 2 has no entry) | Lost by R2 |
  |---|---|---|
  | Crash Course, Full Contact, Pummel, Collision Force | "+180% Impact / +60% Damage" (Melee Damage on Collision Force) | A +0.60 |
  | Fanged Fusillade, Sweeping Serration, Maim, Buzz Kill | "+180% Slash / +45% Status Duration" | SD +0.45 |
  | Piercing Caliber, Breach Loader, Bore, Auger Strike | "+180% Puncture / Increase max stacks of Puncture Status by +1" | Puncture cap +1 |
  | Crack Shot, Overkill, Focus Fire | "+180% Weak Point Damage / +60% <element>"; the single entry belongs to line 2 | the n-th rule assigns the element's type to the weak-point line |

  Only the first row is an A loss under R2. The other three rows go wrong only if an importer uses the n-th rule for
  every bucket; 04 §5.1 maps those lines by text. `pipeline.md` §6.2 tier 1 also matches each line by an anchored text
  pattern (`^\+(?P<v>[\d.]+)% Damage$`) and uses `UpgradeTypes` only for a validation warning (line 365), so the planned
  importer is right and 01 R2/R3 contradicts it. With Serration, the lost +0.60 is a factor 3.25 / 2.65 = 1.226. Trigger header lines ("On Kill:") shift the count in the
  same way on mods such as Galvanized Chamber.
- Proposed correction: reword 01 R2-R4 to follow `pipeline.md`: map by line text (04 §5.1) first; use `UpgradeTypes` only to confirm. Fail the data build when a
  damage-relevant line has neither a text match nor a hand tag. Values come from the data, so the new numbers need no spec
  edit, except that "+1 max Puncture stacks" needs a cap input in 03.
- Confidence: high.
- Verification: corrected (2026-12-28): the module data is as described (my class list gives 427 equal, 77 different, 53
  without entry of 557; the +60 % lines without entry are exactly Crash Course, Full Contact, Pummel, Collision Force).
  But `docs/data/pipeline.md` §6.2 already maps lines by text, so this is a wording contradiction in 01, not a missing
  importer rule. Severity and text changed. The missing Puncture cap input in 03 is real (caps 5 and 3 only).

### AUD-WB-07 Mecha Empowered now counts towards the Mecha set
- Severity: major
- Kind: outdated
- Spec location: 04 §9 (line 2050); OQ-439 (line 2310)
- Spec says: the aura "does **not** count towards N ... Decision: the engine follows the bug".
- Evidence: `U45`: "Fixed Mecha Empowered not counting toward the Mecha Set Bonus." `W:Mecha_Empowered` §Bugs still carries
  the old note; its last edit is 2026-09-26, before the fix. The patch note is newer and is DE's text.
- Effect, default uptime = duration / interval, factor 1 + 1.5·u on direct damage:

  | Aura plus k other Mecha pieces | spec N, u, factor | corrected N, u, factor |
  |---|---|---|
  | k = 1 | 1, 0.05, 1.075 | 2, 0.133, 1.20 |
  | k = 2 | 2, 0.133, 1.20 | 3, 0.30, 1.45 |
  | k = 3 | 3, 0.30, 1.45 | 4, 0.80, 2.20 |
- Proposed correction: count the aura; close OQ-439; keep the uptime model.
- Confidence: high.
- Verification: confirmed (2026-12-28): the patch line is in the Update 45 text; the last edit of the Mecha Empowered
  page is 2026-09-26; factors recomputed. The patch note outranks the page (00 §1.4).

### AUD-WB-08 Flux Overdrive: wrong bucket and wrong condition class
- Severity: major
- Kind: flaw
- Spec location: 04 §5.3 (line 1276)
- Spec says: "SC_rel oscillating between +1.50 and +2.50", class (b); `all_max` +2.50, `simulated` +2.00, so 0 under `none`.
- Evidence: `W:Flux_Overdrive` §Notes: "A +150% status chance bonus that is always applied. This bonus stacks additively with
  other status mods" and "A status chance bonus that oscillates between 0% and +100.8% as the weapon fires. This bonus is
  multiplicative to other status chance bonuses." Flux Rifle SC0 0.24 with one +90 % status mod:

  | Case | Spec | Page |
  |---|---|---|
  | peak | 0.24 × 4.40 = 1.056 | 0.24 × 3.40 × 2.008 = 1.639 |
  | mean (linear oscillation assumed) | 0.24 × 3.90 = 0.936 | 0.24 × 3.40 × 1.504 = 1.227 |
  | conditions off | 0.24 × 1.90 = 0.456 | 0.24 × 3.40 = 0.816 |
- Proposed correction: SC_rel +1.50 unconditional; M_sc,w factor `1 + u`, u ∈ [0, 1.008], class (b) `while_firing`, rank
  rule proportional for both (+25 % / +16.8 % at rank 0).
- Confidence: medium. The page note dates from July 2024 and the card says "+150% and +250%". Test 1 in section 6 settles it.
- Verification: confirmed (2026-12-28): page notes and rank table read; SC0 0.24 in the module; all six numbers
  recomputed. The card values at rank 0 and 5 (+25 % to +41 %, +150 % to +250 %) equal 25 + 16.8 and 150 + 100.8, so the
  card does not contradict the split; only the "multiplicative" wording rests on the page. Confidence stays medium.

### AUD-WB-09 Volatile Variant: the status bonus belongs to the explosion
- Severity: major
- Kind: flaw
- Spec location: 04 §5.3 (line 1286); 09 X-RANK (line 630)
- Spec says: "SC_rel +0.50 on barbs that strike enemies directly", "gate: direct barb hits (not the explosions)".
- Evidence: `W:Volatile_Variant` §Notes: "Status Chance bonus is additive with other status chance mods, and only applies to
  the explosion." The card's "Barbs that strike enemies directly" names which barbs qualify, not which instance.
- Proposed correction: SC_rel +0.50 on the AoE child of a barb that hit an enemy directly; none on the impact. On a
  single target every hitting barb qualifies. The mod also removes the embed delay and adds 4 m radius that neither
  Firestorm nor Primary Compression reads.
- Confidence: high.
- Verification: confirmed (2026-12-28): the quote is on the page, last edited 2026-11-11.

### AUD-WB-10 Hata-Satya has a cap and a known bucket
- Severity: major
- Kind: outdated
- Spec location: 04 §5.3 (line 1279), §4.3 "Effects without a maximum", D-423, OQ-443
- Spec says: "no stated cap", bucket UNVERIFIED, evaluated as `simulated` even under `all_max`.
- Evidence: `W:Hata-Satya`: "The critical chance bonus is capped at '''500%''' at all mod ranks" (rank 5: 417 hits); "additive
  with similar mods ... 30% × (1 + 500% + 150%)"; one extra-hit source counts as one hit; entering or leaving Incarnon
  Form, melee and mercy finishers reset it. `JS(v5.07)` L1231-1244 uses `crit_chance: 5` under `WITH_COND`.
- Proposed correction: CC_rel, cap +5.00; `all_max` = +5.00; delete the no-maximum special case for this mod (Secondary
  Enervate keeps it); close the Hata-Satya part of OQ-443 and D-423.
- Confidence: high.
- Verification: confirmed (2026-12-28): cap, bucket, hit rules and reset rules are on the page; 417 × 1.2 % = 500.4 %.

### AUD-WB-11 Sentient bonus of the Sacrificial and Kinbound mods
- Severity: major
- Kind: contradiction
- Spec location: 04 §5.13 (line 1679), §9 (line 2048), OQ-415; 09 line 614
- Spec says: "F vs Sentient per the mods' rank tables (Pressure rank 5: +0.75 alone; the set column ×1.25)". Kinbound mods are
  not mentioned.
- Evidence: in `W:Sacrificial_Pressure` the +75 % at rank 5 is the *melee damage* of the two-piece column; the Sentient
  value at rank 5 is ×1.17. At rank 10 the card reads "x1.33 Damage to Sentients" (`M:Mods`). The two-piece Sentient value is
  given twice: the table says ×1.65, the notes say "a Sentient damage bonus of +41.3%", which is 0.33 × 1.25 = 0.4125.
  Kinbound Hornet Strike (+220 % damage) and Kinbound Gunslinger (+132 % fire rate), new in Update 45, each give ×1.33; their
  two-piece table says +275 %, +165 % and ×1.70. ×1.25 on the factor gives 1.6625, on the bonus 1.4125; neither is 1.70.
  The Sacrificial ×1.65 is the page's ×1.32 × 1.25. The Kinbound column is linear in rank (0.70·(r + 1)/11), and the set page
  says "x1.70 when both are equipped together", which may be the total of both mods (2 × 0.33 = 0.66 without a set bonus).
  `JS(v5.07)` L355-368 scales the set by 1.25 with `SMITE: { Sentient: 0.33 }`.
- Proposed correction: F +0.33 per mod at rank 10 (0.03·(r + 1)); two-piece F +0.4125 per mod as default for both sets,
  marked UNVERIFIED (for Kinbound only the inspiration supports +0.4125; the page's ×1.70 means +0.35 per mod if it is the total
  and +0.70 per mod if it is per mod, so make the value a user override until test 6 is done); delete "rank 5: +0.75 alone"; add the Kinbound set to §9 (A 2.20 to 2.75, FR 1.32 to 1.65).
- Confidence: high that +0.75 is a misreading; low on the two-piece Sentient value (test 6).
- Verification: corrected (2026-12-28): "+75 %" is the two-piece melee-damage column at rank 5, as claimed, and 09 (line
  614, EC-09-26) already holds the right single-mod values. Single-mod values confirmed in `WFCD74` (×1.03 to ×1.33,
  both sets, `modSetValues` [0.25, 0.5]). The default for the Kinbound pair was stated without its weak support; text
  amended.

### AUD-WB-12 Eleven catalogue mods are Conclave-exclusive, and no rule removes them
- Severity: major
- Kind: flaw
- Spec location: 04 §5.3 (lines 1266-1268, 1295-1296, 1298-1300, 1303); 00 §1.3 puts Conclave out of scope; 09 has no exclusion rule
- Spec says: values for Final Tap, Triple Tap, Measured Burst, Sudden Justice, Gorgon Frenzy, Lie In Wait, Soaring Strike,
  Plan B, Kill Switch, Emergent Aftermath and Secondary Wind as ordinary mods. Explosive Demise is named as out of metric.
- Evidence: each of the eleven pages carries `{{PvPItem}}` and says "Conclave-exclusive". `M:Mods` has
  `Conclave = true` and an `InternalName` under `/PvPMods/` for all of them. The inspiration omits the five I
  checked (Final Tap, Triple Tap, Measured Burst, Kill Switch, Sudden Justice: zero hits). The optimizer would equip them, for
  example Final Tap's +100 % damage on Hind.
- Proposed correction: delete these rows and add a build rule: a mod whose `InternalName` contains `/PvPMods/` is not
  selectable unless it is on the PvE allow list. The list has 23 mods, not two: they carry the same flag and path but their pages have
  no `{{PvPItem}}` and say PvE and Conclave. Damage or timing relevant: Double Tap, Spring-Loaded Broadhead, **Shrapnel Rounds**
  (Marelok, +200 % multishot, −66 % damage; "converted" to PvE in 27.4), Brain Storm (Grakata) and Skull Shots (Viper) (infinite
  ammo on headshot), Focused Acceleration (projectile speed), Tactical Reload, Lock and Load, Eject Magazine (holster reload).
  No damage effect: Directed Convergence, Agile Aim, Snap Shot, Spry Sights, Ambush Optics, Air Recon, Broad Eye, Overview,
  Gun Glide, Double-Barrel Drift, Strafing Slide, Reflex Draw, Twitch, Soft Hands. Section 4, rule D5.
- Confidence: high.
- Verification: corrected (2026-12-28): all eleven pages carry `{{PvPItem}}` and "Conclave-exclusive", and 09 has no
  exclusion rule. The proposed allow list was too short: I checked the page template of all 129 `/PvPMods/` mods and
  found 23 PvE-usable ones; Shrapnel Rounds is a damage mod the short list would have removed. The inspiration does contain one of the
  eleven, Emergent Aftermath (`JS(v5.07)` L2222).

### AUD-WB-13 Primary Compression: outdated rows, missing ammo efficiency, archguns
- Severity: major
- Kind: outdated
- Spec location: 04 §3.1 (lines 803-816); 01 Table 4.8-A (line 369); EC-04-32 (line 2145); 06 E-6.7
- Spec says: Trumna and Trumna Prime "Adds"; attacks marked "Doesn't Work" "get nothing"; "Ammo efficiency +0.055 per metre lost
  is `06`'s".
- Evidence (`W:Primary_Compression`, edited 2026-12-27):
  - Trumna primary and alt-fire, Shedu, and the Bubonico alt-fire are now "0% | Bugged ... recent hotfixes have left it bugged".
  - "Ammo Efficiency is always granted based on radius lost, regardless of how the damage bonus functions." 06 has no
    Compression term: the only hit in that file is EC-06-39, about the damage bucket.
  - `U45`: "Fixed Primary Compression not applying when equipped on Archguns. Also fixed ... weapons with an area of effect
    Alt-Fire (ex: Stahlta and Tenet Tetra)." The table now lists archgun rows (Arbucep, Grattler, Morgha, Kuva Ayanga
    multiplicative; Mausolon additive; Cortege primary none). The page's own note "Archguns, most of which currently gain no
    damage bonus" predates that.
  - "Compression Effectiveness" is **not** a factor on the damage bonus. The page defines it as "how much bigger or smaller
    Compression considers the radius to be, compared to how big it 'should' be". The bonus is 80 % per metre of the radius
    Compression *reads* (column "Base Radius") on every row with values except Battacor. Simulor "always uses 5m base radial, rather
    than changing with orb count" (100 / 83 / 71 / 63 / 56 % = 5/5, 5/6, 5/7, 5/8, 5/9), so its bonus stays +400 % at any multishot.
    Sporothrix with Volatile Variant "ignores ... +radius bonus" (33 % = 2/6 on the Coda variant), so it stays +136 % / +160 %.
    Quanta reads the 0.5 m cube (8 % = 0.5/6.0) and gives +40 %. Vectis Incarnon reads the embed (0.1 m on the page, 0.15 m in
    `M:Weapons`) and gives +8 %. Mausolon's 444 % is 8.0/1.8: it reads the alt-fire radius. The spec's `R_mod·eff_a` (04 lines 803,
    809) gives Quanta 0.8 × 0.5 × 0.08 = +3.2 % instead of +40 %, because `M:Weapons` already lists the 0.5 m cube.
  - "Does not work on Continuous Weapons or beam attacks with an AoE component, e.g. Ignis or Torid's Incarnon Form."
  - Page error: Battacor lists 3.4 m and +208 %; 0.8 × 3.4 gives +272 %. Every other row satisfies 80 % per metre.
- Proposed correction: set Trumna, Shedu and Bubonico to none; add AE = (0.030 + 0.005·r)·0.8·R_mod to 06's ΣAE in every
  attack with a radius, including the no-damage rows (UNVERIFIED for beams: the page also says it "does not work on Continuous Weapons");
  add the archgun rows; replace `R_mod·eff_a` by `R_read`, the modded radius Compression reads: default the attack's own modded radius,
  with a hand table for the exceptions (Mausolon primary while aiming in alt-fire: the alt-fire's 8.0 m; Vectis Incarnon headshot
  explosion: the embed radius; Volatile Variant's +4 m excluded; Simulor 5.0 m whatever the orb count); treat the table as dated data with a per-attack override (section 5).
- Confidence: high on the text; medium on how long the "Bugged" rows stay true.
- Verification: corrected (2026-12-28): bugged rows, ammo-efficiency note, archgun rows, Update 45 lines and the
  Battacor error are as quoted (checked "Max Damage Bonus = 80 % × radius" on every row; `M:Weapons` also has Battacor
  at 3.4 m). The effectiveness reading was wrong and would have cut Simulor from +400 % to +224 % at 5 multishot;
  replaced, and the same error in the spec's E formula is now named. The Trumna, Shedu and Bubonico rows date from 21 to
  27 December.

### AUD-WB-14 Conditional mods and artifacts with weapon damage that no document catalogues
- Severity: major
- Kind: gap
- Spec location: 04 §5.3, §5.8, §5.11. By the exclusion rule (line 1305) the engine leaves these out and lists them in the data-build report.
- Evidence and proposed records:

  | Item | Source | Proposed record |
  |---|---|---|
  | Exploitation (rifle), Death Sender (shotgun), Final Mercy (pistol), U45 | "+300% Weakpoint Damage to enemies open to Mercy Kills"; ranks 150 / 200 / 250 / 300 % (`W:Exploitation`) | `sum_wp_dmg` +3.00 (rank 1.50 + 0.50·r); (a) new trigger `target_mercy_open`. Additivity with Acuity is not stated; the inspiration adds both into one `headshot_mult` sum (`JS(v5.07)` L112-220) |
  | Point Attraction (shotgun), U45 | Void status bubble on weak-point hits | no damage; adds Void to the target's statuses (n) for 2 s |
  | Ambush (Shade) | "+240% Weapon Damage for 3s"; "additive to mods like Serration"; "not a Universal Weapon Bonus" (`W:Ambush`) | A +2.40; (c) |
  | Fired Up (sentinel weapon) | "5% Heat Damage on weapon per hit. Stacks up to 100%. Resets after 5s"; "will combine with elements on the weapon" (`W:Fired_Up`) | E[HEA] combining +0.05 per hit, 20 stacks, 5 s; robotic weapons only |
  | Zid-An Asheir | "6% Status chance for all Warframe weapons for each enemy hit with Tauron Strike, up to 300%", 30 s (`M:Arcane`) | SC_rel +0.06 per hit, cap +3.00; (c); additivity not stated |
  | Zid-An Uskos | up to +250 % Heat on secondaries, "does NOT combine" (`W:Zid-An_Uskos`) | already described in 09 (line 885) and requested in OQ-925; still no row in 04 |
  | Zid-An Haras | 48 % ammo efficiency 30 s after Tauron Strike (`M:Arcane`) | AE +0.48; (c); "additive to other sources of Ammo Efficiency" |
  | Elemental Focus (aura), U45 | "Squad Receives +12% Status Chance" (`M:Mods`) | SC_rel +0.12 per aura ("additive with other status chance mods"; a universal weapon bonus, all weapon types; `W:Elemental_Focus`) |
  | Lohk Canticle (tome) | +30 % fire rate for allies, 15 s on kill | FR +0.30; (c); timing stat |
  | Sensate mods, U45 | "+90% Tau Damage" (120 % archgun) | Tau element; pairing with physical mods belongs to the damage-type auditor |
- Confidence: high that they are missing; buckets as marked.
- Verification: corrected (2026-12-28): every item, value and rank checked on its page, in `M:Mods`, `M:Arcane` or
  `WFCD74`; none is in 04 (Zid-An Uskos only in 09). Fixed: the build reports such lines, it does not drop them
  silently; buckets of Elemental Focus and Zid-An Haras are stated on their pages.

### AUD-WB-15 Which attacks receive an Incarnon perk's flat base damage is never stated
- Severity: major
- Kind: gap
- Spec location: 01 §4.6 (line 286): "Which attacks receive X ... are perk data owned by `04`/`09`"; neither document has the list
- Evidence: exceptions on the pages:

  | Weapon | Statement |
  |---|---|
  | Obex | EVO2 "Bonus base damage does not function." |
  | Destreza | EVO2 "Bonus base damage is not applied to the melee or the spectral rapiers." |
  | Okina | EVO2 gives "base weapon damage instead of base melee damage, which do not affect Okina but do affect the spectral daggers" |
  | Ack & Brunt | spectral axes do not get the +150; "The +150 damage ... is not affected by Stance multipliers" |
  | Ceramic Dagger | spectral daggers do not get +100 / +120, but the +80 of Breacher's Opportunity does apply |
  | Hate | spectral blades do not get the +30 |
  | Stug | the bonus "is only applied once to the embed DoT and explosion, regardless of the number of stacks" |
  | Soma, Strun, Vasto | the bonus is per pellet (Soma form 8 × 12 = +96), as 01 already says |

  The Ack & Brunt stance statement also contradicts 07's Decision that the light multiplier S_j multiplies X (line 807, OQ-725).
- Proposed correction: per-attack `x_applies` flag, default true, with this list as exceptions. Obex and Destreza rest on notes by one
  editor (2026-10-28), so give them a user toggle (section 5). Destreza stays **on** by default: DE's note for 43.0.7 says "Fixed the
  Base Damage added from the Destreza Incarnon's Evolution I and II not being reflected in the Arsenal stats. (This was a UI-only
  issue)", which implies that the damage was applied in missions, and patch notes outrank wiki notes (00 §1.4). Obex has no
  contrary source: off by default, with a warning.
- Confidence: high for Okina, Ack & Brunt, Ceramic Dagger, Hate and Stug; low for Obex and Destreza.
- Verification: corrected (2026-12-28): all eight statements are on the pages. The editor's remark ("probably
  incorrectly added to the table") is about formatting on the Obex page, not doubt about the effect. DE's 43.0.7 note
  contradicts the Destreza claim, so its default was changed to on. The Ack & Brunt stance statement does contradict
  07's OQ-725 Decision; a second weapon should be tested before the Decision is changed for all.

### AUD-WB-16 Felarx's Devastating Attrition is missing
- Severity: major
- Kind: gap
- Spec location: 04 §3.2 (line 837), §5.12 (line 1660)
- Spec says: "Devouring Attrition (Phenmor, Laetum Incarnon)".
- Evidence: `W:Felarx`, EVO5 Devastating Attrition: "50% chance to deal +2000% damage on non-critical hits"; "Affects both
  forms"; "multiplicative to base damage bonuses such as Point Blank, and with Galvanized Savvy". On non-critical hits the
  expected factor is 1 + 0.5 × 20 = 11.
- Proposed correction: add Felarx to both rows and to 02's tier-dependent factor list (line 1092).
- Confidence: high.
- Verification: confirmed (2026-12-28): page text read; no spec document names the perk; 1 + 0.5 × 20 = 11. 01 line 378
  lists Devouring Attrition only and needs the same addition.

### AUD-WB-17 Cascadia Empowered: the page answers the open rules, and one statement is wrong
- Severity: major
- Kind: outdated
- Spec location: 04 §5.4 (line 1353, UNVERIFIED); 02 line 1412 ("flat damage per elemental status")
- Evidence: `W:Cascadia_Empowered`: physical statuses count since 38.0.6 ("Fixed Physical Status types no longer
  triggering"); each proc of a multi-proc hit adds 750, shown as one number; "Not affected by damage, element, physical,
  Galvanized Shot stacks, Synth Charge, or critical mods"; "Affected by faction mods and bonuses once"; "Not affected by Eclipse
  or Garuda's passive"; not affected by falloff; affected by damage vulnerability; triggers on Toxic Lash's Toxin procs, not on
  Xata's Whisper's Void procs; it always hits the centre of the main body, so it uses that part's multiplier and reduction, not
  the struck part's.
- Proposed correction: `750·(1 + F)·V·(type modifier, armor)·Part(body)` per delivered proc of any of the status types except
  Xata's Void; excluded from G_F, G, crit and Φ. Correct 02 line 1412. It also does not trigger on the Cold spores of Dual Coda Torxica. Where the body centre
  overlaps a weak point (Lumbering Fragment), weak-point multipliers do apply. Rank 250 + 100·r (09 agrees).
- Confidence: high.
- Verification: confirmed (2026-12-28): every quote is on the page, including the 38.0.6 fix. That the damage is outside
  *all* of G (not only Eclipse, Garuda and Synth Charge) is an inference. Two details added.

### AUD-WB-18 Cascadia Flare gains one stack per damage instance; buffs shared between weapons
- Severity: minor
- Kind: ambiguity
- Spec location: 04 §5.4 (lines 1328-1330, 1350), §4.1 "Hit units"
- Spec says: "on Heat status from any source" with no unit.
- Evidence: `W:Cascadia_Flare`: "Only one stack can be added per damage instance; applying multiple Heat status effects ... in a
  single hit will not generate multiple stacks." `W:Primary_Frostbite`, `W:Primary_Blight`, `W:Conjunction_Voltage` and
  `W:Cascadia_Flare` say weapons with the same arcane "will all share the same buff", while `W:Primary_Merciless`,
  `W:Secondary_Surge` and `W:Secondary_Enervate` (since U42) track stacks per weapon.
- Proposed correction: `hit_unit` = instance for Flare. Add a field `stack_scope` (`weapon` or `loadout`). It matters only when an
  exalted weapon or archgun carries the same arcane.
- Confidence: high for Flare; UNVERIFIED whether the one-stack rule holds for Frostbite, Blight and Voltage.
- Verification: confirmed (2026-12-28): quotes found on all seven pages (Enervate: patch note).

### AUD-WB-19 Eximus Advantage triggers on weak points, Dreadful Killshot reads current health
- Severity: minor
- Kind: flaw
- Spec location: 04 §5.3 (lines 1265, 1270)
- Spec says: Eximus Advantage `on_headshot`; Dreadful Killshot uses maximum health (Decision).
- Evidence: `W:Eximus_Advantage`: "Despite the description specifying headshots, the effect can be triggered on weak-point hits";
  "additively with base damage bonuses like Hornet Strike". `W:Dreadful_Killshot`: "Buff is based on current health, including
  bonuses, not maximum health"; "rounded down to the nearest multiple of 20%"; "Both ... bonuses are additive".
- Proposed correction: trigger `on_weak_point_hit` on an Eximus; health input labelled current health, whole steps kept.
- Confidence: high for the first; medium for the second (the page was edited anonymously on 2026-11-28).
- Verification: confirmed (2026-12-28): both pages read.

### AUD-WB-20 Primary Bulwark's rate per armor point depends on rank
- Severity: minor
- Kind: flaw
- Spec location: 09 X-RANK (Primary Bulwark row): "rate 0.01 per armor point constant", cap 2.50 + 0.50·r
- Evidence: `W:Primary_Bulwark` table: 0.5 % per armor at rank 0 to 1 % at rank 5; "Damage bonus reaches its cap at 1500 armor for
  all ranks"; "Damage bonus per rank is rounded to the nearest percent in the UI", which explains the constant 1 % in the
  export text. At rank 0 and 1,300 armor: spec +3.00 capped to +2.50; page +1.50.
- Proposed correction: rate 0.005 + 0.001·r.
- Confidence: high.
- Verification: confirmed (2026-12-28): rank table, formula and bug note read; (1,300 − 1,000) × 0.5 % = +1.50.

### AUD-WB-21 Melee Exposure's stack count holds only at rank 5
- Severity: minor
- Kind: ambiguity
- Spec location: 04 §5.4 (line 1359): "+0.60 per stack × 4 (+2.40)"
- Evidence: `W:Melee_Exposure` rank table: 10 % per cast at rank 0, limit 240 % at every rank, so 24 casts, not 4.
- Proposed correction: store the cap +2.40, not the count; value 0.10·(r + 1); stacks expire together ("all will expire at once").
- Confidence: high.
- Verification: confirmed (2026-12-28): limit 240 % at every rank in the table.

### AUD-WB-22 UNVERIFIED items the current pages settle
- Severity: minor
- Kind: outdated
- Spec location: as listed

  | Item (spec line) | Now sourced |
  |---|---|
  | Primary Crux timer (04 line 1035) | "'''All''' stacks are lost when the buff's duration expires" (`W:Primary_Crux`) |
  | Conjunction Voltage timer (1035) | "all stacks are removed" (`W:Conjunction_Voltage`); procs from any source count, even while holstered (row 1330 does not say so) |
  | Split Flights timer (1035) | "Stacks expire all at once after 2 seconds without a hit" (`W:Split_Flights`) |
  | Pain Points timer (1274) | "all stacks expiring once the most recent one expires"; "additive with Pistol Acuity" (`W:Pain_Points`) |
  | Sentient Surge maximum (1273) | "up to 240% each", additive, so 4 tendrils (`W:Sentient_Surge`) |
  | Unseen Dread bucket (1281) | "additive with other crit damage mods" (`W:Unseen_Dread`) |
  | Incarnon form +100 % Melee Damage (07 OQ-720) | "additive with other bonus damage sources like Pressure Point" (`W:Skana_Incarnon_Genesis`) |
  | Cross-stat perks (02 OQ-220) | five perks: Dera High Ground, Destreza Decisive Stature, Cestra and Sicarus Wiseman's Regard, Vectis Survivor's Edge. For Sicarus the crit chance read includes Galvanized Crosshairs, Outburst, Overcharge, Avenger, Enervate and Covenant's base value; it excludes King's Gambit, Cascadia Accuracy, Crystallize and Shadow Haze (`W:Sicarus_Incarnon_Genesis`) |
  | Tek zone uptime (2051) | with 4 pieces "roughly 10s uptime followed by 5s downtime" (`W:Tek_Set`), so u ≈ 0.67 |
  | Exodia Force on the struck target (1364) | blast centred on the player, 100 % falloff over 6 m, cannot crit or proc, scales with `1 + (M − 1)/4` (`W:Exodia_Force`) |
- Proposed correction: replace the UNVERIFIED marks and close the questions.
- Confidence: high.
- Verification: confirmed (2026-12-28): all ten rows read on their pages.

### AUD-WB-23 Gladiator set: the wiki table changed on 2026-12-23; keep the spec
- Severity: minor
- Kind: contradiction
- Spec location: 04 §9 (line 2047), E-4.19
- Spec says: `+0.10·N·(M(c) − 1)`, "110 = 10 × 11 at 12×".
- Evidence: an anonymous edit of `W:Gladiator_Set` (2026-12-23T17:40:04Z) changed the 12× column from 110 % … 660 % to
  120 % … 720 %. The revision of 2026-01-16 still shows 110 %. No update note supports a change. The same page says the bonus stacks with
  Blood Rush for "+100% Melee Critical Chance per combo multiplier", and `W:Blood_Rush` states the (M − 1) form.
- Proposed correction: none. Cite the 2026-01-16 revision and record the contradiction so that a later sync does not adopt the edit.
- Confidence: medium; test 7.
- Verification: confirmed (2026-12-28): revision 2723069 shows 110 to 660 %, the live page 120 to 720 %; Blood Rush uses
  (M − 1).

### AUD-WB-24 Perks that change reload, magazine or ammo use are only partly listed (added by verifier)
- Severity: minor
- Kind: gap
- Spec location: 04 §5.12; section 3.2 of this file
- Evidence: section 3.2 lists some ammo-efficiency and reload perks (Crimson Overture, Daring Reverie, Ready Retaliation) but not
  the others on the same pages. They change sustained DPS, not the damage of a hit:

  | Weapon | Perk | Effect | Class, trigger |
  |---|---|---|---|
  | Lato | Marksman's Gain | AE +0.50, 6 s, refreshes; not in Incarnon form | (b) on_headshot, p 0.20 |
  | Lex | Trusty Sidearm | AE +0.60 | (c) channelled ability active |
  | Bronco | Enough for Everyone | AE +0.75 | (c) 6 enemies within 6 m |
  | Felarx | Ruptured Plentitude / Agile Executor | AE +0.70, 20 s / AE +0.50; not in Incarnon form | (c) punch through 3 enemies / (c) aim gliding or sliding |
  | Laetum | Reaper's Plenty / Feather of Justice | AE +0.40, 6 s / AE +0.60; not in Incarnon form | (b) on_headshot / (c) aim gliding or sliding |
  | Laetum | Lethal Rearmament | RL +0.30 per stack, 12 s, 3 stacks, shared_lose_one | (b) on_headshot |
  | Vasto | Reaper's Plenty | infinite ammo 2 s; not in Incarnon form | (b) on_headshot |
  | Atomos, Gorgon, Stug | Resonant Restore | base magazine +5 × 7, +15 × 3, +10 × 3 | (b) on_reload_from_empty |
  | Thalys | Raging Drift | AS +0.80 | (c) while sliding |

  Two more are damage relevant: Ruvox Permanent Perforation ("Enemies suffer 5 Puncture Status while impaled", so flat crit chance
  through 03) and Thalys Chain Shatter (heavy attacks detonate shards for "200% of Thalys's base damage").
- Proposed correction: add these rows to the perk catalogue. Not exhaustive for combo and heavy-efficiency perks.
- Confidence: high on values (perk tables read).
- Verification: added by the verifier (2026-12-28).

## 3. Per-weapon and per-attack exceptions

### 3.1 Exceptions to a bonus's normal reach

| Weapon / attack | Behaviour | Source | Detectable from data? | In the spec today? | Verdict |
|---|---|---|---|---|---|
| Ack & Brunt "Spectral Axe", Ceramic Dagger and Okina "Spectral Dagger", Hate "Spectral Blade", and their "... Explosion" children | universal weapon damage only; no melee damage mods | Genesis pages, EVO1 notes | yes: `AttackName` starts with "Spectral" (`M:Weapons`); four melee weapons, five records | wrong or missing, 04 §3.4 (AUD-WB-04) | confirmed |
| Same four, explosion child | no Condition Overload | same | child of the above with `ShotType` AoE | check with the CO auditor | confirmed |
| Obex, Okina (melee hits); Destreza disputed | EVO2 flat damage has no effect | Genesis pages; DE's 43.0.7 note contradicts Destreza | no; hand list | no (AUD-WB-15) | corrected |
| Stug | EVO2 flat damage added once whatever the stack count | `W:Stug_Incarnon_Genesis` | no | no | confirmed |
| Trumna, Shedu, Bubonico alt-fire | Primary Compression currently does nothing | `W:Primary_Compression` | no; a bug | Trumna wrong, the others not named | confirmed |
| Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot | Compression reads a radius other than the full explosion: 0.5 m, about 0.1 m, without the +4 m, 5.0 m whatever the orb count | same | no | wrong: `R_mod·eff_a` (AUD-WB-13) | corrected |
| Mausolon primary while aiming during alt-fire | reads the alt-fire radius 8.0 m instead of 1.8 m (444 %) | same | no | yes, 04 §3.1 | confirmed |
| Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie | Compression gives no damage (it still gives ammo efficiency) | same | partly, rule D1 | "Doesn't Work" rows via import | confirmed |
| Archguns | Primary Darkshot cannot be equipped; Shotgun Chipflip can be equipped but never triggers; Shotgun Vendetta only on Corvas and Mandonel | arcane pages | `Slot` / file `archwing` | no | confirmed |
| Fulmin, EFV-5 Jupiter | cannot equip Shotgun Chipflip despite a shotgun mode | `W:Shotgun_Chipflip` | `Class` ≠ Shotgun | no | confirmed |
| Phantasma alt-fire sparks, Coda Bassocyst mites | cannot trigger Chipflip | same | no | no | confirmed |
| Astilla | direct hit and explosion count as two hits for Chipflip | same | no | no | confirmed |
| Sporelacer bounces | count as one hit for Chipflip | same | no | no | confirmed |
| Battery weapons, bows | Primary Plated Round never triggers | `W:Primary_Plated_Round` | battery `ReloadStyle` / no reload | partly (EC-04-87 covers Incarnon transformation) | confirmed |
| Incarnon forms | no Synth Charge; no magazine, reload or ammo-efficiency perks; Vectis form has no Primed Chamber since 43.5 | `W:Synth_Charge`, Genesis pages, `W:Primed_Chamber` | `AttackName` contains "Incarnon Form" | yes, 04 §3.2, 06 | confirmed |
| Zymos homing spores | absolute crit bonuses such as Enervate "applied twice" | `W:Secondary_Enervate` §Tips | no | no | confirmed |
| Riot-848 reload recall | no Synth Charge, although Cantare's recall has it | `W:Synth_Charge` | no | no | confirmed |
| Exalted secondaries | do not get Secondary Outburst or Eximus Advantage from the normal secondary | arcane and mod pages | exalted `Class` | general rule only | confirmed |
| Shadow Clones and other non-channelled exalted melee | Melee Careen "does absolutely nothing" | `W:Melee_Careen` §Bugs | hand list | no | confirmed |
| Hildryn, Lavos | Primary Overcharge has no effect (no energy) | `W:Primary_Overcharge` | warframe identity | no | confirmed |
| Strun, Boar, Ballistica Prime | separate base status bonus for the Incarnon form (for example Strun Prime +11.3 % per pellet, +136 % in form) | Genesis pages | page has two values | yes, 02 line 680 for Strun and Boar | confirmed |
| Kunai form, Vasto form, Felarx | base status bonus divided by the innate multishot (2, 6, 4) | Genesis pages, `W:Felarx` | no: Lato's page has no such note | no | confirmed |

Verifier, 2026-12-28: each row was compared with the quoted page. Extra: the Boar Incarnon form does trigger Shotgun Chipflip
although it is a beam (`W:Boar_Incarnon_Genesis` line 115), and so do all beam shotguns (`W:Shotgun_Chipflip`).

### 3.2 Incarnon perks that need a condition, a special bucket or an attack filter

Values from the perk table of each `W:<Weapon>_Incarnon_Genesis` page or of the native weapon page, fetched 2026-12-28. "Increase Base Damage by +Y" is
read as X, "+n% Multishot" as MS, "+n Base Multishot" as MS0+, "+X% Damage" as A only where the page says additive. Channelled
abilities must be draining energy to count (`W:Braton_Incarnon_Genesis`). "In spec" is stated only where a document already has
the perk. Unconditional perks that follow a default rule ("Increase Base Critical Chance by +X" and so on) are left out.

| Weapon family | Perk (evolution) | Class, trigger | Bucket, value (order: base / variants of the page) | Notes |
|---|---|---|---|---|
| Angstrum | Haven Foray (2) | (c) while_overshields | X +50 (on top of the unconditional X +50) | same perk name: Furis +30, Lato +40/+40/+34 |
| Angstrum | Paladin Virtue (2) | (c) energy_max > 700 | CDM0+ +0.5 | – |
| Atomos | Paladin Virtue (2) | (c) energy_max > 700 | CDM0+ +1.0 | value differs from Angstrum |
| Atomos, Gorgon, Lex | Hoplite Virtue (2) | (c) on_shield_break (own shields), 8 s | X +30; +13/+8/+8; +80 | Lex is the only one the spec names |
| Ballistica | Headcracker (2) | (b) on_headshot, p 0.5, 4 s, 10 stacks | FR +0.075 per stack | timing stat |
| Ballistica | Prolific Perforation (2) | (c) on_punch_through_hit, 3 s, 8 stacks | CC_rel +0.10 per stack | "additive to ... Pistol Gambit"; multi-target trigger |
| Boar | Reified Bane (2) | (b) on_reload_from_empty, no timer, lost on a reload that starts with rounds left | X +14 | the game UI says +10 |
| Lato | Reified Bane (2) | as Boar | X +30/+30/+24 | kept through Incarnon transformation |
| Boar, Burston, Lex, Miter, Phenmor, Sybaris | Ready Retaliation (3) | (b) on_reload_from_empty | RL +1.00 (Sybaris +0.60) | Boar: from the second reload on; Dual Toxocyst has the same perk and it "Currently does not work" |
| Boltor, Dera | Crimson Overture (2) | (c) on_kill, 5 s, 3 stacks | AE +0.25 per stack | not in Incarnon form (AE = 0 there) |
| Braton | Daring Reverie (2) | (c) while a channelled ability drains energy | X +30/+22/+34/+38 (base/Mk1/Vandal/Prime), AE +0.50 | – |
| Braton | Munitions Grit (2) | multishot-generated pellets | G 1 + 0.60/0.48/0.58/0.54; MS +0.20 unconditional | G part is in spec §3.2; MS +0.20 is not |
| Bronco, Gammacor | Infused Shots (2) | (c) per 50 energy spent, 10 s, 4 stacks, shared_lose_all | X +10/+9; +5 per stack | Gammacor: "All stacks are removed after the most recent one expires" |
| Bronco | Rain of Lead (4) | none | MS0+ +2 | – |
| Burston | Forceful Finality (2) | last burst of the magazine, schedule-driven | MS0+ +5 | "added before mods"; not in Incarnon form |
| Burston, Sybaris | Reaver's Rapture (4) | (b) every bullet of a burst hits; reset on reload | A +0.20 per stack, 5 stacks (Burston), 4 (Sybaris) | "additive with base damage mods such as Serration"; Burston cannot stack it in Incarnon form |
| Burston | Fatal Affliction (4) | (a) | C +0.40·n | CO family; missing from spec 04 §2.1 (AUD-WB-05) |
| Cestra | Incarnon Form (1) | (b) while_firing | CC_rel ramps to +2.00 | "additive to Pistol Gambit" |
| Cestra | Steadfast Grit (2) | (c) on_shield_break or own overguard break, 6 s | "x3 Critical Damage": bucket not stated | OQ, section 6 test 5 |
| Cestra | Fortress Salvo (2) | (c) armor > 450 | MS +0.80 | Boar, Burston, Soma use the same name for punch through |
| Cestra, Sicarus | Wiseman's Regard (4) | cross-stat | SC0+ = min(0.40, 0.30·CC) | – |
| Vectis | Survivor's Edge (4) | cross-stat | SC0+ = min(0.40, 0.30·CC) | elsewhere this name is CC0+ and SC0+ |
| Dera | High Ground (4) | cross-stat | CC0+ = min(0.35, 0.25·SC) | – |
| Destreza | Decisive Stature (4) | cross-stat | CC0+ = min(0.35, 0.25·SC) | – |
| Dera | Paragon Essence (2) | (b) on_status, 5 s, 6 stacks | FR +0.05 per stack | – |
| Despair | Stalker's Vendetta (2) | loadout: Dread and Hate equipped | G ×2.00 on multishot-generated pellets; MS +0.30 | Arsenal shows 60 % for the form; "Actual bonus remains 30%" |
| Dread | Stalker's Resentment (2) | loadout: Hate and Despair equipped; (b) on_hit, 5 stacks, reset on miss | X +10 and FR +0.10 per stack | – |
| Dual Toxocyst | Carnage Reign (2) | (a), hidden condition maximum energy ≥ 200 | C +0.33·n | hidden condition not in spec §2.1 |
| Dual Toxocyst | Fevered Frenzy (2) | (c) on_ability_cast, no timer, 20 stacks | MS +0.05 per stack (+1.00) | – |
| Dual Toxocyst | Neurotoxin (4) | (b) on_headshot, 3 s | E[TOX] +0.70 (combining: not stated) | contradicts 01 §4.10.1 (AUD-WB-05) |
| Furis | Stormburst (2) | (a)+(b) hit on a target with Electricity, 2 s, 3 stacks | MS +0.40 per stack (relative or flat not stated) | – |
| Furis | Headcracker (4) | (b) on_headshot, p 0.5, 2 s, 10 stacks | FR +0.05 per stack | – |
| Gammacor, Kunai | Sage's Resolve (2) | (c) channelled ability active | MS +0.25; +1.00 | – |
| Kunai, Lato, Vasto | Deathtrap Trigger (4; Vasto 2) | (c) on_equip from primary, 4 s (Vasto 3 s) | CC0+ +0.40/0.42; +0.50/0.38/0.30; +0.30 and CDM0+ +1.4/1.0; +3.2/2.6/2.3; +2.2/0.8 | on Cestra, Dera and Stug the same name is unconditional; the Arsenal shows Kunai's as permanent |
| Kunai | Accelerating Volley (4) | (b) on_fire, 0.5 s, 5 stacks | FR +0.20 per stack | – |
| Latron | Riddled Target (2) | (b) on_status(PUN), 8 s, 4 stacks | MS +0.25 per stack | – |
| Latron | Swift Punishment (2) | (a) and sprint speed ≥ 1.1 (the text says 1.2) | C +0.30·n | the speed condition is not in spec §2.1 |
| Latron | Flensing Spikes (4) | (a) Puncture stacks on the target | armor strip 0.20 per stack (full at 5) | no spec document mentions it; no effect on Archons |
| Latron, Vectis | Deadhead (4) | none | ΣHS +1.00; +0.25 | not the arcane of the same name |
| Lex | Executioner's Dawn (4) | on_equip, 4 s | none: "Does not work" | engine value 0 |
| Miter | Swift Sawblades (2) | (c) channelled ability active | FR +0.70 | – |
| Miter | Plentiful Mayhem (2) | multishot-generated pellets | flat +20 "not affected by base damage mods", but scaled by physical and elemental mods and crits | no spec stage holds a post-A flat (01 OQ-120); Torid's perk of the same name is ×1.60 |
| Paris | Deadly Pace (2) | (c) sprint speed ≥ 1.1 (the text says 1.2) | FR +0.80, not doubled for bows | – |
| Paris | Guardian's Might (2) | (c) while_overshields | X +52/+40/+74 | – |
| Paris | Ardent Trigger (3) | (c) on_punch_through_hit, 6 s | FR +0.40, not doubled for bows | – |
| Paris | Vicious Promise (4) | (a) target undamaged (health and shield; overguard damage does not count) | CC0+ +0.40 and CDM0+ +2.0 | on one target only the hits before the first health or shield damage |
| Paris | Striking Succession (4) | (b) on_hit, 3 s, 4 stacks, shared_lose_one | X +15 per stack | – |
| Sicarus | Feigned Retreat (2) | (a) target_health_below(0.5) | CO-like +0.40: "additive with ... Hornet Strike but does not take into account the Base Damage increase from this perk" | missing from spec §2.1 |
| Sicarus | King's Gambit (2) | gate weak point / body | ΣCC_WP +1.50; body hits CC ×0 | "multiplicative with all sources of Critical Chance"; exception Crystallize |
| Soma | Fresh Havoc (4) | (b) on_reload_from_empty, no timer, 2 stacks | X +6 per stack, per pellet | – |
| Stug, Sybaris | Blazing Barrel (2) | (b) on_fire, 10 stacks, reset on reload | MS +0.05 per stack (+0.50) | Strun's perk of the same name is MS0+ +0.05, 5 stacks |
| Stug, Sybaris | Elemental Dominance (4) | Incarnon form doubles it | SC0+ +0.20 (form +0.40); +0.15/0.15/0.08 (form +0.30, Prime +0.23 by bug) | – |
| Sybaris | Well Rehearsed (2) | (b) consecutive weak-point hits, 3 stacks, reset by a body shot, a reload or a Blast detonation | X +5 per stack | – |
| Torid | Final Fusillade (2) | last shot of the magazine | MS +3 | in the spec (OQ-230) |
| Vasto | Lone Gun (2) | loadout: no primary equipped | X +40, magazine +14 | – |
| Vectis | Lone Enforcer (2) | (c) no enemy within 5 m | MS +0.25 | on a single target: T-27 distance > 5 m |
| Zylok | Precision's Payoff (2) | (b) both shots of a duplex pair hit the head, 3 stacks | X +20 per stack | lost on reload and on entering the form |
| Zylok | Mauler's Magazine (2) | (b) on_reload_from_empty, 2 stacks, lost on a partial reload | CDM0+ +1.0 per stack | – |
| Felarx | Devastating Attrition (5) | (b) k = 0, p 0.50 | G ×21 | as Devouring Attrition; the spec names only Phenmor and Laetum |
| Felarx | Mounting Momentum (3) | (b) per shell reloaded, 99 stacks, reset at the next reload | FR +0.10 per stack | kept in Incarnon form |
| Felarx | Brutal Edge, Racking Wrath (4) | none | CC_abs +0.10 / −0.10; SC_abs +0.10/4 and +0.20/4 per pellet | "divided by the base multishot of 4" |
| Laetum | Caput Mortuum (4) | none | ΣHS +0.50 | in 02 |
| Onos | Sequential Skullbuster (5) | (b) consecutive weak-point hits, 4 stacks | ΣHS +0.30 per stack | "does not affect Incarnon mode" |
| Onos | Impaler's Ferocity (5) | (c) on_punch_through_hit, 10 s | A +2.00 | "additive to other base damage mods" |
| Onos | Devastation Cascade (5) | (b) hits of the held beam and its DoT ticks, 50 stacks | CC_rel and CD_rel +0.05 per stack (+2.50) on the charged blast only | per-attack filter needed |
| Anku, Magistar | Edge of Justice (2) | melee held, not quick melee | AS +0.40 | – |
| Bo, Furax, Magistar | Flashing Bleed (4) | (b) on_status(IMP) | forced SLA with p 0.40 / 0.40 / 0.50 | belongs to 02 E-2.15; whether the fire-rate doubling applies is not stated |
| Ceramic Dagger | Breacher's Opportunity (2) | (c) on_shield_break, 8 s | X +80 | does reach the spectral daggers, unlike the +120 |
| Ceramic Dagger, Sibear | Red Right Hand (4) | first attack of a quick melee | CDM0+ +2.0 | Ceramic: "only one of the two spectral daggers", not the explosions |
| Destreza | Incarnon Form (1) | (c) per heavy-attack kill | sum_phys[PUN] +0.10 per kill, cap +3.00 | – |
| Destreza | Piercing Stature (2) | (b) on_status(PUN), 6 s, 5 stacks, independent timers | SC_rel +0.20 per stack | – |
| Dual Ichor | Ronin's Rush (2) | (b) last hit of the neutral combo, 33 s | AS +0.30 | – |
| Furax | Kill Joy (2) | (c) enemies within 6 m, 5 stacks | AS +0.10 per stack | – |
| Furax | Kinetic Killer (4) | slide flag, also on heavies and heavy slams while sliding | CDM0 is set to 4.0 | a "set", not an addition |
| Nami Solo | Brigand's Frenzy (2) | (c) on_equip, 4 s | AS +0.30 | – |
| Obex | Armored Finisher (2) | (c) armor > 450 | finisher factor +0.80 | – |
| Obex | Critical Coefficient (4) | Incarnon form doubles it | CDM0+ +0.6 (form +1.2) | – |
| Okina | Synergist Surety (2) | (b) on_crit, 10 s, 5 stacks, shared_lose_one | A_sd +0.08 / +0.06 per stack | – |
| Sibear | Thane's Wrath (2) | (c) armor > 450 | X +40 | – |
| Innodem | Swooping Lunge (4) | (c) airborne melee kill, 10 s, 3 stacks | A +0.50 per stack | "Stacks additively with Pressure Point" |
| Ruvox | Incarnon Form (1) | form | 100 % of Impact damage becomes Puncture; attack speed ×0.65 | "multiplicative to all other attack speed buffs"; contradicts D-009 |
| Ruvox | Lethal Impetus (2) | (c) on_kill, 15 s, 3 stacks | AS +0.15 per stack | – |
| Ruvox | Vulnerability Serum (5) | (a) target impaled | SC +0.35 flat after every multiplier, any damage source | target-side term outside 02 E-2.11's M_sc |
| Thalys | Void Splinters (5) | weak-spot (shard) hits | CC_rel +1.00 | – |

Perks of this kind that the spec already holds and that the pages confirm: Braton and Furis Prelude of Might (thresholds 50 % and
40 %), Strun Blazing Barrel, Torid Plentiful Mayhem and Final Fusillade, Phenmor and Laetum Devouring Attrition, Laetum
Overwhelming Attrition, Phenmor Spiteful Defilement and Lingering Judgement, Kunai Swift Conclusion, Dread Hitman's Opportunity.

Verifier, 2026-12-28: all 84 rows confirmed against the perk tables (values, stacks, durations, variant order). Buckets that the page does not
state stay inferences: Cestra Steadfast Grit, Furis Stormburst, Dual Toxocyst Neurotoxin. Three notes to carry over: Thalys Void Splinters also
halves shard damage ("Shard damage is reduced by -50%"); Vectis Survivor's Edge ignores Primary Acuity's crit chance but counts
Galvanized Scope; Phenmor's Ready Retaliation lasts 6 seconds. Omitted perks are in AUD-WB-24.

## 4. Detection patterns

Precedence: a user override first, then a hand-listed exception, then the rules below, then the spec default.

| Rule | Predicate over data | Behaviour | Coverage | Where it is wrong | Verdict |
|---|---|---|---|---|---|
| D1 Compression bucket | primary or archgun attack with an `AoE` child; take the parent's `ShotType` (`AttackParentIndex`) | parent `Projectile` → multiplicative (G_F); parent `Hit-Scan` → additive (A); trigger Held or no AoE child → none | 102 weapon records in the primary and archwing files have an AoE attack. Of the page's 48 multiplicative and 8 additive rows, 42 and 8 have a parent with a recorded `ShotType`, and all 50 match | says "multiplicative" for projectile parents that give nothing: Ferrox throw field, Enkaus, Larkspur (Atmosphere), Bramma, Zarr and Phantasma bomblets, Mutalist Cernos cloud, Proboscis Cernos appendages, Shedu, Bubonico; says "additive" for bugged Trumna. Vectis form gets the bucket right but not the radius read (embed, not the 6.7 m headshot explosion). No answer where `ShotType` is absent (Cortege, Morgha alt), where there is no AoE child (Komorex, Panthera) or for modular kitguns | confirmed: 102 records, 48 and 8 rows recounted; parents of about 40 listed weapons read |
| D2 Spectral projectiles | melee weapon, `AttackName` starts with "Spectral" | `universal_only`; CO only on the direct hit | 4 weapon families | Destreza's rapiers and Innodem's projectile are not separate records with that name; the Destreza page says melee mods do apply | confirmed: 5 records with that prefix pair |
| D3 Conditional line | description line matches the trigger wording of 04 line 1305, or follows a header line ending in ":" | needs a catalogue entry | 173 uncatalogued mods match a wide word filter; most are reload, companion, augment or utility lines | "Reload Speed" and "Weapon Recoil" match naive filters; use the rule on lines with a damage stat only | principle confirmed; the count of 173 not checked |
| D4 Line to bucket | match the line text ("+X% Damage", "+X% Status Duration"), not the `UpgradeTypes` position | 04 §5.1 table | 574 weapon mods: 430 have equal counts of lines and entries, 80 differ, 64 have no entry | "Damage" inside "+X% Critical Damage", "Weak Point Damage", "Status Damage", "Tau Damage": match the longest stat name first | confirmed (recount 427 / 77 / 53 with a slightly narrower class list); `pipeline.md` §6.2 already works this way |
| D5 Conclave-only | `InternalName` contains `/PvPMods/` | not selectable in PvE | 129 mods, all with `Conclave = true` | 23 of the 129 are PvE-usable (list in AUD-WB-12, Shrapnel Rounds, Double Tap and Spring-Loaded Broadhead among them); build the allow list from "page lacks `{{PvPItem}}`". The stance Noble Cadence also lacks the template but is Conclave-exclusive. `Conclave = true` alone also marks 26 mods outside that path | corrected: allow list |
| D6 Perk identity | key (weapon line, evolution, perk name) | – | 53 lines | the name alone is ambiguous: Blazing Barrel (Strun base multishot, Stug and Sybaris +5 %), Fortress Salvo (Cestra multishot, others punch through), Plentiful Mayhem (Torid ×1.60, Miter flat +20), Survivor's Edge (Vectis cross-stat; Phenmor absolute after mods; others base), Paladin Virtue (+0.5 / +1.0), Absolute Valor (Dual Ichor status, others crit), Critical Parallel (Miter status, others crit damage), Deathtrap Trigger (timed or permanent) | confirmed: every named collision read |
| D7 Native against Genesis stat lines | native weapon page says "+X% Critical Chance", Genesis page says "Increase Base Critical Chance by +X" | native: absolute after mods; Genesis: before mods | 4 native guns (Felarx, Laetum, Phenmor, Onos), 45 Genesis lines | none found; Felarx also divides its status value by 4 | confirmed for the 4 guns ("added after mods as a flat value") |
| D8 Arcane scope | `M:Arcane.Type` | Primary, Secondary, Melee, Bow, Shotgun, Zaw, Kitgun | 67 arcanes | **Shotgun Chipflip has `Type` "Primary"** in `M:Arcane` and "Primary Arcane" in `WFCD74`, so the rule would offer it on rifles: hand-tag it as shotgun only (its page and the inspiration agree). Akimbo Slip Shot has `Type` "Secondary". Dual-pistol, archgun and exalted exceptions are prose only | corrected: Chipflip |

## 5. Toggle candidates

T-02 (conditions) already covers most of what the user must assume: whether stacks are held, kill triggers, aiming (with T-38) and
uptimes `u_e` and stack counts `m_e` per effect. The effects below need more, either because the game applies them
inconsistently or because the condition is about the loadout.

| Toggle | Scope | Default | How to set it automatically |
|---|---|---|---|
| Compression mode: `multiplicative` / `additive` / `none`, plus the radius it reads (metres) | per attack | hand table row; else rule D1 | D1 from `AttackParentIndex` and `ShotType`; show "table", "rule" or "user" as the origin so a user can correct a bugged weapon after a hotfix |
| Perk flat damage applies (X on / off) | per attack | on; off for the spectral projectiles of Ack & Brunt, Ceramic Dagger (except the +80) and Hate, and for Okina melee hits; on for Okina's daggers; off for Obex with a warning; on for Destreza (AUD-WB-15) | exception list of AUD-WB-15 |
| Player state panel: energy (current, maximum), shields, overshields, overguard, armor, current health, sprint speed, invisible, channelled ability draining, airborne | global, class (c) | taken from the selected warframe where known; otherwise the condition is met under `all_max` | one input drives about 20 items: Bulwark, Overcharge, Retaliation, Dreadful Killshot, Dauntless, Paladin Virtue, Haven Foray, Guardian's Might, Cestra Fortress Salvo, Thane's Wrath, Sage's Resolve, Swift Punishment, Deadly Pace, Darkshot. Overguard and shield break exclude each other in practice, so warn when both are assumed |
| Target health band: undamaged / above 50 % / below 50 % / open to Mercy | global, class (a) | `all_max`: every threshold true, but undamaged and below 50 % cannot both hold | derive from the TTK pass in `layered`; Vicious Promise only for hits before the first health damage |
| Loadout conditions: Dread, Hate and Despair together; no primary equipped; melee held or quick melee; equip-from-primary window | global | off | from the loadout if the app has one; else a checkbox beside the perk. T-02 `all_max` should not switch these on by itself, because they describe a different loadout, not an uptime |
| Punch-through and multi-enemy triggers (Prolific Perforation, Ardent Trigger, Impaler's Ferocity, Kill Joy, Critical Mutation) | per effect | on under `all_max`, off under `simulated` on a single target | trigger class "needs a second enemy" in the catalogue |
| Chipflip pellet source: weak-point buff and body buff separately | per weapon | both on if the attack's hits per shot ≥ 8 − rank; else off | pellets from 02's MS; T-03 decides which of the two a single target can feed; T-41 scales the count |
| Zymos double absolute crit; Mausolon reading 8.0 m; other single-weapon oddities | per attack | page value | hand table |
| "Bug as in game" switch for entries tagged as bugs (Trumna, Obex, Melee Careen on clones, Executioner's Dawn) | global | on (follow the game) | the tag and its date in the catalogue; list entries older than the current hotfix in the data report |

T-02 is enough, with no new control, for: Merciless, Deadhead, Dexterity, Galvanized stacks, Frostbite, Blight, Voltage, Flare,
Crux, Outburst, Kinship, Surge, Animosity, Assimilation, Exposure, Vendetta, Sharpshot, and on-hit, on-crit, on-status and
on-reload perks. All need the `m_e` and `u_e` fields that 04 §4.3 defines.

One conflict to design around: under `all_max`, Shotgun Chipflip's two buffs, King's Gambit against body shots, and
Spiteful Defilement against a target with many statuses can be true together or not depending on the hit location. Gates (04
§4.3) decide this, so model them as gates, not as T-02 conditions.

## 6. Open questions for in-game testing

Simulacrum, unarmored level 30 target unless stated. "H" = hypothesis.

1. **Flux Overdrive.** Flux Rifle, rank 5 Flux Overdrive and one +90 % status mod. Read the arsenal status chance (not firing), then
   count procs per tick over 60 s. H-page: arsenal 0.24 × 3.40 = 81.6 %, mean about 122.7 % (if the swing is linear). H-spec: mean 93.6 %.
2. **Volatile Variant.** Sporothrix with and without the mod. Compare the share of impacts and explosions that proc. H-page: impact 53 %,
   explosion 0.53 × 1.5 = 79.5 %. H-spec: the reverse.
3. **Spectral dagger.** Ceramic Dagger in Incarnon form, no other mods, then with Primed Pressure Point. H-page: the direct dagger
   hit does not change. H-spec: ×(1 + 1.65 + 1)/(1 + 1) = ×1.825 if the form's +100 % applied, ×2.65 if it did not.
4. **Primary Compression.** Trumna primary and alt-fire, aiming against hip fire, rank 5. H-page: same damage. H-spec: A + 0.8 × R_mod.
   Repeat with Shedu. For ammo efficiency, count rounds used over 100 shots with Trumna alt-fire (6 m radius: 0.055 × 4.8 = 26.4 %).
5. **Cestra Steadfast Grit.** Base crit damage D0, one crit damage mod +60 %. After a shield break read the crit damage. H-a (ΣCD_abs +2 or
   +3), H-b (M_cdf ×3), H-c (ΣCD_rel +2). With D0 = 2.0: 3.2 becomes 5.2 or 6.2; 9.6; 7.2.
6. **Kinbound pair vs Sentient.** Unarmored Sentient, Kinbound Hornet Strike and Gunslinger, fixed weapon without crits. Each mod alone gives ×1.33.
   Both together: H-page-notes 1 + 2 × 0.4125 = 1.825 (additive); H-table as a per-mod value 1 + 2 × 0.70 = 2.40; H-table as the total 1.70. Repeat with the
   Sacrificial pair (table ×1.65).
7. **Gladiator.** Weapon with 25 % crit chance, one Gladiator mod, combo 12×: arsenal or stat screen. H-spec 25 % × 2.10 = 52.5 %; H-edit
   25 % × 2.20 = 55 %.
8. **Neurotoxin.** Dual Toxocyst with a Cold mod, headshot, then body shot within 3 s. H-combines: Viral share grows. H-separate: a Toxin
   number or Toxin procs appear.
9. **Secondary Dauntless.** Shotgun sidearm (Bronco) with 300 overguard: overguard lost per shot (18 or 18 × pellets hitting) and damage per pellet
   (+36 before Hornet Strike, or 36 split across pellets).
10. **Exploitation.** Rifle with and without Primary Acuity against a target below its Mercy threshold, weak-point hit. Base weak-point
    bonus 3.50 + 3.00 = +6.50 if additive; (4.50 × 4.00) = ×18 if multiplicative. Also find the health share at which it starts.
11. **Obex and Destreza flat perks.** Obex: base 120, EVO2 on against off. H-page: 120 and 120. H-default: 170.
12. **Compression on archguns.** Mausolon and Grattler on foot after Update 45: damage ratio aiming against hip fire, expected 1 + 7.2 = ×8.2 on
    Grattler (9 m).

UNKNOWN, no source found: whether Melee Careen's ×2.5 applies again to DoT ticks; whether Flashing Bleed's chance doubles below
2.5 attacks per second as Internal Bleeding's does; whether Furis Stormburst's "+0.4 Multishot" is base, relative or final; whether Shotgun
Vendetta is additive with multishot mods; the exact Mercy threshold per enemy for the three new weak-point mods.

## 7. Checked and found correct

- Primary and Secondary Merciless, Deadhead, Dexterity: values, stacks, timers, additive bucket, rank gates.
- Primary Frostbite, Primary Blight, Conjunction Voltage, Cascadia Flare: values, 40 stacks, 12 / 10 s; Frostbite any source, Blight primary only.
- Primary Crux: +0.30 SC and +0.06 AE × 10, 10 s, additive with Rifle Aptitude.
- Primary Bulwark at rank 5: +5.00 cap, additive with Serration.
- Primary Overcharge: 0.35 per energy, cap 3.50, 90 % energy.
- Primary Plated Round: formula and durations; triggers on Incarnon transformation from the base magazine (EC-04-87).
- Primary Compression rank table, 0.8·R_mod form, multiplicative on projectile parents and additive on hitscan parents, position in G_F (`W:Condition_Overload_(Mechanic)` §Math).
- Longbow Sharpshot: +3.00, multiplicative with Serration, omitted from the adding CO term.
- Shotgun Vendetta values and 15 s.
- Secondary Outburst: +0.20 per combo tier, additive, 30 s, non-linear rank table in 09.
- Secondary Kinship: +0.20 per buff per ally, additive.
- Secondary Enervate: absolute +0.10 per hit, reset after rank + 1 big crits, 30 per second cap, hit-unit rules.
- Secondary Surge: 0.5 % per energy after the cast, cap ×8, multiplicative, consumed by the next shot.
- Secondary Encumber 0.24, Secondary Fortifier ×8, Secondary Cryogenic 3 stacks, Secondary Irradiate multi-target only.
- Cascadia Accuracy and Cascadia Overcharge: +3.00, additive.
- Melee Animosity (one stack per input, 10 stacks, heavies), Melee Assimilation (+1.50, additive), Melee Careen (×2.5 vs Frozen), Melee Doughty (formula, cap 50), Melee Duplicate (0.25 + 0.15·r), Melee Retaliation (0.30 per 200, cap 4.20, half for overshields; steps of 200 are whole).
- Galvanized Chamber, Diffusion, Hell, Scope, Crosshairs, Steel, Elementalist, Reflex: values, stacks and timers.
- Argon Scope, Bladed Rounds, Synth Charge, Primed and Charged Chamber (additive with each other, separate factor), Lasting Purity (multiplicative), Deadly Efficiency (additive), Spectral Serration (+3.30).
- Critical Precision, Clip Delegation (per trigger pull), Critical Mutation, Necrophagic Vigor, Exposing Harpoon, Range Advantage: value and additive bucket.
- Leaded Gas: E[GAS] +3.00 with the DoT part through 03 §9.3; the 04 row's "not adopted" note refers only to the inspiration's extra status-damage stat.
- Vigilante set 5 % per piece; Nira's set +1.50 per piece; Tek zone radii and cooldowns; Gladiator (see AUD-WB-23).
- Riven coefficients other than Impact, Puncture and Slash; layout factors L; constant D = 1.2.
- Exodia Triumph, Valor, Brave, Hunt, Might and the Pax and Residual arcanes give no direct weapon damage to the struck target.

## 8. Refuted during verification

No finding was refuted as a whole. These single claims were wrong and have been replaced in place; do not raise them again:

- "Primary Compression effectiveness must multiply the bonus and depend on multishot (Simulor) and Volatile Variant" (AUD-WB-13). The
  percentage compares radii; the damage bonus is 80 % per metre of the radius the arcane reads.
- "Only Double Tap and Spring-Loaded Broadhead are PvE-usable among the `/PvPMods/` mods" (AUD-WB-12, rule D5). There are 23.
- "The importer loses the second line of reworked mods" (AUD-WB-06). `docs/data/pipeline.md` maps lines by text; only 01 R2 needs rewording.
- "Destreza's EVO2 flat damage should default to off" (AUD-WB-15). DE's 43.0.7 note calls the missing number a UI-only issue.
- "`M:Arcane.Type` gives the weapon scope of every arcane" (rule D8). It is wrong for Shotgun Chipflip.
- "Uncatalogued conditional lines are left out silently" (AUD-WB-14). 04 §5.3 requires them in the data-build report.
