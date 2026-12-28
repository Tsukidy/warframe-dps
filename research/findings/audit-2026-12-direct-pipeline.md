Status: cross-checked (2026-12-28, one verifier pass)

# Audit 2026-12-28: direct-hit pipeline (damage composition, crit, status chance, multishot)

## 1. Scope and method

**Verification pass (2026-12-28).** Every finding in section 2 has a `Verification` line; checked rows of sections 3 to 5
carry a verdict. Result: 12 confirmed, 7 corrected in place (AUD-DP-01, -03, -05, -06, -08, -09, -16), none refuted, one
added (AUD-DP-20). AUD-DP-03 went from major to minor. The recomputed numbers in section 2 were redone in python3 and
all reproduce. Not redone: the full test-vector sweep in the table below, and section 7.

**Main result.** For the game version the spec targets, the structure of the direct-hit formulas E-1 to E-12 agrees
with the wiki (exceptions: AUD-DP-10, -11, -12, -17), and every test vector I recomputed reproduces. But the game has moved: **Update 45 "Tau" was released on 2026-12-09** (newest hotfix
45.0.5.1, 2026-12-17). It adds a new step to damage composition, changes nearly every physical mod, and adds
weak-point and arcane effects that the spec does not contain. The cached wiki data modules already hold U45 values, so
data and spec no longer describe the same game.

**Read.** Spec: `00` §1.1, §1.4, §2, §3, §5.2, §6, §7, §8; `01` in full; `02` §1 to §9. In `03`, `04`, `05`, `06` only
the lines found by grep. Earlier research: `wiki-core-damage-formula.md` (formula and open-question parts).

**Wiki pages** (fetched 2026-12-28, cached in `research/external/cache/wiki/`, `/` written as `__`): Damage,
Damage/Calculation, Critical_Hit, Status_Effect, Multishot, Enemy_Body_Parts, Calculating_Bonuses, Damage/Tau_Damage,
Bind, Marrow, Rend, Impact and Puncture damage pages, Faction_Damage_Bonus, Update_45:_Tau, Riven_Mods, and the pages of
the mods, arcanes and weapons cited below. `Weak_Point` and `Headshot` only redirect to Enemy_Body_Parts. I also read
page revision dates to separate text that is newer than the spec (2026-11-24). `L<n>` after `W:` is a line of the cached
copy.

**Data modules:** scripts over `Module_Mods_data.lua` (1,688 entries matched) and the `Module_Weapons_data_*.lua` files
(784 weapons, 1,811 attacks; the modular and most companion entries were not matched by my parser and are not counted).

**Inspiration:** `min.pretty.js` v5.07, by function name, read but not executed (except one two-line check with node).

**Recomputation** (python3, my own implementation written from the documents' formulas and inputs):

| Set | Reached | Result |
|---|---|---|
| `01` §5 worked example | all printed totals | reproduces |
| TV-01-01 to TV-01-39 | 39 of 39 vectors, 185 numeric checks, incl. the 48 HCET cells | all reproduce |
| `01` compatibility-profile values | TV-01-01, -02, -04, -14 | all reproduce |
| `02` §5 worked example | E[c], Part × E[c], per shot | reproduces |
| TV-02-01 to TV-02-26 | 25 of 26 vectors, 241 numeric checks | all reproduce |
| `00` §3.8 | steps 1 to 10, 38 values | all reproduce (see note) |

Not reached: the Monte Carlo runs of TV-02-22, -25 and -26 (only their closed forms were checked; TV-02-22 is
therefore counted as not reached), the non-numeric rows (for example "nothing", "exactly one extra Heat"), the F-value
list of TV-01-22 except the Roar and sum examples, and the "old reading" side remarks of TV-01-26.
Note on §3.8 step 1: f1 = 256.17474 and HP = 73,621.375 come out only if the **exponents are also f32**
(`f32(2.12)`, `f32(0.72)`); with f64 exponents f1 is 256.17485 and HP 73,621.360. NP-2 is owned by `05`; I only note
that an implementer needs that detail.

**Not covered:** full review of `03`, `04`, `05` (other audits); kitgun, zaw and companion attack data; in-game tests.

## 2. Findings

### AUD-DP-01 Tau mods and the combined physical types Bind, Marrow and Rend are missing
- Severity: critical
- Kind: outdated
- Spec location: `01` §4.10.1 (line 431), §4.12 E-1.9 (line 622); `00` §2.2 (lines 188-190), E-2 (lines 407-412)
- Spec says: only HEA, COL, ELE and TOX combine; TAU is an innate-only type (`r_t = B'_t/B'`). `DamageType` and
  `StatusType` have no Bind, Marrow or Rend. No document in `docs/` contains "Sensate", "Marrow" or a Tau mod (grep).
- Evidence:
  - `W:Update_45:_Tau` L3123-3158: 7 new mods "which allow you to add Tau Damage": Sensate Rounds, Shell, Shot, Strike,
    Claws +90 %; Sensate Edge, Barrel (arch weapons) +120 %.
  - Same page, L3173-3185: "Bind Damage: Tau + Impact", "Marrow Damage: Tau + Puncture", "Rend Damage: Tau + Slash";
    "A weapon's base physical damage type does not determine the new combined damage types created ... You will need to
    equip both an IPS Mod and a Tau Damage Mod together ... However, a weapon must have base physical damage".
  - `W:Damage/Tau_Damage` §Damage Type Combinations: "Mods that add Tau to weapons will add an amount to the weapon's
    Base damage, just like other Elemental mods"; "The resulting damage amount of a combined type is simply the sum of
    those 2 damage types. If a weapon has modded damage of 20 Impact and 190 Tau, it will result in 210 Bind"; IPS "will
    only combine with Tau if an IPS damage type is present (non-zero), the amount was modified by mods, and it is in the
    correct position if multiple IPS types were modded for"; "if the mods Rending Strike, Sensate Strike, Heavy Trauma
    are added in that order ... then Puncture will be combined into Marrow"; an Impact valence "is NOT sufficient ...
    However additionally adding an Impact mod, does allow combination"; "Riven Mods can serve to enable combinations,
    even if the physical type is modified negatively but not to 0"; a forced physical proc "will not combine with Tau".
  - `W:Damage/Bind_Damage` §Tips: a riven with an Impact curse "can still be used to create Bind damage, provided the
    curse's effect does **not** exceed 100%". So the type combines only while its total bonus is above −100 %.
  - `Module:DamageTypes/data`: Bind, Marrow and Rend have no active `Positives` or `Negatives` (only empty, commented-out
    placeholders); Tau has `Positives = {"Sump Dazannah"}`. The three rows of `W:Damage/Overview_Table` are blank, and the
    in-game descriptions quoted on their pages list no damage efficacy (Tau's does). So a combined type **loses** the
    faction modifier of its physical part.
  - Calculation (per unit Y0, no crit, no armor). Treating Tau as a separate type overstates damage: pure-Impact weapon
    with Heavy Trauma (+1.5) and Sensate Strike (+0.9) against Grineer: separate 80/32 × 1.5 + 29/32 = 4.656, Bind
    109/32 = 3.406 (**+36.7 %**). Braton Prime with Sawtooth Clip (+1.5) and Sensate Rounds against Infested: separate
    3.5625, Rend 2.8125 (**+26.7 %**).
  - Procs: in the Braton case the Slash weight is 0.533 if separate and **0** with Rend (Rend 0.856). Rolled Bleed
    disappears.
  - Reach: 545 of 612 primary, secondary and melee weapons have a physical type on their first listed attack.
- Proposed correction: add `BIN`, `MAR`, `REN` to `DamageType` and `StatusType`, and a step between E-1.6 and E-1.9:
  ```text
  E-1.16  T     = Σ active Tau bonuses (Sensate mods)            fraction of B', class noncombining with elements
          order = physical types named by an active physical mod or riven row, value ≠ 0, in slot order; inside one mod
                  or riven the last listed type first; duplicates dropped. Valence and stance bonuses do not count.
          p     = first type in order with B'_p > 0 (valence included) and 1 + P_p > 0 (total bonus above −100 %)
          T > 0 and p exists:  r_comb(p) = phys_p + B'_TAU/B' + T ;  r_p = 0 ; r_TAU = 0     (IMP→BIN PUN→MAR SLA→REN)
          else:                r_TAU = B'_TAU/B' + T
  ```
  Quantize the combined type once (E-1.10). φ = 1 for every faction. The type is reduced by armor. The status effects
  have no damage effect on the target except Marrow's redirection of damage the player takes; they do count for
  Condition Overload (`W:Condition_Overload_(Mechanic)` L171-176, L190 list Bind, Marrow, Rend and Tau).
  New vectors: Braton Prime + Sawtooth Clip + Sensate Rounds: q IMP 2, PUN 11, REN 77 (/32), Σ 90/32. Wiki sum check:
  20 IMP + 190 TAU = 210 BIN.
- Confidence: high for the combination and the sum (patch note, wiki page and inspiration agree). Medium for the order
  inside one mod: the wiki example with Rending Strike (data text lists Slash, then Puncture) fits "last listed first",
  while the inspiration's order for the same mod yields Slash (AUD-DP-16). Single quantization is inferred from the
  sentence on summed elements in `W:Damage/Calculation`. UNVERIFIED: that a later type in the order takes over when the
  first is ineligible, and that innate Tau joins the sum (both from the inspiration's `applyTauDamage` only). Tests Q-1 to
  Q-3.
- Verification: corrected (2026-12-28): patch note, Tau, Bind, Marrow and Rend pages, the module and the
  inspiration's `applyTauDamage` / `getTauPhysicalModOrder` all support the mechanic and the plain sum; the two overstatement
  figures (+36.7 %, +26.7 %) reproduce; no spec document mentions the types. Changed: the eligibility condition was "value ≠
  0" and is now "total bonus above −100 %", because the Bind page says so and the inspiration does the same (`-1 < n[q]`).
  With U45 riven curses of −146 % to −178 % the old rule would have produced a combined type from a negative one. Also
  reworded the module evidence (the entries are commented-out placeholders, weaker than a stated "none").

### AUD-DP-02 The game baseline is one major update behind
- Severity: critical
- Kind: outdated
- Spec location: `00` §1.1 (lines 87-103)
- Spec says: target "Warframe Hotfix 44.1.4 / 44.1.4.1"; "When the game baseline moves, every register row and open
  question that cites a patch number MUST be re-checked".
- Evidence: `W:Update_45:_Tau`: Update 45 dated December 9, 2026 (L937), then 45.0.1 to 45.0.5.1, the last dated
  December 17, 2026 (L345-346). `Module:Mods/data` was last edited 2026-12-28 and holds U45 values (Sawtooth Clip "+150%
  Slash"; Sensate Rounds `Introduced = "45"`). An engine built from today's data and this spec mixes two versions.
- Proposed correction: move the baseline to 45.0.5.1. U45 items that touch this topic: AUD-DP-01, -03 to -09, -13.
  One change was made and reverted inside U45, so it needs no rule: 45.0.3 removed recursive status chance effects,
  45.0.4 "Reverted the Status Chance Recursion change".
- Confidence: high.
- Verification: confirmed (2026-12-28): dates in `W:Update_45:_Tau` (December 9; 45.0.5 + 5.1 on December 17), the 45.0.3
  recursion change and its reversal in 45.0.4, the module revision of 2026-12-28 and `00` §1.1 all read as stated.

### AUD-DP-03 Rules R2 to R4 do not decide the base-damage line of four U45 mods (only `04` §5.1 does)
- Severity: minor (was major)
- Kind: flaw
- Spec location: `01` §4.8 R2 to R4 (lines 323-348)
- Spec says: the n-th `UpgradeTypes` entry belongs to the n-th description line; a line is in bucket A if its entry is
  `WEAPON_DAMAGE_AMOUNT` or `WEAPON_MELEE_DAMAGE`; R4 covers mods whose `UpgradeTypes` is absent.
- Evidence: these mods have two description lines but one `UpgradeTypes` entry, `WEAPON_PERCENT_BASE_DAMAGE_ADDED`:
  Collision Force ("+180% Impact", "+60% Melee Damage"), Crash Course, Full Contact and Pummel ("+180% Impact", "+60%
  Damage"). The second line has no entry, so neither R2, R3 nor R4 decides it. `04` §5.1 does decide it: its text table, written
  "so the importer can map the text", puts "+X % Damage" on guns and "+X % Melee Damage" in A. An importer built from `01`
  §4.8 alone drops the line; for Collision Force that is a factor 1.60 with no other damage mod and 3.25/2.65 = 1.226 next
  to Primed Pressure Point.
  The same scan found 8 more unconditional damage lines without a usable entry, all with `UpgradeTypes` absent (R4
  applies): the three Semi-… Cannonades, Amanata Pressure, Higasa Serration and three beast-claw Conditioning mods. 36
  lines are handled correctly by R2. More widely, 113 of the 780 non-Conclave mods that have `UpgradeTypes` have a
  different number of entries than description lines, so position alone is a weak key for any stat, not only damage.
- Proposed correction: in `01` §4.8 add **R2b**, pointing to `04` §5.1: if a mod has more stat lines than `UpgradeTypes` entries, classify each line by its
  text; an unconditional line matching `^[+-]N% (Melee )?Damage$` is in A. The data build must report every line whose
  text class and `UpgradeTypes` class differ or are missing.
- Confidence: high for the data pattern. That the +60 % is additive with Serration is the default rule of R4; the
  Collision Force page only says "increases the Impact damage and base damage".
- Verification: corrected (2026-12-28): the module data is as described (my own parser: the same 4 mods, the same 8 with
  absent `UpgradeTypes`, 36 lines correct, 112 of 773 mods with unequal counts). But the spec is not silent: `04` §5.1 maps
  exactly these lines to A, so the spec as a whole gives the right result and only `01`'s rule list has a hole. Title,
  severity and evidence changed. The same mismatch exists on Focus Fire, Overkill and Crack Shot, whose single entry
  (`WEAPON_PERCENT_BASE_DAMAGE_ADDED`) belongs to the second line, not the first.

### AUD-DP-04 Physical mod and riven values changed; hard-coded values and vectors are stale
- Severity: major
- Kind: outdated
- Spec location: `01` §8 (lines 954-959) and TV-01-03, -12, -21, -26, -30; `02` TV-02-14; `04` riven base table (rows
  "Impact / Slash", "Puncture")
- Spec says: Piercing Caliber 1.2, Primed Heavy Trauma 1.65, Rupture 0.9, Concussion Rounds 0.9, Jagged Edge 0.9 as
  "max rank from `Module:Mods/data`"; riven physical base 0.0133 per rank unit (archgun 0.01).
- Evidence: `W:Update_45:_Tau` L3194-3365 and the module: 0.9 → 1.5, 1.2 → 1.8, 1.65 → 2.75, status dual-stats 0.9 →
  1.2, Rending Strike 0.8/0.6 → 1.1/0.9, Accelerated Blast 0.6 → 0.9, Amar's Contempt Slash 0.3 → 0.6. Second lines
  added: the 180 % Slash mods "+45% Status Duration", the 180 % Impact mods "+60% Damage", the 180 % Puncture mods
  "Increase max stacks of Puncture Status by +1". "Riven Mods with IPS bonuses will also receive a x1.5 increase".
  `W:Riven_Mods` base table L890-899 now lists 180 % for all five weapon columns.
  The patch text writes "+180% Impact" for the four Puncture mods; the module and the mod pages say Puncture (typo).
  Recomputed vectors with current values:

  | Vector | Old | With U45 values |
  |---|---|---|
  | TV-01-03 (PUN 1.8) | PUN 6/32, 951.5 | PUN 8/32, 962.3125 |
  | TV-01-12 (b) (SLA 1.5) | 7, 4, 30, 12; 202.0625 | 6, 4, 37, 12; 224.9375 |
  | TV-01-21 (IMP 2.75) | HEA 85/32; 890.625 | HEA 120/32; 1164.0625 |
  | TV-01-26 (SLA 1.5) | 4, 2, 64; 2295.5625 | 4, 2, 81; 2853.05625 |
  | TV-01-30 (b) (IMP 1.5) | 32, 20; 54.6 | 40, 20; 63.0 |
  | TV-02-14 Doughty (PUN 1.8) | 9.7 | 10.1 (raw 10.060) |

  TV-01-13 (b) and TV-01-20 name changed mods but keep their results.
- Proposed correction: keep the old vectors as formula vectors with literal inputs, and stop calling them current mod
  values; add the right-hand column as data-driven vectors. Set the riven physical base from the wiki table.
- Confidence: high for mods. Medium to high for archgun rivens: the wiki's 180 % is ×2 of the spec's 90 %, not ×1.5, but
  the inspiration v5.07 has the same 180 for all five classes (L10236-10237).
- Verification: confirmed (2026-12-28): patch list, module descriptions (Piercing Caliber +180 % Puncture, Primed Heavy Trauma
  +275 %, Rending Strike 90/110) and the riven base table read as stated; all six recomputed vectors reproduce exactly. Added
  the inspiration's riven base value to the confidence line.

### AUD-DP-05 The Puncture stack cap can now be raised by a mod
- Severity: major
- Kind: outdated
- Spec location: `02` E-2.4 `punc_cc(n_PUN)` (line 277); `00` §2.4 `punc_cc` (line 292); cap rule in `03` E-3.2 (line 300)
- Spec says: cap 5, or 7 with Evensong. The value formula is already general: `00` §2.4 and `03` write `0.05·n` for n ≤
  cap_PUN. Only the cap rule E-3.2 has no term for a mod.
- Evidence: `W:Piercing_Caliber`: "Now increases maximum Puncture stacks by 1". Same line on Breach Loader, Bore and
  Auger Strike (patch L3260-3294). Inspiration: `getStatusStackBonuses`, `statusStackLimit` (JS(v5.07) L14077-14089) add
  the bonus to the cap **and** to the enemy cap.
  At 6 stacks the bonus is +0.30 instead of +0.25: in the `00` §3.8 state B build E[c] rises from 2.8706 to 3.0406
  (+5.9 %).
  `W:Evensong` L45-47 states two interactions: the mod "will not increase the number of Puncture stacks applied by the
  radial attack", and on enemies usually capped at 4 (Acolytes, Overguard) its additional stack "will not increase such
  enemies past 5 stacks".
- Proposed correction: in `03` E-3.2 use `cap_PUN = 5 + s` with s = Σ of the mod's stack bonus; `punc_cc` needs no change.
  On Evensong keep 5 on capped and overguarded enemies, whatever s is. UNVERIFIED: the cap of other weapons on 4-capped
  enemies (the inspiration adds s to the enemy cap, giving 5) and whether Evensong's own cap of 7 becomes 8. The planned
  Marrow cap bonus is not live ("will require a code change to enable it in a future update").
- Confidence: high for the cap. Medium to high that the sixth stack gives another +5 % crit chance: no page states it for
  the mod, but Evensong's 7 stacks give 35 % (`W:Evensong` L17), so stacks beyond 5 keep the same value.
- Verification: corrected (2026-12-28): mod pages, patch note, module and `statusStackLimit` / `getStatusStackBonuses` confirm the
  cap; E[c] 2.8706 → 3.0406 reproduces. Changed: the proposed `punc_cc` edit is already in the spec, so the correction is
  limited to E-3.2; the Evensong interaction was called UNVERIFIED but is partly stated on `W:Evensong`.

### AUD-DP-06 New weak-point damage, crit and status sources are not in the buckets
- Severity: major
- Kind: gap
- Spec location: `02` §4.2 table (lines 310-319), §4.3 table (383-390), §4.5 table (line 616), §4.6 table (677-684)
- Spec says: ΣWP members are Acuity, Seek, riven, custom stat. None of the sources below is named in any document. The
  unconditional lines of Focus Fire, Overkill, Crack Shot, Caustic Fortuity and Caustic Ruinate are nevertheless covered by
  the generic text table of `04` §5.1 ("+X % Weak Point Damage", "+X % Critical Chance", "+X % Critical Damage"); for them
  only the member lists of `02` need the names. The other rows are conditional or are arcanes and an aura, which enter the
  engine only through a catalogue entry, so today they are lost (or worse, see AUD-DP-20).
- Evidence and bucket:

  | Source | Value (max rank) | Bucket | Citation |
  |---|---|---|---|
  | Focus Fire, Overkill, Crack Shot | +1.80 weak-point damage (+0.60 ELE / TOX / COL) | ΣWP | `W:Update_45:_Tau` L3420-3427; `W:Enemy_Body_Parts` weak-point gallery |
  | Exploitation, Death Sender, Final Mercy | +3.00 weak-point damage "to enemies open to Mercy Kills" | ΣWP, class (a) condition | same, L3430-3439 |
  | Caustic Fortuity / Caustic Ruinate | +0.40 crit chance / +0.40 crit damage (+0.60 COR) | ΣCC_rel / ΣCD_rel | `W:Critical_Hit` galleries |
  | Primary Darkshot | +3.00 crit chance, 24 s | ΣCC_rel ("additive to mods such as Point Strike") | `W:Primary_Darkshot` §Notes |
  | Shotgun Chipflip (as reworked in 45.0.4) | weak-point hits with ≥ 3 pellets of one shot +1.50 crit chance 5 s; other hits +1.50 crit damage 5 s; both can be active, and both affect all damage of the shotgun; cannot trigger on archguns | ΣCC_rel / ΣCD_rel ("additive to mods such as Blunderbuss and Ravage") | `W:Shotgun_Chipflip` §Notes L68-90; `W:Update_45:_Tau` L425-426 |
  | Elemental Focus (aura) | +0.12 status chance | ΣSC_rel ("additive with other status chance mods") | `W:Elemental_Focus` §Notes |
  | Arcane Thermodynamic | +0.24 HEA and +0.24 COL per stack, 10 stacks | non-combining η_HEA, η_COL ("do not combine"; "additive to elemental mods"); raises Heat DoT | `W:Arcane_Thermodynamic` §Notes |
  | Melee Scourge | 15 %: 7 random statuses per hit while combo ≤ 5× | E-2.20 type roll over the 13 statuses (no Tau, Bind, Marrow, Rend) | `W:Melee_Scourge` §Notes |

  A 3× head with Focus Fire gives 3 + 1.5 × 1.8 = 5.7; with Exploitation 7.5; with both 10.2 (Acuity alone 8.25).
  None of the first three pairs locks multishot (their text has no such line), unlike Acuity.
- Proposed correction: add the rows; values and conditions belong in `04`.
- Confidence: high for values; buckets as marked.
- Verification: corrected (2026-12-28): every value and bucket was checked on the item page or in the module; the 5.7, 7.5, 10.2 and
  8.25 examples reproduce. Changed: five of the mods are already handled by the generic rows of `04` §5.1, which the finding
  had overlooked; the Chipflip buckets are sourced, not UNVERIFIED. Severity stays major for the uncatalogued conditional
  mods, arcanes and the aura.

### AUD-DP-07 Secondary Dauntless adds flat base damage, a case only Incarnon perks cover today
- Severity: major
- Kind: gap
- Spec location: `01` §4.6 E-1.3 (lines 276-295); `00` §2.4 `incarnon_flat` (line 228)
- Spec says: the only flat base addition X is the Incarnon perk; other flat additions are out of scope (OQ-120).
- Evidence: `W:Secondary_Dauntless`: "spends the Warframe's Overguard to increase the weapon's base damage by 200% of the
  consumed Overguard"; 18 Overguard per hit, so +36. On a 20-damage pistol that is ×2.8. The inspiration stores
  `flat_change_dmg: 36` (JS(v5.07) L6777), its Incarnon-flat hook. The wiki page has an empty Notes section.
- Proposed correction: let X be a sum of flat sources, with Dauntless as a member while the player has Overguard.
  UNVERIFIED: whether it is a true base addition, applies per pellet, is split proportionally, and is left out of the
  CO base.
- Confidence: low on the form. Test Q-5.
- Verification: confirmed (2026-12-28): page and patch text ("increase weapon's base damage by 200% of consumed Overguard"), an empty
  Notes section and the inspiration's `flat_change_dmg: 36` are as stated; no spec document names the arcane. The gap is
  confirmed; the exact form (true base addition, per pellet, split, CO base) is unverifiable from the sources and needs Q-5.

### AUD-DP-08 Corecracker (Brysko's exalted revolver) is missing from the Strength table
- Severity: major
- Kind: gap
- Spec location: `01` Table 4.3-A (lines 191-212); "34 entries" (line 177)
- Spec says: 34 exalted entries, listed by model.
- Evidence: the module now has 36 `Class = "Exalted Weapon"` entries (2 arch, 21 melee, 4 primary, 9 secondary); Table
  4.3-A names 35 of them (its text says 34), and the missing one is Corecracker (550 base). `W:Corecracker`:
  "receives a 1x / 1.08x / 1.15x / 1.25x Weapon Damage multiplier when it is summoned, additive with damage bonuses like
  Hornet Strike", with the Strength icon. Same wording as Neutralizer and Lizzie, so model 2, m = 1 / 1.08 / 1.15 /
  1.25. Its overspheres deal 7,500 Tau damage, not affected by weapon mods (ability damage, out of scope).
  The page also lists as a bug: "Galvanized Shot is multiplicative to base damage sources on direct hits in alt fire".
- Proposed correction: add the row (model 2), and pass the Galvanized Shot bug to the CO catalogue of `04` (alt-fire
  direct hit: multiplying).
- Confidence: high for the model; the `m·Str − 1` form stays open (OQ-109). The inspiration adds the full `1.25·Str` for
  this weapon (`BaseModsDmg`, "brysko") but uses a separate factor for Neutralizer, so it is no evidence either way.
- Verification: corrected (2026-12-28): the ability page gives the multiplier 1 / 1.08 / 1.15 / 1.25 with the Strength icon,
  "additive with damage bonuses like Hornet Strike", and the Galvanized Shot bug, as quoted; `BaseModsDmg` reads as stated.
  Changed the entry count from 35 to 36 (counted by grep and by parser).

### AUD-DP-09 Faction tables lack the two new factions and contradict the wiki on two enemies
- Severity: major
- Kind: outdated
- Spec location: `01` Tables 4.15-B, 4.15-C (lines 738-764), Table 4.10-A (523-534), OQ-113; `00` §2.2 (line 194)
- Spec says: 17 factions; Sentient sources apply to Sentient only; Stalker "none"; applicability follows the affiliation.
- Evidence: `W:Faction_Damage_Bonus` L8: Sentient faction mods "do apply to ... Fornax Drowners"; L6: Sump Dazannah
  "lack any faction mods"; L10: "Sentient Faction Mods do work against the Wolf of Saturn Six and Shadow Stalker, who
  respectively belong to the Wild and Stalker factions ... do not apply to the Profit-Taker Orb, Corpus Amalgam, and
  Narmer". L6 also lists Kinbound Hornet Strike and Kinbound Gunslinger as Sentient faction mods (×1.33 each). With both
  equipped, each mod's page shows ×1.70 in its set column and the first stat rises by 25 % (Hornet Strike A 2.20 → 2.75,
  Gunslinger fire rate 1.32 → 1.65); `W:Kinbound_Set` says faction damage rises "to x1.70 when both are equipped together".
  Whether that is per mod (F = 0.70 + 0.70) or the total is not stated: the same open form as OQ-415 for the Sacrificial set.
  Weakness map: `W:Sentient_Incision` now has Impact for Sump Dazannah and adds Fornax Drowners to Electricity.
  `W:Reactive_Storm`: "Impact combined with Tau into Bind will NOT be converted".
- Proposed correction: add both factions; Fornax Drowners → group Sentient; Sump Dazannah → none; a per-enemy
  `faction_mod_group` override with Wolf of Saturn Six and Shadow Stalker = Sentient; add the Kinbound mods to Table
  4.15-A and the Kinbound set to the set table of `04` §9 (sum form UNVERIFIED); extend Table 4.10-A (Sentient Incision: IMP, ELE; Reactive Storm: its page has no entry for either, so
  UNVERIFIED) and run E-1.16 before the Reactive Storm conversion.
  φ for the new factions is `05`'s: Sump Dazannah Impact and Tau ×1.5, Radiation ×0.5; Fornax Drowners Cold and
  Electricity ×1.5, Toxin ×0.5 (`W:Damage/Sump_Dazannah`, `W:Damage/Fornax_Drowners`; inspiration `typeOfFaction`).
- Confidence: high, except the Kinbound set sum.
- Verification: corrected (2026-12-28): the quotes of `W:Faction_Damage_Bonus` L6-10, `W:Sentient_Incision` and `W:Reactive_Storm`
  are exact; hotfix 45.0.4 ("Kinbound Mods not dealing extra damage to Hive-Drowned Sentients in Fornax" fixed) and the
  inspiration's `getFactionMod` (Fornax Drowners → Sentient) agree. No spec document has the Wolf or Shadow Stalker
  exception (`05` L531 gives the Wolf only a damage-type override). Changed: the ×1.70 is ambiguous and the set's 25 % on the
  first stat was missing; φ of the Drowners added.

### AUD-DP-10 Negative physical damage is now an ordinary riven outcome, and 00 and 02 treat it differently
- Severity: major
- Kind: contradiction
- Spec location: `00` E-9 (line 442) against `02` E-2.13 (lines 720-721); `01` EC-01-08, OQ-106
- Spec says: `00`: `w_s = q_s·[s not immune] / Σ_u q_u·[u not immune]`, with no clamp, over every u. `02`: `q⁺_t = max(0,
  q_t)`, TRU, FIN and CIN excluded. `01` describes the case as a 3+1 riven curse of −97.2 % to −118.8 %.
- Evidence: `W:Riven_Mods` L64: the physical curse is now −145.8 % to −178.2 % (3+1) and −96.2 % to −117.6 % (2+1).
  **Every** 3+1 physical curse, and most 2+1 ones, push the type below zero unless a mod offsets it. Braton Prime
  Incarnon (Impact share 0.40) at −178.2 %: r = −0.313, q = −10/32. Under `00` E-9 that is a negative probability.
  Evidence that the game keeps negative values: `W:Melee_Doughty` patch history, U39 "Fixed Arcane Melee Doughty not
  functioning correctly on weapons with negative Impact and/or Slash damage", U38.0.3 "Fixed Rivens that give weapons
  negative Puncture Damage causing Melee Doughty's Critical Multiplier to increase beyond intended amounts". The
  inspiration clamps each type at 0 (`reCalcWithTypeBase`, `0 > I && (I = 0)`).
- Proposed correction: `00` E-9 takes `02`'s q⁺ and the exclusion list. Raise the priority of OQ-106: whether a negative
  type subtracts from the hit is worth up to 10/32 of base here.
- Confidence: high for the contradiction and the ranges; the game's treatment inside the hit total is UNVERIFIED.
- Verification: confirmed (2026-12-28): `00` E-9 has no clamp, `02` E-2.13 has one, and `00` calls itself the master that topic
  documents must not contradict. The riven ranges (−145.8 % to −178.2 %; −96.2 % to −117.6 %) and both Doughty patch notes
  read as quoted; r = −0.313 → −10/32 reproduces; `reCalcWithTypeBase` clamps at 0. How the game treats the hit total stays
  unverifiable from the sources.

### AUD-DP-11 Melee Doughty has no rule for negative types
- Severity: major
- Kind: gap
- Spec location: `02` E-2.5a (lines 401-406)
- Spec says: `doughty = min(50, round1((r_PUN / Σ_t r_t) × ...))` with unclamped r_t.
- Evidence: both patch notes quoted in AUD-DP-10 say the game had this problem and fixed it. Example: r = IMP −0.06,
  PUN 0.50, SLA 0.40: raw share 0.595, clamped share 0.556 (7 % too much crit multiplier). With r_PUN = −0.10 the raw
  formula gives a negative bonus.
- Proposed correction: share = `max(0, r_PUN) / Σ_t max(0, r_t)`, 0 if the sum is 0. The clamped form is my reading of
  "fixed"; the exact fix is not published.
  Also from the page (edited 2026-11-28): "Some stance attacks have unlisted damage bonuses to Physical Damage that will
  affect the damage distribution and therefore Melee Doughty's buff" supports the spec's per-hit composition (part of
  OQ-209). Under Marrow the Puncture type is gone; whether Doughty then gives 0 is UNVERIFIED.
- Confidence: medium.
- Verification: confirmed (2026-12-28): E-2.5a uses unclamped r_t and nothing else in the spec clamps it; the U39 and U38.0.3 notes
  are on `W:Melee_Doughty`; 0.595 against 0.556 reproduces. The clamped form remains an inference, as the finding says.

### AUD-DP-12 Ignis Wraith is no longer a 1×-headshot weapon, and flamethrower explosions may headshot
- Severity: major
- Kind: contradiction
- Spec location: `02` §4.5 (lines 629-632), E-2.10 radial rule, EC-02-40, EC-02-41
- Spec says: "Ignis and Ignis Wraith" are on the 1× list; radial instances never headshot (only exception: Zymos).
- Evidence: `W:Enemy_Body_Parts` §Weapons and Sources With 1x Headshot Multiplier, changed 2026-12-23 (revision 2837217):
  "Ignis (but not Ignis Wraith)". Two weapon pages say more: `W:Ignis_Wraith` L17 "Area of effect can headshot (bug)" and
  L55 "can deal headshots and target enemy weak spots"; `W:Ignis` L48-49 "The Ignis can deal headshots ... Contrary to
  what was stated in update 32, the area of effect can deal headshots with bonus damage". So for the plain Ignis two
  wiki pages disagree.
  Size: unmodded Ignis Wraith (crit chance 0.17, crit multiplier 2.5) on a Grineer head: expected factor Part × E[c] is
  1.255 with the flag and 5.041 without it (×4.0, including the ×2 head-crit).
  The list also names Athodai Prime, which `02` does not.
- Proposed correction: remove Ignis Wraith from the hand list; add Athodai Prime; record Ignis as disputed (keep 1× by
  `00` §1.4 rule 3, the page edited last) and give it the toggle of section 5; add a per-attack flag
  `radial_can_headshot`, default false, UNVERIFIED for both Ignis variants.
- Confidence: medium. Test Q-6.
- Verification: confirmed (2026-12-28): the revision list and the diff of revision 2837217 (2026-12-23) show the change from "Ignis
  (Ignis Wraith)" to "Ignis (but not Ignis Wraith)"; the page was last edited on 2026-12-27, `W:Ignis_Wraith` on 2026-12-05
  and `W:Ignis` on 2026-11-16, so rule 3 gives the stated decision. 1.255 and 5.041 reproduce. Against the area-damage
  claim, the same Enemy_Body_Parts page (L1046) says radial parts of all AoE weapons are 1× and cannot trigger headshot
  conditions, so `radial_can_headshot = false` is the right default.

### AUD-DP-13 Beam explosions named by the multishot rule do not exist as attacks in the data
- Severity: minor
- Kind: gap
- Spec location: `02` §4.1 (lines 251-256), EC-02-05
- Spec says: the spherical blast of Ignis, Ignis Wraith, Glaxion Vandal, Embolist, Catabolyst and Cortege is "a child
  attack (E-2.1)" that draws no multishot.
- Evidence: in the weapon module Ignis, Ignis Wraith, Glaxion Vandal and Embolist have a single attack ("Normal Attack",
  Hit-Scan). Catabolyst's and Cortege's children belong to the thrown reload grenade and the grenade alt-fire, not to
  the beam. The rule therefore never fires for these beams.
- Proposed correction: state that these blasts are not modelled, or author the child attacks by hand. For one directly
  hit target nothing changes if beam and blast do not both hit it; no source says whether they do (Q-7).
- Confidence: high for the data; the double-hit question is open.
- Verification: confirmed (2026-12-28): the module lists one Hit-Scan attack for the four beams; Catabolyst's and Cortege's
  children are the reload and grenade attacks.

### AUD-DP-14 Health damage is rounded to an integer in the game
- Severity: minor
- Kind: outdated
- Spec location: `00` U-5 (line 179); E-12
- Spec says: "the engine never rounds internally except where a rule says so".
- Evidence: `W:Damage/Calculation` §Damage Over Time (edited 2026-12-14): "After all applicable multipliers and target
  defenses are applied, non-negative raw Health damage is rounded to a whole number: ⌊Raw Damage + 0.5⌋ ... both the
  damage pop-up and the actual Health deducted from the target use this rounded integer value."
- Proposed correction: in the depleting target model round each instance's health damage with `floor(x + 0.5)`; leave
  expected-value outputs unrounded. The effect is at most 0.5 per instance, visible only at very low damage.
- Confidence: medium. The sentence stands in the DoT section, so applying it to direct hits is a reading, and it is a
  recent edit.
- Verification: confirmed (2026-12-28): quote is exact and stands in the DoT section (page edited 2026-12-14). For direct hits the
  page only says (L40) that the number in the pop-up is rounded; it does not say so for the Health deducted.

### AUD-DP-15 The DoT tick formula in E-13 differs from the current wiki in three details
- Severity: minor
- Kind: outdated
- Spec location: `00` E-13 (lines 570-573); owner `03`
- Spec says: `tick = (seed + 1)·X_p` with status damage in X_p; Slash and Toxin form one tick group per proc.
- Evidence: `W:Damage/Calculation` (edited 2026-12-14): `max(1, (1 + Σ S_i)·C)·M`, where S_i is "each stored damage seed
  (already including Status Damage bonuses)"; "Slash and Toxin cycle through 10 timing slots ... stacks ticking in the
  same slot are further grouped by source, with each group receiving its own initial 1".
  With +90 % status damage the "+1" is therefore not scaled by 1.9: seed 143.76 gives 148.73 instead of 149.21
  (−0.3 %); seed 16 gives 17.03 instead of 17.52 (−2.8 %).
  Also there: a Blast detonation at the cap makes "each cleared stack also deal its individual expiry damage ... to the
  primary target", which agrees with the Blast page and removes the conflict behind D-306 and OQ-306 (1).
- Proposed correction: for the owner of `03`: move `(1 + A_sd + A_sd,s)` into the seed, add the floor of 1, decide on slot
  grouping.
- Confidence: medium (one page, recent edits). Another audit covers `03`; do not count this twice.
- Verification: confirmed (2026-12-28): formula, slot text and Blast sentence are on the page (L618-632). The numbers reproduce for
  Slash (0.35) with +90 % status damage and +55 % faction: 149.21 against 148.73, 17.52 against 17.03.

### AUD-DP-16 The inspiration changed; at least nine register rows in this topic are out of date
- Severity: major
- Kind: outdated
- Spec location: `00` §5.2; `01` §7; `02` §7; `00` §4.6 (oracle)
- Spec says: rows describe the November bundle; the Compat profile emulates it.
- Evidence (v5.07, by function):

  | Row | Now | Function |
  |---|---|---|
  | D-001 grid | **1/32**, no longer 1/16 (`b /= 32; Math.round(c/b)*b`) | `setQuantize` L13686 |
  | D-004 innate order | HCET after all mods | `combineAttackElements` L17535 |
  | D-006 Violet shard | shard skipped in the mod order, then added in HCET order | `getListElementMods(true)` L12164, `newElements` L17565 |
  | D-008 Murmur, Amalgam | keys exist, Corpus mods hit Amalgam | `findAllFactionMods` L12036, mod data L2543-2592 |
  | D-010 riven weak-point crit chance | now `crit_chance_weakp` | riven keys L21312 |
  | D-013, D-211 head values | defaults 2 and 3, user-adjustable per enemy | `getFinalWeaponCritMulti` L11827, L11016 |
  | D-014 absolute crit damage | Crepuscular-type bonus now **inside** CDM, before tiers and head factor; only Doughty is still added after | `getFinalWeaponCritMulti` |
  | D-105 `addColdS` | value is no longer lost (added in HCET order) | `combineAttackElements` |
  | D-203 Tau | with a Tau mod, stacks are tracked over time and capped by the enemy cap | `procStatusArray` L13879 |

  Checked and unchanged: D-002, D-003 (no 4095 grid), D-005, D-007, D-009, D-011, D-015, D-016, D-017, D-018, D-020,
  D-021, D-022, D-023, D-101, D-103, D-104, D-107, D-201, D-202, D-204, D-205, D-206, D-208, D-209, D-212.
  Not checked: D-012, D-019, D-024, D-102, D-106, D-207, D-210.
  Differences the register does not have:
  (a) Tau order inside a mod: `getTauPhysicalModOrder` reverses its own stored order, so Rending Strike yields Slash →
  Rend, while the wiki example yields Puncture → Marrow;
  (b) it combines only if the total physical modifier is above −100 %. This is no difference: `W:Damage/Bind_Damage` §Tips
  states the same limit (see AUD-DP-01);
  (c) Phoenix Talons ×1.3 no longer reaches a physical type once it became Bind, Marrow or Rend (`physDmgTypes` has only
  the three base types);
  (d) status durations of Marrow, Bind and Rend are 10 s there, 8 s on `W:Status_Effect` (Bind 7 s on its own page).
- Proposed correction: the old bundle cannot be fetched any more (`research/external/STATUS.md`). Re-baseline the register
  and the Compat profile on v5.07, or drop compat flags whose behaviour no longer exists. Emulating D-001 at
  1/16 or D-014's old bracket would make oracle comparisons fail wherever quantization or absolute crit damage matters.
- Confidence: high for the rows listed (code read, not run).
- Verification: corrected (2026-12-28): all nine rows of the table were confirmed in the code (`setQuantize`,
  `combineAttackElements`, `getListElementMods`, `findAllFactionMods` with `getFactionMod`, the riven keys,
  `getFinalWeaponCritMulti`, `procStatusArray`), as were (a), (c) and (d). Changed (b): the wiki agrees with the inspiration.
  Of the "unchanged" list only D-003, D-005, D-011, D-103, D-104, D-201 and D-208 were rechecked, and they hold.

### AUD-DP-17 E-2 in the master document omits terms that 01 adds
- Severity: minor
- Kind: contradiction
- Spec location: `00` E-2 (lines 407-412) against `01` E-1.7, E-1.9 (lines 405-408, 618-623)
- Spec says: `00`: IPS: `r_t = (B'_t/B')(1 + P_t)(1 + S_t)`; other types {VOI, TAU, TRU, FIN}. `01` adds Phoenix Talons
  PT_t, the Unairu Impact η_IMP and Reactive Storm to the IPS lines, and CIN to the last set.
- Evidence: TV-01-12 gives 156.3125 with PT and cannot come from `00` E-2 as written.
- Proposed correction: write `r_t = (…)(…) + PT_t + η_t` in `00` E-2, add CIN, and add E-1.16. Also: `01` line 448 quotes
  overview OQ-024 as "exilus after slot 8"; it says "after slot 7 (position 8)". Same meaning, stale words.
- Confidence: high.
- Verification: confirmed (2026-12-28): `00` E-2 lacks PT_t, η_t and CIN, which `01` E-1.7 and E-1.9 have; `01` Table 4.10
  position 8 quotes OQ-024 as "after slot 8", `00` says "after slot 7 (position 8)".

### AUD-DP-18 Open questions that the wiki now helps to settle
- Severity: minor
- Kind: gap
- Spec location: `00` §8, `01` §9, `02` §8.2
- Evidence:

  | Question | What the current wiki says | Effect |
  |---|---|---|
  | OQ-205 (is a promoted non-crit a crit?) | `W:Critical_Hit` §Notes: a normally non-critting ability "may still be able to critically hit through enemy weakpoints with Critical Tier increase properties. These abilities have a critical damage multiplier of 1x that can be increased with Arcane Crepuscular" | supports the spec: a promoted hit uses CDM as a normal crit. The order with Vigilante and on-crit triggers stay open |
  | OQ-025 (Electricity and Gas headshots) | `W:Primary_Deadhead` §Tips: they "benefit twice from the headshot multiplier bonus. Both of these procs will have 1.69x headshot damage from the bonus" | a worked number (1.3²) against the spec's "HS bonuses apply once". By `00` §1.4 rule 3 the numeric example wins; needs a decision in `03` |
  | D-033 (Impact lasts 6 s or 1 s) | `W:Status_Effect` table (rewritten 2026-12-23): Impact 6 s; the stagger is 1 s | the pages now agree; drop UNVERIFIED |
  | OQ-007 (does a Blast bonus scale Blast?) | `W:Damage_over_Time` L174, clarified 2026-11-29: "Blast and Slash procs cannot be increased in this way" | supports "no" |
  | OQ-209 (Doughty composition) | see AUD-DP-11 | stance physical bonuses count |
  | OQ-206 (True damage in proc weights) | the proposed test "Basmu (True)" is impossible: Basmu deals Electricity and Heat in the module, and no scanned weapon attack has True damage | choose another test or close as irrelevant |

  On the pages I read (section 1; I did not open every page tied to each question, for example Microwave, Kohm or
  Zymos) there is nothing new for: OQ-001, OQ-002, OQ-003, OQ-004, OQ-016, OQ-018, OQ-019, OQ-020, OQ-024, OQ-027, OQ-028,
  OQ-030, OQ-101, OQ-102, OQ-105, OQ-107 to OQ-109, OQ-207, OQ-208, OQ-211 to OQ-215, OQ-220 to OQ-222, OQ-226 to OQ-234.
- Proposed correction: update the rows.
- Confidence: high for the quotes.
- Verification: confirmed (2026-12-28): the quotes for OQ-205, OQ-025, OQ-007, D-033 and OQ-209 are on the named pages, and no
  weapon attack in the module has True damage except the Parazon mercy finisher. OQ-205 is weak support: the sentence is
  about abilities, not weapons. The list of questions with nothing new was not rechecked.

### AUD-DP-19 Two data errors and one changed page the importer must handle
- Severity: minor
- Kind: gap
- Spec location: `01` §4.8 (data rules); `02` §4.5
- Evidence: `Module:Mods/data` has `Type = "Rifle"` for Crack Shot (internal path `/Mods/Pistol/`, patch note "Pistol")
  and Overkill (path `/Mods/Shotgun/`, patch note "Shotgun"). An importer that trusts `Type` offers both on rifles and
  not on their real class. `W:Enemy_Body_Parts` moved the 1× list from §Notes into its own section, so the `L999-1020`
  reference in `02` and any parser keyed on §Notes break.
- Proposed correction: cross-check `Type` against the folder in `InternalName` and report differences.
- Confidence: high.
- Verification: confirmed (2026-12-28): both `Type` values and paths are in the module, and a scan of the Rifle, Shotgun, Pistol and
  Melee folders finds only these two; the 1× list has had its own section since 2026-12-27.

### AUD-DP-20 The mercy-kill weak-point mods would be applied unconditionally by the importer (added by verifier)
- Severity: major
- Kind: gap
- Spec location: `04` §5.3 "Uncatalogued conditional lines" (line 1305) and §5.1; `03` line 605 and EC-03-50
- Spec says: a line is conditional if it contains a listed trigger wording ("On …", "When …", …, `"vs" or "against" a
  target state`); an uncatalogued conditional line is excluded, any other line follows the text table of §5.1. `03`: the
  mercy threshold (+8 % per Impact stack) is "not modelled" and has "no damage effect".
- Evidence: `Module:Mods/data` describes Exploitation, Death Sender and Final Mercy as "+300% Weakpoint Damage to enemies
  open to Mercy Kills". None of the listed wordings occurs, so the text table can give +3.00 in every state. On a 3× head
  that is 7.5 instead of 3 (×2.5) against targets that are not open to a Mercy Kill. The condition can be computed:
  `W:Parazon` L20: prompts appear "only ... on specific heavy units", at 40 % of total health, 60 % on Corpus "with all their
  shields removed", 80 % on Eximus; each Impact proc adds 8 %, up to 80 % (100 % on Corpus and Eximus). L174: enemies with
  active Overguard cannot be Mercy Killed.
- Proposed correction: add "to enemies …" to the trigger list and accept both spellings ("Weak Point", "Weakpoint");
  catalogue the three mods in `04` as class (a) with the condition above; in `03` note that Impact stacks now have this
  damage effect. `05` needs a flag for the heavy units that show the prompt.
- Confidence: high for the wording gap and the thresholds; which units qualify needs the unit list of `W:Parazon`.
- Verification: added by the verifier (2026-12-28) from the module, `W:Parazon` and `W:Exploitation`; not checked by a
  second person.

## 3. Per-weapon and per-attack exceptions

| Weapon / attack | Behaviour | Source | Detection from data | In the spec today? | Verdict (2026-12-28) |
|---|---|---|---|---|---|
| Ignis Wraith | normal headshots; AoE can headshot (bug) | `W:Ignis_Wraith` L17, L55; `W:Enemy_Body_Parts` | none (hand list) | wrong: `02` line 631 lists it as 1× | confirmed |
| Ignis | 1× by one page, normal by its own page | `W:Enemy_Body_Parts`; `W:Ignis` L48-49 | none | 1× (`02` line 631), conflict not recorded | confirmed |
| Athodai, Athodai Prime alt-fire | 1× headshot | `W:Enemy_Body_Parts` | none | Athodai only | confirmed |
| Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon | 1× headshot | same | `ExtraHeadshotDmg = -2` | yes, `02` §4.5 | confirmed (field) |
| Synapse, Coda Synapse +0.2; Kuva Chakkhurr +0.5 | headshot bonus, additive | module | `ExtraHeadshotDmg > 0` | yes | confirmed |
| Cernos Prime, both shots | ×1.5 headshot, multiplicative | `W:Enemy_Body_Parts` | same field; by name | yes | confirmed (field) |
| Corecracker | Strength model 2, m 1 / 1.08 / 1.15 / 1.25 | `W:Corecracker` | `Class = "Exalted Weapon"`, model by hand | no | confirmed |
| Corecracker alt-fire, direct hit | Galvanized Shot multiplicative (bug) | `W:Corecracker` bugs | none | no (`04` catalogue) | confirmed |
| Kuva Chakkhurr and others with a forced physical proc | the forced proc stays Impact, Puncture or Slash although the damage combined with Tau | `W:Damage/Tau_Damage` | `ForcedProcs` contains a physical name | no | confirmed |
| Glaive thrown explosion, Exodia Contagion direct hit | forced physical proc never combines | same | as above | no | confirmed |
| Adversary weapon with Impact valence, no innate Impact (Tenet Detron, Kuva Nukor, ...) | Bind only if an Impact mod is also equipped | `W:Damage/Bind_Damage` §Notes; `W:Damage/Tau_Damage` | `B0_IMP = 0`, valence IMP, IMP mod present | no | confirmed |
| Haalvu | innate Tau, no physical type: never combines, a Tau mod adds to its Tau | `W:Update_45:_Tau` L3185 | `Damage = {Tau}` only | innate part only | confirmed; Grimoire (Electricity only) also never combines |
| Desert Wind with Reactive Storm | Bind is not converted | `W:Reactive_Storm` | by name | no | confirmed |
| Regulators | always torso | `W:Peacemaker` | by name | yes | not checked |
| Nagantaka, Nagantaka Prime | Impact share 1 % quantizes to 0 | `W:Damage/Calculation` | share < 1/64 | yes; my scan finds only these two weapons | confirmed |

## 4. Detection patterns

Precedence is top to bottom; the first rule that decides wins. A user override always beats the pattern.

| # | Predicate → behaviour | Covers | Wrong or unsure | Verdict (2026-12-28) |
|---|---|---|---|---|
| P-1 | Tau bonus > 0, and a physical mod or riven row (≠ 0, total bonus of the type above −100 %) for a type with B'_p > 0 → that type becomes Bind, Marrow or Rend; first in slot order | 545 of 612 primary, secondary, melee weapons have a physical type on the first attack | two physical types on one mod (Rending Strike); whether a later type takes over when the first is at or below −100 % | corrected: limit is total bonus > −100 % |
| P-2 | Tau bonus > 0 otherwise → plain Tau, separate type | 67 of 612 weapons by their first attack | none known | confirmed |
| P-3 | Evaluate P-1 per attack, not per weapon (children often have other physical types) | 669 of 1,719 primary, secondary, melee and arch attacks have no physical type; 343 one; 114 two; 593 all three | none known | corrected: counts |
| P-4 | description line `^[+-]N% (Melee )?Damage$`, no trigger words → bucket A, even if `UpgradeTypes` disagrees | 36 lines agree with `UpgradeTypes`, 12 weapon-mod lines only by text | "Damage" lines hidden behind a condition in another line (Cannonades: "Only compatible with ...") must still pass | confirmed; same mapping as `04` §5.1 |
| P-5 | line contains "Weak Point Damage" or "Weakpoint Damage" → ΣWP; tail "to enemies open to Mercy Kills" → condition class (a) | 6 new mods, both spellings occur | none known | confirmed; also matches Acuity and Pain Points (conditional) |
| P-6 | line "Increase max stacks of X Status by +N" → stack cap of X | 4 mods | enemy caps | confirmed |
| P-7 | `ExtraHeadshotDmg = -2` → 1× headshot; else hand list | 9 attacks by field (7 in my scan plus both Catchmoons), about 15 more by hand list | Ignis; Incarnon forms | confirmed |
| P-8 | `Class = "Exalted Weapon"` and the ability page says "additive to base damage mods" → model 2; "fixed base damage" → 3; else model 1 | 36 entries (2 of them Necramech, out of scope) | text only, no field | corrected: 36 entries |
| P-9 | mod `Type` differs from the class folder in `InternalName` → trust the folder, report | 2 mods (Crack Shot, Overkill), the only two in the module's Rifle, Shotgun, Pistol and Melee folders | other folders not checked | confirmed |
| P-10 | physical riven curse and no offsetting mod → negative type: flag the build | every 3+1 physical curse | game behaviour unknown | confirmed (riven range) |

## 5. Toggle candidates

| Toggle | Scope | Default | How to set the default automatically |
|---|---|---|---|
| Tau combination: auto / none / Bind / Marrow / Rend | per attack | auto | P-1 to P-3; warn when two physical types sit on one mod |
| Headshot behaviour: normal / 1× / area damage can headshot | per attack | from P-7; Ignis 1×, Ignis Wraith normal | data field, then hand list; show "disputed" for Ignis |
| Target open to a Mercy Kill (Exploitation, Death Sender, Final Mercy) | global (enemy) | follows T-02: on under `all_max` | corrected by the verifier: health at or below 40 % (Corpus without shields 60 %, Eximus 80 %), +8 % per Impact stack up to 80 % (Corpus, Eximus 100 %), specific heavy units only, never with active Overguard (`W:Parazon` L20, L174; AUD-DP-20) |
| Overguard available (Secondary Dauntless), and form of its flat: base / after mods | per weapon | on under `all_max`; base | on when the frame or a buff gives Overguard |
| Shotgun Chipflip buffs: none / crit chance / crit damage / both | per weapon | crit chance when T-03 is a weak point, crit damage on body, if ≥ 3 pellets hit | T-03, pellets × T-41 |
| Primary Darkshot uptime | per weapon | on under `all_max` | needs invisibility and an overguarded target; 24 s duration |
| Negative damage types: subtract / treat as 0 | global, advanced | subtract (current decision) | show only when a build has a negative type |
| Exalted model 2 form: `m·Str − 1` / `m·Str` | per weapon (Neutralizer, Lizzie, Corecracker) | `m·Str − 1` | none; at 100 % Strength and rank 0 only the default gives the listed base |
| Extra pellets "created by multishot": all but the first / only those above the base count | per weapon (Tenet Detron) | all but the first | base multishot > 1 and a multishot-pellet perk (OQ-212) |
| Slash from Internal Bleeding on a hit that already rolled Slash: blocked / allowed | global, advanced | blocked | none (OQ-204) |

Effects that do **not** need a toggle because data decides them: Acuity's multishot lock, weak-point weight 1.5 or 1.0,
child attacks drawing no multishot, Vigilante on primaries only.

## 6. Open questions for in-game testing

Simulacrum, unless noted. Damage numbers are non-crit body hits; Y0 = base × (1 + damage mods).

- **Q-1 Tau order inside one mod.** Any melee with all three physical types, Rending Strike and Sensate Strike only. Read
  the arsenal: Marrow ("last listed first") or Rend.
- **Q-2 Faction modifier of combined types.** A pure-Impact weapon (Desert Wind without augments, or a slam) with Heavy
  Trauma and Sensate Strike against an unarmored Grineer target: 3.406 × Y0 if Bind is neutral, 5.109 × Y0 if Bind keeps
  Impact's ×1.5.
- **Q-3 Physical curse and Tau (confirmation).** Riven with a −146 % to −178 % physical curse plus a Sensate mod: the
  arsenal should show plain Tau (Bind page and inspiration); with an offsetting physical mod that lifts the total above
  −100 %, the combined type. Also test two physical types with the first one below −100 %: does the second combine?
- **Q-4 Negative damage.** Braton Prime Incarnon Form with a −178.2 % Impact curse, no other mods, on a neutral target.
  Y0 = 70: 1/32 Puncture + 18/32 Slash − 10/32 Impact = 19.7 if negative types subtract, 41.6 if they count as 0.
- **Q-5 Secondary Dauntless.** Furis (base 20) with Overguard, with and without Hornet Strike (+220 %). Base addition: 56
  and 179.2. Addition after damage mods: 56 and 100 (before quantization). With a +165 % Heat mod, compare 56 × 2.65 =
  148.4 with 20 × 2.65 + 36 = 89.
- **Q-6 Ignis headshots.** Unmodded Ignis and Ignis Wraith at full ramp on a Grineer head, non-crit: 33 or 99, 35 or 105.
  Then hit the floor next to the head so that only the area damage touches it.
- **Q-7 Beam plus blast.** Ignis on one target, close and at maximum range: one number per tick or two?
- **Q-8 Sixth Puncture stack.** Rifle with a low crit chance and Piercing Caliber, target kept at 6 Puncture stacks,
  hitscan body hits: crit rate over 1,000 hits is the weapon's chance + 25 points or + 30 points.
- **Q-9 Doughty under Marrow.** Destreza Prime, Auger Strike, Sensate Strike, Melee Doughty: does the bonus drop to 0?
- **Q-10 Integer health.** Weapon with 0.4 fractional damage on a target with known health: hits to kill against both
  predictions.

## 7. Checked and found correct

- Order of operations: the wiki's "Get Scale → Quantize Physical and Elemental Damage → Add → Apply all other
  multipliers" is E-1.10 then E-12.
- Quantization formula and sign rule, 1/32 grid (`W:Damage/Calculation`, unchanged in the December edits).
- Physical and elemental bonuses do not move the quantization scale.
- Elements use the full base, physical mods only their own type.
- The 951.5 Nagantaka Prime example and the 48.4375 Zhuge Prime row (still on the CO page, L381).
- Crit chance: relative bonuses, then absolute; combo term `(M − 1)`; Braton and Gram examples.
- Crit multiplier: 12-bit grid on [0, 32] in f32, before mods; the December edit only shortened the text.
- Absolute crit damage enters before tiers: `W:Arcane_Crepuscular` now writes `1 + tier × (multiplier − 1 + bonus)`.
- Tiers: `floor + Bernoulli(frac)`; Vigilante 5 % per mod, primaries, crits only.
- Head-crit formula `P × (1 + k × (2·CDM − 1))`.
- Weak-point term: bonuses × 1.5 on heads, × 1.0 elsewhere; 9.375, 5.25 and 15.9375 examples; Sonar examples.
- Headshot-only bonuses do not apply on non-head weak points; non-body hitboxes ignore Meticulous Aim.
- "Non-weakpoint headshot location" (Techrot tank proboscis) is covered by E-2.10 if `05` flags it head but not weak
  point.
- Status chance per pellet; Tau factor `1 + 0.1·n`, multiplicative (108 % → 151.2 % at 4 stacks); forced procs excluded.
- Proc weights by share of damage, immunity renormalization, independent type draws.
- Average procs per shot = multishot × (forced + status chance).
- Multishot additive; floor at 1 after a curse; Acuity lock; beams merge with summed damage and status chance.
- Secondary Encumber: still 13 types, still one per instant; no Tau, Bind, Marrow or Rend.
- Hunter Munitions and Internal Bleeding: unchanged pages; 54.5 % and 79 %.
- Symbols and rules in `00`, `01` and `02` agree, apart from AUD-DP-10 and AUD-DP-17.

## 8. Refuted during verification

No finding was refuted outright. Three partial claims were wrong and are corrected above; do not raise them again:

- "The wiki lets any non-zero physical curse combine with Tau, unlike the inspiration" (AUD-DP-01, AUD-DP-16 (b), old
  Q-3): `W:Damage/Bind_Damage` sets the same limit as the inspiration, a total above −100 %.
- "The spec loses the +60 % line of Collision Force, Crash Course, Full Contact and Pummel" (AUD-DP-03): `04` §5.1 puts it
  in A; only the rule list in `01` §4.8 is incomplete.
- "Focus Fire, Overkill, Crack Shot, Caustic Fortuity and Caustic Ruinate are in no bucket" (AUD-DP-06): the generic rows
  of `04` §5.1 cover them.
