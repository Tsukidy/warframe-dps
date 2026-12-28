Status: cross-checked register (2026-12-28; one verifier pass per source finding)

# Audit 2026-12-28: register of open problems in the damage specification

This register merges the findings of eight verified audits of the spec into one list of distinct problems ("clusters").
Use it to write tickets, and to see every open problem against a spec section without reading the eight files. The audits
hold the evidence, the tables of values and the worked numbers; the register holds the position to act on.

**Rule for implementers.** Before implementing or editing a spec section, read the rows for that section in
[Index by spec document](#3-index-by-spec-document). An open row means that the section must not be implemented as
written. A row is open until its correction has landed in the spec; the Ticket column of section 2 names the ticket. A row whose
Ticket cell says "out of scope" is not open: nothing in it is to be done (section 4.3).

Conventions: `AC-nn` is a cluster here, `AUD-XX-nn` a finding in an audit file, `IGT-nn` a test in
[in-game-tests-2026-12.md](../../research/test-cases/in-game-tests-2026-12.md). Symbols, `D-`, `OQ-`, `EC-`, `TV-` and `E-` numbers are
those of the spec. "UNVERIFIED" means that no source settles the point. Toggle proposals are in section 5 of each audit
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

**Counts.** 213 findings: 212 in 170 clusters, 1 in section 4.

**Kinds.** `rebaseline-U45`: Update 45 changed the game. `flaw`: the spec is wrong. `gap`: the spec is silent or an open item can be
updated. `contradiction`: sources, or two spec documents, disagree with each other or with the current wiki text. `data-pipeline`: a
problem of the imported data. `inspiration-compat`: comparison with the inspiration, out of scope since 2026-12-28. `needs-in-game-test`: no source can settle it.

| Kind | critical | major | minor | total |
|---|---|---|---|---|
| rebaseline-U45 | 7 | 15 | 5 | 27 |
| flaw | 2 | 32 | 8 | 42 |
| gap | 1 | 33 | 24 | 58 |
| contradiction | 0 | 15 | 11 | 26 |
| data-pipeline | 0 | 3 | 7 | 10 |
| inspiration-compat | 0 | 1 | 0 | 1 |
| needs-in-game-test | 0 | 2 | 4 | 6 |
| **total** | **10** | **101** | **59** | **170** |

## 2. Clusters

One row per distinct problem, most severe first. The correction is the verified form; for tables of values follow the member
findings. Section numbers are those of the spec document named before them; `domain-model.md`, `engine.md` and similar are in
`docs/architecture/`. "Test" names the in-game tests that would settle an open part.

| Cluster | Title | Severity | Kind | Members | Affects | Correction | Confidence | Ticket |
|---|---|---|---|---|---|---|---|---|
| AC-01 | The game baseline is one mainline update behind | critical | rebaseline-U45 | AUD-GC-01, AUD-DP-02, AUD-FB-01, AUD-ML-20 | 00 §1.1; pipeline.md §3.3 (v1.1276.51); domain-model.md §8 (game_baseline) | Move the baseline to Hotfix 45.0.5.1 (2026-12-17), WFCD `v1.1276.74`, snapshot date 2026-12-28, and re-check every register row and open question that cites a patch number, as 00 §1.1 requires. Land it together with the other rebaseline-U45 clusters, because the live data modules already hold Update 45 values and a build against today's spec mixes two versions. | high | SPEC-00 #1 |
| AC-02 | Tau mods and the combined types Bind, Marrow and Rend have no place in damage composition | critical | rebaseline-U45 | AUD-GC-05, AUD-GC-06, AUD-DP-01 | 00 §2.2 (DamageType), §3.2 (E-2); 01 §4.1, §4.10.1, §4.10.3 (Table 4.10-B), §4.11 (E-1.8), §4.12 (E-1.9); 02 §4.7.1 (E-2.13), §4.7.2; 04 §5.1; domain-model.md §3, §13 | Add BIN, MAR and REN to `DamageType`, a Tau mod term `T` on the total base (Sensate mods +0.90, arch weapons +1.20), and a step E-1.16 between E-1.6 and E-1.9, evaluated per attack: with T > 0, the first physical type in mod order that has an active physical mod or riven row, B'_p > 0 and 1 + P_p > 0 becomes `r_comb = phys_p + B'_TAU/B' + T` with r_p = r_TAU = 0; otherwise `r_TAU = B'_TAU/B' + T`. At most one combined type per attack; valence and stance bonuses do not trigger it, Tau never pairs with elements, and inside one mod the last listed line counts first. Test: IGT-05, IGT-07, IGT-08. | high for the rule and the sum; medium for the order inside one mod or riven; UNVERIFIED: a later type taking over from an ineligible first one, innate Tau joining the sum, the exilus slot | SPEC-01 #2 |
| AC-03 | Statuses Bind, Marrow and Rend are missing; the distinct-status maximum is 20, not 17 | critical | rebaseline-U45 | AUD-DE-01, AUD-GC-09, AUD-CO-08 | 00 §2.2 (StatusType); 02 §4.7.2, §4.7.3; 03 §4.1, §4.2, §8.4, §14 (E-3.12); 04 §2.2, §12 (EC-04-28), §14 (OQ-408); pipeline.md §7 (18 modifiers); domain-model.md §3 (StatusType) | Add the three rows to table 4.1 (Bind cap 10, Marrow cap 8, Rend cap 10; 8 s, Bind 7 s; no damage effect on a single target) and use 21 status types with n ≤ 20 (Knockdown and Lifted exclude each other); this closes OQ-408. They count for Condition Overload, take proc weight and scale with status duration; a forced physical proc stays physical; the status "Glue" is ignored. An Impact or Slash share merged into Bind or Rend gives no Impact-triggered procs and no Bleed. Test: IGT-06, IGT-11. | high for existence, caps and count; low for the Bind duration (7 s on its page, 8 s in the status table) and for the Marrow timer rule (refresh or independent) | SPEC-03 #4 |
| AC-04 | Factions Fornax Drowners and Sump Dazannah are missing, and Tau now has a faction modifier | critical | rebaseline-U45 | AUD-GC-10, AUD-DE-07 | 00 §2.2 (Enemy faction); 01 §4.10.4 (Table 4.10-A); 05 §4.2, §5.1, §21 (EC-05-11); pipeline.md §5.2 (faction_modifiers), §7; domain-model.md §5 (Faction) | Add to table 5.1: Fornax Drowners COL ×1.5, ELE ×1.5, TOX ×0.5; Sump Dazannah IMP ×1.5, TAU ×1.5, RAD ×0.5; and a TAU column that is 1.0 for every other faction. Accept both strings in §4.2, or the import rejects or neutralises 40 records. Bind, Marrow and Rend are ×1.0 against everything (assumption: the module has no active data). Weakness map: Sentient Incision gives Electricity against Drowners and Impact against Dazannah. Test: IGT-05, IGT-17. | high for the modifiers; UNVERIFIED for what Reactive Storm picks against the two factions (use the Sentient Incision values) | SPEC-05 #13 |
| AC-05 | Forty physical mods have new values; the spec hard-codes the old ones | critical | rebaseline-U45 | AUD-GC-02, AUD-DP-04 | 01 §4.9 (E-1.6), §8 (TV-01-03, TV-01-12, TV-01-13, TV-01-20, TV-01-21, TV-01-26, TV-01-30); 02 §4.3, §9 (TV-02-14); 03 §5; 09 §16 (EC-09-24) | Refresh the data (common +90 % → +150 %, rare +120 % → +180 % with a second stat, Primed Heavy Trauma +275 %, the full table is in member finding GC-02) and keep the old vectors only as formula vectors with literal inputs, adding data-driven vectors with the recomputed results of member finding DP-04. Of the Flawed variants only Heavy Trauma and Jagged Edge changed; filter WFCD's unreleased +275 % "Expert" copies; take values from the module, not the patch note, which prints Impact for the four Puncture mods. | high | SPEC-01 #2 |
| AC-06 | Riven Impact, Puncture and Slash coefficients are too low | critical | rebaseline-U45 | AUD-GC-04, AUD-WB-03 | 01 §6 (EC-01-08); 04 §8.3; 09 §12.2 | Use b = 0.02 for Impact, Puncture and Slash in all five weapon columns (180 % at rank 8), for positive and negative traits. The 3+1 physical curse range becomes −145.8 % to −178.2 % and the 2+1 range −96.2 % to −117.6 %. With the old value the legality check rejects ordinary physical rolls and the optimizer generates rivens a third too weak. | high for all columns (WFCD `upgradeEntries` and the wiki table agree; arch-gun doubled, although the patch note says ×1.5) | SPEC-04c #7 |
| AC-07 | Primary Compression: stale attack table, wrong radius term, no ammo efficiency, no default rule | critical | rebaseline-U45 | AUD-GC-15, AUD-CO-13, AUD-WB-13 | 01 §4.8 (Table 4.8-A), §6 (EC-01-45); 04 §3.1, §5.4, §12 (EC-04-32), §15; 06 §5.6 (E-6.7), §13 (EC-06-39); 09 §5.3; domain-model.md §4 (compression) | Re-import the page table: Trumna and Trumna Prime (both fire modes), Shedu, and the Bubonico and Coda Bubonico alt-fires are "Bugged" (no damage bonus); Stahlta alt-fire, Komorex and the listed arch-gun attacks now work. Accept the cell words Additive, Multiplicative, Bugged and N/A. The bonus is 80 % per metre of the radius the arcane *reads* (`R_read`, default the attack's own modded radius, with a hand table for exceptions), not `R_mod·eff_a`; ammo efficiency (0.055 per metre lost at rank 5) goes into 06's ΣAE on every attack with a radius, also where the damage bonus is 0. Unlisted attacks: AoE child of a Hit-Scan parent adds (A), of a Projectile parent multiplies (G_F), beams, cluster bomblets and lingering fields none. Test: IGT-19, IGT-20. | high for the table text and the parent rule; medium for the Bugged rows and for the arch-gun gains (only Morgha was tested); UNVERIFIED: ammo efficiency on beams | SPEC-04c #7 |
| AC-08 | Innate passives of ranged weapons are almost entirely missing from the effects catalogue | critical | gap | AUD-RG-01 | 04 §5.12, §5.7; 06 §6.7, §7.2; pipeline.md §7 | Add the rows of Table 3.A of the ranged audit to 04 §5.12, keyed by weapon and attack filter, each with a T-02 class; largest cases are Dread's consecutive-hit ×2 / ×3 and Dual Toxocyst's Frenzy (fire rate ×2.5, +100 % Toxin, infinite ammo). Battacor's charge multiplier and Arca Scisco's Target Analysis are delegated to 04, which has neither. Add a data-build check that every weapon page matching the corrected pattern P-12 has a reviewed record. Test: IGT-64. | high that they are missing; medium on single buckets; medium for the Dread rule (uncited editor note) | SPEC-04g #11 |
| AC-09 | Kitgun Tombfinger and Sporelacer lose their explosion | critical | flaw | AUD-RG-02 | 01 §4.2; 04 §2.14; 06 §4.1, §11.1 (E-6.30), §14 (D-604), §15 (OQ-617); pipeline.md §5.3 | Assemble these chambers as a direct attack plus a radial child, with the structure of `Module:Weapons/data/modular`: Sporelacer Impact direct and Toxin explosion; Tombfinger secondary Radiation split 0.75·R − 3.25 explosion and 0.25·R + 3.25 direct; Tombfinger primary a quick-shot and a charged variant with the per-grip explosion values of `W:Tombfinger` L44-48. Radial rules (no headshot, no CO) apply to the explosion only. Test: IGT-63. | high for the split and the Tombfinger primary numbers; medium for the secondary split formula; unknown: the Sporelacer bomblet explosion value | SPEC-06b #15 |
| AC-10 | Pseudo-exalted melee weapons are evaluated at combo 1x | critical | flaw | AUD-ML-01 | 00 §6.1 (T-11); 07 §6.10 (E-7.44), §8.1 (cycle_loop), §9.8, §11; domain-model.md §9.3 (T-11) | Give the eight `POWER_WEAPON_LITE` records an ordinary combo state: start at Initial Combo, add 20 plus the combo-chance term per cast after its damage, timer from E-7.12 with a base of 5 s, M_ab = clamp(floor(c/20) + 1, 1, 12). T-11 becomes an override whose default is `simulated`. Test: IGT-45. | high that Initial Combo applies and that the spec contradicts itself; medium for the combo a player reaches; open: 20 or 3 combo per hit on Shadow Clones | SPEC-07a #16 |
| AC-11 | Eximus units scale from base level 1 and their step factor uses the absolute level | major | contradiction | AUD-DE-02, AUD-DE-21 | 00 §2.4, §5.2 (D-043), §8 (OQ-009, OQ-010); 05 §3, §6.5, §7.1 (E-5.4), §7.3 (E-5.5), §8, §20, §21 (EC-05-01, EC-05-18), §22 (D-043), §23 (OQ-501), §24 (TV-05-05, TV-05-07, TV-05-19, TV-05-30) | For an Eximus use L0_eff = 1 in q for health, shield and armor and in the level-domain check, and k_exi of the absolute level L; overguard stays q = L − 1. Closes OQ-501, OQ-010 and the Eximus half of OQ-009; the new vector values are in the dot-enemy audit. Test: IGT-13. | medium-high (gadget and inspiration agree; no in-game readout) | SPEC-05 #13 |
| AC-12 | Faction-bonus groups: Drowners take Sentient bonuses, the table cannot express two older cases, Kinbound mods are missing | major | rebaseline-U45 | AUD-GC-11, AUD-DP-09 | 01 §4.15 (Tables 4.15-A, 4.15-B, 4.15-C), §9 (OQ-113); 04 §9; domain-model.md §5 (bane_of) | Set faction_group(Fornax Drowners) = Sentient and Sump Dazannah = none, and add a per-enemy `faction_mod_group` override with Wolf of Saturn Six and Shadow Stalker = Sentient, which 01 today excludes wrongly. Add Kinbound Hornet Strike and Kinbound Gunslinger (+0.33 Sentient each) to F and the Kinbound set to the set table, with membership from WFCD `modSet`; the two-piece value is AC-13. Test: IGT-17, IGT-48. | high for the groups; low for the two-mod sum | SPEC-01 #2 |
| AC-13 | Sentient bonus of the Sacrificial and Kinbound sets: a melee-damage value was read as the Sentient value | major | contradiction | AUD-WB-11 | 04 §5.13, §9, §14 (OQ-415); 09 §5.3 | F is +0.33 per mod at rank 10 (0.03·(r + 1)); delete "rank 5: +0.75 alone". With both mods use +0.4125 per mod as the default for both sets, marked UNVERIFIED and user-overridable, because the pages' ×1.65 and ×1.70 may be per mod or the total. Kinbound first stats rise with the set from 2.20 to 2.75 (damage) and 1.32 to 1.65 (fire rate). Test: IGT-48. | high that +0.75 is a misreading; low on the two-piece value | SPEC-04c #7 |
| AC-14 | Level-scaling class of the two new factions is unknown | major | needs-in-game-test | AUD-GC-12 | 05 §6.1, §6.2 (scaling_class) | Use `Default` for health and shield of both factions, marked UNVERIFIED and flagged in the data and the UI, until tested: at level 100 Default and Orokin differ by a factor of 2.33. Test: IGT-14. | low | SPEC-05 #13 |
| AC-15 | Damage adaptation: three more exempt types, and the Hokra Brothers have their own table | major | rebaseline-U45 | AUD-GC-13, AUD-GC-14, AUD-DE-10 | 05 §4.1 (adaptation), §4.5, §15.4 (E-5.23), §24; domain-model.md §7 (adaptation) | Extend the non-adaptable set to {TRU, FIN, CIN, BIN, MAR, REN} and add an adaptation row for Hokra-Ruuv, -Skoth, -Sten, -Vekk, -Zef and Hokra-Zef's Drone: gates (health lost) 0.10, 0.25, 0.35, 0.55; resistances 0.95, 0.95, 0.90, 0.90; per-hit caps 0.10, 0.15, 0.10, 0.20, then none; no extra 40 % layer. Other Drowners do not adapt. Keep T-28 on by default: Update 45 fixed a bug that had kept adaptation from working. Test: IGT-18. | high for the Hokra numbers; medium for "no extra 40 %" (silence) and for the three exempt types (one editor, one weapon) | SPEC-05 #13 |
| AC-16 | `EximusHealth` in the new enemy modules already contains the Eximus increase | major | data-pipeline | AUD-DE-09 | 05 §4.1 (eximus_health), §7.1 (E-5.4); pipeline.md §7 | In the data build, when `EximusHealth` is within 1 of max(1.1·H, c·(H + 900)) and differs from `Health`, use `Health` and log a warning (17 records); treat Sump Cataphract and Sump Grenadier the same way by hand. Test: IGT-16. | medium-high (arithmetic pattern) | SPEC-05 #13 |
| AC-17 | Damage that breaks enemy overguard should carry over, not be discarded | major | contradiction | AUD-DE-03 | 00 §3.7 (CD-08), §5.2 (D-049), §8 (OQ-011); 05 §17 (E-5.25), §22 (D-049), §24 (TV-05-24); engine.md §6 (CD-08) | On an overguard break route the remaining fraction 1 − OG/Z of the instance to shields, or to health without shields, with the next layer's own multipliers; there is no gate on that step. Keep it marked UNVERIFIED (the 33.6 patch note implies it) with a toggle. Test: IGT-15. | medium-high | SPEC-05 #13 |
| AC-18 | DoT tick formula: status damage belongs in the seed, a floor of 1 exists, and the "+1" is per group | major | contradiction | AUD-DE-05, AUD-DP-15, AUD-GC-18 | 00 §3.5 (E-13), §5.2 (D-025); 03 §9.1 (E-3.4), §9.5 (E-3.5), §9.6, §15, §17 (D-025), §18 (OQ-301, OQ-328), §19 (TV-03-03, TV-03-36); 08 §5.7 | Move (1 + A_sd + A_sd,s) from X_p into the seed and use tick = max(1, (Σ S_p + 1)·K_s)·(1 + E^dot_s)·(1 + F_tick)·V_sd·M_tick. One "+1" per group: same target, status and source, and the same shared pulse (ELE, GAS) or the same of 10 timing slots (SLA, TOX); Heat stays one pool. Keep E-3.6's tick times. Test: IGT-35, IGT-36, IGT-38. | medium (one page, one editor); UNVERIFIED: what "source" means, all procs of one shot sharing a group, the place of V_sd | SPEC-03 #4 |
| AC-19 | Health damage is rounded to whole numbers when it is deducted | major | contradiction | AUD-DE-06, AUD-DP-14 | 00 §2.1 (U-5); 03 §9.5; 05 §6.4; 08 §6.4, §8.12; engine.md §12 | In the depleting (TTK) pass round each instance's health damage with floor(x + 0.5) just before the deduction, after attenuation; leave expected-value and DPS outputs, shields and overguard unrounded. The page states it for damage over time; for direct hits it is a reading, marked UNVERIFIED. Test: IGT-37. | medium | SPEC-08 #18 |
| AC-20 | Four common mods raise the Puncture stack cap by one | major | rebaseline-U45 | AUD-GC-08, AUD-DP-05, AUD-DE-08 | 00 §2.4 (punc_cc), §3.7 (CD-07); 02 §4.2 (E-2.4); 03 §4.1, §6.1 (E-3.2), §8.3 | In E-3.2 add β_PUN = 1 while the weapon that applies the proc carries Piercing Caliber, Breach Loader, Bore or Auger Strike: cap 6 on normal enemies, so punc_cc reaches +0.30 (the value formula 0.05·n is already general). Evensong's radial stays at 7, and at 5 on capped or overguarded enemies; do not apply a Marrow bonus yet. Test: IGT-31, IGT-32. | high for normal enemies; UNVERIFIED: capped enemies with another weapon (5 by the inspiration only) and whether Evensong's direct hit gains the +1 | SPEC-03 #4 |
| AC-21 | Side effects of the combined types on existing mechanics are not stated | major | rebaseline-U45 | AUD-GC-07 | 01 §4.9 (E-1.7), §4.10.4, §4.12 (E-1.9); 04 §5.4 (Melee Influence), §12 (EC-04-89); 05 §5.1, §9.4 | Add the interaction rows: Bind does not trigger Shattering Impact; Phoenix Talons has no interaction with Bind, Marrow or Rend; Reactive Storm does not convert Bind (so E-1.16 runs before it); Melee Influence spreads none of Tau, Bind, Marrow and Rend; forced physical procs never combine; the physical part's faction modifier is lost. Test: IGT-09. | high; open: the exact Phoenix Talons arithmetic when its type is merged | SPEC-01 #2 |
| AC-22 | The inspiration was rewritten (v5.07); many register rows and the compat profile describe code that no longer exists | major | inspiration-compat | AUD-GC-27, AUD-DP-16, AUD-DE-11, AUD-CO-17, AUD-ML-31, AUD-DE-15 | 00 §4.6, §5.1, §5.2 (D-001, D-026, D-054, D-056); 01 §7; 02 §7; 03 §13, §17; 04 §13; 05 §22; 06 §14; 07 §12; 08 §8.8, §11.1, §15; 09 §17; domain-model.md §9.5; engine.md §10; testing.md §5; work-breakdown.md §T36 | Re-derive the inspiration rows against v5.07 (the November bundle can no longer be fetched), pin the oracle to a stored copy of one bundle version, and drop the Compat switch from rows where the site now follows the game (grid 1/32, Heat strip ramp, level scaling, shield gate and others); rows listed in no audit are unchecked and must be re-verified before use. New behaviour to record: the CO count is live in the per-hit simulation but static in the arsenal numbers; Magnetic break has an extra packet with no game source; unique melee combos and Tennokai are modelled. Test: IGT-39. | high for the rows listed (code read, not run) | out of scope (owner decision 2026-12-28) |
| AC-23 | The wiki weapon modules changed after the review: parent links, triggers, cluster counts, key names | major | data-pipeline | AUD-RG-03, AUD-GC-17 | 04 §2.5 (D5a), §2.6, §2.14 (row 202); 06 §4.1, §4.2, §4.3, §9.1, §9.2; pipeline.md §3.3, §5.3, §7 | Pin a module revision per slot, regenerate the tables of 06 §4.2, §4.3 and §9.1 against it, and fail the build when an override contradicts or repeats the data. Battacor, Onos and Stug "Blob Explosion" overrides are redundant now; do not delete the cluster overrides, because the data now links cluster contacts to the explosion, which breaks D5a and `co_ref = parent` unless both are reworded to "nearest non-AoE ancestor". | high | SPEC-06a #14 |
| AC-24 | Lanka: the "infinite fire rate" marker is gone from the data, which would halve its rate | major | data-pipeline | AUD-GC-16, AUD-RG-04 | 06 §3, §4.1, §4.3, §5.8, §6.4 (E-6.12), §10.1, §13 (EC-06-06), §15 (OQ-614), §16 (TV-06-22) | Read the new weapon keys: `CalcIgnoresFireRate = true` (Lanka only) sets the 1/FR term to 0 on CHARGE attacks while FR0 = 1 stays for anything that needs a number; `CalcIgnoresReload = true` (Epitaph, Epitaph Prime) replaces the hand list of no-reload weapons. | high | SPEC-06a #14 |
| AC-25 | Eleven catalogue mods are Conclave-exclusive and no rule removes them | major | flaw | AUD-WB-12 | 00 §1.3; 04 §5.3, §14 (OQ-443); 09 §3.1, §3.3 | Delete Final Tap, Triple Tap, Measured Burst, Sudden Justice, Gorgon Frenzy, Lie In Wait, Soaring Strike, Plan B, Kill Switch, Emergent Aftermath and Secondary Wind, and add a build rule: a mod whose `InternalName` contains `/PvPMods/` is not selectable unless it is on the PvE allow list of 23 mods (Shrapnel Rounds, Double Tap, Spring-Loaded Broadhead and others, listed in the finding). | high | SPEC-09 #19 |
| AC-26 | New arcanes of Update 45 are missing from the catalogue | major | rebaseline-U45 | AUD-GC-21, AUD-WB-02 | 04 §5.4, §5.5, §5.11 | Add Primary Darkshot (CC_rel +3.00, 24 s), Shotgun Chipflip in its 45.0.4 form (CC_rel +1.50 and CD_rel +1.50 on separate 5 s timers, threshold 8 − rank pellets), Secondary Dauntless (flat +36, see AC-30), Melee Scourge (0.15 per hit for rank + 2 random statuses while M(c) ≤ 5, never Tau, Bind, Marrow or Rend; the first upper combo gate) and Arcane Rapport for companion robotic weapons. Record Secondary Targe and the other listed arcanes as "no weapon damage"; Chipflip's data `Type` "Primary" is wrong, it is shotgun-only. Test: IGT-47. | high for values; medium for Secondary Dauntless | SPEC-04d #8 |
| AC-27 | Arcane Thermodynamic and the aura Elemental Focus are missing | major | rebaseline-U45 | AUD-FB-05 | 01 §4.10.3, §4.10.5 (Table 4.10-B); 03 §9.3; 04 §5.5, §5.8 | Thermodynamic: E[HEA] and E[COL] +0.24 per stack, 10 stacks each, non-combining, independent 20 s timers, `dot_scaling` true, class (c), all weapons including exalted. Elemental Focus: SC_rel +0.12, additive, all weapon types, scaled by Coaction Drift. Test: IGT-29. | high; UNVERIFIED: several Elemental Focus auras in one squad | SPEC-04d #8 |
| AC-28 | New weak-point mods: the mercy-kill trio would be applied unconditionally | major | rebaseline-U45 | AUD-GC-20, AUD-DP-20 | 03 §8.5, §16 (EC-03-50); 04 §5.1, §5.3; 05 §4.1, §15.4 | Add "to enemies …" to the trigger wordings, accept "Weakpoint" and "Weak Point", and catalogue Exploitation, Death Sender and Final Mercy (ΣWP +3.00) as class (a) on "target open to a Mercy Kill": health share ≤ 40 % (Corpus without shields 60 %, Eximus 80 %), +8 % per Impact stack, only on units that show the prompt, never with active overguard. Focus Fire, Overkill and Crack Shot (+1.80) follow the generic text rows; Point Attraction holds a Void status for 2 s, counts for CO, ignores status duration and does not reset Sentient adaptation. Test: IGT-78. | high for values and the wording gap; medium for the bucket; UNVERIFIED: whether the 1.5 head weight applies | SPEC-04d #8 |
| AC-29 | The bucket member lists of 02 do not name the Update 45 crit, status and weak-point sources | major | rebaseline-U45 | AUD-DP-06 | 02 §4.2, §4.3, §4.5, §4.6 | Add the members: ΣWP the six weak-point mods; ΣCC_rel Caustic Fortuity, Primary Darkshot, Chipflip; ΣCD_rel Caustic Ruinate, Chipflip; ΣSC_rel Elemental Focus; the random-status roll of Melee Scourge over 13 types. Values and conditions belong in 04 (AC-26, AC-27, AC-28, AC-31); the unconditional mod lines are already mapped by the text table of 04 §5.1. | high for values and buckets | SPEC-02 #3 |
| AC-30 | Secondary Dauntless adds flat base damage, which only Incarnon perks can do today | major | rebaseline-U45 | AUD-DP-07 | 00 §2.4 (incarnon_flat); 01 §4.6 (E-1.3), §9 (OQ-120); domain-model.md §10 (incarnon_flat) | Let X be a sum of flat sources with Secondary Dauntless (+36 at rank 5, 6·(r + 1)) as a member while the player has overguard. Whether it is a true base addition, applies per pellet, is split proportionally and stays out of the CO base is UNVERIFIED. Test: IGT-47. | low on the form | SPEC-01 #2 |
| AC-31 | Caustic mods, Umbra polarity on secondaries and an equip rule are missing | major | rebaseline-U45 | AUD-GC-22 | 04 §5.1; 09 §3.3, §6.1 (UMB), §16 (EC-09-04) | Add the seven Caustic mods (+0.60 non-pairing Corrosive plus a second stat; Caustic Induction's fire rate is not doubled for bows because its text lacks "(x2 for Bows)"), allow Umbra Forma on secondary weapons, and forbid Primary Plated Round on battery weapons. | high | SPEC-09 #19 |
| AC-32 | Conditional mods and Tektolyst artifacts with weapon effects have no catalogue row | major | gap | AUD-WB-14, AUD-FB-30 | 04 §5.3, §5.8, §5.11; 09 §8, §18 (OQ-925) | Add rows for Ambush (A +2.40, 3 s), Fired Up (combining Heat +0.05 per hit, 20 stacks, robotic weapons), Zid-An Uskos (non-combining Heat up to +2.50 on secondaries), Zid-An Haras (ammo efficiency +0.48 for 30 s, additive), Zid-An Asheir (status chance +0.06 per hit up to +3.00) and Lohk Canticle (fire rate +0.30). Today the build excludes and reports these lines. Test: IGT-28. | high that they are missing; UNVERIFIED: relative or absolute status chance and the trigger of Zid-An Asheir | SPEC-04d #8 |
| AC-33 | Conditional Incarnon perks have no bucket catalogue | major | gap | AUD-WB-01 | 00 §1.5; 01 §4.6; 04 §5.12, §5.13, §5.3; 09 §13; work-breakdown.md §T20-T29 | Promote the 84 rows of section 3.2 of the weapon-bonuses audit to 04 §5.12 as the bucket source of curation tasks T26 to T28, keyed by (weapon line, evolution, perk name) because names repeat with different effects, and extend the exclusion rule of 04 §5.3 to perk lines. Test: IGT-79. | high that the rows are missing; medium on single buckets where the page only says "+X % Damage" | SPEC-04h #12 |
| AC-34 | "None in current data" claims that Incarnon perks disprove, and missing members of the CO family | major | flaw | AUD-WB-05, AUD-CO-19 | 00 §5.2 (D-009); 01 §4.4, §4.10.1, §6 (EC-01-27), §7 (D-009); 04 §2.1 | Remove both "none" statements: Dual Toxocyst Neurotoxin adds +70 % Toxin on headshot for 3 s and Ruvox's form converts 100 % of Impact to Puncture. Add Burston and Burston Prime Fatal Affliction (0.40·n) and Sicarus Feigned Retreat (+0.40 below half health, adding form) to 04 §2.1, plus the hidden conditions maximum energy ≥ 200 (Dual Toxocyst) and sprint speed ≥ 1.1 (Latron). Test: IGT-82. | high that the perks exist; low on whether Neurotoxin combines with modded elements | SPEC-01 #2 |
| AC-35 | Which attacks receive an Incarnon perk's flat base damage is never stated | major | gap | AUD-WB-15, AUD-ML-33 | 01 §4.6; 04 §5.13; 07 §9.7, §9.10 | Add a per-attack flag `x_applies`, default true, with exceptions: not on the spectral projectiles of Ack & Brunt, Ceramic Dagger (except the +80 of Breacher's Opportunity) and Hate; on Okina only on the daggers; Obex off with a warning; Destreza on by default with a user toggle; Stug once whatever the stack count. Hate's blade and explosion also scale with the stance multiplier of the launching strike. Test: IGT-40, IGT-44. | high for Okina, Ack & Brunt, Ceramic Dagger, Hate and Stug; low for Obex and Destreza | SPEC-01 #2 |
| AC-36 | Felarx's Devastating Attrition is missing | major | gap | AUD-WB-16 | 01 §4.8; 02 §4.9; 04 §3.2, §5.12 | Add Felarx to the Devouring Attrition rows: 50 % chance of ×21 on non-critical hits in both forms (expected factor 11), multiplicative to base damage. | high | SPEC-04h #12 |
| AC-37 | Cascadia Empowered: open rules are answered and 02 describes it wrongly | major | flaw | AUD-WB-17 | 02 §6; 04 §5.4 | Use 750·(1 + F)·V·(type modifier, armor)·Part(body centre) per delivered proc of any status type (physical included) except Xata's Whisper's Void, outside G_F, G, crit and falloff; it does not trigger on Dual Coda Torxica's Cold spores. | high; that it is outside all of G is an inference | SPEC-04d #8 |
| AC-38 | Flux Overdrive has the wrong bucket and condition class | major | flaw | AUD-WB-08 | 04 §5.3, §14 (OQ-443) | SC_rel +1.50 unconditional plus a multiplicative status factor 1 + u, u oscillating between 0 and 1.008 while firing (class (b)), both proportional to rank. Test: IGT-80. | medium (one page note; the card values fit) | SPEC-04d #8 |
| AC-39 | Volatile Variant's status bonus belongs to the explosion, not to the barb | major | flaw | AUD-WB-09 | 04 §5.3; 09 §5.3 | Put SC_rel +0.50 on the AoE child of a barb that hit an enemy directly and none on the impact; its +4 m radius is not read by Firestorm or Primary Compression. Test: IGT-81. | high | SPEC-04d #8 |
| AC-40 | Hata-Satya has a cap and a known bucket | major | flaw | AUD-WB-10 | 02 §4.2; 04 §4.3, §5.3, §13 (D-423), §14 (OQ-443); 08 §11.4 | CC_rel, +0.012 per hit, cap +5.00 at every rank; `all_max` gives +5.00. Drop its no-maximum special case (Secondary Enervate keeps it) and close its part of OQ-443 and D-423; the reset rules are on the page. | high | SPEC-04d #8 |
| AC-41 | Mecha Empowered now counts towards the Mecha set | major | rebaseline-U45 | AUD-GC-24, AUD-WB-07, AUD-FB-23 | 04 §9, §14 (OQ-439); 09 §11 (set_noncounting), §16 (EC-09-70), §19 | Count the aura: empty `set_noncounting` in E-9.40, update EC-09-70 and the set-count vector, close OQ-439. N = 4 is reachable, with uptime 0.80; the uptime model stays. | high (patch note; the bug note on the aura's page is stale) | SPEC-09 #19 |
| AC-42 | `T-33 = derive` cannot derive Strength: no Strength mod is in the catalogue | major | gap | AUD-FB-02 | 00 §6.1 (T-33); 04 §4.4 (E-4.10), §9; domain-model.md §6 | Add a "Strength sources" table to 04 §5 with the mods and non-mod sources of the finding and a `scope` field (all abilities, 4th ability only, next cast, named frame); find mods by `AVATAR_ABILITY_STRENGTH`, excluding Archwing, Necramech and Conclave mods. The Umbral set needs a Strength exception. | high | SPEC-04c #7 |
| AC-43 | Helminth Invigorations are missing | major | gap | AUD-FB-03 | 04 §5.6; 09 §10; domain-model.md §9.1 | Add a warframe-level field with one offense and one utility choice: A +2.50 or CC_rel +2.00 for primary, secondary or melee (exalted weapons of the class included), Strength +2.00, reload speed +0.75; class (u), no Strength scaling, additive with the same stat. | high | SPEC-04e #9 |
| AC-44 | Self buffs from abilities, passives and augments that the catalogue does not contain | major | gap | AUD-FB-04, AUD-GC-23 | 04 §5.6, §5.10, §5.11 | Add the rows of the frame-buffs finding (among them Blood Gambit, Cathode Grace, Penance, Speed, Thrall Pact, Airburst Rounds, Undying Rampage, Critical Surge, Teeming Virulence, Tharros Lethality, Blazing Glory, Magus Aggress, Void Fuel) as class (u). Primal Forces, Koumei's passive and Zid-An Asheir go in with "form UNVERIFIED". Test: IGT-28. | high for rows with a formula on the page; low for the three named; UNVERIFIED: whether Blazing Glory's Heat combines | SPEC-04e #9 |
| AC-45 | "Melee strikes have no multishot" is no longer true (Brysko's Blood Gambit) | major | rebaseline-U45 | AUD-FB-06 | 07 §1, §4.3 (FollowThrough), §11 (EC-07-76), §12 (D-707) | Keep MS ≡ 1 as the default and add an external melee multishot m = min(2.00, 0.75·Str): floor(m) copies plus one with probability frac(m), copy i dealing FollowThrough^i of the hit with its own crit and status rolls; not on glaive throws or Exodia Contagion. No copies on slams until tested. Test: IGT-23. | high that the rule is wrong for Brysko; UNVERIFIED for m > 1 and for slams | SPEC-07a #16 |
| AC-46 | Extra-hit ammo buffs override each other; the spec adds them up | major | gap | AUD-FB-07 | 04 §6.1 | Put Silken Stride, Resupply, the Demonium rune and Reconifex Active Reload in one slot `magazine_element` with one active entry: Silken Stride beats the others, and between Resupply and Demonium the latest applied wins (a running Demonium buff returns after a reload clears Resupply). Xata's Whisper, Toxic Lash and Gastroparesis stay independent. Test: IGT-27. | high for the named pairs; UNVERIFIED: Reconifex against Resupply or Demonium, and Sangodae sharing the slot | SPEC-04f #10 |
| AC-47 | Narin's Sangodae extra hit lands after its parent's procs, the spec evaluates it before them | major | contradiction | AUD-FB-08 | 03 §7.1; 04 §6.2 | Add a per-source flag `xh_sees_parent_procs`: on for Sangodae, whose page says so; every other extra hit keeps the spec's rule, marked UNVERIFIED (R-B), until tested. Test: IGT-21. | high for Sangodae; the general rule is open | SPEC-04f #10 |
| AC-48 | Two operator-only effects are listed as weapon buffs | major | flaw | AUD-FB-09 | 04 §5.7, §5.10, §12, §14 (OQ-415) | Delete Temporal Shot and Contamination Wave from the catalogue: both pages say they raise operator damage only, which is out of scope, and 02 already says so for Temporal Shot. | high | SPEC-04e #9 |
| AC-49 | Vulnerability values recorded as "not researched" are documented; Demonium is in the wrong group | major | gap | AUD-FB-10 | 04 §5.7, §14 (OQ-417) | Fill in: Demonium +0.50·Str (additive group), Jade's Judgments +0.50, Prey of Dynar +0.50·Str, Atomi-Barrage +2.00 (all additive); Beguiling Lantern +1.00·Str, and for finishers Lull +1.00, Sling Stun +0.30, Savage Silence and Radiant Finish +3.00·Str each (multiplicative by default); add Stinkbrain. Closes the matching part of OQ-417. Test: IGT-22. | high; the group of the finisher rows is the default, not sourced | SPEC-04e #9 |
| AC-50 | Dual Coda Torxica's spore debuff is a weapon-side factor that applies twice to DoT | major | flaw | AUD-FB-11 | 03 §9.4 (M_dot); 04 §3.2, §5.7, §14 (OQ-417) | Move it from V to G with factor 1.5 against spore-affected targets, only for this weapon's damage, and add a second factor 1.5 in M_tick (as Mecha Empowered), so a DoT tick carries 2.25; class (c), 20 s. | high | SPEC-04e #9 |
| AC-51 | Beguiling Lantern does not raise DoT; its overguard behaviour is disputed | major | flaw | AUD-FB-12 | 04 §5.7; 05 §13 | Add a field `dot_mask` to vulnerability records (default: applies to ticks) and set it to Blast only here. Overguard: the sources conflict (patch note yes, bug line no), so under R-B the mask keeps OG, SH, HP, marked as a conflict with a user override. Test: IGT-22. | high for DoT; low for overguard | SPEC-04e #9 |
| AC-52 | The spec does not say when Ability Strength is read | major | gap | AUD-FB-14 | 04 §4.4 (E-4.10), §5.6; domain-model.md §9.1 (BuffPick) | Add `str_read` = snapshot, dynamic or unknown per buff. Snapshot: exalted weapons, Cathode Grace, Silken Stride, Penance, Vex Armor (only partly), Peacemaker, Noctua, Elusive Retribution, Razorwing Blitz, Blazing Glory; dynamic: Wrathful Advance, Shock Trooper. Unlisted buffs keep today's single build Strength, marked as a guess (R-B). For snapshot entries define `Str_cast`, to which next-cast sources contribute only when the user marks them as used. | high for the named entries; low for unlisted buffs | SPEC-04c #7 |
| AC-53 | Toxic Lash hits twice on Spore-infected targets | major | gap | AUD-FB-16 | 00 §6.1 (T-16); 04 §5.6, §6.1 | Add a T-16 sub-option "target has Spores": the direct extra hit counts twice, the forced Toxin proc once. | high for the statement; the page gives no numbers | SPEC-04f #10 |
| AC-54 | Damage echoes on the same target (Takedown, Marked for Death) have no stage | major | rebaseline-U45 | AUD-FB-17 | 00 §1.2; 04 §6 | Add a class "echo": Takedown deals min(1, 0.50·Str) of the damage of each second again to a lifted target as True or Shield Drain damage, without armor or status, never on overguard; Marked for Death (0.75·Str, cap 1.50) is one event per cast and belongs at most in the burst metric. Test: IGT-26. | high that the effect exists; UNVERIFIED: damage before or after mitigation | SPEC-04f #10 |
| AC-55 | Corecracker (Brysko's exalted revolver) is missing from the Strength table | major | rebaseline-U45 | AUD-DP-08 | 01 §4.3 (Table 4.3-A), §9 (OQ-109) | Add the row as model 2 with m = 1 / 1.08 / 1.15 / 1.25 and base 550, "additive with damage bonuses like Hornet Strike"; the module has 36 exalted entries and the table names 35. Its overspheres are ability damage, out of scope. | high for the model; the form m·Str − 1 stays open (OQ-109) | SPEC-01 #2 |
| AC-56 | Negative physical damage is now an ordinary riven outcome, and 00 and 02 treat its proc weights differently | major | contradiction | AUD-DP-10 | 00 §3.2 (E-9); 01 §6 (EC-01-08), §9 (OQ-106); 02 §4.7.1 (E-2.13) | Give 00 E-9 the clamp q⁺ = max(0, q) and the exclusion of TRU, FIN and CIN that 02 has, and raise the priority of OQ-106: whether a negative type subtracts from the hit total is unknown (today it subtracts). Test: IGT-33. | high for the contradiction; the hit total is UNVERIFIED | SPEC-02 #3 |
| AC-57 | Melee Doughty has no rule for negative types | major | gap | AUD-DP-11 | 02 §4.3 (E-2.5a), §8.2 (OQ-209); 04 §5.4 | Compute the Puncture share as max(0, r_PUN) / Σ max(0, r_t), and 0 when the sum is 0. Stance physical bonuses count in the composition, which answers part of OQ-209. Test: IGT-10. | medium (two patch notes say the problem was fixed; the exact fix is not published) | SPEC-02 #3 |
| AC-58 | Ignis Wraith is no longer a 1×-headshot weapon | major | contradiction | AUD-DP-12 | 02 §4.5 (E-2.10), §6 (EC-02-40, EC-02-41) | Remove Ignis Wraith from the 1× list, add Athodai Prime, keep plain Ignis at 1× marked as disputed with a toggle, and add a per-attack flag `radial_can_headshot`, default false and UNVERIFIED for both Ignis variants. Test: IGT-75. | medium | SPEC-02 #3 |
| AC-59 | T-04 cannot represent a per-attack CO behaviour or say which values are guesses | major | gap | AUD-CO-10 | 00 §6.1 (T-04); 04 §2.5 (co_tested), §2.10; domain-model.md §9.3 (co_multiplicative); server-api.md §4 (co_multiplicative); frontend.md §6 (T-04) | Replace the global switch by a per-attack override (auto, adding, multiplying, none, optional ratio) with an evidence level instead of the `co_tested` bit (user, measured, conflict, reported, rule, guess); keep T-04 as a link-import alias. Proposal TG-1 in section 5 of the CO audit. | high | SPEC-04a #5 |
| AC-60 | The CO default rules are wrong for one gun projectile in three | major | gap | AUD-CO-11 | 04 §2.5; pipeline.md §5.2 | Keep D6 (adding), which is better than "projectiles multiply", add rules R2 (same family, attack name and shot type), R3 (charge ratio from the uncharged sibling) and R6 (robotic projectiles multiply), and show results that rest on D6 alone as a guess. Test: IGT-02. | high for hitscan; medium for the projectile share | SPEC-04a #5 |
| AC-61 | Multiplying variants are missing from the CO catalogue and fall to `adding` | major | gap | AUD-CO-03 | 04 §2.5 (D6), §2.14 | Add rows: multiplying for Coda Bubonico Auto and Burst, Fulmin Prime Semi-Auto, Trumna Prime Grenade Impact, Epitaph Prime (both shots), Akarius, Coda Catabolyst (both impacts), Latron Wraith and Mk1-Paris Incarnon, Onos Normal Attack; adding at ratio 0.5 for Daikyu Charged Shot. Copy the 0.4 / 0.2 ratios and `no_combo` for Quassus from the Prime rows. Test: IGT-59. | high for the table; medium for the "also likely" list; Daikyu rests on the Testing page alone | SPEC-04b #6 |
| AC-62 | Vadarya Prime's main shot gets no CO because its lightning row is mapped onto it | major | flaw | AUD-CO-02 | 04 §2.14 (row 82) | Make row 82 `no_data_attack` and let "Normal Attack" be adding 1.0, tested. Data-build check: a `none` row may not resolve to a weapon's only firing attack without review. Test: IGT-04. | high | SPEC-04a #5 |
| AC-63 | Atmospheric arch-guns match no CO catalogue row | major | gap | AUD-CO-04 | 04 §2.11, §2.14 (rows 170 to 183); pipeline.md §5.2 | Apply arch-gun rows to both records of a weapon by stripping " (Atmosphere)" before matching, but only when both records give the attack the same `ShotType` (seven weapons differ, among them Corvas). | high that the spec mis-resolves; medium that both modes behave alike | SPEC-04b #6 |
| AC-64 | Tenet Detron: extra multishot pellets are plain Detron pellets, not pellets with weaker CO | major | flaw | AUD-CO-05 | 00 §2.4 (co_ms_factor), §3.3 (E-11); 02 §4.1, §6, §8.2 (OQ-212); 04 §2.4 (E-4.3), §2.14 (row 114), §15 (TV-04-35) | Delete κ. Pellets beyond the innate 10 use Detron's record: damage 40, crit 4 % at 1.5×, status chance 9 % per pellet (not 12.86 %), with B_co = 26; pellets 0 to 9 are normal. "Burst Shot" is unaffected. Offer a bug switch, default on. Test: IGT-57. | high for the mechanism; unknown: whether the progenitor bonus reaches the 40 | SPEC-04a #5 |
| AC-65 | Three Incarnon radial CO rows carry a ratio measured against flat-inflated damage | major | flaw | AUD-CO-06 | 04 §2.6, §2.9, §2.14 (rows 11, 14, 148) | For the Braton, Burston and Zylok families set `co_ref = self`, ρ_co = 1, flags `direct_target_only, flat_excluded`, state that "B listed" of an Incarnon row may include the flat, and check it in the build. Today §2.6, §2.14's text and its column disagree. Test: IGT-58. | high for the arithmetic; medium that the parent rule does not apply (only Zylok distinguishes the two) | SPEC-04a #5 |
| AC-66 | CO is multiplying on six families of melee projectiles; the spec gives `adding` | major | gap | AUD-CO-07 | 04 §2.14, §3.4 (M3, M4); 07 §9.7 (Tatsu, Caustacyst) | Set `multiplying`, ρ = 1, for the direct hits of Okina and Ceramic Dagger "Spectral Dagger", Ack & Brunt "Spectral Axe", Tatsu "Soul Swarm Projectile" and Caustacyst "Corrosive Wave", and for Hate "Spectral Blade" untested; explosions and "Corrosive Pool" get none. Their damage bucket is AC-93, the Evolution flat AC-35. Test: IGT-41. | medium (one page each; Hate's behaviour is not stated) | SPEC-04b #6 |
| AC-67 | Tenet Agendus disk: the CO term must not take the combo multiplier | major | flaw | AUD-CO-01 | 04 §2.4 (E-4.3), §2.14 (rows 165, 166), §15 (TV-04-34); 07 §9.7 | Allow `co_omit` on multiplying rows: Y·G = B'·max(0, 1 + A_w)·G'·(O + ρ_co·C) with O the omitted factors, and flag rows 165 and 166 `co_omit = {combo}` (not the stance: the 5× is already in the data value and in ρ = 0.2). TV-04-34 stays valid only at combo 1x with its A read as A_w. The bucket part is AC-93. Test: IGT-42. | medium for the combo part (one page, one editor) | SPEC-04a #5 |
| AC-68 | Attacks with a stated CO behaviour that the catalogue does not have | major | gap | AUD-CO-09 | 04 §2.10, §2.14, §13 | Add rows: Corecracker "Alt-Fire" multiplying 1.0 and "Normal Attack" adding 1.0; none for Vondar "Alternate Fire", Grimoire "Active Attack" and its radials, Artemis Bow "Concentrated Arrow …" and Vitrica Prime "Glass Explosion"; Grimoire "Normal Attack" adding 1.0; Embolist with Vile Discharge multiplying. Test: IGT-60. | medium (one page each; Vondar and Grimoire rest on informal notes) | SPEC-04b #6 |
| AC-69 | Wiki pages contradict each other on seven catalogued CO attacks | major | contradiction | AUD-CO-15 | 00 §8 (OQ-001); 04 §2.4, §2.14 (rows 1, 68, 69, 99, 102 to 104, 156, 169, 180, 181) | Keep the rows and mark them `disputed`: Scourge and Scourge Prime primary fire (stays adding, R-B), the Zenistar disc, Mausolon radials, Castanas and Sancti Castanas, Acceltra Prime's ratio, the Innodem projectile. Ballistica and Rakta Ballistica Incarnon are no conflict and take multiplying by family rule R2. Test: IGT-01, IGT-03, IGT-43, IGT-59, IGT-61. | high that they conflict; low on which source is right | SPEC-04b #6 |
| AC-70 | Child count is squared when the data repeats the parent's pellet count | major | flaw | AUD-RG-05 | 06 §9.2 (E-6.24) | Let f(a) = m_a only when m_a > 1 and the firing attack's own data `Multishot` differs from m_a; when equal, f(a) = 1. Corrects Kompressa, Kompressa Prime, Coda Catabolyst and Cortege (both records) and keeps every cluster weapon right. | high | SPEC-06b #15 |
| AC-71 | Larkspur alt-fire and Lizzie waves are classified as beams | major | flaw | AUD-RG-07 | 06 §4.2, §7.1 | Test `ChargeTime` before a simple weapon trigger is inherited, and require `ShotType = Hit-Scan` (or an own `Trigger = Held`) for an inherited HELD class. Lizzie waves get a hand entry "ability-triggered", scheduled like a gauge-gated attack. | high | SPEC-06a #14 |
| AC-72 | Scyotid's alternate fire becomes a child of its primary | major | flaw | AUD-RG-08 | 06 §9.1 (E-6.23) | An attack with its own firing `Trigger` (anything but `DoT`) and no `AttackParentIndex` is always a firing attack; before removing the implicit-parent rule give Simulor "Orb Merging Damage" a hand record. Scyotid alt: ammo cost 4, damage not moddable. | high | SPEC-06b #15 |
| AC-73 | Five attack modes with a time or hit gauge are scheduled as continuous fire | major | gap | AUD-RG-09 | 00 §6.1 (T-42); 06 §4.3, §6.7 (E-6.14a), §11.3 | Add a fill model gauge = {size, per_hit, per_weak_point_hit, per_second} and compute uses per second from the player's own hits: Noctua 60 (1 per second, 1 per hit), Grimoire 45, Nunchasa 5 (0.5 per hit, 1 per weak-point hit), Vondar 18 (1 per hit); Glory's alt-fire detonates Judgments applied at 10 % per shot. When T-42 is 0, offer the computed rate as the default. Test: IGT-65. | high that they are gated; UNVERIFIED: what counts as a Vondar hit | SPEC-06b #15 |
| AC-74 | Noctua's four seeking fragments are not modelled | major | gap | AUD-RG-10 | 06 §9.2, §11.3 | Add a hand child "Fragment", 4 per parent projectile with the parent's stats and a user hit count; count 0 on a single target when the modded punch through is above 0. Test: IGT-62. | high that they exist; low on whether they can hit the struck enemy | SPEC-06b #15 |
| AC-75 | Tenet Plinx alt-fire is ten times too low | major | contradiction | AUD-RG-11 | 04 §2.14 (row 129), §3.2; 06 §6.4, §16 (TV-06-21) | Relative to the module damage of 100 + 100 the G factor is Mag_mod itself (10 at the base magazine), on both the impact and the AoE; it replaces 1 + x·(Mag_mod − Mag_base), which only fits a base of 1000. The alt-fire fires only from a full magazine. | high | SPEC-06b #15 |
| AC-76 | Phenmor's Incarnon form spools down | major | gap | AUD-RG-12 | 06 §6.6, §7.3 | Allow a falling spool curve: r_k = FR·max(0.60, 1 − 0.40·k/50), reset when firing stops. Test: IGT-69. | medium-high; the linear shape is an assumption | SPEC-06a #14 |
| AC-77 | Crossbows do get the doubled fire rate | major | flaw | AUD-RG-13 | 06 §5.1, §13 (EC-06-02), §15 (OQ-613) | Use w_src = 2 when `Slot = Primary` and `Class` is Bow or Crossbow (or on the bow hand list); magazine and nock rules stay limited to `Bow`, and the Ballistica family (secondary) is unaffected. Test: IGT-70. | high (five identical page statements, no measurement cited) | SPEC-06a #14 |
| AC-78 | Beam ramp start values differ from the weapon pages on 21 weapons | major | contradiction | AUD-RG-14 | 00 §8 (OQ-013), §1.5; 06 §7.1 (E-6.15), §13 (EC-06-16), §15, §4.3 | Under ruling R-C the eight weapons released after the patch note take their page values (Phantasma and Phantasma Prime 0.15, Spectra Vandal 0.25, Tenet Cycron, Glaxion Vandal, Kuva Nukor and Tenet Quanta 0.30, Cortege 0.33); the other 13 keep the patch-note value, marked UNVERIFIED, with the page value recorded. Add a per-weapon ramp time (0.6 s, Basmu 0.5 s). Test: IGT-77. | medium; the effect is below 0.5 % of window DPS, up to 12.5 % in the first 0.6 s | SPEC-06a #14 |
| AC-79 | Onos: the held beam ramps up to 2.5×, not from 20 % to 100 % | major | flaw | AUD-RG-15 | 06 §6.6, §7.1, §15 (OQ-616) | Use the factor 1 + 1.5·t/T_charge, capped at 2.5, instead of E-6.15, and combine beam and charged shot into one cycle that spends one round per tick plus 50 on release. Test: IGT-68. | medium; UNVERIFIED: the 4 s charge time and whether a separate 20 % ramp exists | SPEC-06a #14 |
| AC-80 | Coda Bubonico's spool is missing | major | gap | AUD-RG-16 | 06 §4.2, §7.3, §15 (OQ-603) | Override "Auto" to SPOOL with 7 shots, start 0.30, step 0.1167; cite the Kuva Kohm page for the Kohm-family step, which closes that part of OQ-603. | high | SPEC-06a #14 |
| AC-81 | Battery delays when emptied: Bubonico family and Haalvu | major | gap | AUD-RG-17 | 06 §5.7 (E-6.9), §13 (EC-06-32) | Hand `ReloadDelayEmpty` = 0.1 s for Bubonico and Coda Bubonico, and a from-empty reload of 2 s for Haalvu. Test: IGT-72. | high for the Bubonicos; medium for Haalvu (whether the 2 s replace the recharge is not stated) | SPEC-06a #14 |
| AC-82 | Deployed fields overlap although only one can exist | major | flaw | AUD-RG-18 | 06 §6.4, §9.4 (E-6.25) | Add child fields `max_active`, `no_crit`, `sc_fixed`, `tick_rate_scales_with_FR`; `max_active = 1` for the Ferrox, Afentis, Scourge and Alternox fields. Exceptions: Tenet Ferrox spears embedded in a body are not removed, and a second Alternox alt-fire detonates the sphere. The field has a fixed 50 % status chance. | high; UNVERIFIED by analogy: no crits and fire-rate scaling on the plain Ferrox | SPEC-06b #15 |
| AC-83 | Spear throws ignore the magazine | major | flaw | AUD-RG-19 | 04 §3.2; 06 §6.4, §13 (EC-06-65) | Javlok "Spear Throw Explosion" gets a G factor 1 + 0.20·Mag_mod, spends the whole magazine and cycles at the weapon reload (1.9 s, not 0.6 s); Ferrox, Scourge, Scourge Prime, Afentis and Afentis Prime throws cost 1 round, Tenet Ferrox none. | high for the Javlok factor; medium for its cycle; low for the other cycles | SPEC-06b #15 |
| AC-84 | Vadarya Prime lightning strikes have no trigger rule | major | gap | AUD-RG-20 | 04 §2.14 (row 82), §5.12; 06 §9.2, §13 (EC-06-79) | Add a hand child "Lightning Strike": probability 0.7 per parent hit with a guaranteed strike after 3 failures (0.706 per hit on average on one target), full modded parent stats, no CO, no Primed Chamber. Add the second-zoom CD_rel +0.50; first-zoom shots do not build combo. | high | SPEC-06b #15 |
| AC-85 | Vectis Incarnon form: wrong number of orb hits | major | flaw | AUD-RG-21 | 06 §9.2, §9.3 | Head hit: direct, one embed hit at once, and two headshot AoE hits after 0.4 s; body hit: direct, one embed hit at once and two more ticks over 2.5 s. The forced Cold procs scale the same way. | high for Vectis Prime; UNVERIFIED: base values on plain Vectis and the AoE falloff (page 70 %, module 0) | SPEC-06b #15 |
| AC-86 | Reload-recall damage of Riot-848 and Cantare is wrong or missing | major | flaw | AUD-RG-22 | 06 §9.2, §9.3, §9.5, §13 (EC-06-77) | Add a `recall` child class: one instance per round fired since the last reload (× multishot for Cantare), all at reload start, times a user hit fraction; Cantare's recall has crit chance set to 3.00, and on Riot-848 each round beyond 32 embedded detonates the oldest without a reload. Test: IGT-71. | high on the timing; the hit fraction cannot be known | SPEC-06b #15 |
| AC-87 | Knell's status bonus is in the wrong bucket | major | flaw | AUD-RG-23 | 02 §4.3, §4.6 | Death Knell adds ΣSC_abs +0.20 per stack (not ΣSC_rel), 3 stacks, 2 s, `shared_lose_one`, on weak-point hits, with infinite ammo while active; applies to Knell and Knell Prime. Test: IGT-67. | high; "final" read as absolute by analogy with the crit formula on the page | SPEC-02 #3 |
| AC-88 | Stug: the stacking model is missing | major | gap | AUD-RG-24 | 06 §6.6, §9.1, §13 (EC-06-73) | Model a stack counter per target: multishot adds stacks, not blobs; the blob explodes at 10 stacks (5 in the Incarnon form) or 1.5 s after the last stack for 75 per stack; the embed damage scales with the stacks. Add the charged alt-fire by hand. | medium | SPEC-06b #15 |
| AC-89 | Phage and Phantasma multishot may scale from one beam less | major | needs-in-game-test | AUD-RG-25 | 02 §4.1 (E-2.1) | Keep MS = MS0·(1 + ΣMS) until tested (R-B). If the test confirms the page notes, add a per-weapon `ms_scaling_base` = MS0 − 1 for Phage, Phantasma and, by analogy, Phantasma Prime. Test: IGT-74. | medium; the game behaviour is not settled by the sources | SPEC-02 #3 |
| AC-90 | New Update 45 weapons Vondar, Corecracker and Rauta Prime need rules the spec does not have | major | rebaseline-U45 | AUD-RG-26 | 06 §6.8, §11.3; 07 §6.3, §11 (EC-07-08) | Add the three weapons; make `ms_as_damage` a data flag (both Arbucep records and Vondar); state that an exalted weapon with `Magazine` > 0 and `Reload` > 0 uses both, instead of "the one exalted weapon"; Rauta Prime's combo cap is 36 per shot (Rauta 28). Test: IGT-65. | high; unknown: Vondar's falloff | SPEC-06b #15 |
| AC-91 | Aim-only and hip-only fire modes are not tied to T-38 | major | gap | AUD-RG-27 | 00 §6.1 (T-38); 06 §5.9; domain-model.md §4 (while_aiming) | Add an attack field `aim_state` (any, aim_only, hip_only) from the hand list of the finding; it overrides T-38 for that attack. Not needed for Regulators, where 09 already forbids the on-aim mods. | high | SPEC-06a #14 |
| AC-92 | Glory's alternate fire ignores base damage mods, multishot and fire rate | major | gap | AUD-RG-33 | 01 §4.3; 04 §5.8; 06 §11.3 | Attack flags on Glory "Alternate Fire": A = 0, MS = MS0, fire rate locked, and Cascadia Empowered and Secondary Irradiate, Shiver and Surge excluded; crit, elemental, faction and status bonuses apply. | high (explicit page list, no measurement) | SPEC-06b #15 |
| AC-93 | Melee projectile attacks get melee damage mods that do not apply to them | major | flaw | AUD-ML-04, AUD-WB-04 | 04 §3.4 (M3, M4); 07 §9.7 | Set to `universal_only` (1 + A_w): Tenet Agendus "Energy Disk", the spectral projectiles and explosions of Ack & Brunt, Ceramic Dagger, Hate and Okina, Caustacyst and Coda Caustacyst "Corrosive Wave", Tatsu and Tatsu Prime "Soul Swarm Projectile". "Corrosive Pool" is the reverse: 1 + A_m, no universal damage, status chance locked. Exodia Epidemic and Wolf Sledge stay `single_bucket` (no statement found). Test: IGT-41, IGT-42. | high | SPEC-04c #7 |
| AC-94 | The light stance multiplier does not multiply the Incarnon flat damage on Ack & Brunt | major | contradiction | AUD-ML-02 | 00 §3.3; 01 §4.6; 07 §7.2 (E-7.20), §13 (OQ-725), §14 (TV-07-04) | Use B'_j,t = S_j·(Bw_t + V_t) + X_t for Ack & Brunt, whose page states it. For the other Genesis melee weapons the wiki is silent on light strikes, so under R-B the default stays S_j·(Bw + V + X), marked as a guess, with a global toggle for the new form; keep OQ-725 open. Test: IGT-40. | medium (one page, listed there as a bug) | SPEC-07a #16 |
| AC-95 | Sarpa fires one bullet per shot instead of five | major | flaw | AUD-ML-03 | 07 §9.5 (E-7.45) | One Ranged strike fires `BurstCount` (default 1) sequential bullets at t + i·BurstDelay, each with its own multishot roll and combo gain; a Tennokai event stays one per shot. Test: IGT-46. | high | SPEC-07b #17 |
| AC-96 | Verdilac's energy waves ignore the stance multiplier | major | flaw | AUD-ML-05 | 07 §9.7 (table 9-C) | Mark the row `scaled`: waves of 852, 426 and 1,065 instead of 213 each. Test: IGT-50. | high | SPEC-07b #17 |
| AC-97 | Argo & Vel's heavy glaive is missing its 3x multiplier | major | flaw | AUD-ML-06 | 04 §2.14, §15 (TV-04-30); 07 §9.7 (table 9-C) | Mark the row `scaled` with s = 3 for the glaive and its AoE child (600 and 300 before the combo multiplier); the CO ratio 1/3 then applies to 600, and TV-04-30 changes from B' = 200 to 600. Test: IGT-51. | high | SPEC-07b #17 |
| AC-98 | The wiki changed the Machete first heavy from 6x to 5x | major | contradiction | AUD-ML-07 | 07 §9.1 (table 9-A), §11 (EC-07-32), §14 (TV-07-10) | Table 9-A Machete heavy 1 = 5x (4 × 125 %), σ = 1; update TV-07-10. The module's `HeavyAttack` field still says 6x but is unreliable for multi-strike heavies. Add the page's new Bayonet and Gunblade rows, which equal the spec's stance data. Test: IGT-54. | medium (the edit cites no test) | SPEC-07a #16 |
| AC-99 | Four heavy blades have combo "mini-slams" that scale with mods and the combo multiplier | major | gap | AUD-ML-08 | 07 §7.1, §11 (EC-07-36), §13 (OQ-710) | For Gram Prime, Masseter, Masseter Prime and Paracesis add the flag `combo_slam_scaled`: `Slam` entries of light combos become radial instances with base S_j·B, times M(c), able to crit, with a per-weapon toggle; elsewhere they stay excluded. Test: IGT-49. | medium; which entries count is in no source | SPEC-07a #16 |
| AC-100 | Weapon-unique combo shockwaves with known damage are dropped on a single target | major | flaw | AUD-ML-09 | 07 §7.1, §8.1, §9.7 (table 9-C), §11 (EC-07-69) | Add a kind `flat_slam` (slam bonuses and faction only, no A, no elements, status locked, no CO): Korumm Block 1,040 Electricity with forced Impact, Azothane Block 85 Heat with forced Impact and 4 combo, Jat Kusar 218 Blast on each heavy. Test: IGT-52. | high for Korumm's value; medium that the struck target is hit; the Azothane pages conflict (85 or 170) | SPEC-07a #16 |
| AC-101 | One heavy-bonus default does not fit the heavy projectiles | major | contradiction | AUD-ML-10 | 07 §7.5, §9.7, §11 (EC-07-33), §13 (OQ-717) | Split `heavy_bonus` into `heavy_A`, `heavy_crit2` and `tennokai_bonus` per row: Arum Spinosa, Quassus, Argo & Vel and Corufell yes/yes; Syam no/yes; Destreza no/no and `heavy_combo` no; Edun and unlisted rows no/no with a per-weapon toggle. Test: IGT-55. | high that one default is wrong; medium for the "probably yes" cells | SPEC-07b #17 |
| AC-102 | Most damage-relevant melee weapon passives are in no document | major | gap | AUD-ML-11 | 04 §5.12; 07 §6.9 | Add table A in section 3 of the melee audit to 04 §5.12 as catalogue entries (25 rows, from Lesion and Sibear to Tonkkatt and Pennant, whose 04 entries 07 already refers to). | high that they are missing; per row see the source column | SPEC-04g #11 |
| AC-103 | Melee Incarnon forms and evolution perks are not modelled | major | gap | AUD-ML-12 | 04 §5.12; 07 §9.10, §13 (OQ-720); 09 §13 | Add a form row per weapon and a perk table for the 14 Genesis and 4 native weapons. Settled: "+40" is +40 % attack speed; +100 % melee damage is additive with Pressure Point; Ruvox's form is −35 % attack speed (multiplicative) with Impact converted to Puncture; Thalys shards deal nothing to the main target; Obex and Prisma Obex last 90 s, not the module's 180 s. | high | SPEC-07b #17 |
| AC-104 | Attack speed has multiplicative sources | major | flaw | AUD-ML-13 | 07 §5.2 (E-7.2) | Use AS = max(0.05, FR_w·(1 + ΣAS)·Π(1 + as_k)) with as_k = +0.15 for Lesion and −0.35 for the Ruvox Incarnon form. Test: IGT-12. | high | SPEC-07a #16 |
| AC-105 | Attack speed does not affect Landslide Fists, Shattered Lash and Whipclaw | major | flaw | AUD-ML-14 | 07 §8.1 (cycle_loop); 09 §3.2 | With the tag `NO_ATTACK_SPEED` the cycle time is a user value (default 1.0 s, UNVERIFIED), scaled by Casting Speed for Shattered Lash and Whipclaw but not for Landslide Fists; Shadow Clones cap the attack-speed factor at 1.5. | high for the exclusion; no source gives the cast cadence | SPEC-07a #16 |
| AC-106 | Warfan slams hit twice | major | gap | AUD-ML-15 | 07 §9.2 | Class rule for Warfan: a normal slam is 2 × `Slam Attack`, a heavy slam is `Heavy Slam Attack` + `Slam Attack`, the second hit without the heavy combo multiplier. Test: IGT-53. | high for the second hit; low for its combo multiplier | SPEC-07b #17 |
| AC-107 | Wolf Sledge's throw explosions are innate, and it has no `Charged Throw` | major | flaw | AUD-ML-16 | 07 §9.4, §11 (EC-07-22) | Wolf Sledge row: bounce explosion weight 1 per outward strike, throw = `Throw` with charge 0.75 s scaled by wind-up speed as EC-07-22 says (not by attack speed). | high | SPEC-07b #17 |
| AC-108 | Some weapons use another stance's combos when no stance is equipped | major | gap | AUD-ML-17 | 07 §4.2 (E-7.0b) | Add a hand map `default_stance`: Paracesis and Galatine Prime Tempo Royale, Broken War Vengeful Revenant, Sarpa the Block combo of Bullet Dance for every input, Tatsu and Tatsu Prime Wise Razor. | high for Paracesis, Broken War and Sarpa; low for Tatsu; UNVERIFIED: which combos "unranked" gives Galatine Prime | SPEC-07a #16 |
| AC-109 | Zenistar: deploying the disc weakens the blade and adds a damage aura | major | gap | AUD-ML-18 | 07 §9.7 | Add a two-state schedule (disc in, disc out) with a per-weapon toggle: 298 or 130 per light strike, aura 50 Heat at 1.2 per second (module) or every 0.8 s (page) for 10 s × M; default "disc in" for light plans and "disc out after the first heavy" for heavy plans. | medium for the profile switch; low for the aura hitting a single target | SPEC-07b #17 |
| AC-110 | Zenistar's disc ignores the combo multiplier and Killing Blow | major | contradiction | AUD-ML-32 | 04 §2.14 (row 169); 07 §9.7 | Set the Zenistar row to `heavy_combo` = no and `heavy_bonus` = no. The page also says CO does not affect the disc, against row 169: record it as a conflict and keep the row (AC-69). Test: IGT-43. | high for combo and Killing Blow (added by the verifier, not checked by a second agent) | SPEC-07b #17 |
| AC-111 | Tatsu slides always release five projectiles | major | flaw | AUD-ML-19 | 07 §9.7 | Make the Soul Swarm charges a class (c) stack count, 0 to 5 (9 with Revenant), consumed by the first slide and not regained on one living target; default 0 under `simulated`, 5 under `all_max`. | high | SPEC-07b #17 |
| AC-112 | 01's rule for `UpgradeTypes` misreads the reworked mods; the pipeline and 04 already map lines by text | minor | flaw | AUD-GC-03, AUD-DP-03, AUD-WB-06 | 01 §4.8 (R2, R3, R4); 04 §5.1; pipeline.md §6.2, §7 | Reword 01 R2 to R4: classify every stat line by its text (04 §5.1, `docs/data/pipeline.md` §6.2) and use `UpgradeTypes` only as a cross-check that writes a report line. As written, 01 alone drops the +60 % damage of Crash Course, Full Contact, Pummel and Collision Force. | high | SPEC-01 #2 |
| AC-113 | CO default rules D3 and D5 overlap, and D5 has no data predicate | minor | flaw | AUD-CO-12 | 04 §2.5 | Test D5 before D3 but after D2, limited to guns, with the predicate `EffectDuration` present, `ShotType = AoE`, parent Projectile; `co_ref = parent`; the two Ferrox "Attraction Field"s stay `none` by row. | medium | SPEC-04a #5 |
| AC-114 | The list of CO-untested weapons is out of date | minor | gap | AUD-CO-14 | 04 §2.5, §12 (EC-04-29), §14 (OQ-409) | Import the CO page's `/Testing` subpage as an evidence source (`tested` flag per weapon) and replace OQ-409's list with the 26 untested projectile attacks of the finding. Test: IGT-02. | high | SPEC-04a #5 |
| AC-115 | The CO page changed its attack labels and column order | minor | data-pipeline | AUD-CO-16, AUD-GC-31 | 04 §2.14; pipeline.md §5.2 | Key any importer on column titles, match by the new attack names first (they follow the data module) and keep a hand map only for the remainder listed in the finding. No existing row changed its values; the two new Corecracker rows are in AC-68. | high; the join count and the Scyotid label were only partly rechecked | SPEC-04b #6 |
| AC-116 | "Cull the Weak" belongs to the CO family and is not mentioned | minor | gap | AUD-CO-18 | 04 §2.1 | Add one line to 04 §2.1: beast-claw mods are out of scope. | high | SPEC-04a #5 |
| AC-117 | Beam explosions named by the multishot rule do not exist as attacks in the data | minor | gap | AUD-DP-13 | 02 §4.1, §6 (EC-02-05) | State that the blasts of Ignis, Ignis Wraith, Glaxion Vandal and Embolist are not modelled, or author them by hand; Catabolyst's and Cortege's children belong to their grenades. Whether beam and blast both hit one target is unknown. Test: IGT-76. | high for the data | SPEC-02 #3 |
| AC-118 | E-2 in the master document omits terms that 01 adds | minor | contradiction | AUD-DP-17 | 00 §3.2 (E-2); 01 §4.10.1 | Write r_t = (…)(…) + PT_t + η_t in 00 E-2, add CIN to the last set and add the Tau step E-1.16 (AC-02); correct 01's quote of OQ-024 to "after slot 7 (position 8)". | high | SPEC-01 #2 |
| AC-119 | Direct-hit open questions that the wiki now helps to settle | minor | gap | AUD-DP-18 | 00 §5.2 (D-033), §8 (OQ-007, OQ-025); 02 §8.2 (OQ-205, OQ-206, OQ-209); 03 §9.3, §12 | Update the rows: D-033 Impact lasts 6 s (settled); OQ-007 no; OQ-205 weakly supports the spec; OQ-206 the proposed test is impossible; OQ-025 the Deadhead page gives 1.69x, so headshot bonuses count twice on Electricity and Gas, which needs a decision in 03. | high for the quotes | SPEC-02 #3 |
| AC-120 | Two mods have the wrong class in the data, and the 1×-headshot list moved to its own section | minor | data-pipeline | AUD-DP-19 | 01 §4.8; 02 §4.5; 09 §3.1; pipeline.md §7 | Take the class of Crack Shot (pistol) and Overkill (shotgun) from the `InternalName` folder or WFCD `compatName`, not from `Type`, and report differences; key any parser of `W:Enemy_Body_Parts` on the new section. | high | SPEC-09 #19 |
| AC-121 | Blast detonation: the wiki conflict is resolved in favour of the spec | minor | contradiction | AUD-DE-12, AUD-GC-19 | 03 §11, §16 (EC-03-21), §17 (D-306), §18 (OQ-306), §19 (TV-03-12, TV-03-23) | No change of behaviour: the host takes max(1, 0.3·H) per cleared stack. Remove the UNVERIFIED mark and the "alternative 0" values, mark D-306 settled and close OQ-306 (1), (3) and (4); (2) stays open. | high | SPEC-03 #4 |
| AC-122 | Level-scaling arithmetic order changed (visible on overguard only); Anarchs scaling is sourced | minor | contradiction | AUD-DE-13, AUD-GC-30 | 00 §5.2 (D-044, D-045); 05 §6.1, §6.3 (E-5.2), §21 (EC-05-13), §22 (D-044, D-045), §23 (OQ-503), §24 (TV-05-07) | Blend the growth terms without the 1 and add it last, in the page's order, without pre-grouping s: overguard moves by at most 0.06 %, everything else in the last bits; TV-05-07 changes. Drop the UNVERIFIED mark for Anarchs. | medium for the order (archive the current page text); high for Anarchs | SPEC-05 #13 |
| AC-123 | Status open questions the wiki now answers in the spec's favour | minor | gap | AUD-DE-14 | 03 §8.4, §8.6, §8.8, §18 (OQ-305, OQ-311) | Settle: the 3 thaw stacks get fresh 6 s timers, 10 Cold stacks while Frozen, Void is one instance. Tau self-application is supported but its own page still contradicts it, so keep it on the test list. Test: IGT-06. | medium-high | SPEC-03 #4 |
| AC-124 | Attenuation parameters exist only as estimates for enemies the spec flags unknown | minor | gap | AUD-DE-16 | 00 §8 (OQ-022); 05 §4.5, §15.1, §15.2, §23 (OQ-510) | Do not adopt the inspiration's numbers; make the per-hit and per-second fractions editable per enemy, with "unknown" as the default. | high that the values exist; their origin is unknown | SPEC-05 #13 |
| AC-125 | New bosses and vehicles need hand rows for flags, immunities and health gates | minor | gap | AUD-DE-17 | 05 §4.1, §4.4, §4.5 | Add the six Hokra ids to the `boss` override list, a status-immunity row for Salvaged Bolkor (only Heat, Electricity and Corrosive land), and an optional `health_gates` list with Ancient Thumper as first user, or a result flag "phase gates not modelled". | high; UNVERIFIED: Cold and Blast caps of 4 on the Hokra | SPEC-05 #13 |
| AC-126 | Two faction strings have no mapping, and no rule covers unknown ones | minor | data-pipeline | AUD-DE-18 | 05 §4.2, §6.2; pipeline.md §7 | Map "Bladeswarm" and "Bloodfrenzy" (37 records), and any unknown string, to Neutral with scaling class Default, reported by the data build. | medium; the real modifiers are UNVERIFIED | SPEC-05 #13 |
| AC-127 | Unrecorded wiki conflict on Heat armor recovery (2 s or 6 s) | minor | contradiction | AUD-DE-19 | 03 §10.4, §17 | Keep 6 s in four steps (per-mechanic page and module) and record the conflict in the register. | high | SPEC-03 #4 |
| AC-128 | Line citations and record counts in 03 and 05 are stale | minor | data-pipeline | AUD-DE-20 | 03 §10.4, §11; 05 §4.1, §4.2, §4.3, §5.2, §6.1; pipeline.md §3.3 | Throughout 03 and 05 cite section names with a revision id instead of line numbers, update the counts (14 enemy modules, 1,101 records, 15 `Overguard` entries, 154 `FactionDamageOverride` entries, 128 empty) and pin the data build to a module revision. | high | SPEC-05 #13 |
| AC-129 | Three debuffs reach overguarded targets, the spec masks them to health | minor | contradiction | AUD-FB-13 | 04 §5.7 | Set the mask of Paralysis to OG, SH, HP; keep Sea Snares and Sentient Wrath as they are, marked UNVERIFIED, and expose the mask as a per-debuff switch. Test: IGT-22. | medium; whether the overguard layer itself takes more damage is stated nowhere | SPEC-04e #9 |
| AC-130 | G_F lists two effects that do not change the player's weapon, and Furious Javelin has a value | minor | flaw | AUD-FB-15 | 00 §2.4, §3.1a; 01 §4.8; 03 §9.2; 04 §3.1 | Furious Javelin: factor 1 + 0.15·Str·N (N enemies hit, user count), melee only, 16 s, omitted by additive CO. Remove Duality and Hall of Mirrors: they are specter and clone damage. | high | SPEC-04c #7 |
| AC-131 | T-13 to T-17 accept only a finished number | minor | gap | AUD-FB-18 | 00 §6.1 (T-13, T-14, T-15, T-16, T-17); 04 §4.4; domain-model.md §9.1 (BuffPick) | Give each a value mode: `auto` = listed value (native when the frame owns the ability, else subsumed) × cast Strength; `manual` stays for link import. | high | SPEC-00 #1 |
| AC-132 | T-18 adds melee-only crit chance to guns | minor | flaw | AUD-FB-19 | 00 §6.1 (T-18); 02 §4.2; 04 §5.6; domain-model.md §9.3 | Split T-18 into `covenant` (all weapons), `wrathful_advance` (melee and exalted melee, 2.00·Str native, 1.00·Str subsumed) and `custom flat` with a user-chosen scope. | high | SPEC-00 #1 |
| AC-133 | Resupply has no toggle | minor | gap | AUD-FB-20 | 00 §6.1; 04 §6.1 | Add a toggle with element, value mode (as AC-131) and "recast as reload"; nothing on arch-guns and battery weapons, ×2 on sniper rifles and on Neutralizer. | high | SPEC-00 #1 |
| AC-134 | E-4.16 disagrees with the overview on rank-40 weapons | minor | contradiction | AUD-FB-21 | 04 §7.1 (E-4.16), §14 (OQ-407) | Copy the overview's two-case formula into E-4.16 (1 + 0.15·rank for weapons with maximum rank 40) and close that part of OQ-407. | high | SPEC-04c #7 |
| AC-135 | Four armor strips are missing from the list | minor | gap | AUD-FB-22 | 04 §5.7 | Add Vicious Bond (0.15 per companion melee hit, not Strength-scaled), Gravitic Slash and Wrecking Wall (0.50·Str armor and shields each) and Nurinarim (0.05·Str of maximum armor per Cold status, before each slash deals damage). | high | SPEC-04e #9 |
| AC-136 | Garuda Talons receive the elemental augments | minor | rebaseline-U45 | AUD-FB-24 | 01 §6 (EC-01-62); 04 §5.6; 09 §8 | State the scope of the six augments as "every weapon whose `Class` is not `Exalted Weapon`" and add a test for Garuda Talons. | high | SPEC-04e #9 |
| AC-137 | Brysko is missing from the Helminth host list | minor | rebaseline-U45 | AUD-FB-25 | 09 §10 (E-9.32), §16 (EC-09-37) | Add `Brysko: Blood Gambit` as the tenth host. | high | SPEC-09 #19 |
| AC-138 | Allies can carry Sangodae and Demonium; Gastroparesis has a cap | minor | gap | AUD-FB-26 | 04 §6.1 | Allow `caster = ally` for Sangodae and Demonium (the latter with the caster's Strength) and cap Gastroparesis at 0.75 (5 enemies). | high | SPEC-04f #10 |
| AC-139 | External statuses (T-43) have no presets | minor | gap | AUD-FB-27 | 00 §6.1 (T-06, T-43) | Add an editable preset list that fills T-43 from the selected frame, augment or arcane: Arcane Truculence and Nourish 10 Viral (1 subsumed), Piercing Roar 5 Puncture, Neote maximum Cold and Puncture, Fangs of Raksh 5 random statuses at 10. | high for the counts | SPEC-00 #1 |
| AC-140 | Small buff corrections that close open questions | minor | gap | AUD-FB-28 | 02 §4.5; 04 §5.6, §5.7, §5.10, §5.11, §14 (OQ-415, OQ-417) | Absorb is a fraction capped at 4.00; Biting Frost needs a target frozen by 10 Cold; Lethal Levitation covers arch-guns and exalted weapons; Provoked works only in bleedout (default off, secondary only); Seek is +0.75·Str. Magnetize stays open: 2·Str or 1 + Str. Test: IGT-24. | high, except Magnetize | SPEC-04e #9 |
| AC-141 | Splinter Storm as a weapon vulnerability rests on conflicting pages | minor | needs-in-game-test | AUD-FB-29 | 04 §5.7, §14 (OQ-417) | Keep the current decision (it raises weapon damage), marked UNVERIFIED, and expose it as a switch until tested. Test: IGT-25. | low | SPEC-04e #9 |
| AC-142 | Ground-finisher multipliers corrected for Fist and Sparring; the comparison table is stale | minor | contradiction | AUD-GC-25 | 07 §9.11 (table 9-E) | Take ground values from the page's Ground Finisher section: Fist, Sparring and Claws 13.5×, Tonfa 10×, Gunblade 11×, Dual Nikanas 16×. Affects the finisher mode only. | high for the tested classes; medium for Tonfa | SPEC-07b #17 |
| AC-143 | "No recursive status" was added in 45.0.3 and reverted in 45.0.4 | minor | rebaseline-U45 | AUD-GC-26 | 04 §6, §6.4 | No rule change; record the revert so that nobody implements 45.0.3. The older restriction on Blast stays. | high | SPEC-04f #10 |
| AC-144 | Patch-note, wiki and WFCD errors that a data refresh must not copy | minor | data-pipeline | AUD-GC-28 | 04 §9; 09 §2.1; pipeline.md §7 | Assert ranges on imported damage (WFCD zaw and kitgun parts hold garbage) and report a mod that vanishes from one source instead of deleting it (Range Advantage, Eximus Advantage, Combat Reload, Metamorphic Magazine). | high | DES-5 #38 |
| AC-145 | Arbucep's multishot factor now includes stacking arcanes | minor | rebaseline-U45 | AUD-GC-29 | 06 §6.8 (E-6.14b) | State that the damage factor of a volley group uses the full modded multishot, conditional sources included. | high | SPEC-06b #15 |
| AC-146 | Status-count passives and Melee Doughty with the combined types | minor | rebaseline-U45 | AUD-GC-32 | 02 §4.3 (E-2.5a); 04 §5.4, §5.12 | Give the status-count function a per-consumer exclusion set (Galariak Prime does not count Bind, Marrow and Rend) and add the Galariak Prime and Venato Prime passives; let Melee Doughty read r_PUN after the Tau combination, which makes it 0 under Marrow. Test: IGT-10. | high for the passives; UNVERIFIED for Melee Doughty | SPEC-02 #3 |
| AC-147 | Projectiles of light combos would add combo that the game does not give | minor | flaw | AUD-ML-21 | 07 §6.3 (E-7.13), §9.7 | g = 0 for every mapped table 9-C attack except gunblade shots, exalted waves and thrown hits; add Nepheri's guaranteed Impact proc within 10 m. | high | SPEC-07a #16 |
| AC-148 | Flat extra combo points per hit are missing | minor | gap | AUD-ML-22 | 07 §6.3 (E-7.13) | g_i = floor(Dmg/100 + 0.5) + g_flat(i), with g_flat from the perk table under a target-state condition (Skana 9, Dual Ichor 5, Okina 5, Sibear 10, Praedos and Ruvox 4 per slam hit, Thalys 5 per slide hit). | high for the values; not stated: per strike or per input | SPEC-07a #16 |
| AC-149 | Combo gain of shotgun gunblades is contradicted by their own pages | minor | needs-in-game-test | AUD-ML-23 | 07 §6.3, §13 (OQ-704) | Keep 1 per pellet as the default, make the gain a per-weapon field and record the conflict in OQ-704. Test: IGT-46. | low which value is current | SPEC-07a #16 |
| AC-150 | Signature bonuses: one is wrong, four are missing | minor | flaw | AUD-ML-24 | 04 §5.12; 07 §11 (EC-07-17) | Corufell with Citrine is +20 % heavy wind-up speed, not efficiency (Dual Keres stays efficiency). Add with a frame gate: Tekko (Prime) with Atlas +6 % base status chance, Volnus with Gara +100 % radial slam damage, Venato with Caliban 50 % extra combo point. | high for Corufell and Tekko; unknown: the bucket of Volnus's bonus | SPEC-04g #11 |
| AC-151 | Orvius' quick throw is not a quick glaive throw | minor | gap | AUD-ML-25 | 07 §9.4, §9.7 | Quick-throw cycle: throw hit, 3 `Hover Attack` ticks at 1 s spacing, then the explosion; cycle time at least 3 s. | medium (the page's notes give another tick damage) | SPEC-07b #17 |
| AC-152 | Quoted melee module values are no longer true | minor | data-pipeline | AUD-ML-26 | 07 §4.3, §9.1, §9.3 | Remove the exception lists of `HeavyAttack`, `SlideAttack` and `ComboDur` from the text and compute them at data-build time (253 melee records today). | high | SPEC-07a #16 |
| AC-153 | Throw data errors in the melee module | minor | data-pipeline | AUD-ML-27 | 07 §9.4; pipeline.md §7 | Pipeline checks "bounce explosion = 0.5 × recall explosion ± 2 %" and "equal crit chance within one throw type"; override Halikar's uncharged `Throw Bounce Explosion` to 225. | high for Halikar; medium for the 0.12 crit chances | SPEC-07b #17 |
| AC-154 | Sources that answer open questions about gunblades | minor | gap | AUD-ML-28 | 07 §9.5, §13 (OQ-717, OQ-723, OQ-730, OQ-731, OQ-733) | Close OQ-731 and the gunblade part of OQ-723: heavies are 4× the shot damage, and Sarpa and Vastilok shots, heavies included, take +25 % physical (S^phys = +0.25). Charged shots take heavy and stealth bonuses. | high | SPEC-07b #17 |
| AC-155 | Azothane's second heavy strikes once, not twice | minor | gap | AUD-ML-29 | 07 §9.1 | Weapon row: heavy 2 = 1 × 300 %, marked as a bug of unknown current state. | medium (old bug note) | SPEC-07a #16 |
| AC-156 | Exalted Blade heavy: two waves or four | minor | needs-in-game-test | AUD-ML-30 | 07 §9.8, §13 (OQ-736) | Keep 2 (ability page), record 4 (weapon page) in OQ-736 and expose the number of waves that hit as a per-weapon input from 0 to 4. | low which is right | SPEC-07b #17 |
| AC-157 | Sarpa's ten-bullet stance attacks: full or half damage per bullet | minor | needs-in-game-test | AUD-ML-34 | 07 §9.5 | Keep the stance data (two shots of five bullets at full damage) and record the conflict with the page introduction. Test: IGT-46. | low which is right | SPEC-07b #17 |
| AC-158 | Child count is undefined for parents without a `ShotType` | minor | gap | AUD-RG-06 | 06 §9.2 (E-6.24) | Hand value `Projectile` for the six grenade and mortar attacks of Trumna, Trumna Prime, Cortege ×2 and Morgha ×2, and a build error for any new parent without `ShotType`. | high on the data; UNVERIFIED: whether multishot multiplies these grenades | SPEC-06b #15 |
| AC-159 | Charge and burst timings that fire rate does not change | minor | gap | AUD-RG-28 | 06 §4.3, §5.3 (E-6.4), §5.4 (E-6.5) | Fixed charge time for Aeolak "Alt-Fire"; fixed burst delay for Burst Laser and, by analogy, Prisma Burst Laser and Burst Laser Prime. | high for Aeolak; medium for Burst Laser; UNVERIFIED for its two variants | SPEC-06a #14 |
| AC-160 | Ammo costs where page and module disagree | minor | contradiction | AUD-RG-29 | 06 §4.1, §5.6, §15 (OQ-605) | Hand overrides, flagged: Kuva Nukor 0.5 per tick, Enkaus "Alt-Fire" 15; close the Bubonico part of OQ-605 (9 rounds per burst). Test: IGT-73. | medium for Kuva Nukor; high for Enkaus and Bubonico | SPEC-06a #14 |
| AC-161 | Headshot-only and 1×-headshot lists need new entries | minor | gap | AUD-RG-30 | 02 §4.5; 06 §9.2 | Detect headshot-only children by the name pattern `Headshot` (adds the Artemis Bow explosions); add Nunchasa alt-fire, both Sporelacer direct hits and Coda Bassocyst alt-fire to the 1× list. Ignis is AC-58. Test: IGT-75. | high | SPEC-02 #3 |
| AC-162 | Incarnon gauge fill can now be computed | minor | gap | AUD-RG-31 | 06 §4.1, §6.6 (E-6.29) | Map `IncarnonChargeGain`; hits to fill = ceil(IncarnonCharges / IncarnonChargeGain); offer an optional "Incarnon cycle" metric beside the form DPS. Torid, Angstrum and Stug charge on direct hits. | high for the field meaning | SPEC-06a #14 |
| AC-163 | Falloff without a `Reduction`, and zero placeholders | minor | gap | AUD-RG-32 | 06 §8.1 (E-6.20) | Absent `Reduction`, or 0 on a non-AoE attack with EndRange > StartRange: no falloff, flagged "falloff unknown" when T-27 exceeds StartRange. | high on the data | SPEC-06a #14 |
| AC-164 | Cascadia Flare gains one stack per damage instance; some buffs are shared between weapons | minor | contradiction | AUD-WB-18 | 04 §4.1, §5.4 | `hit_unit` = instance for Cascadia Flare; add a field `stack_scope` (weapon or loadout), loadout for Frostbite, Blight, Voltage and Flare. | high for Flare; UNVERIFIED: the one-stack rule for the other three | SPEC-04c #7 |
| AC-165 | Eximus Advantage triggers on weak points; Dreadful Killshot reads current health | minor | flaw | AUD-WB-19 | 04 §5.3 | Trigger `on_weak_point_hit` on an Eximus; label the health input "current health" and keep whole steps. | high for the first; medium for the second (anonymous edit) | SPEC-04d #8 |
| AC-166 | Primary Bulwark's rate per armor point depends on rank | minor | flaw | AUD-WB-20 | 04 §5.4; 09 §5.3 | Rate 0.005 + 0.001·r per armor point. | high | SPEC-04d #8 |
| AC-167 | Melee Exposure's stack count holds only at rank 5 | minor | contradiction | AUD-WB-21 | 04 §5.4 | Store the cap +2.40 instead of the count; 0.10·(r + 1) per cast; all stacks expire at once. | high | SPEC-04d #8 |
| AC-168 | UNVERIFIED weapon-bonus items the current pages settle | minor | gap | AUD-WB-22 | 02 §8.2 (OQ-220); 04 §4.2, §5.3, §5.4, §9; 07 §13 (OQ-720) | Replace the UNVERIFIED marks of the ten rows in the finding: timers of Primary Crux, Conjunction Voltage, Split Flights and Pain Points (all stacks expire together), Sentient Surge at 4 tendrils, Unseen Dread additive, the five cross-stat perks, Tek zone uptime 0.67, Exodia Force. | high | SPEC-04d #8 |
| AC-169 | Gladiator set: the wiki table was edited without a source; keep the spec | minor | contradiction | AUD-WB-23 | 04 §9 (E-4.19) | No change of value: keep 0.10·N·(M − 1), cite the page revision of 2026-01-16 and record the contradiction so that a later sync does not adopt 120 %. Test: IGT-83. | medium | SPEC-04c #7 |
| AC-170 | Perks that change reload, magazine or ammo use are only partly listed | minor | gap | AUD-WB-24 | 04 §5.12 | Add the finding's rows to the perk catalogue of AC-33, together with Ruvox Permanent Perforation (5 Puncture while impaled) and Thalys Chain Shatter (heavy attacks detonate shards for 200 % of base damage). Not exhaustive for combo and heavy-efficiency perks. | high on values | SPEC-04h #12 |

### 2.1 Reconciliation notes

Every Verification line carries the same date, so the date alone does not order them. The order used is:

0. A manager ruling (section 5) decides over everything below.
1. A verifier who explicitly changed a severity or a claim on the exact point.
2. A verifier who examined the exact point, over one who only passed it.
3. Otherwise the highest severity that a verifier left standing.

| Clusters | Disagreement | Taken | Why |
|---|---|---|---|
| AC-01 | Severity: critical (GC, DP) against major (FB, WB, ML). Date of 45.0.5.1: 17 December (update page) against 18 December (version module). | Critical; 17 December. | Rule 3; the hotfix entry of the update page is DE's text. |
| AC-02 | Whether any non-zero negative physical bonus still combines (first text of the DP finding) or only a total above −100 %; order inside one mod: wiki example Marrow, inspiration Rend. | Total bonus above −100 %; the last listed line counts first (Marrow). | The DP verifier corrected the condition after reading the Bind page, and GC has the same rule; the wiki outranks the inspiration (IGT-05, IGT-07, IGT-08). |
| AC-03 | Severity: critical (DE) against major (GC, CO). Bind lasts 7 s (GC takes its own page) or stays a conflict (DE). | Critical; 7 s, marked UNVERIFIED. | Rule 3: the DE finding covers the whole status side and AC-02 cannot be built without these enum members. A per-mechanic page beats a summary table (00 §1.4). |
| AC-04 | Severity: critical (GC) against major (DE, DP). Reactive Storm against the two factions: a proposed value (GC) against "page has no entry" (DP). | Critical; the Sentient Incision values, marked UNVERIFIED. | Rule 3: the import breaks on 40 records. Both verifiers call the Reactive Storm choice unsourced. |
| AC-112 | Severity: critical (GC) against minor (DP and WB, both lowered from major). The counts of mismatching mods differ (89 of 567, 77 of 557, 112 of 773). | Minor. | Rule 1: two verifiers examined exactly this point and found that 04 §5.1 and the pipeline document already map lines by text, so only 01's wording is wrong; the GC verifier noted the same but left the severity. The counts use different mod classes. |
| AC-05, AC-06 | Severity: critical (GC) against major (DP, WB). Arch-gun riven coefficient: ×1.5 per the patch note against ×2 in the data. | Critical for both; 0.02 on arch-guns. | Rule 3; the WB verifier read 0.02 in the exported riven data of every class. |
| AC-07 | Severity: critical (GC) against major (CO, WB). The WB finding first multiplied the bonus by "Compression Effectiveness"; the CO finding first said thrown spearguns never work; GC warns that eight of the nine new rows were entered untested. | Critical; the bonus uses the radius the arcane reads; Javlok and Scourge throws multiply; the arch-gun gains are medium confidence. | The WB and CO verifiers refuted the two claims; the GC verifier found the edit comment ("only ag i tested was morgha"). |
| AC-41 | Severity: major (GC, WB) against minor (FB). | Major. | Rule 3; the content is identical. |
| AC-20 | Cap on enemies limited to 4: 5 (GC, medium), UNVERIFIED (DP), 5 by the inspiration only (DE). Whether the mods raise Evensong: no (GC, DE) against open (DP). | 6 on normal enemies; 5 on capped ones marked UNVERIFIED; nothing on Evensong's radial, open for its direct hit. | The DE verifier checked that the Evensong sentence is about Evensong only and that no page states the general case. |
| AC-18 | Severity: major (DE) against minor (DP, GC). DE first read "source" as the same attack and all procs of one shot as one group. | Major; grouping readings marked UNVERIFIED. | Rule 3; the DE verifier found that the page never defines "source". |
| AC-19 | Severity: major (DE) against minor (DP). DE also rounds expected values per crit tier; DP and GC round only when health is depleted; DP notes that the sentence stands in the DoT section. | Major; rounding in the depleting pass only; direct hits marked UNVERIFIED. | The DP verification narrowed the scope to what the page says; nothing supports rounding an expected value. |
| AC-11 | Severity: major (scaling) against minor (level domain, added by the verifier). | One major cluster. | One change, L0_eff = 1 for Eximus, resolves both. |
| AC-122 | TV-05-07 changes "from 1,048,576 to 1,048,577" (GC) or "from 12,582,912 to 12,582,924" (DE). | Both are right. | The first is the multiplier, the second the overguard value (× 12). |
| AC-12, AC-13 | Two-piece Sentient bonus: ×1.70 for each mod (GC), ambiguous (DP), +0.4125 per mod as default (WB). | +0.4125 per mod, UNVERIFIED, user-overridable. | All three verifiers call the page ambiguous; WB is the only finding with a usable default (IGT-48). |
| AC-26 | Arcane Rapport: out of scope (FB) against in scope for companion robotic weapons (GC). | In scope for robotic weapons. | The GC verifier corrected it against 00 §1.2. |
| AC-44, AC-45, AC-54 | Blood Gambit's second melee hit: out of scope with a note (GC) or modelled (FB). Takedown: a target-side multiplier (GC) or its own echo stage (FB). | Modelled; echo stage. | The FB findings examined both in depth and were confirmed; the pulse ignores armor and status, which a multiplier cannot express. |
| AC-32 | Zid-An Asheir: relative status chance (WB) against "form not stated, trigger unclear" (FB). | UNVERIFIED. | The FB verifier read both the record and the empty page notes (IGT-28). |
| AC-94 | The ML verifier calls "the stance multiplier never touches the flat" the better default for every Genesis weapon; the WB verifier wants a second weapon tested before the Decision is changed for all. | New form for Ack & Brunt only; the others keep the spec's form as a marked guess. | Ruling R-B: the wiki is silent on light strikes of the other weapons (IGT-40). |
| AC-35 | Destreza's Evolution II flat: X = 0 (ML) against on by default (WB, changed by its verifier). | On, with a user toggle. | DE's 43.0.7 note calls the missing number a UI-only issue; patch notes outrank page notes. |
| AC-66, AC-67, AC-93 | Four findings in three audits cover one group of attacks, and their verifiers suggest one ticket; the CO findings also change the CO term. | Three clusters: damage bucket, CO behaviour, Agendus' combo term. | Fixing the bucket does not fix the CO behaviour. The ticket stage may still bundle them. For Agendus `co_omit` is {combo}, not {combo, stance} (CO verifier). |
| AC-69, AC-110 | Zenistar's disc and CO: row 169 with ratio 10.4 (CO page) against "does not affect" (weapon page). | Row kept, marked disputed; combo multiplier and Killing Blow off. | No verifier could decide it; R-B keeps today's behaviour (IGT-43). |
| AC-08, AC-50 | Dual Coda Torxica's spores: a vulnerability of +0.50 (ranged Table 3.A) against a weapon-side factor (FB). | Weapon-side factor in G, twice on DoT. | The page says it acts like a faction mod and applies twice to status effects; V does not double-dip. |
| AC-23 | Cluster parent links: "the parents do not change, overrides can become assertions" (GC) against "cluster contacts now point to the explosion, keep the overrides" (RG). | Keep the cluster overrides; only Battacor, Onos and Stug "Blob Explosion" are redundant. | The RG verifier re-parsed both revisions; the GC verifier did not recheck the parent links. |
| AC-22 (out of scope, see 4.3) | Freeze the compat profile to the November bundle or drop it (GC), or re-derive on v5.07 (DP, DE). D-044 "no difference in form" (GC) against remaining differences on Techrot and Orokin shields (DE); D-056 "live count" (GC) against live only in the per-hit simulation (CO). | Re-derive on v5.07; the narrower statements of DE and CO. | The November bundle can no longer be fetched; DE and CO read the exact functions. |
| AC-78 | The finding proposes the page values for all 21 weapons; its verifier asks for an explicit decision. | Page values for eight weapons, patch-note value for 13. | Ruling R-C. |
| AC-51 | The finding would switch Beguiling Lantern off on overguard; a patch line says it applies, a bug line says it does not. | Keeps applying, marked as a conflict with an override. | Ruling R-B, and patch notes outrank page notes. |
| AC-52 | The finding evaluates unlisted buffs as cast-time snapshots and asks for a decision. | Unlisted buffs keep the build's single Strength, marked as a guess. | Ruling R-B. |
| AC-47, AC-89 | Both findings propose a new general rule on one page statement (every extra hit sees its parent's procs; Phage scales from 6 beams). | New rule only for Sangodae; Phage and Phantasma keep the spec until tested. | Ruling R-B; the Phage verifier says to test before changing E-2.1. |
| AC-58, AC-161 | Confidence that Ignis Wraith left the 1× list: medium (DP) against low (RG). | Medium: Ignis Wraith off the list, Ignis on it and disputed. | The DP verifier checked the page revisions and applied 00 §1.4 rule 3. |
| AC-55, AC-68, AC-90 | Corecracker is in five audits. Its primary fire is hitscan on the ability page and a projectile in the module and on the CO page; the number of exalted entries is 34, 35 or 36. | Projectile; 36 entries in the module, 35 named in the table. | Data and CO page agree; the DP verifier counted the entries. |
| AC-28, AC-29 | Head weight of the new weak-point mods: the DP examples use 1.5 (5.7 and 7.5 on a 3× head); GC marks the weight UNVERIFIED. | Bucket ΣWP; the weight stays UNVERIFIED. | The pages give only the wording "weak point damage". |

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

### 2.3 Behaviour recorded without a finding

Section 3 of the audits also holds verified exceptions that no finding covers, so they have no cluster and no severity. They are
listed here, and in the index as `NF-n`, so that they are not lost; the ticket stage decides what to do with them.

| Id | Behaviour | Source | Affects |
|---|---|---|---|
| NF-1 | Extra damage events without a data attack: the emptied batteries of Basmu and Shedu, Quatz and Aksondol on reload, the Cortege flame puddle, Mausolon against Lifted enemies, Grimoire orb bolts, the full-magazine charge of Angstrum | ranged Table 3.C | 04 §5.12; 06 §9.2, §13 (EC-06-44) |
| NF-2 | Children whose number of hits depends on geometry: bouncing or re-hitting shots (Trumna, Latron and Miter forms, Sporelacer, Tenet Arca Plasmor, Cedo, Vondar) and explosions that need travel or a surface (Corinth, Morgha, Mutalist Cernos, Kuva Grattler in space); on Corinth the direct hit and the explosion exclude each other, the spec adds them | ranged Table 3.D; toggles TG-RG-03 and TG-RG-05; test IGT-66 | 06 §9.2 |
| NF-3 | Bonuses of signature weapons that depend on the equipped warframe: Alternox, Knell, Phantasma, Velox, Acceltra, Akarius, Hystrix, Tenora, Pandero | ranged, paragraph after Table 3.A | 04 §5.12 |
| NF-4 | Arcane exceptions: weapons that cannot equip or trigger Shotgun Chipflip and how their hits count, Shotgun Vendetta on arch-guns, Primary Overcharge on Hildryn and Lavos, Melee Careen on Shadow Clones, no Synth Charge on the Riot-848 recall | weapon-bonuses §3.1 | 04 §5.3, §5.4; 09 §8 |
| NF-5 | Base status bonuses divided by the innate multishot on the Kunai and Vasto forms and Felarx, a separate one on the Ballistica Prime form; absolute critical bonuses applied twice on Zymos spores | weapon-bonuses §3.1 | 02 §4.2, §4.6 |
| NF-6 | Trumna's radius can now be raised by Firestorm according to its page, while the Trumna Prime page still says it cannot; no effect at distance 0, but Primary Compression reads the radius | game-changes §3 | 06 §13 (EC-06-38) |
| NF-7 | Vitrica Prime has the 10 s combo duration of Vitrica; the "Glass Explosion" excludes physical and elemental mods on the Prime page, while the Vitrica page partly disagrees | game-changes §3; melee Table B | 07 §9.7, §11 (EC-07-13) |
| NF-8 | Heavy slides: Tenet Grigori also releases its disk, Edun and Corufell perform the normal class heavy; Caustacyst's "Corrosive Pool" has no tick rule (page 8 s, module 4 s) | melee Table B | 07 §9.3, §9.7 |
| NF-9 | Rain & Shine adds +150 % finisher damage with 3 or more enemies within 5 m; Dabormu's slide orbs apply Knockdown and Tau and are not in the data | game-changes §3; melee Tables A and B | 04 §7.2; 07 §9.3 |
| NF-10 | Styanax's speargun bonus applies to the class `Speargun`, so also to Scourge and Scourge Prime, which the spec's list omits | frame-buffs §3 | 04 §5.6 |

## 3. Index by spec document

Sections in document order; critical clusters are in bold. A row covers its subsections. The words in brackets are the
equations, tables, rows or ids that the cluster touches there. `NF-n` is an entry of section 2.3.

### 00-overview.md

| Section | Clusters |
|---|---|
| §1.1 Target game version | **AC-01** |
| §1.2 In scope | AC-54 |
| §1.3 Out of scope | AC-25 |
| §1.5 Data limits that bound the model | AC-33; AC-78 |
| §2.1 Units and numeric conventions | AC-19 (U-5) |
| §2.2 Index sets and enumerations | **AC-02** (DamageType); **AC-03** (StatusType); **AC-04** (Enemy faction) |
| §2.4 Symbol table | AC-11; AC-20 (punc_cc); AC-30 (incarnon_flat); AC-64 (co_ms_factor); AC-130 |
| §3.1a Buckets | AC-130 |
| §3.2 Weapon-side stats (E-1 to E-10) | **AC-02** (E-2); AC-56 (E-9); AC-118 (E-2) |
| §3.3 The base scalar Y and the Condition-Overload family (ST-4) | AC-64 (E-11); AC-94 |
| §3.5 Status DoT tick (E-13) | AC-18 (E-13) |
| §3.7 Cross-cutting decisions | AC-17 (CD-08); AC-20 (CD-07) |
| §4.6 The inspiration as test oracle | AC-22 |
| §5.1 Policy | AC-22 |
| §5.2 Register | AC-11 (D-043); AC-17 (D-049); AC-18 (D-025); AC-22 (D-001, D-026, D-054, D-056); AC-34 (D-009); AC-119 (D-033); AC-122 (D-044, D-045) |
| §6.1 Toggle definitions | **AC-10** (T-11); AC-42 (T-33); AC-53 (T-16); AC-59 (T-04); AC-73 (T-42); AC-91 (T-38); AC-131 (T-13, T-14, T-15, T-16, T-17); AC-132 (T-18); AC-133; AC-139 (T-06, T-43) |
| §8. Open questions that block exact accuracy | AC-11 (OQ-009, OQ-010); AC-17 (OQ-011); AC-69 (OQ-001); AC-78 (OQ-013); AC-119 (OQ-007, OQ-025); AC-124 (OQ-022) |

### 01-damage-composition.md

| Section | Clusters |
|---|---|
| §4.1 Order of operations | **AC-02** |
| §4.2 Per-attack base damage per pellet | **AC-09** |
| §4.3 Exalted base scaling by Strength | AC-55 (Table 4.3-A); AC-92 |
| §4.4 Base conversions | AC-34 |
| §4.6 Incarnon flat damage | AC-30 (E-1.3); AC-33; AC-35; AC-94 |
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
| §4.1 Multishot (E-10) | AC-64; AC-89 (E-2.1); AC-117 |
| §4.2 Crit chance (E-5) | AC-20 (E-2.4); AC-29; AC-40; AC-132; NF-5 |
| §4.3 Crit multiplier (E-4) | **AC-05**; AC-29; AC-57 (E-2.5a); AC-87; AC-146 (E-2.5a) |
| §4.5 Body part (E-7) | AC-29; AC-58 (E-2.10); AC-120; AC-140; AC-161 |
| §4.6 Status chance (E-8) | AC-29; AC-87; NF-5 |
| §4.7.1 Rolled procs | **AC-02** (E-2.13); AC-56 (E-2.13) |
| §4.7.2 Forced procs | **AC-02**; **AC-03** |
| §4.7.3 Impact-triggered procs: Internal Bleeding, Hemorrhage, Magnetic Welt | **AC-03** |
| §4.9 Summary of what the EV evaluator uses | AC-36 |
| §6. Edge cases | AC-37; AC-58 (EC-02-40, EC-02-41); AC-64; AC-117 (EC-02-05) |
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
| §2.4 The three behaviours (refines overview E-11) | AC-64 (E-4.3); AC-67 (E-4.3); AC-69 |
| §2.5 Per-attack data and the default rule | AC-23 (D5a); AC-59 (co_tested); AC-60; AC-61 (D6); AC-113; AC-114 |
| §2.6 CO base reference | AC-23; AC-65 |
| §2.9 Hitscan AoE (hitscan explosions) | AC-65 |
| §2.10 Attacks where CO does nothing | AC-59; AC-68 |
| §2.11 Archguns | AC-63 |
| §2.14 Per-attack catalogue (ingestable) | **AC-09**; AC-23 (row 202); AC-61; AC-62 (row 82); AC-63 (rows 170 to 183); AC-64 (row 114); AC-65 (rows 11, 14, 148); AC-66; AC-67 (rows 165, 166); AC-68; AC-69 (rows 1, 68, 69, 99, 102 to 104, 156, 169, 180, 181); AC-75 (row 129); AC-84 (row 82); AC-97; AC-110 (row 169); AC-115 |
| §3.1 G_F: final multipliers omitted by the adding CO term | **AC-07**; AC-130 |
| §3.2 G: every other weapon-side multiplier | AC-36; AC-50; AC-75; AC-83 |
| §3.4 Melee projectiles: two weapon-damage buckets | AC-66 (M3, M4); AC-93 (M3, M4) |
| §4.1 Classes and triggers | AC-164 |
| §4.2 Effect state machine | AC-168 |
| §4.3 Evaluation per T-02 mode | AC-40 |
| §4.4 Strength at the caster | AC-42 (E-4.10); AC-52 (E-4.10); AC-131 |
| §5.1 Unconditional weapon-mod stat lines | **AC-02**; AC-28; AC-31; AC-112 |
| §5.3 Other conditional and special weapon mods | AC-25; AC-28; AC-32; AC-33; AC-38; AC-39; AC-40; AC-165; AC-168; NF-4 |
| §5.4 Weapon arcanes | **AC-07**; AC-21 (Melee Influence); AC-26; AC-37; AC-57; AC-146; AC-164; AC-166; AC-167; AC-168; NF-4 |
| §5.5 Warframe arcanes | AC-26; AC-27 |
| §5.6 Warframe ability buffs and Helminth values | AC-43; AC-44; AC-52; AC-53; AC-132; AC-136; AC-140; NF-10 |
| §5.7 Target vulnerabilities, debuff abilities and armor strips | **AC-08**; AC-48; AC-49; AC-50; AC-51; AC-129; AC-135; AC-140; AC-141 |
| §5.8 Auras and Coaction Drift | AC-27; AC-32; AC-92 |
| §5.10 Focus | AC-44; AC-48; AC-140 |
| §5.11 Companion, squad and environment buffs | AC-26; AC-32; AC-44; AC-140 |
| §5.12 Weapon passives and Incarnon perks owned here | **AC-08**; AC-33; AC-36; AC-84; AC-102; AC-103; AC-146; AC-150; AC-170; NF-1; NF-3 |
| §5.13 Values other documents delegate to this catalogue | AC-13; AC-33; AC-35 |
| §6. Extra hits (E-14) and Melee Duplicate | AC-54; AC-143 |
| §6.1 Sources | AC-46; AC-53; AC-133; AC-138 |
| §6.2 Damage | AC-47 |
| §6.4 Melee Duplicate | AC-143 |
| §7.1 Stealth damage bonus on melee hits (T-08) | AC-134 (E-4.16) |
| §7.2 Finishers (optional mode) | NF-9 |
| §8.3 Coefficients b | **AC-06** |
| §9. Set bonus effects | AC-12; AC-13; AC-41; AC-42; AC-144; AC-168; AC-169 (E-4.19) |
| §12. Edge cases | **AC-03** (EC-04-28); **AC-07** (EC-04-32); AC-21 (EC-04-89); AC-48; AC-114 (EC-04-29) |
| §13. Inspiration differences | AC-22; AC-40 (D-423); AC-68 |
| §14. Open questions | **AC-03** (OQ-408); AC-13 (OQ-415); AC-25 (OQ-443); AC-38 (OQ-443); AC-40 (OQ-443); AC-41 (OQ-439); AC-48 (OQ-415); AC-49 (OQ-417); AC-50 (OQ-417); AC-114 (OQ-409); AC-134 (OQ-407); AC-140 (OQ-415, OQ-417); AC-141 (OQ-417) |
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
| §4.1 Field map | **AC-09**; AC-23; AC-24; AC-160; AC-162 |
| §4.2 Trigger normalisation | AC-23; AC-71; AC-80 |
| §4.3 Hand-authored tables the data pipeline must supply | AC-23; AC-24; AC-73; AC-78; AC-159 |
| §5.1 Fire rate | AC-77 |
| §5.3 Charge time | AC-159 (E-6.4) |
| §5.4 Burst delay | AC-159 (E-6.5) |
| §5.6 Ammo cost, ammo efficiency, infinite ammo | **AC-07** (E-6.7); AC-160 |
| §5.7 Reload time | AC-81 (E-6.9) |
| §5.8 Reload lead (delay between the last shot and the reload) | AC-24 |
| §5.9 Timing stats under conditional buffs | AC-91 |
| §6.4 Rules per trigger class | AC-24 (E-6.12); AC-75; AC-82; AC-83 |
| §6.6 Incarnon form | AC-76; AC-79; AC-88; AC-162 (E-6.29) |
| §6.7 Gauge-gated attacks | **AC-08**; AC-73 (E-6.14a) |
| §6.8 Volley groups | AC-90; AC-145 (E-6.14b) |
| §7.1 Beam damage ramp (HELD attacks) | AC-71; AC-78 (E-6.15); AC-79 |
| §7.2 Sniper combo | **AC-08** |
| §7.3 Auto-spool fire rate | AC-76; AC-80 |
| §8.1 Falloff curve | AC-163 (E-6.20) |
| §9.1 Resolving links | AC-23; AC-72 (E-6.23); AC-88 |
| §9.2 Children per parent shot | AC-23; AC-70 (E-6.24); AC-74; AC-84; AC-85; AC-86; AC-158 (E-6.24); AC-161; NF-1; NF-2 |
| §9.3 Child timing | AC-85; AC-86 |
| §9.4 Lingering effects | AC-82 (E-6.25) |
| §9.5 Reload-triggered attacks | AC-86 |
| §10.1 Effective fire rate (burst rate) | AC-24 |
| §11.1 Kitguns | **AC-09** (E-6.30) |
| §11.3 Exalted ranged weapons | AC-73; AC-74; AC-90; AC-92 |
| §13. Edge cases | **AC-07** (EC-06-39); AC-24 (EC-06-06); AC-77 (EC-06-02); AC-78 (EC-06-16); AC-81 (EC-06-32); AC-83 (EC-06-65); AC-84 (EC-06-79); AC-86 (EC-06-77); AC-88 (EC-06-73); NF-1 (EC-06-44); NF-6 (EC-06-38) |
| §14. Inspiration differences | **AC-09** (D-604); AC-22 |
| §15. Open questions | **AC-09** (OQ-617); AC-24 (OQ-614); AC-77 (OQ-613); AC-78; AC-79 (OQ-616); AC-80 (OQ-603); AC-160 (OQ-605) |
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
| §8.1 Plans | **AC-10** (cycle_loop); AC-100; AC-105 (cycle_loop) |
| §9.1 Heavy attacks: the synthesized attack and its hit table | AC-98 (table 9-A); AC-152; AC-155 |
| §9.2 Slams and heavy slams | AC-106 |
| §9.3 Slide, aerial and wall attacks | AC-152; NF-8; NF-9 |
| §9.4 Glaives and thrown weapons | AC-107; AC-151; AC-153 |
| §9.5 Gunblades | AC-95 (E-7.45); AC-154; AC-157 |
| §9.7 Weapon-unique melee attacks (table 9-C) | AC-35; AC-66 (Tatsu, Caustacyst); AC-67; AC-93; AC-96 (table 9-C); AC-97 (table 9-C); AC-100 (table 9-C); AC-101; AC-109; AC-110; AC-111; AC-147; AC-151; NF-7; NF-8 |
| §9.8 Exalted melee weapons | **AC-10**; AC-156 |
| §9.10 Incarnon melee form | AC-35; AC-103 |
| §9.11 Finishers (optional mode) | AC-142 (table 9-E) |
| §11. Edge cases | **AC-10**; AC-45 (EC-07-76); AC-90 (EC-07-08); AC-98 (EC-07-32); AC-99 (EC-07-36); AC-100 (EC-07-69); AC-101 (EC-07-33); AC-107 (EC-07-22); AC-150 (EC-07-17); NF-7 (EC-07-13) |
| §12. Inspiration differences | AC-22; AC-45 (D-707) |
| §13. Open questions | AC-94 (OQ-725); AC-99 (OQ-710); AC-101 (OQ-717); AC-103 (OQ-720); AC-149 (OQ-704); AC-154 (OQ-717, OQ-723, OQ-730, OQ-731, OQ-733); AC-156 (OQ-736); AC-168 (OQ-720) |
| §14. Test vectors | AC-94 (TV-07-04); AC-98 (TV-07-10) |

### 08-evaluation-and-outputs.md

| Section | Clusters |
|---|---|
| §5.7 DoT: per-proc expected landed damage | AC-18 |
| §6.4 Passes | AC-19 |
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
| §13. Incarnon evolutions | AC-33; AC-103 |
| §16. Edge cases | **AC-05** (EC-09-24); AC-31 (EC-09-04); AC-41 (EC-09-70); AC-137 (EC-09-37) |
| §17. Inspiration differences | AC-22 |
| §18. Open questions | AC-32 (OQ-925) |
| §19. Test vectors | AC-41 |

### docs/data/pipeline.md

| Section | Clusters |
|---|---|
| §3.3 Cache layout and lock file | **AC-01** (v1.1276.51); AC-23; AC-128 |
| §5.2 Spec-table ingestion | **AC-04** (faction_modifiers); AC-60; AC-63; AC-115 |
| §5.3 Derive | **AC-09**; AC-23 |
| §6.2 The three tiers | AC-112 |
| §7. Validation and auto-patching | **AC-03** (18 modifiers); **AC-04**; **AC-08**; AC-16; AC-23; AC-112; AC-120; AC-126; AC-144; AC-153 |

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

Under ruling R-D these are not spec fixes; they are on the in-game test list.

| Finding or claim | Why it cannot be acted on | Test |
|---|---|---|
| AUD-DE-04 Electricity and Gas may gain a tick at fractional status duration (03 §5, §7.3; OQ-307; CD-06) | The same wiki page supports 8 and 9 ticks at 8.7 s, `Lasting_Sting` supports floor, only the inspiration's code clearly supports ceil. Keep `floor` for all four statuses. | IGT-34 |
| Vinquibus "Gunshot" in the Harrowing Spire Block combo is scaled by the stance to 780 (melee audit, Table B) | Inferred only from the data match 260 = 260; no page says it. It stays unmapped (OQ-727). | none proposed |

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
| weapon-bonuses | Destreza's Evolution II flat damage should default to off. | DE's 43.0.7 note calls the missing number a UI-only issue. | AC-35 |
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

### 4.3 Out of scope by owner decision

The owner decided on 2026-12-28 that the inspiration site is no longer a reference (ruling R-E). These clusters have no ticket.

| Cluster | Reason |
|---|---|
| AC-22 The inspiration was rewritten; many register rows and the compat profile describe code that no longer exists | It concerns only how well we describe and reproduce the site. No part of it corrects a rule of the game: the game rule for Magnetic breaks (`03` E-3.10) stands and IGT-39 tests it. The spec tickets delete the `Compat` switches instead of re-checking them. |

Clusters whose correction names the inspiration beside a game source (AC-02, AC-11) stay as they are: the game source carries
them. Where the inspiration is the only source (the cap of 5 in AC-20 on capped enemies) the value stays UNVERIFIED and is tested
in the game (IGT-31, IGT-32). In AC-131 the value mode `manual` stays as the user's own input, not for link import.

## 5. Manager rulings

- R-A. The spec baseline moves to Hotfix 45.0.5.1 (WFCD warframe-items v1.1276.74). Applying that to the spec is ticketed work, not yours.
- R-B. Where sources are evenly split or silent on a behaviour (examples: Scourge primary fire adding or multiplying CO; whether a buff the Snapshotting page does not list reads Ability Strength at cast or live), the automatic default keeps what the spec does today, is marked as a conflict or guess, and the user can override it.
- R-C. Beam ramp start values (AUD-RG-14): the source ranking of 00 section 1.4 stands. The weapons released after the patch note take their page values; the others keep the patch-note value, marked UNVERIFIED, until tested in game.
- R-D. A finding whose verdict is "unverifiable" (for example AUD-DE-04) is not a spec fix; it goes to the in-game test list.
- R-E. (Owner's decision of 2026-12-28.) The game is the only standard: the wiki, patch notes, the data modules and in-game tests. The inspiration is background reading. Agreeing with it proves nothing and disagreeing with it is no defect. `Compat` switches, the compatibility profile, the comparison with recorded results and the import of its links go. A rule whose only source is the inspiration is kept, marked UNVERIFIED and put on the in-game test list.

## 6. Per-weapon exception index

Where the exceptional behaviour of each weapon is recorded, in section 3 of the audit files. A quoted text is the first cell of
the row; for the Incarnon perk table (weapon-bonuses §3.2) it is the perk name with its evolution. "(named in)" marks a weapon
that the row mentions without being about it. Enemy exceptions are in the second table of dot-enemy §3.

- **Acceltra**: co-family §3.2 ratio table, row 1 / ranged Table 3.A "Acceltra, Prime / Akarius, Prime"; signature-bonus paragraph after Table 3.A
- **Acceltra Prime**: ranged Table 3.A "Acceltra, Prime / Akarius, Prime"
- **Ack & Brunt**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / melee Table A "Ack & Brunt" / weapon-bonuses §3.1 "Ack & Brunt "Spectral Axe", Ceramic Dagger and Okina "Spectral Dagger", Hate "Spectral Blade", and their "... Explosion" children"
- **Aegrit**: co-family §3.2 mismatch list, row 92
- **Aeolak**: co-family §3.2 mismatch list, rows 2, 3
- **Afentis**: frame-buffs (named in) §3 "Spearguns with Styanax's passive" / ranged Table 3.A "Afentis, Prime" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Afentis Prime**: ranged Table 3.A "Afentis, Prime"
- **Akarius**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon" / ranged Table 3.A "Acceltra, Prime / Akarius, Prime"; signature-bonus paragraph after Table 3.A
- **Akarius Prime**: co-family §3.2 mismatch list, row 89 / ranged Table 3.A "Acceltra, Prime / Akarius, Prime"
- **Akmagnus Prime**: ranged Table 3.A "Akmagnus Prime, Magnus Prime"
- **Aksondol**: ranged Table 3.C "Aksondol"
- **Alternox**: co-family §3.2 mismatch list, row 4 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon" / ranged signature-bonus paragraph after Table 3.A
- **Alternox Prime**: co-family §3.2 mismatch list, row 5 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon"
- **Amanata**: melee Table A "Amanata"
- **Amprex**: ranged Table 3.B, start "0.30"
- **Angstrum**: co-family §3.2 mismatch list, row 93 / ranged Table 3.C "Angstrum, Prisma" / weapon-bonuses §3.2 Haven Foray (2); §3.2 Paladin Virtue (2)
- **Anku**: weapon-bonuses §3.2 Edge of Justice (2)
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
- **Atomos**: ranged Table 3.B, start "0.35" / weapon-bonuses §3.2 Paladin Virtue (2); §3.2 Hoplite Virtue (2)
- **AX-52**: ranged Table 3.A "AX-52"
- **Azothane**: melee Table B "Korumm Block, Azothane Block, Jat Kusar heavy"
- **Balefire Charger**: frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries"
- **Ballistica**: co-family §3.2 ratio table, row 97 / weapon-bonuses §3.2 Headcracker (2); §3.2 Prolific Perforation (2)
- **Ballistica Prime**: co-family §3.1 "Ballistica Prime "Charged Shot""; §3.2 mismatch list, row 99; §3.2 ratio table, row 98 / weapon-bonuses §3.1 "Strun, Boar, Ballistica Prime"
- **Basmu**: co-family §3.2 mismatch list, row 9 / ranged Table 3.B, start "0.20, as in the spec"; Table 3.C "Basmu"
- **Battacor**: co-family §3.2 mismatch list, row 10 / ranged Table 3.A "Battacor alt"
- **Bo**: weapon-bonuses §3.2 Flashing Bleed (4)
- **Boar**: ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Strun, Boar, Ballistica Prime"; §3.2 Reified Bane (2); §3.2 Ready Retaliation (3); note after the §3.1 table
- **Boltor**: weapon-bonuses §3.2 Crimson Overture (2)
- **Braton**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 11 / weapon-bonuses §3.2 Daring Reverie (2); §3.2 Munitions Grit (2); paragraph after the §3.2 table
- **Braton Prime**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 11
- **Braton Vandal**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 11
- **Bronco**: weapon-bonuses §3.2 Infused Shots (2); §3.2 Rain of Lead (4)
- **Bubonico**: co-family §3.2 mismatch list, rows 12, 13 / game-changes §3 "Trumna, Shedu, Bubonico" / ranged Table 3.A "Bubonico, Coda alt explosion" / weapon-bonuses §3.1 "Trumna, Shedu, Bubonico alt-fire"
- **Burst Laser**: co-family §3.2 mismatch list, row 190
- **Burst Laser Prime**: co-family §3.2 mismatch list, row 190
- **Burston**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.1 "Burston, Burston Prime "Fatal Affliction" (Evo 4)"; §3.2 ratio table, row 14 / weapon-bonuses §3.2 Ready Retaliation (3); §3.2 Forceful Finality (2); §3.2 Reaver's Rapture (4); §3.2 Fatal Affliction (4)
- **Burston Prime**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.1 "Burston, Burston Prime "Fatal Affliction" (Evo 4)"; §3.2 ratio table, row 14
- **Buzlok**: co-family §3.2 mismatch list, rows 15, 16 / ranged Table 3.A "Buzlok"
- **Cantare**: ranged (named in) Table 3.A "Evensong"; Table 3.A "Cantare"; Table 3.C "Cantare" / weapon-bonuses (named in) §3.1 "Riot-848 reload recall"
- **Castanas**: co-family §3.2 mismatch list, row 102
- **Catabolyst**: co-family §3.2 mismatch list, rows 105, 106 / ranged Table 3.B, start "0.20, as in the spec"
- **Catchmoon**: direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon"
- **Catchmoon (Primary)**: co-family §3.2 mismatch list, row 17
- **Catchmoon (Secondary)**: co-family §3.2 mismatch list, row 107
- **Caustacyst**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / melee Table B "Caustacyst Corrosive Wave"; Table B "Caustacyst Corrosive Pool"
- **Cedo**: co-family §3.2 mismatch list, row 18 / ranged Table 3.A "Cedo, Gotva Prime, Sagek Prime"; Table 3.D "Cedo glaive"
- **Cedo Prime**: co-family §3.2 mismatch list, row 18
- **Ceramic Dagger**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / weapon-bonuses §3.1 "Ack & Brunt "Spectral Axe", Ceramic Dagger and Okina "Spectral Dagger", Hate "Spectral Blade", and their "... Explosion" children"; §3.2 Breacher's Opportunity (2); §3.2 Red Right Hand (4)
- **Cernos**: co-family §3.2 ratio table, row 19
- **Cernos Prime**: co-family §3.2 ratio table, row 20 / direct-pipeline §3 "Cernos Prime, both shots"
- **Cestra**: ranged Table 3.A "Cestra Incarnon form" / weapon-bonuses §3.2 Incarnon Form (1); §3.2 Steadfast Grit (2); §3.2 Fortress Salvo (2); §3.2 Wiseman's Regard (4)
- **Cinta**: co-family §3.2 mismatch list, rows 29, 30, 31
- **Cobra & Crane**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)"
- **Cobra & Crane Prime**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)"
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
- **Cortege**: ranged Table 3.B, start "0.33"; Table 3.C "Cortege"
- **Corufell**: co-family §3.2 mismatch list, row 152 / melee (named in) Table A "Corufell Prime"; Table B "Edun, Corufell"
- **Corufell Prime**: melee Table A "Corufell Prime"
- **Corvas**: weapon-bonuses (named in) §3.1 "Archguns"
- **Corvas Prime**: co-family §3.2 mismatch list, rows 173, 174
- **Cryotra**: co-family §3.2 mismatch list, row 191
- **Cyanex**: co-family §3.2 mismatch list, rows 110, 111
- **Cycron**: ranged Table 3.B, start "0.30"
- **Dabormu**: dot-enemy §3 "Venato Prime; Dabormu slide" / game-changes §3 "Dabormu, slide" / melee Table B "Dabormu slide"
- **Daikyu**: co-family §3.1 "Daikyu "Charged Shot""
- **Daikyu Prime**: co-family (named in) §3.1 "Daikyu "Charged Shot""; §3.2 ratio table, row 32 / ranged Table 3.A "Daikyu Prime"
- **Deconstructor**: game-changes §3 "Deconstructor (added by verifier)"
- **Dera**: weapon-bonuses §3.2 Crimson Overture (2); §3.2 High Ground (4); §3.2 Paragon Essence (2)
- **Desert Wind**: direct-pipeline §3 "Desert Wind with Reactive Storm"
- **Despair**: weapon-bonuses §3.2 Stalker's Vendetta (2)
- **Destreza**: weapon-bonuses §3.1 "Obex, Okina (melee hits); Destreza disputed"; §3.2 Decisive Stature (4); §3.2 Incarnon Form (1); §3.2 Piercing Stature (2)
- **Detron**: co-family (named in) §3.1 "Tenet Detron pellets j ≥ 10"
- **Dex Pixia**: frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries"
- **Dorrclave**: melee Table A "Dorrclave"
- **Drakgoon**: co-family §3.2 ratio table, row 33
- **Dread**: co-family §3.2 mismatch list, row 36; §3.2 ratio table, row 35 / ranged Table 3.A "Dread, normal form" / weapon-bonuses §3.2 Stalker's Resentment (2); paragraph after the §3.2 table
- **Dual Coda Torxica**: frame-buffs §3 "Dual Coda Torxica" / ranged Table 3.A "Dual Coda Torxica"
- **Dual Ichor**: weapon-bonuses §3.2 Ronin's Rush (2)
- **Dual Toxocyst**: ranged Table 3.A "Dual Toxocyst" / weapon-bonuses §3.2 Carnage Reign (2); §3.2 Fevered Frenzy (2); §3.2 Neurotoxin (4)
- **Dual Viciss**: melee Table A "Dual Viciss"
- **Edun**: co-family §3.2 ratio table, row 154 / melee Table B "Syam, Nepheri, Edun projectiles"; Table B "Edun, Corufell"
- **EFV-5 Jupiter**: weapon-bonuses §3.1 "Fulmin, EFV-5 Jupiter"
- **Ekhein**: melee Table A "Ekhein"
- **Embolist**: ranged Table 3.B, start "0.45"
- **Enkaus**: ranged Table 3.A "Enkaus"; Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Epitaph**: co-family §3.2 mismatch list, rows 117, 118 / ranged signature-bonus paragraph after Table 3.A
- **Epitaph Prime**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon"
- **Evensong**: co-family §3.2 ratio table, row 37 / dot-enemy §3 "Evensong, direct hit and radial" / game-changes §3 "Evensong" / ranged Table 3.A "Evensong"; (named in) Table 3.A "Cantare"
- **Exergis**: co-family §3.2 mismatch list, row 39
- **Exodia Contagion**: direct-pipeline §3 "Glaive thrown explosion, Exodia Contagion direct hit" / frame-buffs §3 "Glaive throws, Exodia Contagion with Blood Gambit"
- **Felarx**: co-family §3.2 mismatch list, rows 40, 41 / weapon-bonuses §3.1 "Kunai form, Vasto form, Felarx"; §3.2 Devastating Attrition (5); §3.2 Mounting Momentum (3); §3.2 Brutal Edge, Racking Wrath (4)
- **Ferrox**: frame-buffs (named in) §3 "Spearguns with Styanax's passive" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Flux Rifle**: ranged Table 3.B, start "0.25"
- **Fragor**: melee Table A "Brokk skin (Fragor), Manticore skin (Scindo)"
- **Fulmin**: co-family §3.2 mismatch list, row 44 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon" / weapon-bonuses §3.1 "Fulmin, EFV-5 Jupiter"
- **Fulmin Prime**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon" / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon"
- **Furax**: weapon-bonuses §3.2 Flashing Bleed (4); §3.2 Kill Joy (2); §3.2 Kinetic Killer (4)
- **Furis**: ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.2 Stormburst (2); §3.2 Headcracker (4); paragraph after the §3.2 table
- **Galariak Prime**: melee Table A "Galariak Prime"
- **Gammacor**: ranged Table 3.B, start "0.25" / weapon-bonuses §3.2 Infused Shots (2); §3.2 Sage's Resolve (2)
- **Garuda Talons**: frame-buffs §3 "Garuda Talons" / game-changes §3 "Garuda Talons" / melee Table A "Garuda Talons + Blending Talons"
- **Gaze**: ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Ghoulsaw**: frame-buffs (named in) §3 "Heavy blades and hammers"
- **Glaxion**: ranged Table 3.B, start "0.20, as in the spec"
- **Glaxion Vandal**: ranged Table 3.B, start "0.30" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Glory**: frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries" / ranged Table 3.A "Glory"
- **Gorgon**: weapon-bonuses §3.2 Hoplite Virtue (2)
- **Gotva Prime**: ranged Table 3.A "Cedo, Gotva Prime, Sagek Prime"
- **Grattler**: co-family §3.2 mismatch list, row 176
- **Grimoire**: co-family §3.1 "Vondar "Alternate Fire", Grimoire "Active Attack", Artemis Bow "Concentrated Arrow ..."" / direct-pipeline (named in) §3 "Haalvu" / dot-enemy §3 "Haalvu, Grimoire" / ranged Table 3.C "Grimoire"
- **Haalvu**: direct-pipeline §3 "Haalvu" / dot-enemy §3 "Haalvu, Grimoire"
- **Harmony**: dot-enemy §3 "Harmony heavy attack" / melee Table B "Harmony heavy" / ranged (named in) Table 3.A "Evensong"; (named in) Table 3.A "Cantare"
- **Harpak**: co-family §3.2 mismatch list, row 46
- **Hate**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / weapon-bonuses §3.1 "Ack & Brunt "Spectral Axe", Ceramic Dagger and Okina "Spectral Dagger", Hate "Spectral Blade", and their "... Explosion" children"
- **Helstrum**: co-family §3.2 mismatch list, row 192
- **Hema**: co-family §3.2 mismatch list, row 47
- **Hystrix**: ranged signature-bonus paragraph after Table 3.A
- **Ignis**: direct-pipeline §3 "Ignis" / game-changes §3 "Ignis (not Ignis Wraith)" / ranged Table 3.B, start "0.35" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Ignis Wraith**: direct-pipeline §3 "Ignis Wraith" / game-changes §3 "Ignis (not Ignis Wraith)" / ranged Table 3.B, start "0.35"
- **Innodem**: co-family §3.2 ratio table, row 156 / weapon-bonuses §3.2 Swooping Lunge (4)
- **Jat Kusar**: melee Table B "Korumm Block, Azothane Block, Jat Kusar heavy"
- **Javlok**: co-family §3.2 mismatch list, row 48 / frame-buffs (named in) §3 "Spearguns with Styanax's passive" / ranged Table 3.A "Javlok throw explosion"
- **Knell**: ranged Table 3.A "Knell, Prime"; (named in) Table 3.A "Arca Scisco"; signature-bonus paragraph after Table 3.A
- **Knell Prime**: ranged Table 3.A "Knell, Prime"
- **Komorex**: game-changes §3 "Komorex, 3.5× zoom explosion"
- **Korumm**: melee Table B "Korumm Block, Azothane Block, Jat Kusar heavy"
- **Kunai**: co-family §3.2 mismatch list, row 123 / weapon-bonuses §3.1 "Kunai form, Vasto form, Felarx"; §3.2 Sage's Resolve (2); §3.2 Deathtrap Trigger (4; Vasto 2); §3.2 Accelerating Volley (4); paragraph after the §3.2 table
- **Kuva Ayanga**: co-family §3.2 mismatch list, row 171
- **Kuva Bramma**: weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Kuva Chakkhurr**: direct-pipeline §3 "Synapse, Coda Synapse +0.2; Kuva Chakkhurr +0.5"; §3 "Kuva Chakkhurr and others with a forced physical proc"
- **Kuva Drakgoon**: co-family §3.2 ratio table, row 34
- **Kuva Grattler**: ranged Table 3.D "Kuva Grattler, atmosphere"
- **Kuva Nukor**: direct-pipeline §3 "Adversary weapon with Impact valence, no innate Impact (Tenet Detron, Kuva Nukor, ...)" / ranged Table 3.B, start "0.30"
- **Kuva Seer**: co-family §3.2 mismatch list, row 132
- **Laetum**: weapon-bonuses §3.2 Caput Mortuum (4); paragraph after the §3.2 table
- **Lanka**: co-family §3.2 ratio table, row 50 / game-changes §3 "Lanka"
- **Larkspur**: ranged Table 3.B, start "0.20, as in the spec"
- **Larkspur Prime**: co-family §3.2 mismatch list, row 177 / ranged Table 3.B, start "0.20, as in the spec"
- **Laser Rifle**: co-family §3.2 mismatch list, row 194
- **Lato**: weapon-bonuses §3.2 Reified Bane (2); §3.2 Deathtrap Trigger (4; Vasto 2)
- **Latron**: co-family §3.2 mismatch list, row 49 / ranged Table 3.D "Latron Incarnon forms" / weapon-bonuses §3.2 Riddled Target (2); §3.2 Swift Punishment (2); §3.2 Flensing Spikes (4); §3.2 Deadhead (4)
- **Latron Prime**: co-family §3.2 mismatch list, row 49
- **Latron Wraith**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon"
- **Lesion**: melee Table A "Lesion"
- **Lex**: weapon-bonuses §3.2 Hoplite Virtue (2); §3.2 Ready Retaliation (3); §3.2 Executioner's Dawn (4)
- **Lizzie**: frame-buffs (named in) §3 "Corecracker" / ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Magistar**: weapon-bonuses §3.2 Edge of Justice (2); §3.2 Flashing Bleed (4)
- **Magnus Prime**: ranged Table 3.A "Akmagnus Prime, Magnus Prime"
- **Mandonel**: co-family §3.2 mismatch list, row 178 / weapon-bonuses (named in) §3.1 "Archguns"
- **Mausolon**: ranged Table 3.C "Mausolon" / weapon-bonuses §3.1 "Mausolon primary while aiming during alt-fire"
- **Miter**: co-family §3.1 "Miter "Charged Shot""; §3.2 mismatch list, row 52; §3.2 ratio table, row 51 / ranged Table 3.D "Miter Incarnon form" / weapon-bonuses §3.2 Ready Retaliation (3); §3.2 Swift Sawblades (2); §3.2 Plentiful Mayhem (2)
- **Mk1-Braton**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 11
- **Mk1-Kunai**: co-family §3.2 mismatch list, row 124
- **Mk1-Paris**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon"; §3.2 ratio table, row 61
- **Morgha**: ranged Table 3.D "Morgha mortar"
- **Multron**: co-family §3.2 mismatch list, row 195
- **Mutalist Cernos**: co-family §3.2 mismatch list, rows 25, 28; §3.2 ratio table, row 26 / ranged Table 3.D "Mutalist Cernos cloud" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Nagantaka**: direct-pipeline §3 "Nagantaka, Nagantaka Prime" / ranged Table 3.A "Nagantaka, Prime"
- **Nagantaka Prime**: direct-pipeline §3 "Nagantaka, Nagantaka Prime" / ranged Table 3.A "Nagantaka, Prime"
- **Nami Solo**: weapon-bonuses §3.2 Brigand's Frenzy (2)
- **Nataruk**: co-family §3.2 mismatch list, rows 53, 54 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon"
- **Nepheri**: co-family §3.2 mismatch list, row 157 / melee Table B "Syam, Nepheri, Edun projectiles"
- **Neutralizer**: frame-buffs (named in) §3 "Corecracker"; §3 "Neutralizer" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Nightwatch Napalm**: dot-enemy §3 "Nightwatch Napalm Heat procs"
- **Noctua**: co-family §3.2 ratio table, rows 184, 185 / frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries" / ranged Table 3.C "Noctua"
- **Nukor**: ranged Table 3.B, start "0.30"
- **Nunchasa**: co-family §3.2 mismatch list, row 55
- **Obex**: weapon-bonuses §3.1 "Obex, Okina (melee hits); Destreza disputed"; §3.2 Armored Finisher (2); §3.2 Critical Coefficient (4)
- **Ocucor**: ranged Table 3.B, start "0.20, as in the spec"
- **Okina**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles" / weapon-bonuses §3.1 "Ack & Brunt "Spectral Axe", Ceramic Dagger and Okina "Spectral Dagger", Hate "Spectral Blade", and their "... Explosion" children"; §3.1 "Obex, Okina (melee hits); Destreza disputed"; §3.2 Synergist Surety (2)
- **Okina Prime**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles"
- **Onos**: co-family §3.1 "Onos "Normal Attack"" / ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.2 Sequential Skullbuster (5); §3.2 Impaler's Ferocity (5); §3.2 Devastation Cascade (5)
- **Pandero**: ranged signature-bonus paragraph after Table 3.A
- **Panthera**: ranged Table 3.B, start "no statement on the page (not re-checked)"
- **Paracyst**: co-family §3.2 mismatch list, row 58
- **Paris**: co-family §3.2 mismatch list, row 62; §3.2 ratio table, row 59 / weapon-bonuses §3.2 Deadly Pace (2); §3.2 Guardian's Might (2); §3.2 Ardent Trigger (3); §3.2 Vicious Promise (4); §3.2 Striking Succession (4)
- **Paris Prime**: co-family §3.2 mismatch list, row 62; §3.2 ratio table, row 60
- **Pennant**: melee Table A "Pennant"
- **Penta**: weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Perigale**: ranged Table 3.A "Perigale, Prime"
- **Perigale Prime**: ranged Table 3.A "Perigale, Prime"
- **Phage**: ranged Table 3.B, start "as in the spec"
- **Phahd Scaffold**: co-family §3.2 mismatch list, row 200
- **Phantasma**: co-family §3.2 mismatch list, row 63 / game-changes §3 "Coda Bassocyst, Phantasma alt-fires" / ranged Table 3.B, start "0.15"; signature-bonus paragraph after Table 3.A / weapon-bonuses §3.1 "Phantasma alt-fire sparks, Coda Bassocyst mites"
- **Phantasma Prime**: co-family §3.2 mismatch list, row 64 / ranged Table 3.B, start "0.15"
- **Phenmor**: weapon-bonuses §3.2 Ready Retaliation (3); paragraph after the §3.2 table
- **Pox**: co-family (named in) §3.1 "Coda Pox "Poison Cloud""; §3.2 mismatch list, row 130
- **Pride**: melee Table A "Pride"
- **Prime Laser Rifle**: co-family §3.2 mismatch list, row 193
- **Prisma Angstrum**: co-family §3.2 mismatch list, row 93 / ranged Table 3.C "Angstrum, Prisma"
- **Prisma Burst Laser**: co-family §3.2 mismatch list, row 190
- **Purgator 1**: ranged Table 3.A "Purgator 1"
- **Pyrana Prime**: ranged Table 3.A "Pyrana Prime"
- **Quanta**: ranged Table 3.B, start "0.30" / weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Quanta Vandal**: ranged Table 3.B, start "0.30" / weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Quassus**: melee Table B "Arum Spinosa, Quassus (Prime)"
- **Quassus Prime**: co-family §3.2 ratio table, rows 160, 161 / melee Table B "Arum Spinosa, Quassus (Prime)"
- **Quatz**: ranged Table 3.C "Quatz"
- **Quellor**: co-family §3.2 mismatch list, row 67
- **Rain & Shine**: game-changes §3 "Rain & Shine" / melee Table A "Rain & Shine"
- **Rakta Ballistica**: co-family §3.2 ratio table, row 100
- **Rakta Cernos**: co-family §3.2 ratio table, row 24
- **Rauta**: game-changes (named in) §3 "Rauta Prime"
- **Rauta Prime**: game-changes §3 "Rauta Prime"
- **Reconifex**: ranged Table 3.A "Reconifex"
- **Regulators**: direct-pipeline §3 "Regulators" / frame-buffs (named in) §3 "Airburst Rounds on exalted secondaries"
- **Riot-848**: weapon-bonuses §3.1 "Riot-848 reload recall"
- **Ruvox**: weapon-bonuses §3.2 Incarnon Form (1); §3.2 Lethal Impetus (2); §3.2 Vulnerability Serum (5)
- **Sagek Prime**: ranged Table 3.A "Cedo, Gotva Prime, Sagek Prime"
- **Sampotes**: melee Table B "Sampotes heavy slam shockwaves"
- **Sancti Castanas**: co-family §3.2 mismatch list, row 103
- **Sarpa**: melee Table B "Sarpa Ranged Attack"
- **Scindo**: melee Table A "Brokk skin (Fragor), Manticore skin (Scindo)"
- **Scourge**: co-family §3.2 mismatch list, row 68 / frame-buffs (named in) §3 "Spearguns with Styanax's passive"
- **Scourge Prime**: co-family §3.2 mismatch list, row 69 / frame-buffs (named in) §3 "Spearguns with Styanax's passive"
- **Seer**: co-family §3.2 mismatch list, row 131
- **Sepulcrum**: co-family §3.2 mismatch list, rows 133, 134
- **Shadow Clones**: weapon-bonuses §3.1 "Shadow Clones and other non-channelled exalted melee"
- **Shedu**: co-family §3.2 mismatch list, row 70 / game-changes §3 "Trumna, Shedu, Bubonico" / ranged Table 3.C "Shedu" / weapon-bonuses §3.1 "Trumna, Shedu, Bubonico alt-fire"
- **Shraksun Scaffold**: co-family §3.2 mismatch list, row 201
- **Shwaak Prism**: co-family §3.2 mismatch list, row 199
- **Sibear**: melee Table A "Sibear" / weapon-bonuses §3.2 Red Right Hand (4); §3.2 Thane's Wrath (2)
- **Sicarus**: weapon-bonuses §3.2 Wiseman's Regard (4); §3.2 Feigned Retreat (2); §3.2 King's Gambit (2)
- **Sigma & Octantis**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)"
- **Silva & Aegis**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)"
- **Silva & Aegis Prime**: melee Table A "Cobra & Crane (Prime), Sigma & Octantis, Silva & Aegis (Prime)"
- **Simulor**: weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Slaytra**: melee Table A "Slaytra"
- **Soma**: weapon-bonuses §3.2 Fresh Havoc (4)
- **Sonicor**: co-family §3.2 mismatch list, row 135
- **Spectra**: ranged Table 3.B, start "0.25"
- **Spectra Vandal**: ranged Table 3.B, start "0.25"
- **Sporelacer**: game-changes (named in) §3 "Coda Bassocyst, Phantasma alt-fires" / ranged Table 3.D "Sporelacer primary" / weapon-bonuses §3.1 "Sporelacer bounces"
- **Sporelacer (Primary)**: co-family §3.2 mismatch list, row 71
- **Sporelacer (Secondary)**: co-family §3.2 ratio table, rows 136, 137
- **Sporothrix**: weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Stahlta**: co-family §3.2 mismatch list, rows 72, 73
- **Steflos**: co-family §3.2 mismatch list, row 74
- **Steflos Prime**: co-family §3.2 mismatch list, row 74
- **Stropha**: co-family §3.2 ratio table, row 162
- **Strun**: weapon-bonuses §3.1 "Strun, Boar, Ballistica Prime"; paragraph after the §3.2 table
- **Strun Prime**: weapon-bonuses (named in) §3.1 "Strun, Boar, Ballistica Prime"
- **Stug**: ranged Table 3.C "Stug" / weapon-bonuses §3.1 "Stug"; §3.2 Blazing Barrel (2); §3.2 Elemental Dominance (4)
- **Syam**: co-family §3.2 mismatch list, rows 163, 164 / melee Table B "Syam, Nepheri, Edun projectiles"
- **Sybaris**: weapon-bonuses §3.2 Ready Retaliation (3); §3.2 Reaver's Rapture (4); §3.2 Blazing Barrel (2); §3.2 Elemental Dominance (4); §3.2 Well Rehearsed (2)
- **Synapse**: direct-pipeline §3 "Synapse, Coda Synapse +0.2; Kuva Chakkhurr +0.5" / ranged Table 3.B, start "0.20, as in the spec"
- **Synoid Gammacor**: ranged Table 3.B, start "0.30"
- **Synoid Simulor**: weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Tatsu**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles"
- **Tatsu Prime**: co-family §3.1 "Okina, Ceramic Dagger, Ack & Brunt, Hate, Tatsu, Caustacyst projectiles"
- **Tazicor**: ranged Table 3.B, start "no statement on the page (not re-checked)"
- **Tekko**: melee Table A "Tekko (Prime) + Atlas"
- **Tekko Prime**: melee Table A "Tekko (Prime) + Atlas"
- **Tenet Agendus**: co-family §3.1 "Tenet Agendus "Energy Disk""; §3.2 mismatch list, row 166 / melee Table B "Tenet Agendus, Tenet Grigori disk"
- **Tenet Arca Plasmor**: co-family §3.2 mismatch list, row 8 / direct-pipeline §3 "Alternox (Prime), Arca Plasmor (Tenet), Fulmin (Prime) semi-auto, Nataruk perfect shot, Catchmoon" / ranged Table 3.D "Tenet Arca Plasmor"
- **Tenet Cycron**: ranged Table 3.B, start "0.30"
- **Tenet Detron**: co-family §3.1 "Tenet Detron pellets j ≥ 10" / direct-pipeline §3 "Adversary weapon with Impact valence, no innate Impact (Tenet Detron, Kuva Nukor, ...)"
- **Tenet Diplos**: co-family §3.2 mismatch list, row 142
- **Tenet Envoy**: co-family §3.2 mismatch list, row 75
- **Tenet Exec**: melee Table B "Tenet Exec heavy slam shockwaves"
- **Tenet Glaxion**: ranged Table 3.B, start "0.20, as in the spec"
- **Tenet Grigori**: co-family §3.2 mismatch list, row 167 / melee Table B "Tenet Agendus, Tenet Grigori disk"; Table B "Tenet Grigori disk"
- **Tenet Plinx**: co-family §3.2 mismatch list, row 129 / ranged Table 3.A "Tenet Plinx alt"
- **Tenet Quanta**: ranged Table 3.B, start "0.30" / weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"
- **Tenet Spirex**: co-family §3.2 mismatch list, row 143 / ranged Table 3.A "Tenet Spirex"
- **Tenora**: ranged signature-bonus paragraph after Table 3.A
- **Thalys**: weapon-bonuses §3.2 Void Splinters (5)
- **Tombfinger (Primary)**: co-family §3.2 mismatch list, row 77
- **Tombfinger (Secondary)**: co-family §3.2 mismatch list, row 144
- **Tonkkatt**: melee Table A "Tonkkatt"
- **Torid**: co-family §3.2 mismatch list, rows 78, 79 / ranged Table 3.B, start "no statement on the page (not re-checked)" / weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"; §3.2 Final Fusillade (2); paragraph after the §3.2 table
- **Trumna**: co-family §3.2 mismatch list, row 81 / game-changes §3 "Trumna, Shedu, Bubonico"; §3 "Trumna radial" / ranged Table 3.D "Trumna, Prime grenade" / weapon-bonuses §3.1 "Trumna, Shedu, Bubonico alt-fire"
- **Trumna Prime**: co-family §3.1 "Coda Bubonico, Fulmin Prime, Trumna Prime, Epitaph Prime, Akarius, Coda Catabolyst, Latron Wraith, Mk1-Paris Incarnon" / ranged Table 3.D "Trumna, Prime grenade"
- **Vadarya Prime**: co-family §3.1 "Vadarya Prime "Normal Attack""; §3.2 mismatch list, row 82 / ranged Table 3.C "Vadarya Prime"
- **Vasto**: weapon-bonuses §3.1 "Kunai form, Vasto form, Felarx"; §3.2 Deathtrap Trigger (4; Vasto 2); §3.2 Lone Gun (2)
- **Vectis**: weapon-bonuses §3.1 "Quanta family cube, Vectis Incarnon, Sporothrix with Volatile Variant, Simulor with multishot"; §3.2 Survivor's Edge (4); §3.2 Deadhead (4); §3.2 Lone Enforcer (2)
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
- **Vondar**: co-family §3.1 "Vondar "Alternate Fire", Grimoire "Active Attack", Artemis Bow "Concentrated Arrow ..."" / game-changes §3 "Vondar, primary"; §3 "Vondar, alternate fire"; §3 "Vondar, falloff" / ranged Table 3.D "Vondar alt"
- **Vulcax**: co-family §3.2 ratio table, row 197
- **Vulklok**: co-family §3.2 mismatch list, row 198
- **War**: melee Table A "War, War Prime"
- **War Prime**: melee Table A "War, War Prime"
- **Wrath**: melee Table A "Wrath"
- **Zakti**: co-family §3.2 mismatch list, row 147
- **Zakti Prime**: co-family §3.2 mismatch list, row 147
- **Zarr**: weapon-bonuses §3.1 "Kuva Bramma, Zarr bomblets; Penta napalm; Afentis and Ferrox throw; Mutalist Cernos cloud; Enkaus alt; Neutralizer; Torid form; Vadarya lightning; Ignis, Glaxion Vandal, Gaze, Lizzie"
- **Zenistar**: co-family §3.2 ratio table, row 169
- **Zhuge Prime**: ranged Table 3.A "Zhuge Prime"
- **Zylok**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 148 / weapon-bonuses §3.2 Precision's Payoff (2); §3.2 Mauler's Magazine (2)
- **Zylok Prime**: co-family §3.1 "Braton, Burston, Zylok families, Incarnon radial"; §3.2 ratio table, row 148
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
