Status: cross-checked (2026-12-28, one verifier pass)

# Audit 2026-12-28: game and inspiration changes since the spec baseline

## 1. Scope and method

**Result in one paragraph.** The spec is one mainline update behind. After Hotfix 44.1.4.1 came one mainline update, **Update 45 "Tau" (2026-12-09)**, and Hotfixes 45.0.1 to **45.0.5.1 (2026-12-17)**. No 44.1.5 or 45.0.6 exists on the wiki. Update 45 changed 40 physical-damage mods, riven physical coefficients, the damage-type system (Tau becomes moddable and combines with Impact, Puncture and Slash), two enemy factions, and Primary Compression. It did not change the base damage, crit or status of any existing primary, secondary or arch-gun.

**Sources read**

| Source | What was used |
|---|---|
| `W:Update_45:_Tau` (cache `Update_45:_Tau.wiki`, 4,100 lines) | every patch-note section from 45.0 to 45.0.5.1, read for damage relevance. Line numbers below refer to this file as `U45 L<n>` |
| `W:Update_44:_Iceblade_of_Narin` | the last entry is still 44.1.4 + 4.1; 44.1.5 exists only as a commented-out link (L18) |
| `Module:Version/data` (live, 2026-12-28) | last entries H44.1.4.1, U45, H45.0.1, .2, .2.1, .3, .4, .5, .5.1 |
| Wiki pages of every new or changed mod, arcane, weapon and damage type; faction and Hokra pages | quoted per finding |
| Revision comparison (own script, wiki API) | the 430 `W:` page titles cited in `docs/mechanics/` were checked: **about 143 were edited after 2026-11-23**. Old revision (as of 2026-11-23) and current revision were compared; the CO catalogue and the Primary Compression table were compared row by row |
| Data modules | the weapon and stance modules compared with their revision of 2026-11-23; `Mods`, `Arcane`, `DamageTypes`, `Enemies/data/{fornaxdrowners,sumpdazannah}` read directly |
| WFCD warframe-items | tags `v1.1276.51` (spec) and `v1.1276.74` (latest) compared for weapons, mods, arcanes |
| Inspiration | `index.html` changelog 2026-11-27 to 2026-12-28; bundle v5.07 cited as `JS(v5.07) L<a>-<b>` |

**npm.** The registry entry named in the brief, unscoped `warframe-items`, is dead: latest `1.1269.87`, 2025-04-10. The live package is the one the spec already uses, `@wfcd/items`: latest **1.1276.74, 2026-12-19**.

**Not covered.** In-game tests; the inspiration's per-weapon data (`getWeapon.php`, not fetched); Conclave, Railjack and companion AI changes; a line-by-line read of the largest cosmetic page rewrites (`Melee`, `Riven_Mods`, `Bosses`), which were only filtered for changed wording. Public Export manifests were not read (its index is dated 2026-12-18, consistent with 45.0.5.1).

## 2. Findings

### AUD-GC-01 The baseline is outdated; move it to Hotfix 45.0.5.1
- Severity: critical
- Kind: outdated
- Spec location: 00 §1.1 (line 89); `docs/data/pipeline.md` line 144 (`v1.1276.51`); `docs/architecture/domain-model.md` line 447
- Spec says: "The spec targets Warframe Hotfix 44.1.4 / 44.1.4.1".
- Evidence: U45 L345 "update number=45.0.5 + 5.1 ... date=December 17, 2026"; `Module:Version/data` ends at "H45.0.5.1". DE announced further fixes for "the new year" (U45, 45.0.5 notes), so another hotfix is likely in January 2027.
- Proposed correction: target **Hotfix 45.0.5.1 (2026-12-17)**, WFCD `v1.1276.74`, snapshot date 2026-12-28. Do it together with AUD-GC-02 to -15, because the live data modules already carry U45 values: a data build run today against the current spec mixes both versions.
- Status of each patch-sensitive fact of 00 §1.1:

| Fact | Still true? | Evidence |
|---|---|---|
| 1/32 quantization (U40) | yes | `W:Damage/Calculation` (edited 2026-12-14) still says 1/32; the inspiration now uses it too, `setQuantize` JS(v5.07) L13686-13690 |
| Post-U36 faction table | yes for the listed factions; **incomplete** | two factions added, Tau now has a modifier: AUD-GC-10 |
| U36 armor formula, 200/2700 clamp | yes | no U45 entry; `W:Armor` last edited 2026-09-28; same clamp in `enemyArmorAtLevel` JS(v5.07) L11620-11625 |
| U40 health-proportional attenuation | yes | no U45 entry |
| Riven disposition fixed at 1.2 | yes | the new weapons have `Disposition = 1.2`; but the riven physical coefficients changed: AUD-GC-04 |
| Ammo efficiency cap 75 % | yes | `W:Ammo` L224 "ammo efficiency is hard capped at +75%" |
| Arcane Pistoleer infinite ammo | yes | page's only edit since is "FR/RU interwiki links" (2026-12-25) |
| Arcane Precision on weak-point hit | yes | page last edited 2026-09-24 |

- Confidence: high
- Verification: confirmed (2026-12-28): `Module:Version/data` fetched live ends at H45.0.5.1; npm registry: `@wfcd/items` latest 1.1276.74 (2026-12-19), unscoped `warframe-items` 1.1269.87 (2025-04-10); `W:Ammo` L224 and `setQuantize` read; `W:Damage/Calculation` still 1/32; `enemyArmorAtLevel` clamps 200/2700. The update page dates 45.0.5.1 December 17, the version module December 18. The "page last edited" remarks for Armor, Pistoleer and Precision were not rechecked.

### AUD-GC-02 Forty physical (IPS) mods have new values
- Severity: critical
- Kind: outdated
- Spec location: 01 §4.9 E-1.6 (line 394) takes values from data; old values are written into 01 §10 test vectors (lines 957-958, TV-01-03, -12, -13, -20, -21, -26, -30), 02 line 408 and TV-02-14 (Auger Strike)
- Spec says: "Piercing Caliber PUN 1.2, Primed Heavy Trauma IMP 1.65, Rupture IMP 0.9, Concussion Rounds IMP 0.9, Jagged Edge SLA 0.9".
- Evidence: U45 L3192-3365 "IPS Mod Rework". `Module:Mods/data` and WFCD `v1.1276.74` agree with the table (maximum rank):

| Group | Old | New |
|---|---|---|
| Common: Rupture, Disruptor, Concussion Rounds, Heavy Trauma, Comet Blast, Meteor Crash (Impact); Piercing Hit, Flechette, No Return, Sundering Strike, Quasar Drill, Nebula Bore (Puncture); Sawtooth Clip, Shredder, Razor Shot, Jagged Edge, Zodiac Shred, Astral Slash (Slash) | +90 % | **+150 %** |
| Primed Heavy Trauma | +165 % | **+275 %** |
| Rare Impact: Crash Course, Full Contact, Pummel, Collision Force | +120 % | **+180 % and +60 % Damage** (Collision Force: Melee Damage) |
| Rare Puncture: Piercing Caliber, Breach Loader, Bore, Auger Strike | +120 % | **+180 % and +1 maximum Puncture stack** |
| Rare Slash: Fanged Fusillade, Sweeping Serration, Maim, Buzz Kill | +120 % | **+180 % and +45 % Status Duration** |
| Set mods: Saxum Spittle, Saxum Thorax, Jugulus Spines, Jugulus Barbs, Carnis Stinger, Carnis Mandible | +90 %, +60 % status chance | **+120 %**, +60 % status chance |
| Accelerated Blast | +60 % Puncture | **+90 %** (fire rate unchanged) |
| Rending Strike | +80 % Puncture, +60 % Slash | **+110 %, +90 %** |
| Amar's Contempt | +30 % Slash | **+60 %** (melee damage unchanged) |

  Two Flawed variants moved from +60 % to +100 %: Flawed Heavy Trauma and Flawed Jagged Edge (WFCD `...ModBeginner` entries and `Module:Mods/data`). The other ten IPS Flawed variants did not change. WFCD also raises 12 `...ModExpert` records to +275 % under the plain mod name (for example a second "Jagged Edge"); only Primed Heavy Trauma is a released mod, so keep the identity rule of 09 EC-09-24. Size of the effect: a pure-Impact weapon with Primed Heavy Trauma goes from ×2.65 to ×3.75 physical (+41.5 %).
- Proposed correction: refresh the data; rename or restate the test vectors. Vectors that give the number explicitly stay valid as arithmetic but no longer describe the named mod.
- Confidence: high
- Verification: corrected (2026-12-28): all 40 mods read in `Module:Mods/data` and in the diff of WFCD v1.1276.51 against .74; every old and new value in the table matches, as do the spec lines quoted. Changed: only two Flawed variants moved (not all of them); added the unreleased +275 % `Expert` copies in WFCD.

### AUD-GC-03 The importer rule for `UpgradeTypes` loses the new second stat of the reworked mods
- Severity: critical
- Kind: flaw
- Spec location: 01 §4.8 rules R2 and R3 (lines 323-343); contradicts 04 §5.1 (line 1162 on), which maps lines by their text
- Spec says: R2 "The n-th `UpgradeTypes` entry belongs to the n-th line of the description"; R3 "A mod stat line with any other `UpgradeTypes` entry is not a member even when its text reads '+X % Damage …'".
- Evidence: in the current `Module:Mods/data` the reworked and new mods have **one** entry for **two** lines:

| Mods | Description lines | `UpgradeTypes` |
|---|---|---|
| Crash Course, Full Contact, Pummel, Collision Force | "+180% Impact", "+60% Damage" / "+60% Melee Damage" | `{ "WEAPON_PERCENT_BASE_DAMAGE_ADDED" }` |
| Piercing Caliber, Breach Loader, Bore, Auger Strike | "+180% Puncture", "Increase max stacks of Puncture Status by +1" | same single entry |
| Fanged Fusillade, Sweeping Serration, Maim, Buzz Kill | "+180% Slash", "+45% Status Duration" | same single entry |
| Rending Strike | "+90% Slash", "+110% Puncture" | same single entry |
| Focus Fire, Overkill, Crack Shot | "+180% Weak Point Damage", "+60% <element>" | single entry, and it belongs to line **2** |
| Caustic Bloodlust (claws) | "+60% Corrosive", "+10% Attack Speed" | single entry for line 1 |

  The mismatch is not new: a scan of the whole module finds 89 of 567 weapon-side mods whose entry count differs from the line count, among them older ones (Argon Scope, Bladed Rounds and Deadly Efficiency put the trigger on a line of its own; Critical Focus has one line for two entries). R2's "n-th entry belongs to the n-th line" was therefore already unsafe before U45.

  Under R2/R3 the "+60% Damage" line has no `WEAPON_DAMAGE_AMOUNT` entry and is left out of A. Example, 80 % Impact and 20 % Puncture base, Serration + Crash Course, quantized: correct (1 + 2.25)·(72/32 + 6/32) = 7.921875; with the line dropped 6.459375, **18.5 % too low**.
- Proposed correction: classify each description line by its text (04 §5.1); use `UpgradeTypes` only as a cross-check, and only when the number of entries equals the number of lines. On a mismatch, use the text and write a data-build report line. Public Export / WFCD `levelStats` give the lines already split and per rank.
- Confidence: high for the data; high that R2/R3 as written fail
- Verification: corrected (2026-12-28): descriptions and `UpgradeTypes` read for every mod in the table; 7.921875, 6.459375 and 18.5 % recomputed. The spec contradicts itself here: 04 §5.1 maps "+X % Damage" by text, 01 R2/R3 by tag, and `docs/data/pipeline.md` line 365 already treats the tags as a cross-check ("sometimes wrong"). So 01 R2/R3 is the part to change. Added: Caustic Bloodlust (17 U45 mods, not 16) and the older mismatches.

### AUD-GC-04 Riven Impact, Puncture and Slash coefficients changed
- Severity: critical
- Kind: outdated
- Spec location: 04 §8.3 (table from line 1995, rows "Impact / Slash" and "Puncture")
- Spec says: 0.013333 / 0.01333 (Rifle, Shotgun, Pistol), 0.01 (Archgun), 0.0133 (Melee).
- Evidence: U45 L3194 "Riven Mods with IPS bonuses will also receive a x1.5 increase on those damage bonuses." WFCD `upgradeEntries` for `WeaponImpactDamageMod`, `WeaponArmorPiercingDamageMod` and `WeaponSlashDamageMod`: `v1.1276.51` 0.013333 / 0.01333 / 0.0133 (Archgun 0.0099999998); `v1.1276.74` **0.02 in every class**. `W:Riven_Mods` base-value table: 180 % for every class.
- Proposed correction: b = **0.02** for all three traits in all five columns. Arch-gun therefore doubled (0.01 to 0.02), which the patch note's "x1.5" does not say. The change applies to negative traits too. With `v = b·10·9·1.2·W` and L = 1: 1.944 to 2.376 (was 1.296 to 1.584).
- Also update 01 EC-01-08 (line 859): the 3+1 riven curse range "−97.2 % … −118.8 %" is now **−145.8 % … −178.2 %** (`W:Riven_Mods` range table), and the 2+1 range is −96.2 % … −117.6 %. So every 3+1 curse on a physical type makes that type negative, and it then cannot form a Tau combination (AUD-GC-06).
- Confidence: high
- Verification: confirmed (2026-12-28): WFCD `upgradeEntries` read in both tags for the rifle, shotgun, pistol, kitgun, arch-gun, melee and zaw rivens: 0.02 everywhere in .74, 0.0100 (arch-gun) and 0.0133 (others) in .51; `W:Riven_Mods` rows give 145.8-178.2 % for 3+1, −145.8 … −178.2 % and −96.2 … −117.6 % for curses, the same in all five class tables. Formula values recomputed.

### AUD-GC-05 Tau is now a moddable damage type; the composition has no place for it
- Severity: critical
- Kind: gap
- Spec location: 00 E-2 (line 412 `r_t = B'_t / B'` for t ∈ {VOI, TAU, TRU, FIN}); 01 §4.10.1 and Table 4.10-B; 04 §5.1 (stat lines)
- Spec says: elemental mod contributions exist only for the four primaries and the six secondaries. No line maps "+X % Tau Damage".
- Evidence: U45 L3115-3160: Sensate Rounds (rifle), Shell (shotgun), Shot (pistol), Strike (melee), Claws (beast): +90 % Tau; Barrel (arch-gun), Edge (arch-melee): +120 %. `W:Damage/Tau_Damage`: "Mods that add Tau to weapons will add an amount to the weapon's **Base** damage, just like other **Elemental** mods." It never pairs with Heat, Cold, Electricity or Toxin.
- Proposed correction: add Tau as a non-combining-with-elements contribution on the total base: `r_TAU = B'_TAU/B' + τ`, `τ = Σ Tau mod values`; quantize as its own type unless AUD-GC-06 applies. Tau procs then feed the already specified `tau_sc(n) = 1 + 0.1·n`. This matters for every status build: at 10 stacks all later rolled status chance doubles.
- Rivens cannot roll Tau (U45: "Tau Damage will not be available as part of the Riven Traits").
- Confidence: high
- Verification: confirmed (2026-12-28): the seven Sensate mods read in the module (five +90 %, two +120 %); quote found on `W:Damage/Tau_Damage`; 00 line 412 and 01 line 622 give TAU only its innate share, and 04 §5.1 has no Tau line. No hit for Sensate in `docs/mechanics/`.

### AUD-GC-06 New combined types Bind, Marrow and Rend are missing
- Severity: critical
- Kind: gap
- Spec location: 00 §2.2 (`DamageType`, `StatusType`), 01 E-1.8, E-1.9, 02 E-2.13 (type weights, line 720) and the type-to-status map (02 line 819); no match for Bind, Marrow or Rend in `docs/mechanics/`
- Evidence:
  - U45 L3165-3190: "**Bind** ... Tau + Impact", "**Marrow** ... Tau + Puncture", "**Rend** ... Tau + Slash"; "A weapon's base physical damage type does not determine the new combined damage types created ... You will need to equip both an IPS Mod and a Tau Damage Mod"; "a weapon must have base physical damage".
  - `W:Damage/Tau_Damage` §Damage Type Combinations: "The resulting damage amount of a combined type is simply the sum of those 2 damage types"; IPS "will only combine with Tau if an IPS damage type is present (non-zero), the amount was modified by mods, and it is in the correct position if multiple IPS types were modded for"; order example "Rending Strike, Sensate Strike, Heavy Trauma ... then Puncture will be combined into Marrow"; "Riven Mods can serve to enable combinations, even if the physical type is modified negatively but not to 0"; an Impact valence alone "is NOT sufficient", "However additionally adding an Impact mod, does allow combination".
  - The inspiration implements the same rule: `applyTauDamage` JS(v5.07) L17552-17565, `getTauPhysicalModOrder` L12206-12217.
- Proposed correction (ratio space, after E-1.6 and E-1.8, before quantization):

```text
  order = IPS types in the order their first active mod (or riven physical row) appears, slots 0..7 then exilus;
          inside one mod, lines bottom-up (Rending Strike: Puncture, then Slash)
  if τ > 0:
     t* = first t in order with B'_t > 0 and (1 + P_t) > 0        (none -> no combination, r_TAU as AUD-GC-05)
     c  = BIND / MARROW / REND for t* = IMP / PUN / SLA
     r_c = phys_t* + B'_TAU/B' + τ ;   r_t* = 0 ;   r_TAU = 0
```

  At most one combined type exists **per attack composition**; the other physical types stay separate. Evaluate the rule for every attack on its own base types, never once per weapon: "As each shot has a different IPS damage type ... with Sensate Strike and Rending Strike, Deconstructor will inflict Impact + Tau, Marrow, and then Rend in sequence" (`W:Deconstructor` L36). The same holds for weapons whose radial attack has other physical types than the direct hit (list on `W:Damage/Bind_Damage`).
  Example, Braton Prime (IMP 1.75, PUN 12.25, SLA 21), Sawtooth Clip + Sensate Rounds: without combining q = IMP 2, PUN 11, SLA 48, TAU 29 (/32); combined q = IMP 2, PUN 11, REND 77 (/32). The total is 2.8125 either way, but Slash's share of procs falls from 53 % to **0 %**: the bleed build is gone.
- Conflict: within-mod order. The wiki example gives Puncture for Rending Strike; the inspiration reverses `{Puncture, Slash}` (JS(v5.07) L3343-3354) and gets Slash (Rend). Follow the wiki.
- UNVERIFIED: whether the exilus slot, stance physical bonuses and innate Tau (Haalvu has no physical damage, so it is untested) take part.
- Confidence: high for the rule; medium for the order inside one mod (one wiki example) and inside a riven (by analogy with the bottom-up rule for riven elements, 01 §4.10.1)
- Verification: corrected (2026-12-28): all quotes found in U45 L3165-3190 and `W:Damage/Tau_Damage`; `applyTauDamage`, `getTauPhysicalModOrder` and the inspiration's Rending Strike record read (it does yield Slash first); Braton Prime numbers recomputed (2, 11, 48, 29 and 2, 11, 77 of 32). Module text order "+90% Slash / +110% Puncture" fits the bottom-up reading. Changed: the rule is per attack, not per weapon (`W:Deconstructor`); added the 02 lines that need the new types; confidence on order lowered to what one example supports.

### AUD-GC-07 Side effects of the combined types
- Severity: major
- Kind: gap
- Spec location: 01 E-1.7 (Phoenix Talons), 01 E-1.9 (Reactive Storm), 05 §9.4 (Shattering Impact, line 898), 04 §5.4 line 1362 and EC-04-89 (Melee Influence), 05 §5.1
- Evidence and rule for each:

| Interaction | Rule | Source |
|---|---|---|
| Faction modifiers | Bind, Marrow, Rend are ×1.0 against every faction; the lost Impact, Puncture, Slash or Tau bonus is not kept | `Module:DamageTypes/data` `Types.Bind/Marrow/Rend`: `Positives`, `Negatives` commented out; the inspiration's `typeOfFaction` has no entry (JS(v5.07) L7978 on) |
| Shattering Impact | "Combining the Impact damage on a weapon into Bind will render it unable to trigger Shattering Impact" | `W:Shattering_Impact` L36 |
| Phoenix Talons | "Has no interaction with Bind, Marrow nor Rend" | `W:Focus/Madurai` L38 |
| Reactive Storm | "Impact combined with Tau into Bind will NOT be converted into any other damage types" | `W:Reactive_Storm` L46 |
| Forced physical procs | do not combine; Kuva Chakkhurr's forced Impact "will remain unchanged" | `W:Damage/Tau_Damage` |
| Evensong radial | the forced Puncture "will not combine into Marrow stacks" | `W:Evensong` |
| Melee Influence | the 7 types Impact, Puncture, Slash, Tau, Bind, Marrow, Rend are "Physical" and "NOT" spread | `W:Damage/Tau_Damage` |
| Sentient adaptation | cannot adapt to Bind, Marrow, Rend: AUD-GC-14 | `W:Sentient` L317 |

  Size, Corecracker primary (IMP 400, PUN 75, SLA 75), Pummel + Sensate Shot, unscaled quantized sums: against Grineer 4.203 without combining, **3.188** combined (−24 %); against Sump Dazannah 4.656 against **3.188** (−32 %).
- Proposed correction: add the rows. A UI warning is worthwhile when Tau + an IPS mod removes the build's main physical type.
- Confidence: high; the exact Phoenix Talons arithmetic (is only the t* share lost?) is open, see section 6
- Verification: confirmed (2026-12-28): each quote found at the cited page and line (`W:Shattering_Impact` L36, `W:Focus/Madurai` L38, `W:Reactive_Storm` L46, `W:Evensong` L52, `W:Melee_Influence` L36-37, `W:Damage/Tau_Damage`); the module has `Positives` and `Negatives` commented out for the three types, which is "no data", so ×1.0 is an assumption shared with the inspiration, not a measurement; 4.203, 3.188 and 4.656 recomputed. More interactions: AUD-GC-32.

### AUD-GC-08 Maximum Puncture stacks can be 6
- Severity: major
- Kind: outdated
- Spec location: 03 E-3.2 (`cap0`), table 4.1, E-3.3 `punc_cc(n) = 0.05·n` (n ≤ cap_PUN)
- Spec says: cap 5; 7 only with Evensong.
- Evidence: Piercing Caliber, Breach Loader, Bore, Auger Strike "Increase max stacks of Puncture Status by +1" (`Module:Mods/data`). `W:Evensong`: "Piercing Caliber's bonus effect will not increase the number of Puncture stacks applied by the radial attack"; on capped enemies "Piercing Caliber's additional Puncture stack will not increase such enemies past 5 stacks". U45 L3262: the bonus "is intended to also increase max stacks of Marrow Status by +1 but this will require a code change".
- Proposed correction: `cap_PUN = cap0 + β_PUN`, β_PUN = 1 while one of the four mods is on the weapon that applies the proc; `punc_cc(6)` = +0.30. No bonus on Evensong's 7. Rank scaling of the +1 is not documented (the wiki table lists only damage per rank).
- Open: which hits benefit (only the modded weapon's, like Emerald shard Corrosive?) and whether a cap of 4 becomes 5. The inspiration adds the bonus to both the base and the boss cap (`statusStackLimit` JS(v5.07) L14083-14089).
- Confidence: high for +1; medium for capped enemies
- Verification: confirmed (2026-12-28): the four descriptions, `W:Evensong` L44-47 and `statusStackLimit` read; 03 E-3.2 has β only for Corrosive. `W:Evensong` also settles one case: a target capped at 4 gets 5 Puncture from Evensong and the +1 "will not increase such enemies past 5 stacks", so β_PUN is not added in the Evensong branch. `W:Piercing_Caliber` states the +1 without a rank table.

### AUD-GC-09 New statuses: table rows and Condition Overload count
- Severity: major
- Kind: gap
- Spec location: 03 table 4.1, E-3.12 (line 1145 "s over the 18 StatusTypes ... n ≤ 17"); 04 EC-04-28 (line 2141), OQ-408 (line 2279)
- Evidence:

| Status | Cap | Duration | Damage effect | Source |
|---|---|---|---|---|
| Bind (`PT_BLACKHOLE`) | 10 | **7 s** (own page) or **8 s** (`W:Status_Effect` table) | none on a single target | `W:Damage/Bind_Damage`; `W:Status_Effect` L68-76 |
| Marrow (`PT_DAMAGELINK`) | 8 | 8 s | redirects damage the player takes; "can be refreshed" | `W:Damage/Marrow_Damage` |
| Rend (`PT_POWERUP`) | 10 | 8 s | orb drops | `W:Damage/Rend_Damage` |

  The inspiration uses 10 s for all three (JS(v5.07) L8056-8058), unsourced. CO: `W:Condition_Overload_(Mechanic)` §What Counts now lists Bind, Marrow and Rend. `W:Condition_Overload`, `W:Galvanized_Shot`, `_Savvy`, `_Aptitude`: "the maximum number of status effects that can be applied to an enemy is **20**" (was 16) and all now name Tau.
- Proposed correction: 21 StatusTypes, n ≤ **20** (Knockdown and Lifted exclusive). This settles OQ-408 (16 or 17): Tau counts. Bind duration: the per-mechanic page wins (00 §1.4 rule 3), so 7 s, UNVERIFIED. The CO page also lists a status "Glue", found only on Scyto Raknoids: ignore. Primary Debilitate needs 10 stacks, so it works with Bind and Rend but not Marrow (`W:Primary_Debilitate`).
- Confidence: high for the count; low for Bind's duration
- Verification: confirmed (2026-12-28): the CO page list is 18 damage-type statuses plus Lifted, Knockdown, Microwave (21, two exclusive: 20) and Glue; the sentence with 20 is on all four mod pages; caps and durations read (Bind 7 s on its page, 8 s in the `W:Status_Effect` table); inspiration 10 s at JS(v5.07) `statusDuration`. "Refreshed" for Marrow leaves its timer rule open (independent or shared).

### AUD-GC-10 Factions Fornax Drowners and Sump Dazannah; Tau has a faction modifier
- Severity: critical
- Kind: gap
- Spec location: 05 §4.2 (line 250, list of accepted `Faction` strings), §5.1 (line 504 "Types not shown (Tau, True, Cinematic, Finisher) are ×1.0 for every faction"); 00 §2.2 (17 factions)
- Evidence: `Module:DamageTypes/data`, `W:Damage/Fornax_Drowners`, `W:Damage/Sump_Dazannah`, U45 "Vulnerable to ..."; the inspiration agrees (JS(v5.07) L7982-7983):

| damage_faction | ×1.5 | ×0.5 |
|---|---|---|
| Fornax Drowners | Cold, Electricity | Toxin |
| Sump Dazannah | Impact, **Tau** | Radiation |

- Proposed correction: add both rows and a TAU column (all others 1.0). Add both strings to §4.2, or the import rejects or neutralises 40 records: 24 in `Enemies/data/fornaxdrowners` and 16 in `sumpdazannah`. New base stats are in the modules (e.g. Hokra Brothers 10,000 health, 1,000 armor; Drowner Dowager 15,000 / 500; Sump Marauder 325 / 150; Jeldrin and Zoff 150,000 with `SteelPathHealthBonus` 440,000).
- Table 4.10-A (Sentient Incision, Reactive Storm weakness): add Fornax Drowners → **Electricity**, Sump Dazannah → **Impact** (`W:Sentient_Incision`: "Impact (Sump Dazannah)", "Electricity (Anarchs, Fornax Drowners)"). Reactive Storm's own page lists neither. It "will prioritize combined and non-physical elements and the first element a given faction is vulnerable to", so against Sump Dazannah it could pick **Tau** or stay Impact (×1.5 either way, but the status differs), and against Drowners Cold or Electricity. UNVERIFIED for both; use Electricity and Impact as on `W:Sentient_Incision`.
- Drowners can be Eximus, ordinary Sentients cannot (`W:Eximus` L33). The fallback "faction Sentient → not capable" (05 line 186) must not catch Drowners.
- Missing data: no body-part, head-crit or status-cap data for either faction exists on `W:Enemy_Body_Parts` or in the modules.
- Confidence: high
- Verification: corrected (2026-12-28): both rows and the Tau modifier read in `Module:DamageTypes/data`, both faction pages and `typeOfFaction`; 24 and 16 records counted; the quoted base stats match (Hokra-Zef's Drone has 5,000 health, not 10,000; one Jeldrin & Zoff phase has 60,000); no record has `Multis`. Changed: the Reactive Storm sentence, because the page's rule could also pick Tau.

### AUD-GC-11 Sentient faction bonuses apply to Fornax Drowners; Kinbound mods are new members
- Severity: major
- Kind: gap
- Spec location: 01 Tables 4.15-A, 4.15-B (line 747), 4.15-C (line 760); 04 §9 (set table)
- Evidence: `W:Faction_Damage_Bonus`: "Grineer, Corpus, Infested, and Sentient Faction Mods **do** apply to Kuva Grineer, Corpus Amalgam, Infested Deimos, and Fornax Drowners enemies, respectively." It also says Sentient mods work "against the Wolf of Saturn Six and Shadow Stalker" but not Profit-Taker, Corpus Amalgam or Narmer. The inspiration maps Fornax Drowners to Sentient (`getFactionMod` JS(v5.07) L12914-12921). Hokra Brothers take the Paracesis bonus too (`W:Hokra_Brothers`).
  Kinbound set (secondaries, rank 10): Hornet Strike **+220 % damage, ×1.33** Sentient; Gunslinger **+132 % fire rate, ×1.33**. Both equipped: **+275 %**, **+165 %**, **×1.70** each (`W:Kinbound_Set`, stat tables). `Module:Mods/data` has no `Set` field on them, but WFCD does: `modSet = /Lotus/Upgrades/Mods/Sets/Alliance/AllianceSetMod` (`numUpgradesInSet` 2).
- Proposed correction: `faction_group(Fornax Drowners) = Sentient`; `faction_group(Sump Dazannah) = none` (no page names one). Add Kinbound to F and to the set table; take set membership from WFCD `modSet`. **Wolf of Saturn Six and Shadow Stalker are a separate error in the spec**: Table 4.15-C uses the affiliation (Wolf: Neutral, Shadow Stalker: Stalker in the enemy modules) and says these "only receive the universal sources", while the page says Sentient mods "do work" against both. Add a per-enemy override `faction_group = Sentient` for the two. With both mods, F = 0.70 + 0.70 is **not** established: the tables give ×1.70 for each mod with the set active, as for the Sacrificial set (OQ-415).
- Confidence: high for the group; low for the two-mod sum
- Verification: corrected (2026-12-28): quotes, rank tables and `getFactionMod` read. `W:Fornax_Drowners` names Sacrificial Pressure and Kinbound Hornet Strike as working. Changed: WFCD does carry the set link; the Wolf of Saturn Six and Shadow Stalker case is a definite spec error, not a thing to check (01 Table 4.15-C and the closing sentence of its sources).

### AUD-GC-12 Level-scaling curve of the two new factions is unknown
- Severity: major
- Kind: ambiguity
- Spec location: 05 §6.1, §6.2 (`scaling_class`)
- Evidence: `W:Enemy_Level_Scaling` (edited 2026-12-14) names neither faction. `Module:Enemies/infobox` has no key for them (last edited 2026-10-08, before U45), so its fallback is `Default`. The inspiration also falls through to the default (`enemyHealthMultiplier` JS(v5.07) L10893 on). Neither is evidence of game behaviour. The Dazannah descend from the Anarchs, whose class is Orokin. Effect at level 100 on 325 base health (Sump Marauder): Default 35,033; Orokin 81,537, a factor **2.33**.
- Proposed correction: `Default` for both, marked UNVERIFIED, with a data flag shown in the UI; settle with the test in section 6.
- Confidence: low
- Verification: confirmed (2026-12-28): `W:Enemy_Level_Scaling` names neither faction; the infobox module was last edited 2026-10-08 and has no key for them; 35,033 and 81,537 (factor 2.327) recomputed, also 40,423 and 94,082.

### AUD-GC-13 Hokra Brothers: a third adaptation kind
- Severity: major
- Kind: gap
- Spec location: 05 §15.4 E-5.23, field `adaptation {kind, res[1..4], extra, gates, hit_caps}` (line 206)
- Evidence: `W:Hokra_Brothers` §Damage Adaptation; same gates and resistances in the inspiration's `enemies-min.json`:

| | Sentient (spec) | Hokra Brothers |
|---|---|---|
| Gates (health lost) | 25, 45, 65, 80 % | **10, 25, 35, 55 %** |
| Resistance per adaptation | 90, 80, 75, 70 % | **95, 95, 90, 90 %** |
| Extra permanent 40 % | yes | not mentioned |
| Maximum health per hit, by band | 25, 20, 20, 15 % | **10 % (100-90 %), 15 % (90-75 %), 10 % (75-65 %), 20 % (65-45 %)**, then none |

  Reset sources are the same as for Sentients (Void, Xata's Whisper, Shedu pulse, rank 40 Paracesis, Radial Howl).
- Proposed correction: add the row for Hokra-Ruuv, -Skoth, -Sten, -Vekk, -Zef and Hokra-Zef's Drone ("separate health, armor, and Sentient adaptation"). All other Drowners do not adapt (`W:Fornax_Drowners` §Notes). The existing field layout is sufficient. These replace Acolytes on Tau Steel Path, so they are a common target.
- Confidence: high for the numbers; medium for "no extra 40 %"
- Verification: confirmed (2026-12-28): gates, resistances and per-hit maxima read on `W:Hokra_Brothers` §Damage Adaptation; the five records in `enemies-min.json` carry gates 0.9/0.75/0.65/0.45 and 0.95/0.95/0.9/0.9. 05 E-5.23 has no such kind. The page says the brothers use "Sentient adaptation mechanics" in general, so "no extra 40 %" rests on silence only. The reset by "Void damage from any source" is worded wider than the spec's "VOI status proc".

### AUD-GC-14 Sentient adaptation: works again, and has three more exempt types
- Severity: major
- Kind: outdated
- Spec location: 05 E-5.23 (line 1239 "not in {TRU, FIN, CIN}")
- Evidence: `W:Sentient` L317: "cannot adapt to the following damage types: **Bind, Marrow, Rend**, True, Finisher, and Cinematic". U45 L3893: "Fixed Sentient adaptation not properly reducing the Damage types they are adapted to. This issue has persisted for a few years, meaning Sentients who used this Adaptation mechanic will return to their original tankiness with this update."
- Proposed correction: extend the set to {TRU, FIN, CIN, BIND, MARROW, REND}. Keep T-28 default on: before U45 the spec's model overstated resistance; it is now right. The page kept its old numbers after the fix; it is not known whether they were re-measured.
- Confidence: high
- Verification: confirmed (2026-12-28): `W:Sentient` L317 and U45 L3893-3894 read; the revision of 2026-11-23 listed only True, Finisher and Cinematic, so the three types are new; 05 line 1239 excludes only {TRU, FIN, CIN}.

### AUD-GC-15 Primary Compression: nine table rows gained it, four lost it
- Severity: critical
- Kind: outdated
- Spec location: 04 §3.1 (lines 803, 809-817), 01 Table 4.8-A row "Primary Compression" (line 369: lists "Trumna and Trumna Prime primary AoE"), 04 EC-04-32, 01 EC-01-45
- Evidence: U45 L3904-3905: "Fixed Primary Compression not applying when equipped on Archguns. Also fixed Primary Compression not applying on weapons with an area of effect Alt-Fire (ex: Stahlta and Tenet Tetra)." Row-by-row comparison of the `W:Primary_Compression` table, 2026-11-19 against 2026-12-27:

| Attack | Before | Now |
|---|---|---|
| Stahlta alt-fire; Komorex; Arbucep; Cortege alt-fire; Grattler and Kuva Grattler; Kuva Ayanga (9.0 m ground, 6.0 m atmosphere); Morgha primary (3.0 m) and alt-fire (20.0 / 12.0 m) | "Doesn't Work", 0 % | 100 %, Multiplicative, Snapshot |
| Bubonico and Coda Bubonico alt-fire; Shedu | 100 %, multiplies | **0 %, "Bugged"** |
| Trumna and Trumna Prime primary | 100 %, adds | **0 %, "Bugged"** |
| Trumna and Trumna Prime alt-fire | "127 %, both, merged" | **0 %, "Bugged"** |

  Edit comments: "Testing in the simulacrum shows it does not work (possibly fixed at the same time as Tenet Envoy ...)" (2026-12-21); "Updated more weapons I've tested that appear to be bugged". Factor at rank 5: Stahlta 1 + 0.8·7.2 = **6.76**; Komorex 1 + 0.8·3.6 = 3.88.
- Proposed correction: re-import the table and remove Trumna from the hand-written lists. The page's cells now read "Additive" and "Multiplicative" where they read "Adds" and "Multiplies": the importer must accept both, plus "Bugged" and "N/A". The page's introduction still says arch-guns "gain no damage bonus" and its columns still say "Archguns cannot equip mod"; the table rows and the patch note win. Because DE's fixes and regressions move this table every few weeks, it is the strongest case for a per-attack toggle (section 5).
- Confidence: high for what the table says; medium for the bugged rows (Shedu: one named editor on 2026-12-21; Trumna and Bubonico: one anonymous editor the same day); medium for Arbucep, Kuva Ayanga, Grattler and Cortege, see Verification
- Verification: corrected (2026-12-28): revisions of 2026-11-19 and 2026-12-27 compared: nine rows gained, four lost, exactly as listed; U45 L3904-3905 read; 6.76 and 3.88 recomputed. **All nine gains were entered in one edit on 2026-12-09 whose comment says "only ag i tested was morgha so ill test others later"**: Morgha is tested; Arbucep, Kuva Ayanga, Grattler and Cortege rest on the patch note plus that editor's assumption; for Stahlta the patch note names the weapon, for Komorex it does not. Changed: confidence line. The spec does not list Komorex or Stahlta as "not working"; it imports the table, so only the Trumna entries (04 line 813, 01 line 369, EC-04-32) are wrong text.

### AUD-GC-16 Lanka's data changed shape and would halve its fire rate
- Severity: major
- Kind: outdated
- Spec location: 06 lines 90, 146, 452, 612-613, 1171, EC-06-06 (line 1359)
- Spec says: "Lanka: FR = ∞ in data, so no delay between charged shots (EFR = 1/CT)".
- Evidence: `Module:Weapons/data/primary` now has `FireRate = 1` on both Lanka attacks and a weapon-level `CalcIgnoresFireRate = true` (was `FireRate = math.huge` on 2026-11-14). With the generic charge rule: 1/(1 + 1/1) = 0.5 shots/s instead of 1/1 = 1.0.
- Proposed correction: read `CalcIgnoresFireRate` (Lanka is the only holder): when true, 1/FR = 0 in E-6.11. Read `CalcIgnoresReload` (Epitaph, Epitaph Prime), which replaces the hand list "no-reload weapons" (06 line 232) and supports OQ-614.
- Confidence: high
- Verification: confirmed (2026-12-28): live module: `FireRate = 1` on both attacks and `CalcIgnoresFireRate = true` on Lanka only; revision of 2026-11-14: `math.huge` and no such flag; `CalcIgnoresReload` on Epitaph and Epitaph Prime only. E-6.11/E-6.12 with FR = 1 gives 0.5 instead of 1.0 shots/s.

### AUD-GC-17 Other data-module corrections since the snapshot
- Severity: minor
- Kind: outdated
- Spec location: 06 §9.1 override table; any example quoting these values
- Evidence: comparison of the weapon modules, 2026-11-23 against 2026-12-28. These are wiki corrections, not game changes; no U45 note mentions them. WFCD shows no change of damage, crit or status for any existing primary, secondary or arch-gun, and no change in the first 20 damage slots of ordinary weapons.
  - `AttackParentIndex` added to Ambassador, Braton and Burston families, Evensong, Ferrox, Tenet Ferrox, Kuva Bramma, Opticor, Phantasma, Trumna, Zarr, Kuva Zarr, Kulstar, Stug, Zylok, glaives; corrected on Battacor (1 → 2) and Onos (2 → 3); removed from many melee heavy slams (Ack & Brunt, Okina, Tatsu, Syam, …). E-6.23 already gives the same parents, so overrides for Battacor, Onos and Stug can become assertions.
  - `Multishot` of the Phantasma cluster explosion 1 → 5 and Kulstar 1 → 3: harmless under the once-per-chain rule of E-6.24.
  - `EmbedDelay` renamed `ExplosionDelay` (Stahlta, Tenet Plinx, Hate); `"Semi"` → `"Semi-Auto"`; `"Hitscan"` → `"Hit-Scan"` (Zylok); `Ammocost` → `AmmoCost` (Coda Bassocyst, now readable).
  - Melee numbers: Amphis slam 378 → 390; Falcor 750 → 690; Galariak Prime slams 702 → 468 and 1170 → 702; Machete Wraith slams 240 → 422 and 360 → 633; Spinnerex slam 168 → 336; Tak & Lug 522 → 591; War Prime 500 → 540; Prisma Machete heavy 756 → 1158; Thalys heavy 800 → 5400; Wolf Sledge heavy 1036 → 1554; Cadus heavy 850 → 650; Coda Caustacyst heavy 1560 → 1710. Reloads: Riot-848 1.24, Tenet Detron 1, EFV-8 Mars 1.667. Wind-up: Edun, Argo & Vel 0.7 → 1. Slide: Skana 75 → 120, Coda Pathocyst 524 → 540, Wrath 500 → 440, Cadus 170 → 130, Coda Caustacyst 520 → 570. Follow-through: Sun & Moon 0.6 → 0.55.
- Proposed correction: refresh; no rule change except AUD-GC-16.
- Confidence: high
- Verification: confirmed (2026-12-28): (minor) own comparison of the primary, secondary, arch-gun and melee modules: the only ranged number changes are Lanka, Phantasma (both) and Kulstar multishot; all melee numbers listed were found. Added: slide and follow-through changes the list had left out. `AttackParentIndex` changes were not rechecked.

### AUD-GC-18 The wiki rewrote the DoT tick formula
- Severity: minor
- Kind: contradiction
- Spec location: 00 E-13 (lines 565-573), D-025; 03 E-3.4, E-3.5; 00 rule U-5 ("the engine never rounds internally")
- Spec says: `tick = (Σ seed_p·X_p + 1·X_p0)·M_tick` with the status-damage bucket inside `X_p`, so the "+1" is multiplied by status damage; one "+1" per Slash or Toxin stack.
- Evidence: `W:Damage/Calculation` §Damage Over Time, edits of 2026-12-14 ("Clarify Status Damage placement in DoT seeds, 10-group Slash/Toxin consolidation, final Health rounding, and Blast cap detonation"):
  - `Unrounded Tick Damage = max(1, (1 + Σ S_i) × C) × M`, "S_i is each stored damage seed (**already including Status Damage bonuses**)"; M holds the elemental and the second faction bonus.
  - "Slash and Toxin cycle through 10 timing slots ... stacks ticking in the same slot are further grouped by source, with each group receiving its own initial 1."
  - "Electricity and Gas tick on a shared pulse, but stacks from different sources form separate tick groups."
  - Damage is rounded with `floor(raw + 0.5)`, and "both the damage pop-up **and the actual Health deducted** from the target use this rounded integer value" (the old text said display only).
- Proposed correction: move `(1 + A_sd)` from `X_p` into the seed; apply `max(1, …)`; make one "+1" per group; round health damage to an integer per instance in the depleting (TTK) pass. Effect with +90 % status damage: seed 40 gives 38.5 instead of 38.95 (−1.2 %); seed 1,000 gives −0.05 %. Rounding matters only for hits of a few points of damage.
- Confidence: medium: a single editor, no linked measurement
- Verification: confirmed (2026-12-28): (minor) formula and all quotes found at `W:Damage/Calculation` L617-627; edit comments by one user on 2026-12-14; 38.5 against 38.95 recomputed. The page text also says stacks added "before the next update share a slot even below 10 stacks" and that DoT operations use binary32.

### AUD-GC-19 Blast detonation: the wiki conflict D-306 is resolved
- Severity: minor
- Kind: outdated
- Spec location: 03 D-306 (line 1314), OQ-306 part 1, EC-03-21, §11 (line 1043)
- Evidence: `W:Damage/Calculation` (2026-12-14): "When triggered at the stack cap on a living target, **each cleared stack also deals its individual expiry damage max(1, 0.3 × H_i) to the primary target**." The radial `3 × Σ H_i` goes to "other enemies within 5 m (ignoring the primary target)". H already includes status damage.
- Proposed correction: keep the spec's decision (Blast page: the host takes 0.3·H per stack) and drop its UNVERIFIED mark; both pages now agree. OQ-306 (4) is answered: the floor of 1 applies at detonation too.
- Confidence: medium-high
- Verification: confirmed (2026-12-28): (minor) `W:Damage/Calculation` L630-632 read; it now agrees with the Blast page on host damage. Same single editor as AUD-GC-18.

### AUD-GC-20 New weak-point mods; two parse problems
- Severity: major
- Kind: gap
- Spec location: 02 ΣWP list (line 616); 04 §5.1, §5.3 trigger-word rule (lines 1305-1315)
- Evidence: `W:Focus_Fire`, `W:Exploitation` and sister pages; `Module:Mods/data`:

| Mod | Class | Rank 0 to max | Bucket |
|---|---|---|---|
| Focus Fire / Overkill / Crack Shot | rifle / shotgun / pistol | +30 % … **+180 %** weak-point damage; +10 % … **+60 %** Electricity / Toxin / Cold (rank 5) | ΣWP; combining element |
| Exploitation / Death Sender / Final Mercy | rifle / shotgun / pistol | +150, 200, 250, **300 %** weak-point damage "to enemies open to Mercy Kills" (rank 3) | ΣWP, condition on the target |
| Point Attraction | shotgun | weak-point hits apply Bullet Attractor for 0.5 … **2 s** | forced VOI status: counts for CO |

  (1) The conditional trio is worded "+300% **Weakpoint** Damage **to enemies open to** Mercy Kills": no trigger word of the §5.3 rule matches "to enemies …", so the line would be applied unconditionally, or not recognised at all, since every other mod says "Weak Point". (2) `Type` is wrong in the module: Crack Shot and Overkill both say `"Rifle"`; their `InternalName` paths say `/Pistol/` and `/Shotgun/`, and WFCD `compatName` says Pistol and Shotgun.
  Point Attraction does not reset Sentient adaptation ("does not remove Sentient resistances"), is "Not affected by Status Duration mods" and does nothing on Sweeper: an exception to 05 E-5.23, where "a weapon's own Void procs" reset it.
- Proposed correction: add catalogue entries; add "to enemies …" to the trigger words; accept "Weakpoint"; take the class from WFCD `compatName` when the sources disagree and report it. The mods' membership in ΣWP is by wording; whether the head weight k_wp = 1.5 applies is UNVERIFIED.
- Confidence: high for values; medium for the bucket
- Verification: confirmed (2026-12-28): pages of Focus Fire, Exploitation and Point Attraction and all seven module entries read; wrong `Type = "Rifle"` on Crack Shot and Overkill confirmed, WFCD `compatName` Pistol and Shotgun; the trigger-word list of 04 §5.3 has no "to enemies". The Xata's Whisper extra hit still resets adaptation while Point Attraction is active (`W:Point_Attraction` §Notes).

### AUD-GC-21 New weapon and warframe arcanes that change weapon damage
- Severity: major
- Kind: gap
- Spec location: 04 §5.4, §5.5 (no match in `docs/mechanics/`)
- Evidence (rank 5 unless stated; pages of the same name):

| Arcane | Effect | Bucket and condition |
|---|---|---|
| Shotgun Chipflip (reworked in 45.0.4) | 3 pellets on a weak point: **+150 % crit chance**, 5 s; 3 pellets elsewhere: **+150 % crit damage**, 5 s. Rank only lowers the pellet count (8 … 3) | CC_rel, CD_rel ("additive to mods such as Blunderbuss and Ravage"); buffs apply to all damage of that shotgun; direct and radial hit count as two; equippable on arch-guns but never triggers |
| Primary Darkshot | **+300 % crit chance**, 24 s, after damaging Overguard while invisible | CC_rel ("additive to mods such as Point Strike"); not on arch-guns ("May be a bug") |
| Secondary Dauntless | consumes 18 Overguard per hit; **+36 flat base damage** (page: "Maximum Base Damage bonus +36") | a flat addition to base damage; placement UNVERIFIED (inspiration `flat_change_dmg: 36`, JS(v5.07) L6772-6777) |
| Melee Scourge | 15 % per hit to apply **7** random statuses while combo is below 6× (text says 5×; "being at 5x combo does not prevent triggering") | proc source; excludes Tau, Bind, Marrow, Rend; feeds CO |
| Arcane Thermodynamic | per Energy orb **+24 % Cold**, per Health orb **+24 % Heat**, 10 stacks each, 20 s: up to **+240 % / +240 %** | non-combining with mods or each other, but "additive to elemental mods"; universal; Heat part raises Heat DoT |
| Arcane Rapport | "On Ability Blast Damage: Companion Weapon Damage increased by 300% for 5s" | A of companion weapons only ("additive to base damage bonuses from mods like Serration or Hornet Strike"); class (c). Companion robotic weapons are in scope (00 §1.2), so it is a member there |
| Arcane Glacier, Arcane Barricade, Arcane Excision, Arcane Investment, Arcane Transposition, Magus Phase, Secondary Targe | no weapon damage of the player | exclude |

- Proposed correction: add the five damage rows, and Arcane Rapport for robotic weapons. Thermodynamic belongs in 01 Table 4.10-B with `dot_scaling` true for Heat.
- Confidence: high for values
- Verification: corrected (2026-12-28): all pages and `Module:Arcane/data` descriptions read; values match. Changed: Arcane Rapport is not excluded, since companion robotic weapons are in scope. The Dauntless page has no notes at all, so the placement of +36 has no wiki source.

### AUD-GC-22 New auras, corrosive mods and Umbra polarity on secondaries
- Severity: major
- Kind: gap
- Spec location: 04 §5.8 (auras), 09 §6 Forma table (line 695 "only warframes and melee weapons"), EC-09-04
- Evidence:
  - **Elemental Focus** (aura, madurai): +12 % status chance, "additive with other status chance mods", a universal weapon bonus: SC_rel +0.12.
  - **Caustic** mods (rank 3): +60 % Corrosive each, with Induction (rifle) +40 % fire rate, **not doubled for bows**; Ruinate (shotgun) +40 % crit damage; Fortuity (pistol) +40 % crit chance; Span (melee) +1 range; Bloodlust (claws) +10 % attack speed; Barillet (arch-gun) +40 % ammo maximum; Severity (arch-melee) +40 % melee damage. Corrosive is a secondary, so it never pairs. The names of 45.0 (Caustic Trigger, Ravage, Scope, Reach, Furor, Edge, Ammo Chain) were replaced in 45.0.2.
  - Umbra Forma: U45 "This Forma converts a mod slot to UMBRA polarity on max rank Warframes, **Secondary Weapons**, or Melee Weapons." The Kinbound mods have Umbra polarity and base drain 6 (16 at rank 10).
  - Primary Plated Round can no longer be equipped on battery weapons such as the Haalvu (U45 L3929).
- Proposed correction: add the mods; allow UMB on secondaries. The "x2 for Bows" rule must come from the mod's own text, not from its bucket: Caustic Induction's text lacks it.
- Confidence: high
- Verification: confirmed (2026-12-28): Elemental Focus, the seven Caustic mods and the renames (U45 L726-733) read; "the effect is not doubled for bows" is on `W:Caustic_Induction`; Umbra Forma text at U45 L3864 and `W:Umbra_Forma`; U45 L3929-3930 on Plated Round. The spec already ties bow doubling to the card text (06 line 269, EC-06-02), so Caustic Induction needs only the data entry.

### AUD-GC-23 New ability and augment buffs to weapon damage
- Severity: major
- Kind: gap
- Spec location: 04 §5.6; 01 Table 4.3-A
- Evidence:

| Source | Effect | Bucket |
|---|---|---|
| Undying Rampage (Inaros) | +20 % melee damage per melee kill, 40 stacks: **+800 %** | A, melee: "Base Damage × (1 + Damage Mods + Undying Rampage Bonus)"; example 100·(1 + 1.2 + 8) = 1020 |
| Blazing Glory (Jade) | +10 %·Str melee Heat per Glory kill, maximum +250 %, 25 s·Dur, with a guaranteed Heat proc per hit | E[HEA], combining behaviour not stated (UNVERIFIED) |
| Blood Gambit (Brysko) | +75 %·Str multishot for all his weapons, maximum +200 %; Corecracker +150 %·Str, maximum +400 % | ΣMS, "additively with multishot mods"; also gives **melee hits** a chance of a second hit scaled by follow-through |
| Takedown (Brysko) | 50 %·Str (maximum 100 %) of damage dealt is pulsed once per second to all lifted enemies, the original target included; True or Shield Drain damage, ignores armor | target-side multiplier; needs a target that can be lifted (no Overguard) |
| Corecracker (Brysko's exalted pistol) | `strength = 1x / 1.08x / 1.15x / 1.25x Weapon Damage multiplier ... additive with damage bonuses like Hornet Strike`; base fixed at 550 | exalted **model 2**, m = 1 / 1.08 / 1.15 / 1.25 |

- Proposed correction: add the rows; Corecracker to Table 4.3-A as model 2. Its Oversphere (7,500 Tau·Str, 3 beams) is ability damage, out of scope. Blood Gambit's second melee hit does not fit "melee has no multishot"; treat it as out of scope with a UI note, or model it as an extra strike at the follow-through factor.
- Confidence: high for values; medium for model 2's exact form (OQ-109 already covers it)
- Verification: confirmed (2026-12-28): pages of Undying Rampage, Blazing Glory, Blood Gambit, Takedown and Corecracker read; every value matches. "Additive with damage bonuses like Hornet Strike" is the wording of 01 model 2 (Lizzie, Neutralizer). The gunblade part of Blood Gambit does fit the spec: it raises projectile count of melee shots.

### AUD-GC-24 Mecha Empowered now counts towards the Mecha set
- Severity: major
- Kind: outdated
- Spec location: 04 §9 set table, row Mecha; OQ-439; also 09 E-9.40 (`set_noncounting = { Mecha Empowered }`, line 959), EC-09-70 (line 1299) and the set-count test vector (line 1499)
- Spec says: "the Mecha Empowered aura itself does **not** count towards N (bug ...; Decision: the engine follows the bug, OQ-439)".
- Evidence: U45 L3895: "Fixed Mecha Empowered not counting toward the Mecha Set Bonus. Also fixed the Mark icon staying longer than the effect duration." `W:Mecha_Set` removed the bug note.
- Proposed correction: count it and empty `set_noncounting`; N = 4 is reachable (mark every 15 s for 12 s, uptime 0.80). Close OQ-439.
- Confidence: high
- Verification: corrected (2026-12-28): U45 L3895-3896 read; the November revision of `W:Mecha_Set` had the bug note, the current one has not. `W:Mecha_Empowered` L42 still says "does not provide a set bonus": that note is stale. Changed: added the four places in 09 that encode the bug.

### AUD-GC-25 Ground-finisher multipliers corrected for Fist and Sparring; the comparison table is stale
- Severity: minor
- Kind: contradiction
- Spec location: 07 §9.11, table 9-E (line 1458)
- Spec says: values from `W:Finisher` §All Finishers Multiplier Comparison, e.g. "Claws ground 30× (5× × 6)".
- Evidence: the page's §Ground Finisher table (Fist and Sparring tested 2026-12-07 and -09; the Claws value is older) gives Fist, Sparring and Claws **13.5×** (2.5× × 5 + 1×), Tonfa **10×**, Gunblade **11×** (10× + 1×), Dual Nikanas 16×. The comparison table further down still says 30×, 30×, 30×, 20× and 10×. Comment: "Tested Fists and Sparring weapons and updated values".
- Proposed correction: take ground values from §Ground Finisher. T-34 (finisher mode) only.
- Confidence: high for the three tested classes; medium for Tonfa
- Verification: confirmed (2026-12-28): (minor) `W:Finisher` L37, L47, L51, L71, L81 against L458 onward read; the stale table still has the old values.

### AUD-GC-26 "No recursive status" was added in 45.0.3 and reverted in 45.0.4
- Severity: minor
- Kind: ambiguity
- Spec location: 04 line 1819 (Melee Duplicate), 04 §6; no patch reference today
- Evidence: 45.0.3: "Removed the ability for all Status Chance effects to trigger recursively". 45.0.4: "**Reverted** the Status Chance Recursion change from Hotfix 45.0.3, as it had unintended side effects on Abilities and Enhancements, like Saryn's Toxic Lash and Melee Influence." The Blast restriction ("already applied to Blast") stays.
- Proposed correction: no rule change. Record it so that nobody implements 45.0.3. The Shotgun Chipflip page still quotes both the 45.0 and the 45.0.4 designs; only the latter is live.
- Also fixed in U45 (L3897): "Okina Incarnon and Dual Ichor Incarnon incorrectly triggering their unique effects upon killing an enemy with Gas Status Effects, leading to recursive damage instances". The spec does not model that trigger.
- Confidence: high
- Verification: confirmed (2026-12-28): (minor) U45 L419 and L527-530 read.

### AUD-GC-27 The compatibility profile and many "inspiration behaviour" cells no longer describe the live site
- Severity: major
- Kind: outdated
- Spec location: 00 §5.1 compatibility profile (line 887), §5.2 register; 08 parity outputs
- Spec says: `compat = inspiration` switches the `Compat` rows to the inspiration's behaviour for golden tests.
- Evidence: the changelog and bundle v5.07. Rows checked in the code:

| Row | Inspiration now | Conflict with the spec's decision? |
|---|---|---|
| D-001 grid | 1/32 (`setQuantize` L13686-13690) | none left |
| D-026 Heat strip | `0.5^(stage/4)` ramp (L14994, `refreshHeatArmor`); changelog 12.01 | none left |
| D-042, D-044, D-045 scaling | f32, smoothstep, overguard on level − 1, armor floored, wiki curves (L10854-10965, L11620); changelog 12.08 | none in form. It uses the module's Infested C2 16.1; the spec uses the page's 16.0998 |
| D-043 Eximus | `max(1.1·B, c·(B + 900)·k)` (L10887-10892) with k read at the **absolute level** | k's argument: spec uses level − BaseLevel (OQ-010) |
| D-046 faction table | Corpus Amalgam Magnetic added; Sentient **+Magnetic 1.5** and Scaldra **Toxin 0.5** remain (L7981, L7993) | yes, keep the wiki table |
| D-047 unique DR | attenuation on 10 enemies, adaptation on the 5 Hokra Brothers, not Zef's Drone (`createDamageAttenuation` L18659, `createHealthAdaptation` L18733); not on ordinary Sentients | partly; see below |
| D-048 shield gate | 0.1 s, 5 % body, 100 % weak point (`ENEMY_GATE` L7918-7922) | none left |
| D-055 Steel Path health bonus | read from data (L11254) | none left |
| D-056 CO count | counted from the timeline (L15013) | none in form |
| D-085 distance falloff | modelled (L12471 on); changelog 12.11 | none in form |
| D-015 Cold crit damage, D-032 Puncture 6 s, D-033 Impact 1 s, D-060 Shiver +4.5 | unchanged (L15008-15011, L8027, L8029, L6785) | yes, unchanged |

  Changelog 2026-12-16: "the number of effects is not randomly set depending on the multishot, but is equal to the number of direct hits". Changelog 12.08 claims enemy stats "EXACTLY with the game (the calculation on the wiki widget is not entirely accurate)" without a source.
- Proposed correction: freeze the compat profile to the November bundle and label it so (sha256 `7b9e4711…`), or drop it: that bundle exists only as notes, and the site no longer serves it. For new oracle runs, use v5.07 and list only the rows that still differ. Re-verify every other `Compat` row before relying on it; rows not in the table above were **not** checked.
- Leads for OQ-022/OQ-510 (unsourced, do not copy): the site uses per-hit / per-second health fractions of 0.25 / 0.25 for Archons, 2 / 1 for Eidolons, 0.05 for Lephantis, and for Hemocyte 0.2 falling to 0.05 by level 50. The spec's 0.05 for Hemocyte equals the high-level value.
- Confidence: high for the listed rows
- Verification: confirmed (2026-12-28): code read for the rows D-001, D-015, D-026, D-032, D-033, D-043 to D-048, D-056, D-060, D-085 and for `enemies-min.json` (10 `damageAttenuation` and 5 `adaptation` records; the fractions quoted match); changelog entries of 2026-12-08 and 2026-12-16 read. The sha256 of the November bundle is in `docs/project/continuation.md` line 131. The spec's remaining `Compat` rows stay unchecked.

### AUD-GC-28 Patch-note and wiki errors that must not be copied
- Severity: minor
- Kind: contradiction
- Spec location: none yet (guards the data refresh)
- Evidence:
  - U45 lists Piercing Caliber, Breach Loader, Bore and Auger Strike as "+180% **Impact**", repeated on `W:Damage/Puncture_Damage`. The module, WFCD and `W:Piercing_Caliber` say **Puncture**.
  - `W:Gladiator_Set`, edit of 2026-12-23: the column "at 12x" changed from 110 % to 120 % per piece (10 % × 12). `W:Blood_Rush` still uses "(Combo Multi − 1)". No comment or test supports the change. Keep `0.10·N·(M − 1)`; the spec's citation "110 = 10 × 11" (04 line 2047) no longer matches the page.
  - WFCD `v1.1276.74`: zaw and kitgun parts carry garbage damage (Balla `cold = 4.45e16`); Range Advantage, Eximus Advantage, Combat Reload and Metamorphic Magazine vanished from `Mods.json`, while the wiki module still has them. No patch note removes them. `damagePerShot` grew from 20 to 23 entries for the new types.
- Proposed correction: assert ranges on imported damage; treat a mod missing from one source as a report line, not a deletion.
- Confidence: high
- Verification: confirmed (2026-12-28): (minor) "+180% Impact" on `W:Damage/Puncture_Damage` L158-183; Gladiator column 120-720 %, changed by an anonymous edit on 2026-12-23 without a comment; Balla `cold` 4.45e16; exactly those four mods are gone from WFCD `Mods.json`; `damagePerShot` 20 to 23.

### AUD-GC-29 Arbucep multishot now includes stacking arcanes
- Severity: minor
- Kind: outdated
- Spec location: 06 §6.8 (line 765 on), E-6.14b
- Evidence: U45 L3902: "Fixed Arbucep's passive not working with sources of 'dynamic' multishot, namely Primary Blight, Primary Frostbite, and Primary Overcharge."
- Proposed correction: state that the damage factor of a volley group uses the full modded multishot, conditional sources included. The spec does not say so today.
- Confidence: high
- Verification: confirmed (2026-12-28): (minor) U45 L3902 read; 06 §6.8 speaks of multishot as a factor without saying which sources count.

### AUD-GC-30 Anarchs scaling is now sourced
- Severity: minor
- Kind: outdated
- Spec location: 05 §6.1 (Orokin row), D-044, OQ-503, EC-05-13
- Evidence: `W:Enemy_Level_Scaling` (2026-12-14) now reads "The formula by which **Anarchs and Corrupted** health scales" and the same for shields; the old text listed Anarchs with Murmur and Sentient. It also moved the binary32 blend to growth terms: `g = g1 + (g2 − g1)·s`, then + 1.
- Proposed correction: drop the UNVERIFIED mark for Anarchs. Check 05 §6.3 against the new evaluation order (1 is added **after** the blend); for health, shields and armor this moves the last bits only (relative 2·10⁻⁶ at most, scanned to level 9999), but for **overguard** up to 0.06 % (level 794: multiplier 105,729 instead of 105,792). The page also fixes the order `((g2 − g1)·(3 − 2t))·t²` and forbids pre-grouping `s`, which E-5.2 does. TV-05-07 changes from 1,048,576 to 1,048,577.
- Confidence: high
- Verification: corrected (2026-12-28): (minor) page and its November revision read (the old text put Anarchs with "Murmur, Sentient"). Changed: the effect of the new evaluation order was computed; it is visible on overguard.

### AUD-GC-31 CO catalogue: two new rows, renamed attack labels
- Severity: minor
- Kind: outdated
- Spec location: 04 §2.14 (rows and join labels)
- Evidence: comparison of the catalogue, 2026-11-23 against 2026-12-27. No value or behaviour of an existing row changed. New: Corecracker "Normal Attack" adding 550 / 550 and "Alt-Fire Direct Hit" **multiplying** 75 / 75. Attack names were changed to match the data module (e.g. "Main-fire" → "Auto", "Heavy Attack 1 Daggers" → "First Heavy Attack - Toxic Spines"), and columns were reordered with a projectile-type column first. The page is now split; `/Testing` lists Vondar, Dabormu, Vitrica Prime as untested and Rauta Prime as "Likely Additive".
- Proposed correction: add the two rows; an importer must key on column headers, not positions.
- Confidence: high
- Verification: confirmed in part (2026-12-28): (minor) both Corecracker rows found (catalogue L772, L774); the claim that no existing row changed was not rechecked.

### AUD-GC-32 More interactions of the combined types: status-count passives, Tau passive, Melee Doughty (added by verifier)
- Severity: minor
- Kind: gap
- Spec location: 04 §5.4 Melee Doughty row and 02 E-2.5a; weapon passives in 04 (no entry for Galariak Prime or Venato Prime)
- Evidence:
  - `W:Galariak_Prime`: flat +10 % crit chance per unique status type; "Bind, Marrow, and Rend procs do not count for the passive" (Tau does). The CO count of AUD-GC-09 must therefore not be reused for this passive.
  - `W:Venato_Prime`: "Applying a Status Effect has a 100% chance to proc a Tau status"; bug: "Applying Radiation, Bind, Marrow, and Rend status effects does not proc Tau through the passive."
  - `W:Melee_Doughty` uses "Modded Puncture Damage / All Modded Damage". When Puncture combines into Marrow, r_PUN is 0 and by this formula the bonus is 0. No page says so: inference, UNVERIFIED.
- Proposed correction: give the count function a per-consumer exclusion set; add both passives (see also `audit-2026-12-melee.md` §3); let E-2.5a read r_PUN after the Tau combination and test it.
- Confidence: high for the two passives; low for Melee Doughty
- Verification: added by verifier (2026-12-28) from the pages named.

## 3. Per-weapon and per-attack exceptions

| Weapon / attack | Behaviour | Source | Detection from data | In the spec today? | Verdict (2026-12-28) |
|---|---|---|---|---|---|
| Vondar, primary | 6 pellets, 6 ammo per shot; "**Multishot increases the weapon's damage rather than increasing projectile count**" | `W:Vondar` | no field; `Multishot = 6` looks ordinary. Hand list, with Arbucep | no (the Arbucep rule in 06 §6.8 is the model) | confirmed; module Multishot 6, AmmoCost 6 |
| Vondar, alternate fire | needs 18 primary hits per use, "Does not use ammo" (module says `AmmoCost = 1`, wrong); 6 projectiles, each up to 3 additional hits on nearby enemies; "Galvanized Savvy mod doesnt work on Alternate Fire" | `W:Vondar` | hand list: gauge-gated by **hits**, not kills | no. 06 §6.7 covers kill-charged gauges only; a hit-charged gauge has a computable steady rate | confirmed; the "module is wrong" reading rests on the page's "Does not use ammo" |
| Vondar, falloff | module `{StartRange 20, EndRange 30, Reduction 0}`: no reduction | module | `Reduction = 0` | works with E-6.20; the value looks unfinished | confirmed |
| Corecracker, primary | exalted model 2; CO adding | `W:Corecracker`; CO catalogue | `Class = "Exalted Weapon"` | no | confirmed; the ability page calls the shot hitscan, module and CO catalogue say projectile |
| Corecracker, alt-fire (Fan the Hammer) | fires the whole magazine; "listed as a 3x Burst ... actual burst size is equal to the weapon's current magazine capacity"; direct hit CO multiplying | same | `Trigger = "Mag Burst"` | yes: MAG_BURST (06 line 184) schedules it; the CO behaviour is missing | confirmed; the page lists the multiplying CO as a known bug |
| Rauta Prime | 2 combo per pellet, **36** per shot (Rauta 28); the cap carries over between shots | `W:Rauta_Prime` | no field; hand value per weapon (36, and 28 for Rauta) | Rauta only (07 line 493) | confirmed; "cap floats over to the next shot" is new for the spec too |
| Vitrica Prime | combo duration 10 s; glass explosion: takes base damage, crit, status chance; **not** Condition Overload, physical or elemental mods | `W:Vitrica_Prime` | `ComboDur = 10`; attack name "Glass Explosion" | combo: Vitrica only (07 EC-07-13); the explosion's exclusions are missing for both | confirmed; also not affected by Valence Formation and Blazing Glory; affected by Pressure Point, Melee Duplicate, Toxic Lash |
| Rain & Shine | 3+ enemies within 5 m: +150 % finisher damage, "additive to Finishing Touch" | `W:Rain_&_Shine` | hand list | no; T-34 mode only | confirmed |
| Dabormu, slide | launches orbs with forced Knockdown and Tau; up to 3 orbs | `W:Dabormu` | **not in the module** (3 attacks only) | no; matters as a Tau primer | confirmed |
| Komorex, 3.5× zoom explosion | Primary Compression now works | AUD-GC-15 | compression table | no entry; import covers it | corrected: the spec has no compression entry for Komorex (it imports the table); see AUD-GC-15 on how well the row is tested |
| Trumna, Shedu, Bubonico | Primary Compression currently broken | AUD-GC-15 | compression table "Bugged" | Trumna listed as adding | confirmed (04 line 813) |
| Trumna radial | radius can now be increased by Firestorm | `W:Trumna` (edit 2026-12-16) | — | EC-06-38 says it cannot | corrected: `W:Trumna` L45 says it can, `W:Trumna_Prime` L46 still says it cannot; one anonymous captura test. No effect at d_aoe = 0, but R_mod of a compression row would use it |
| Lanka | no fire-rate delay after a charged shot | AUD-GC-16 | `CalcIgnoresFireRate` | by `math.huge`, which is gone | confirmed |
| Evensong | Puncture 7, unaffected by the +1 mods; no Marrow from forced procs | AUD-GC-07, -08 | hand list (exists) | partly | confirmed |
| Ignis (not Ignis Wraith) | 1× headshot weapon | `W:Enemy_Body_Parts` (new subsection; the old text named both) | hand list | 02 line 631 lists both | confirmed (`W:Enemy_Body_Parts` L1024; the November text named both) |
| Coda Bassocyst, Phantasma alt-fires | cannot trigger Chipflip; Convectrix can with 2 beams; "bouncing shots from Sporelacer count as a single hit" | `W:Shotgun_Chipflip` | hand list | no | confirmed |
| Garuda Talons | now receive "Elemental Augment mod buffs" (Shock Trooper, Fireball Frenzy, …) although exalted weapons do not | U45 L3891 | `Class = "Claws"` | yes, by class | confirmed; the exclusion of exalted weapons is on `W:Shock_Trooper` L35 and `W:Fireball_Frenzy` L31 |
| Deconstructor (added by verifier) | shots cycle Impact, Puncture, Slash; each shot combines with Tau on its own | `W:Deconstructor` L36 | three attacks with one physical type each | no | confirmed |

## 4. Detection patterns

| Predicate | Behaviour | Coverage | Where it fails | Verdict (2026-12-28) |
|---|---|---|---|---|
| mod line text `^\+X% (Impact\|Puncture\|Slash)$` | P_t | 40 mods + flawed variants | none seen | confirmed on the whole module after stripping the `<DT_…>` tag; WFCD needs the unreleased `Expert` copies filtered first (AUD-GC-02) |
| line "Increase max stacks of Puncture Status by +N" | β_PUN | 4 mods | — | confirmed: exactly 4 lines in the module |
| line "+X% Tau Damage" (`<DT_SENTIENT_COLOR>`) | τ | 7 mods | "+11% Tau Resistance" on the Umbral mods uses the same tag: match the word "Damage" | confirmed; the shared tag is WFCD v1.1276.74 only, the wiki module writes `<DT_SENTIENT>` on the Umbral mods |
| τ > 0 and an active IPS mod on a type with B'_t > 0 | combine (AUD-GC-06) | every weapon with physical damage; **not** pure-elemental weapons such as Haalvu, Grimoire | IPS from valence or stance alone must not trigger it | confirmed, evaluated per attack (AUD-GC-06) |
| line contains "to enemies open to Mercy Kills" | ΣWP, target condition | 3 mods | spelled "Weakpoint" | confirmed: 3 mods |
| number of `UpgradeTypes` entries ≠ number of stat lines | distrust `UpgradeTypes` | 17 reworked or new mods (AUD-GC-03), 89 in all | — | corrected: 17 mods from U45 and about 70 older ones differ too, so the predicate fires on 89 of 567 weapon-side mods. Use the text always; do not treat a mismatch as an exception |
| `CalcIgnoresFireRate`, `CalcIgnoresReload` | 1/FR = 0; no reload | 1 and 2 weapons | — | confirmed: Lanka; Epitaph and Epitaph Prime |
| faction string "Fornax Drowners" and name starts with "Hokra-" | Hokra adaptation | 6 records | store as an id list | confirmed: 6 records |
| Primary Compression: projectile AoE on a primary or arch-gun, not a beam | multiplicative | 48 of the table's 79 rows read "Multiplicative", 8 "Additive" | hitscan AoE is additive; bugged rows (4 weapons) and the 0 % rows need the table | corrected: the table has 48 "Multiplicative" rows. The rule itself holds on all rows: every multiplicative row has a projectile parent and all 8 additive ones (and the bugged Trumna primary) a hitscan parent in the weapon modules (Kuva Ayanga and the kitgun rows not looked up) |

## 5. Toggle candidates

Not verified row by row (proposals, not claims). Values repeated from section 2 carry the verdicts there; the Fornax Ante and Black Rain rows were not checked.

| Proposed toggle | Scope | Default | How to set it automatically |
|---|---|---|---|
| Primary Compression mode: auto / multiplies / adds / off | per attack | auto = table row; "Bugged" → off with a notice | imported table; fallback: projectile AoE multiplies, hitscan AoE adds, beam off |
| Target open to Mercy (Exploitation, Death Sender, Final Mercy) | per build | off | in the TTK pass switch on when health falls below the threshold (needs a per-enemy value; +8 % per Impact stack, maximum +40 %) |
| Shotgun Chipflip: Heads active, Tails active | per weapon | auto | pellets that hit = MS × T-41 hit fraction; ≥ 3 on the T-03 part turns the matching buff on; force off for the exceptions of section 3 and arch-guns |
| Primary Darkshot active | per build | off | offer it when the target has overguard and the frame can turn invisible |
| Secondary Dauntless active | per build | off | user's overguard ÷ 18 gives the number of empowered hits |
| Arcane Thermodynamic stacks (Cold, Heat), 0-10 each | per build | 0 under `simulated`, 10 under `all_max` | none: orb pickup is external |
| Undying Rampage 0-40, Blazing Glory 0-25 stacks | per build | as other on-kill stacks (T-02) | kill rate as in T-02 |
| Brysko: Blood Gambit on; Takedown share | per build | off | Takedown off when the target has overguard or cannot be lifted |
| Rain & Shine Sunshower | per weapon | off (single target) | on when a multi-target mode has ≥ 3 enemies within 5 m |
| Fornax bonuses (The Fornax Ante): +25 % Cold and Radiation, +25 % physical, +50 % to Overguard, +25 % heavy weapons to Sentients, +2 Bind stacks | global | off | show only when the target is a Fornax Drowner. Buckets are not documented |
| Black Rain / hive-drowned enemy | global | off | no stat values published |
| Enemy scaling class override (Default / Orokin) | per enemy | Default for the new factions | remove after the test below |

## 6. Open questions for in-game testing

1. **Scaling of Sump Dazannah.** Simulacrum, Sump Marauder, level 100, no Steel Path, not Eximus: health **35,033** (Default) or **81,537** (Orokin, as Anarchs). Fornax Drowners: Drowner Clotholyst (base 375), level 100: 40,423 (Default) or 94,082 (Orokin).
2. **Within-mod order.** Lesion or any melee weapon with all three physical types, only Rending Strike and Sensate Strike: arsenal shows Marrow (wiki) or Rend (inspiration).
3. **Riven order.** A riven with two physical traits plus a Sensate mod: does the last displayed trait win, as for elements?
4. **Phoenix Talons with Bind.** Fragor Prime (IMP 189, PUN 40.5, SLA 40.5), Heavy Trauma + Sensate Strike, Phoenix Talons on and off, neutral target: is the +30 % lost completely, only the Impact-weighted share, or spread over Puncture and Slash?
5. **Puncture cap.** Piercing Caliber on a Braton Prime: stacks shown on a normal enemy (6 expected), an Acolyte (4 or 5), an Eximus with overguard.
6. **Kinbound pair.** Both mods at rank 10 on a Lex against a Drowner Soldato: Sentient multiplier 1.70 or 2.40, compared with an equal-health neutral target.
7. **Secondary Dauntless.** Lex with Hornet Strike: white hit without and with the arcane. If the +36 is multiplied by mods the difference is 36 × 3.2 = 115.2; if it is added after mods it is 36.
8. **DoT "+1" and status damage.** 40-damage seed, +90 % status damage, no elemental or faction bonus: Toxin tick 38.5, shown as 39 (floor(38.5 + 0.5)) under the new formula, and 38.95, also shown as 39, under the old one. Use a seed of 10 with +165 % status damage instead: new (26.5 + 1)·0.5 = 13.75 → **14**; old (10 + 1)·0.5·2.65 = 14.575 → **15**.
9. **Bind duration.** Status icon timer: 7 s or 8 s.
10. **Primary Compression on Trumna, Shedu, Bubonico** after the next hotfix.
11. **Hokra per-hit cap.** One overkill hit at full health: 10 % of health removed?

## 7. Checked and found correct

- No existing primary, secondary or arch-gun had its base damage, crit, status or fire rate rebalanced in U45: WFCD `v1.1276.51` against `v1.1276.74` differs only by data-format additions (Lanka speed, Opticor charge time).
- 1/32 quantization, armor formula and clamp, disposition 1.2, 75 % ammo-efficiency cap, Arcane Pistoleer, Arcane Precision: unchanged (AUD-GC-01).
- The 14 existing faction rows of 05 §5.1 equal (checked with a script) the current `Module:DamageTypes/data` for every faction listed there.
- Tau status: +10 % status chance per stack, 10 stacks, 8 s, multiplicative (03 E-3.3, 02 M_sc,t); forced procs do not gain from it.
- Sentient adaptation gates (25/45/65/80 %) and resistances (90/80/75/70 % and the extra 40 %) are still what `W:Sentient` says.
- The CO catalogue values of 04 §2.14: no existing row changed (not rechecked by the verifier).
- E-6.23 parent rules and E-6.24 "once per chain" give the same result before and after the module corrections.
- Hunter Synergy, Contagious Bond, Tenacious Bond on Laika: companion-only changes, out of scope as 00 §1.3 says.
- Garuda Talons treated as non-exalted (01 Table 4.3-A): agrees with the U45 fix.
- D-306's decision (host damage at Blast detonation): now confirmed.
- Inspiration changelog items that agree with the spec: Primary Compression per attack, Heat strip ramp, distance falloff, shield gate, Tau and the combined types, Kinbound, Chipflip values, Elemental Focus.
- `@wfcd/items` is the right package name in `docs/data/pipeline.md`; the unscoped `warframe-items` is not.
- Verifier (2026-12-28): the 14 faction rows and the "no ranged rebalance" statement were recomputed from the modules and WFCD and hold.

## 8. Refuted during verification

No finding was refuted. Statements inside findings that were wrong and are now corrected, so that nobody repeats them:

- "Flawed variants moved from +60 % to +100 %": only Flawed Heavy Trauma and Flawed Jagged Edge did (AUD-GC-02).
- "Set detection from data fails" for Kinbound: WFCD `modSet` has it (AUD-GC-11).
- "Arcane Rapport ... exclude": it raises companion weapon damage, which is in scope for robotic weapons (AUD-GC-21).
- "The new blend order affects the last bits only": overguard moves by up to 0.06 % (AUD-GC-30).
- "Komorex ... listed as not working" in the spec: the spec has no such entry (section 3).
