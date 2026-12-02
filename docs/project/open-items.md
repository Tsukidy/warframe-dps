Status: living (project management; updated 2026-12-02)

# Open items at the pause

Everything left unfinished when the work paused, in the order `continuation.md` §5 handles it. Each item names its
source so the next session can verify it before acting.

## 1. Failing checks on the branch head

Resolved 2026-11-27 by T01d and the regeneration for D-056: the full Definition of done passes on the dev branch
(fmt, clippy, tests, spec-sync with 75 Compat flags and 43 toggles, gen-ts, gen-schema, doc-check, lint-engine).

## 2. Contract requests waiting for a manager ruling

Resolved 2026-11-27: every request C-1 … C-30 is ruled (`CONTRACTS.md` "Manager · Rulings on the T01b and T01c
requests" and "Manager · Rulings on T01d"). T01b's duplicate C-17 … C-21 were renumbered C-26 … C-30; the next free
number is C-31.

## 3. T03 review issues (fix run started 2026-11-27, `W0-frontend-fixtures`)

T03 (mini fixtures) was merged at its implementation commit; its review found the 15 issues below and the fix agent
was stopped before it finished. Run the fix as its own `impl-phase.js` task (`id: "T03"`, `mode: "main"`,
`review: true`, a note pointing here) after T01d, since some fixes depend on the renumbered toggles.

1. **critical** — `data/fixtures/mini/combo_tables.json (every strike, e.g. line 17-21); crates/wfd-model/tests/fixtures.rs:818-819`
   - Problem: Strike.phys is written in IMP, PUN, SLA order. The frozen contract orders it SLA, IMP, PUN. A Slash bonus is therefore stored in the PUN slot and a Puncture bonus in the IMP slot. The acceptance test asserts the wrong layout, which hides the error.
   - Evidence: crates/wfd-model/src/weapon.rs:780-781: `/// S^phys_t = factor − 1 for SLA, IMP, PUN (E-7.0 step 5), in that order. pub phys: [f64; 3]`. domain-model.md:253 says the same.

Blind Justice Guiding Light input 1 has SlashMultiplier [2] (Stances_data), but the fixture stores phys [0.0, 0.0, 1.0]. Stanceless Dagger input 0 has PunctureMultiplier [2] and is stored as [0.0, 1.0, 0.0].

The test at fixtures.rs:818-819 asserts `(3.0, [0.0, 0.0, 1.0])` under the comment 'S^phys_SLA = 1.0'. TV-07-08 (S^phys_SLA = 1.0 on Guiding Light 1) will be computed as a Puncture bonus by T08b/T13.
   - Fix: Rewrite every strike's phys as [SLA, IMP, PUN] (Guiding Light 1 becomes [1.0, 0.0, 0.0]). Change the test to index by the contract order, and add one assertion on a Puncture-only strike (Dagger input 0, expected [0, 0, 1.0]).

2. **critical** — `data/fixtures/scenarios/furis_incarnon_corrupted_heavy_gunner_l1000_sp.json:65,73; data/fixtures/mini/weapons/secondary.json:196-208`
   - Problem: The Furis scenario selects perk index 1 in slots inc3 and inc4. Each Furis tier in the bundle holds only one perk, so both picks point at perks that do not exist. Only Haven Foray resolves. Extended Volley and Prelude of Might (the D-014 'base add' case and the magazine case the scenario is meant to exercise) are never picked.
   - Evidence: build.rs:429: `/// inc<t>: index into IncarnonDef.tiers[t-1].` Fixture tiers are [[], [61], [60], [62], []]:
- inc3 reads tiers[2] = [60] at index 1, which is out of range.
- inc4 reads tiers[3] = [62] at index 1, which is out of range.

The scenario test (fixtures.rs:536-611, `every_scenario_decodes_and_resolves`) checks only that StableKeys exist. It never checks Perk indices against tiers, so the bug passes.
   - Fix: Use index 0 in inc3 and inc4, or put the real per-tier perk lists in tiers. Extend the scenario test so every SlotContent::Perk index is < tiers[t-1].len() and every slot's item kind fits its SlotId.

3. **major** — `data/fixtures/mini/weapons/primary.json:1248,1261 (Rubico zoom levels)`
   - Problem: Rubico's zoom critical-damage bonus is encoded as cd_abs. The spec puts sniper zoom crit damage in ΣCD_rel. The Rubico overguard scenario will produce wrong crit multipliers whenever the zoom level is active (aiming is on by default and all_max picks the highest zoom level, D-406).
   - Evidence: 02 §4.3 bucket table (02-crit-status-multishot.md:388): 'ΣCD_rel | … sniper zoom crit damage (Rubico etc.) …'.

EC-02-17 (02:1201-1202): Lanka's zoom is flat after mods, and 'other sniper zoom bonuses are relative'.

Fixture: `"stat": "cd_abs", "value": 0.35` and `0.5`, with no UNVERIFIED mark.
   - Fix: Use stat cd_rel for both zoom levels and cite 02 §4.3 and EC-02-17.

4. **major** — `data/fixtures/mini/items/incarnon.json:427 (wfd:perk/phenmor/spiteful_defilement)`
   - Problem: Spiteful Defilement is encoded as cd_rel. The spec has settled on ΣCD_abs (OQ-406 closed). With Vital Sense this gives 6.402 instead of 5.401 (TV-02-01).
   - Evidence: 04 row at 04-conditional-bonuses-and-buffs.md:1641: '`sum_cd_abs` +1.00 … register D-067 (amended 2026-11-24) and `02` §4.3 put it in ΣCD_abs … (OQ-406 closed)'. 02:390 lists Spiteful Defilement under ΣCD_abs.

The fixture follows the stale domain-model.md:1456 row. work-breakdown §2.4 says the spec wins over the architecture.
   - Fix: Use stat cd_abs and cite D-067 (amended) and 02 §4.3. Record the stale domain-model §16 row for T41/T01d.

5. **major** — `data/fixtures/mini/items/weapon_arcane.json:20-31 (Melee Doughty)`
   - Problem: Melee Doughty is encoded as cd_rel × floor(SC_PUN / 0.10). The spec defines a different bucket and formula: ΣCD_abs with doughty = min(50, round1((r_PUN/Σr)·100·SC·0.1·d_rank)), applied only to the Puncture-bearing part. The rounding (floor vs round-half-up to 0.1), the input (sc_of.PUN vs Puncture share × weapon SC), the cap and the bucket all differ.
   - Evidence: 02 E-2.5a (02:400-405) and ΣCD_abs (02:390: 'Melee Doughty (`doughty`, bucket UNVERIFIED, OQ-209)').

04 row 1336: 'Melee Doughty | CD_abs `doughty = min(50, round1(…))` … applies only to the Puncture-bearing part'. TV-02-14 and TV-04-22 give +9.7 for Destreza Prime.

The fixture again copies domain-model.md:1463 instead of the spec.
   - Fix: Encode the E-2.5a form in ΣCD_abs and cite 02 E-2.5a and 04 §5.4. If the DSL cannot express it, mark the item `draft` and record the DSL gap in CONTRACTS.md, rather than shipping a `verified` record with the wrong formula.

6. **major** — `data/fixtures/mini/items/weapon_arcane.json:217 (Primary Deadhead)`
   - Problem: Primary Deadhead's stack timer is set to shared_lose_all and marked 'UNVERIFIED: stack timer kind'. The spec names it explicitly as shared_lose_one (24 s, full decay 72 s). The simulated and MC modes would drop all three stacks at once.
   - Evidence: 04 stack-timer table (04:1028): '`shared_lose_one` | … Primary and Secondary Deadhead (24 s, full decay 72 s) … (`W:Primary_Deadhead` line 32 …)'. 04 row 1305: 'Primary / Secondary Deadhead | A +1.20 per stack × 3 … 24 s, `shared_lose_one`'.
   - Fix: Use stack_timer shared_lose_one, remove the UNVERIFIED note and cite 04 §4.2 (line 1028).

7. **major** — `data/fixtures/mini/COVERAGE.md; crates/wfd-model/tests/fixtures.rs:438-509`
   - Problem: Several domain-model.md §17 rows are only partly covered. The test accepts a row as soon as it names one existing record, so the gaps pass. T17's effects_coverage.rs needs a fixture for every mechanic in each row. Missing:
- the σ≠1 heavy and 9-A breakdown case (Machete, TV-07-10): every heavy in the bundle has σ = [1, 1];
- lingering children (Torid cloud): no attack has `lingering`;
- set `member_scale` (Sacrificial): all four sets have member_scale null;
- the `mult = "slam"` group (Nira's set): no slam multiplier group in rules.json mult_groups;
- param-typed vulnerability (Theorem Contagion);
- Arcane Arachne on a glaive throw: no glaive weapon in the bundle;
- `strip_ability`, `ammo_eff` and `charge_rate`: no item uses them.
   - Evidence: domain-model.md:1488: 'Every row has a fixture item in data/fixtures/mini/'. The §17 fixture column names Machete heavy (TV-07-10), Torid cloud, Sacrificial, Nira's set, Theorem Contagion, 'Arcane Arachne on a glaive throw', and encodings strip_ability, ammo_eff, charge_rate.

`grep` finds no member_scale other than null in sets.json, no 'slam' group in mult_groups, and no strip_ability, ammo_eff or charge_rate in items/*.json. COVERAGE.md's own header admits that the Torid cloud is not included.
   - Fix: Add the missing records: a Machete or another σ≠1 class with its 9-A row, Torid, Sacrificial set mods, a slam multiplier item with its mult group, Theorem Contagion with a type param, a glaive, and items for strip_ability, ammo_eff and charge_rate. Make the coverage test check each encoding named in the §17 Encoding column, not only one uniqueName per row.

8. **major** — `data/fixtures/mini/items/buff.json (wfd:buff/magus_accelerant effects)`
   - Problem: Magus Accelerant is fixed at one stack (`per = ["stack"]`, `stacks.max = 1`) with no parameter for the number of applications. The spec and architecture make it a user count with no limit. The documented 3-application example cannot be expressed.
   - Evidence: 04 row 1402: '+0.65 per application, Heat / Puncture only, permanent, no limit | (c) count of applications' (Ignis Wraith example `(1 + 3 × 0.65)`). domain-model.md:1469: 'value 0.65 per application (per = ["stack"], stacks = user count, class (c))'.
   - Fix: Add a count parameter, bind the stack maximum to it (or use an unbounded maximum with a user count), and cite 04 §5.5.

9. **major** — `data/fixtures/README.md (extra/<task>.json rule); crates/wfd-model/tests/fixtures.rs:61-74 (struct Extra)`
   - Problem: The extra/<task>.json merge format can append only weapons, items, enemies, sets, frames, combo_tables, stances, names and stable_keys. It cannot add rules.json entries or modular parts. rules.json holds only a subset:
- 6 factions and 5 scaling families (no Techrot);
- heavy_class for 3 melee classes;
- 9 toggles;
- 1 special_dr.
A later task (T07, T08b, T14) that needs more rule rows would have to edit the T03-owned rules.json, which breaks the ownership scheme of work-breakdown §2.2.
   - Evidence: work-breakdown §2.2: 'a later task that needs more fixture entries adds a new file data/fixtures/mini/extra/<task-id>.json (the loader merges extra/*.json)'. Extra has `deny_unknown_fields` and no `rules` or `modular` field.
   - Fix: Define rule-table extension in the extra format: per-table append for the list tables, a merge for the map tables, and modular parts. Document the merge order in README.md and CONTRACTS.md so T04 and T18 implement the same rule.

10. **minor** — `data/fixtures/mini/COVERAGE.md:3-8; data/fixtures/mini/rules.json toggles`
   - Problem: COVERAGE.md says the toggle-only parts of rows (T-06 external Viral, T-07 external strip) live in scenarios and rules.json. Neither is true: no scenario sets armor_strip or external_viral, and rules.json has no T-06 or T-07 descriptor. rules.json also has no descriptor for melee_plan, which the Nikana scenario uses, although README says rules.json holds 'the toggles the scenarios use'.
   - Evidence: rules.json toggles hold only T-01, T-02, T-03, T-09, T-13, T-15, T-20, T-24 and T-25. A grep of scenarios/*.json for a non-zero armor_strip or a non-null external_viral finds nothing.
   - Fix: Add a scenario with T-06 and T-07 set, plus their descriptors (and the proposed melee-plan descriptor), or correct the claims in COVERAGE.md and README.md.

11. **minor** — `data/fixtures/mini/frames.json; crates/wfd-model/tests/fixtures.rs:191`
   - Problem: frames.json is not sorted by uniqueName: Excalibur comes before Choir (Jade). pipeline.md §8.1 and the README both require that order, and dense FrameIds depend on it. The test comment says records are sorted, but nothing checks it.
   - Evidence: frames.json ids: 0 = /Lotus/Powersuits/Excalibur/Excalibur, 1 = /Lotus/Powersuits/Choir/Choir. pipeline.md §8.1: 'records sorted by `uniqueName`'.
   - Fix: Sort the frames (Jade id 0, Excalibur id 1) and add a sort assertion for every record file.

12. **minor** — `data/fixtures/reference_weapons.toml; crates/wfd-model/tests/fixtures.rs:851-865`
   - Problem: The file says its keys are 'the classes of domain-model.md WeaponClass plus the modular, companion and archwing classes'. Six WeaponClass members have no reference weapon: speargun, shotgun_sidearm, amp, crossbow, dual_shotguns, tome. The test checks only that there are at least 10 entries starting with /Lotus/; it does not check the keys against WeaponClass.
   - Evidence: enums.rs:305-326 defines WeaponClass with 20 members; the TOML has 17 keys and none of the six above.
   - Fix: Add reference weapons for the missing classes, or state which classes are out of scope. Make the test check that every key is a WeaponClass name or one of the documented extras.

13. **minor** — `data/fixtures/mini/items/weapon_arcane.json (Primary Plated Round stacks)`
   - Problem: Plated Round's duration is fixed at 10 s. The spec says the duration depends on rank (3, 4, 5, 6, 8, 10 s), so a build with a lower-rank arcane gets the wrong duration.
   - Evidence: 04 row 1313: 'the value does not depend on rank, the duration does (3 / 4 / 5 / 6 / 8 / 10 s)'. Fixture: "stacks": {"duration": 10.0, "max": 1} with no bind_duration.
   - Fix: Bind the duration to the rank table.

14. **minor** — `data/fixtures/mini/manifest.json sources; SOURCES.md:163`
   - Problem: Module:Enemies/data/orokin and themurmur are cited with revision 'fetched-2026-11-23' instead of a wiki revision id or timestamp. These fixtures cannot be traced to a revision the way pipeline.md expects.
   - Evidence: manifest.json: {"id": "Module:Enemies/data/orokin", "revision": "fetched-2026-11-23"}.
   - Fix: Record the actual revid or timestamp from the cache index.

15. **minor** — `crates/wfd-model/tests/fixtures.rs; CONTRACTS.md`
   - Problem: The commit edits two paths outside the task's ownership (`data/fixtures/**`): a new test file in the T01a-owned crates/wfd-model/** tree, and CONTRACTS.md. Both are recorded in CONTRACTS.md, and the acceptance command needs the test file, so this is process noise rather than a conflict. The ownership map should name the file's owner.
   - Evidence: `git show --stat f0c505f` lists CONTRACTS.md and crates/wfd-model/tests/fixtures.rs besides data/fixtures/**. work-breakdown §8 gives crates/wfd-model/** to T01a.
   - Fix: Ask the manager to add `crates/wfd-model/tests/fixtures.rs` to T03's row of the §8 map.

## 4. Items left undone by T01b, T01c and T03 (their own reports)

- T01b: none beyond the contract requests; the merge conflict it predicted was resolved as it prescribed (commit
  "Merge T01b").
- T01c: MechanicKind variants are not in the lint-engine exemption list (wfd-model has no list of them).
- T03: Balla (zaw) carries placeholder melee data; Incarnon attacks of Braton Prime, Paris and Gorgon, and the §17
  example weapons Torid, a glaive and Machete are not in the fixture (COVERAGE.md names substitutes); `rules.json` is a
  subset (full tables are T03b/T03c); two enemy modules are cited as "fetched-2026-11-23" without a revision id; the
  fixture generator was a scratch tool and is not committed.

## 4b. Items T01d left for later owners (CONTRACTS.md "Review fixes (T01d, second pass)")

- T19 / T13: E-4.9 gives no rate for `while_firing` (Flux Overdrive's 04 row gives a per-mode value); the compile rule
  of domain-model.md §12.2 for it is open. Validator checks: `Slot` elements only in slots with `element_order`;
  `spot` exactly on `Spot`-stage members with params of the right kinds.
- T41: optimizer.md l.59 (`CapacityRule` precedence of server-api.md §8.1); optimizer.md and testing.md still describe
  Overwhelming Attrition as a reader of "instances with no crit and no status" (now the trigger rate of `OnPlainHit`).
- domain-model.md §16.13 Melee Doughty row still has the old form (02 E-2.5a is the spec); the T03 fix run decides
  whether the DSL can express it.
- Findings that describe the inspiration's pre-2026-11-27 behaviour (I:stat Q10 and §9.2, I:status §5.7, Q30 and §6.1,
  I:queue L96 and L327, I:model L154-155, I:opt §4.8) are historical; the update file supersedes them for D-014,
  D-056 and the optimizer trust check.
- Contract review pass 3 (CONTRACTS.md "Contract review fixes (pass 3)"; every item of
  `docs/project/inputs/contract-review-recheck.json` was applied there, nothing was deferred). Follow-ups it leaves:
  - T21 (or whoever first adds the Athodai to the mini fixture through `data/fixtures/mini/extra/<task>.json`): the
    §17 token `Cond::Attack` has no fixture user since Prelude of Might became the rows `cd_base_cond` /
    `cd_base_cond_thr` (ENG-R7); add Pain Points (`Cond::Attack(AttackPred::Roles)` at its gain event, DC-10, 04 §5.3)
    with its weapon, then drop the `Cond::Attack` gap in `crates/wfd-model/tests/fixtures.rs`
    (`every_coverage_encoding_is_exercised`, gap count back to 3) and in `data/fixtures/mini/COVERAGE.md`.
  - T25: `rules/mult_groups.toml` now has the `sc_vuln` groups `custom_sc_vuln`, `pageflight` and `dante_passive`
    (DC-12); Dante's passive still needs its user flag (default on when Dante is the frame, 04 §5.6).
  - T01b / T41: `cargo doc -p wfd-model --no-deps` reports three older broken intra-doc links (`api/mod.rs` L17
    `codegen::typescript_files`; `api/opt.rs` `dps_sustained[auto]` twice, unescaped brackets); not in any
    acceptance command, left as they are.

- Fixture data bug (pass-3 tail fixer): `wfd:buff/nourish` has a VIR line without `dot_scaling = false`, which 03 §9.3
  and the `effect.rs` doc require. No numeric effect today (Viral has no DoT). Fixed in the fixture 2026-12-01
  (`data/fixtures/tools/history/wave1_followup_2026_12_01.py`, `fixture-mini.6`); T25's real data still has to carry
  it.

## 5. Spec

- Done 2026-11-27: the converge round of 2026-11-24 was rechecked (two fix rounds), its six-item tail fixed, and the
  spec updated for the 2026-11-27 inspiration bundle; every final recheck was clean.
- Open questions marked UNVERIFIED (`OQ-` items in each document) need in-game testing; they go into the final report.
  OQ-016 (does the headshot doubling also double flat crit damage?) gained weight: the inspiration now doubles it.

## 6. research/external rebuild kit

Done 2026-11-27: `research/tools/` (README, rebuild script, 571 wiki pins, manifest of 716 files), tested from an
empty directory. Not rebuildable: the earlier inspiration bundle (web.archive.org is blocked here), `cache/poc/`
outputs (regenerable once the data pipeline exists), the WFCD source clone (GitHub API blocked).

## 7. Wave-1 requests deferred to later tasks (2026-12-01)

Source: `docs/project/inputs/wave1-followup-review.json` (key `requests`) and the manager's rulings in `CONTRACTS.md`
"2026-12-01 · Manager · Rulings on wave 1". Each item names its owner; the wave-2/3 task sections of
`docs/architecture/work-breakdown.md` repeat them in a "Carried from wave 1" line. Items applied before wave 2 are in
`CONTRACTS.md` "Wave-1 follow-up fixes (…)"; spec-text items go to a spec round (`docs/mechanics/`).

| Request | Deferred part | Owner |
|---|---|---|
| T06 req 1 | `ElemOutcome.gated` (E-1.14) written by T06's lowering; replace the L2 `UnsupportedMechanic` of `compile/lower.rs`; the `ElemOutcome` literal of `stage_registry.rs` | T13b (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13") |
| T06 req 3 | `StateVar::ComboAtLeast(u8)`, `Cond::Attack` on a resolved stat; `Cond::Any` once effect-smoke reports a user | `ComboAtLeast` done (T13); `Cond::Attack` and `Cond::Any`: T19's effect-smoke lists users, an engine follow-up implements (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13") |
| T06 req 4 | Spot parameters L_σ, ν_σ as an additive `CompiledScenario` field (E-2.10) | done (T13, `CompiledScenario.spots`) |
| T06 req 6 | the `MechanicMc::mechanic_ids` registration loop in `compile/sources.rs` step 6 | T14 |
| T06 req 8 | `Frame.compat_category`, only if pool size measurably matters | T32 (decision); T18 data and T04 switch if adopted |
| T06 req 9 | one `resolve::firing::modded_magazine` (06 E-6.6) | done (3dab962, engine follow-up fix) |
| T07-R2 | option (a): an oracle-only table for D-501, D-502, D-510 (option (b), inert rows, is in effect); until then the oracle harness excludes the D-501, D-502 and D-510 enemies explicitly, by a list built from the oracle's own enemy data and never bundled (W1F-V4, testing.md §5.2) | T36; T17 keeps the inert test |
| T07-R4 | registry rows `strip_ability_sf`, `shield_strip_aura` and their lowering | T19, with the L3 feed (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13") |
| T07-R5 | `compile_scenario` → `try_scale_enemy` | done (3dab962, engine follow-up fix) |
| T07 observation | 05 §22 D-row for the party factor after the roundings; then implement or list it | done: D-514 (spec round 34fc395) and its branch and touched row in `enemy/scaling.rs` (wave-1 recheck fixes, 2026-12-02); T17's compat suite keeps the test |
| T08a-R1 | 06 E-6.4 charge-rate term; the "Fire/Charge Rate" curation validator | spec round; T19 |
| T08a-R2 | (a) reload delay, (b) `rs_scales_delay`, (c) attack-level battery fields, (e) Vadarya flag; (f) `multishot_ammo`, (h) `fire_mult` rows; (g) 06 EC-06-84 known gap | T18 (a-c, e); T19 (f, h); spec round and T40 (g) |
| T08a-R3 | 06 §5.9 Decisions (schedule choices) | spec round |
| T08a-R5, R-T09-6 | vector parts moved off T08a, T08b and T15b (engine.md §14 updated 2026-12-01) | T13, T15a, T15b, T16, T17 |
| T08a-R6 | 06 E-6.26 bow row in an infinite-ammo state (UNVERIFIED) | spec round |
| T08b-1 | 07 §5.2: τ_class, f_sl, τ_heavy computed by the engine; no model fields | spec round; T18 |
| T08b-2 (rest) | `fr_base` snapped by E-7.1 (Nikana Prime 65/60, Machete 55/60): T08b's unit tests assert 1/1.08 on the fixture value, so the snap goes with those tests | done (T13, `t13_2026_12_02.py`) |
| T08b-2 (rest) | PE drains: `ExportUpgrades` differs from the fixture on 7 mods, not 3 (Point Strike 4, Vital Sense 4, Infected Clip 6, plus Barrel Diffusion 6, Split Chamber 10, Rupture 4, Rifle Aptitude 4; EC-09-73: PE wins); the fixture's Braton scenario then needs more than its 4 Forma (T04's note), so the change goes with a check of the scenario and the tests that read it | done (T03d, 6a8e649) |
| T08b-2 (rest) | Torid's `Rifle` / `Assault Rifle` categories (needs a new `Assault Rifle` category row) and Glory's categories | done (T03d, 6a8e649) |
| T08b-2 (rest) | a stanceless Neutral and a heavy combo with a wiki Duration: the cached `Module:Stances/data` has no Duration for any fixture stanceless Neutral or heavy combo (only Blind Justice's five stance combos and the Slides carry one), so the fixture's tables cannot get one | T03d (the note in `data/fixtures/README.md`) (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13"); a melee scenario that needs one adds a table that has one through its own extension pair |
| T08b-3 | Tennokai curation rule and validator (every Tennokai mod has a T_tk = 2 s entry; a `tennokai_chance` entry of 0 does not enable Tennokai); 07 E-7.17 Decision (done, spec round 34fc395) | T19 |
| T08b-4 | registry row `combo_decay` (07 E-7.14); `melee_resolved` reads it | T19 (row and reader, CONTRACTS.md "2026-12-02 · Manager · Rulings on T13") |
| T08b-5 | the `SlashProcs` provider | T13 |
| T08b-6, -7, -9, -10, -14 | 07 Decisions | spec round |
| T08b-8 | combo-specials marks of 07 §4.4 and 9.8: Desert Wind slam gain 0, Hysteria heavy 1 (`MeleeData` field) | T18 (field, reader) and T03c (rows); the spec round documented them (34fc395) |
| T08b-12 | 07 E-7.4 Valkyr Talons' ΣWU | spec round; T17 note; T40 |
| T08b-13 | `StanceCoRow.stance_id` (model field, reader, `documents.rs` literal); fixture and T03c tables fill it | T18; T03c |
| R-T09-1 | the `schedule` stage adapter | done (3dab962, engine follow-up fix) |
| R-T09-3 | testing.md §2.1 vector count | T41 |
| R-T09-4 | `@t(<s>)`, `@shot(<n>)` probe selectors | T17 |
| R-T09-5 | `crit_factor`, `mc_stats` registry entries | T13, T16 |
| R-T09-7 | the 252 scenario cases that were pending on the finished wave-1 tasks (T06 38, T07 129: 101 without a scenario file and 28 with one that wait on T17's probe, T08a 0, T08b 85; the recheck's counts) are re-pointed (W1F-V1, 2026-12-02): T17 159 (probe or scenario file only), T13 83 (resolve), T14 10 (status); the pair rule applies to whoever removes a marker | T17, T13, T14 (their "Carried from wave 1" lines) |
| T04-R1 | `_TooltipAttackDisplay` attack first | T18 |
| T04-R2 | effect message area and renderer; fill `effects_text`, `bonus_text`, `scope_text` | T19; T35 |
| T04-5, T10-3 | shard uniqueNames `wfd:shard/<colour>/<bonus>` for all 18 bonuses; `[[shard]]` alias rows | T18 |
| T10-2 | enemy slug function; `[enemies]` aliases | T18 (slug); T29 (aliases) |
| T04-2 … -17 | 09 Decisions and Clarifications | spec round |
| T04 (EC-09-56) | `CapacityReport` field for the Swap Polarity Forma | T34, T35 |
| T04 note | `CapacityModel::report` cost per call | T32, T33; T37 measures |
| T05-R1 | bundles named with `PePin::label()` (docs updated 2026-12-01) | T18 |
| T05-R2, R-3 | work-breakdown.md T05 counts (754 weapons, 1,827 attacks, 134 stance entries); `DS:wiki` in research/findings | T41 (manager) |
| T05-R4 | keep `Mods/data.Sets` and `DefaultUpgrades` in the join (docs updated 2026-12-01) | T18 |
| T05-R6, R-8, R-9 | pipeline.md §3.2 npm URL, §3.3 lock format, §4.1 60 s limit | T41 (manager) |
| T10-1 | 09 §2.4 wording; optional UX fallback for an unmapped `w` or `e` | spec round; T34 |
| T11-1 … -6, -8 | server-api.md §1.2, §8.2, §10, §11, §12.1, §12.3 | T41 (manager) |
| T11-7 | server-api.md §11 `AppState::new` | T41 (manager) |

## 8. T13 requests (2026-12-02)

Rulings: `CONTRACTS.md` "2026-12-02 · Manager · Rulings on T13". The wave-1 rows above that named T13 are updated.

| Request | Item | Owner |
|---|---|---|
| R-T13-1 | the 299 scenario cases T13 could not run (TV-01 80, TV-02 71, TV-04 68, TV-05 58, TV-07 22), re-pointed to `pending = "T17v"` | T17v (after T17, T13b) |
| R-T13-2 | `GateAssign::Mean` folds switch gates only; stack gates and target predicates are the evaluators' (engine.md L39, §7.4 amended) | T15a |
| R-T13-3 | D-002 not reproduced by the compat profile for attacks with CO or the named multipliers | known gap: T17 (states it), T36 (gap class), T40 (decides) |
| R-T13-4 | D-104 limited to Neutralizer needs a `strengthType == "cyte"` marker | T19 (marker), T17 (reads it), T36 (until then) |
| R-T13-5 | `co_flat_excluded` row → `CoResolved.c_x` (04 E-4.3 row 36, OQ-442) | T19 |
| R-T13-6 | `target_vuln` group with a parameter type (`UnsupportedMechanic` at L2) | effect-smoke rule (T19 lists users) |
| R-T13-7 | zaw slam radius: no falloff while the evaluation is single-target at the epicentre (07 E-7.32) | precondition of any multi-target evaluation |
| T06 req 1 | `ElemOutcome.gated` (E-1.14), TV-01-28 | T13b |

## 9. T18 requests (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on T18".

| Request | Item | Owner |
|---|---|---|
| T18-R1 | Primary Compression as a curated transcription; conditional second values and Trumna's alt-fire not imported | done; known gaps: T20, T40 |
| T18-R3, R4, R9 | names from the wiki `Name`; join minimums measured on the pinned inputs; enemy slug of the wiki key | done (pipeline.md §5.1, testing.md §4, domain-model.md §2 amended) |
| T18-R6 | Toxin Cloud's per-parent CO (04 §2.14 rows 27-28) needs a model field | known gap; T40 |
| T18-R12, R15 | 07 E-7.1 tolerance 1e-5; 04 §2.6 against §2.14 (family-row CO ratios) | spec round |
| T18-R16 | `AttackFireOverride` field for T_ret; the Cedo glaive's 5 s | T19 (field), T20 (value) |
| — | Quassus Prime's heavy daggers (9-C path) | T22 |
| — | Helminth host abilities | T25 |
| — | compression radius of a direct impact attack (`compile/build.rs`, TV-04-15) | T15a |
| — | flaky timing test `fetch::tests::hosts_are_spaced_across_threads_and_clients` | T19 |

## 10. T30 and T31 requests (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on T30 and T31".

| Request | Item | Owner |
|---|---|---|
| T30-R1, T30-R10, T31-R10, T31-R11 | binding weapon-stats region; edits outside the Owns lines; mock composition | done |
| T30-R2, R7, R8, R9, T31-R9 | optional DTO fields (weakness and damage faction, riven trait sign, riven family, stance polarity, part DR) | T34 |
| T31-R6 | parity specs' `openBuild` with real codes on the server target | T34, T38 |

## 11. T14, T13b and T03d requests (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on T14 and T13b"; CONTRACTS.md "2026-12-02 · Manager · Rulings on T03d".

| Request | Item | Owner |
|---|---|---|
| R-T14-1, R-T14-2, R-T14-4, R-T14-5 | spawned-attack tick carrier; pick rank on `MechInst` for `counter_bonus`; crowd-control procs on schedule records; hashed ordinal table | T16 |
| R-T14-3, R-T13b-1, R-T13b-4 | Harmony detonation under external Heat; user uptime period; Uptime override outside `simulated` | spec round, then T13c (R-T13b-4) and T16 (R-T13b-1) |
| R-T14-6, R-T14-8, R-T13b-3 (files) | vector routing; breaking struct changes; T13b's edits of T06's files | done (approved; engine.md §2.1 and domain-model.md §12.2 amended) |
| R-T14-7, R-T13b-3 (dot-twice) | mod-only elemental sum for Xata's detonation; partial uptime on `dot = "twice"` groups under `simulated` | T13c |
| R-T13b-2 | `GateSet.elem_mixed`: consumers resolve element states with `Fixed` | T15a |
| — | Archon Continuity EV without the Encumber term ε_S (02 E-2.18); Melee Afflictions EV without "Frozen target: only Ragdoll" | known approximations; T40 |
| T03d-1, T03d-3 | fixture categories (Telos Boltace, Furis, Catchmoon); mock capacity heuristic | T17v; T35 |
| — | fixture-diff snapshot test pops the last mini item (breaks with every new pair) | T19 |

## 12. T19 and SF18 requests (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on T19 and SF18".

| Request | Item | Owner |
|---|---|---|
| T19-R1 … R7 | provisional choices (fire_mult sum inside the factor, description order, validators) | accepted |
| T19-R8 | placement of curated buffs, custom stats, sets and Incarnon families in the bundle; the fixture-diff snapshot test | T18b |
| T19-R9 | call sites of `target_strips` and `layered_pools(_with_aura)` | T15a (steady), T15b (windows) |
| T19-R10 | D-104 marker file in T29's directory; `MultSlot` 48 → 64 (`N_STATS` 332) | approved |
| SF18-R1, R2 | engine.md §14 04 row; pipeline.md §5.3 Condition Overload row | done (manager) |
| SF18-R3 | doc comment of `CoFlags::FLAT_EXCLUDED` | T13c |

## 13. Spec-round follow-ups for the running engine tasks (2026-12-02)

Source: the spec round on R-T14-3, R-T13b-1, R-T13b-4 and its tail (merged with T13c, 2911c11); CONTRACTS.md
"Rulings on T13c".

| Item | Owner |
|---|---|
| `ev/gates.rs`: split or fold class (u) switch gates in every T-02 mode (engine.md §7.4) | T15a (else T15b) |
| `mc/sim.rs`: M_tick(τ) for the Mecha and Vauban second dips; on/off processes only for the uptimes E-8.18 allows; the state at t = 0; TV-08-33's MC cases | T16 (else its follow-up) |

## 14. T18b, T20 and T22 requests (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on T18b, T20 and T22".

| Item | Owner |
|---|---|
| effect-smoke's 34 problems (T22-R4) and the other tool requests (T22-R2, R3, R5, R9, R10, R13; T20-R3, R4, R14, R17; T18b-R1, R3; the incarnon fixture) | T19b |
| spec, construct and legality requests (T20-R1, R5-R13, R15, R16; T22-R1, R6, R7, R8, R11) | one triage after T21, T24, T29 |
| `LoadoutPane.test.tsx` timeouts under load | T38 |
| Harkonar Scope (a weapon augment) | T29 |

## 15. T15a and T16 requests (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on T15a and T16"; triage `docs/project/inputs/engine-triage-T15a-T16.json`.

| Item | Owner |
|---|---|
| Bench targets (R-T15a-2, R-T16-1): Steady ≤ 1 µs on `Kernel::score`; MC and residual tuning | T15c; T37 |
| M_tick carrier (03 §9.4) and its EV side; R-T15a-3, 5, 8, 9, 10, 12 (b), (g); R-T16-2; EV class (u) switch test | T15b |
| M_tick MC side; R-T16-3 (`unless_status`); TV-08-33 MC cases and process tests; Kohm SC0 in MC | T16b |
| R-T15a-1, 6, 7, 12 (a, c, d, e, f); R-T16-4 | spec round wf_49292914-0e7 |
| R-T15a-4 (engine.md §7.1), R-T15a-11 (§8) | done (manager) |

## 16. T19b requests (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on T19b".

| Item | Owner |
|---|---|
| `SetSummary.status`, `SetView.status` | T34 (DTOs), T35 (badge) |
| effect-smoke for every item kind, target-class scenarios, override directories; Cedo override citations | T19c |
| bound buff values without an upstream reader with numbers (T18b-R1) | open, no owner until needed |


## 17. Spec round on the T15a and T16 requests (2026-12-02)

Three spec-converge runs (xhigh, approved) on the spec questions of the T15a/T16 triage (inputs:
`docs/project/inputs/spec-issues-T15a-T16.json`, `spec-tail-T15a-T16.json`, `spec-tail2-T15a-T16.json`). The open
count went 5 → 6 → 9, 9 → 6 → 3, 3 → 4 → 8: each round's new text opened finer edge cases. Manager ruling: stop the
loop. The revised 01, 02, 04, 06 and 08 land on `wip/T15b` with T15b's twins and code (they add TV-02-12 rows,
TV-04-52 to TV-04-56, TV-08-34, TV-08-35 and gap classes G-20 to G-25).

**Open spec items** (`docs/project/inputs/spec-open-after-T15a-T16-rounds.json`, each with a proposed fix): the next
spec round settles them after T15b merges, together with the curation spec questions. Until then T15b and T16b
implement the text as written; where an item shows the text has no rule for a case, they use the item's proposed fix
and record it as a request in CONTRACTS.md.

| Doc | Severity | Item |
|---|---|---|
| 04 | major | §5.4 E-4.21 Secondary Enervate per-unit rules: extra-hit and expiring-Blast units use no Enervate CC; child-instance units; EV mean CC over crit-rolling instances only (TV-04-56) |
| 08 | major | §5.10 E-8.15 restatement of E-4.21 with the same gaps; E-8.15b reset_on and Enervate |
| 03 | major | §9.8 the DoT seed of the event's Secondary Encumber proc on an extra hit (S_p = XH, no "+1"; UNVERIFIED) |
| 08 | minor | E-8.2 η, E-8.10 a_{s,j}, E-8.11, E-8.15 on_plain_hit: an extra hit's procs belong to its own instance, not its parent's |
| 04 | minor | E-4.9 on_plain_hit: a Xata's Whisper extra hit counts with probability 1 − Σ_s e_s,i under Secondary Encumber |
| 02 | minor | E-2.17 w_i' is conditional on i existing; 1 for i's parent and earlier siblings |
| 00 | minor | §4.2 "Live stacks": EV presence exact up to 08 A-6's derived-instance tie (G-6) |
| 08 | minor | E-8.16 draw keys of the duplicated extra hit of 04 E-4.15's bug path (`dup/xh/<source>/…`) |

Also for that round or T40: the 08 fixer named two EV approximations no request lists (ev/kernel.rs takes predicates
and outcome gates at their probability outside the direct damage: DoT seeds, extra hits, the tier law; `var_mean` takes
target-state variables at their marginal expectations): list them as gap classes or show they are exact.

**Code** (from the fixers' reports; the work-breakdown sections carry them): EV → T15b; MC and T14's
`mechanics/proc_on_event.rs` → T16b; the deviation flag's G-20 to G-25 → T17.

| Item | Owner |
|---|---|
| the validator row "Layer scope on draw inputs" (pipeline.md §7; 02 §4.8, EC-02-91) in `wfd-datagen check` | next datagen tools task after T19c |
| `data/curated/weapon_arcane/secondary/cascadia_flare.toml`: `hit_unit = shot` (04 OQ-445); `conjunction_voltage.toml`: drop the "by analogy" note (the timer is now sourced) | curation triage (T21's files) |
| wiki pins for W:Conjunction_Voltage and W:Primary_Blight in `research/tools/wiki-pins.tsv` | curation triage |
| pre-existing, seen by the rounds: Gotva/Sagek misses not consuming; the MC `ExtraHit` early return; the 04 §3.2 Double Tap `reset_on` form | T16b (MC), T15b (EV), next spec round (04) |

## 18. Curation requests T20-T25 and T29 (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on the curation batches T20-T25 and T29" (triage
`docs/project/inputs/curation-triage-T20-T29.json`).

| Item | Owner |
|---|---|
| 34 requests as 27 spec questions (04 17, 06 3, 05 2, 09 2, 00 2, domain-model 1); common builds: Conclave-exclusive mods (T21-R3), Battacor's passive (T20-R6) | next spec round, after T15b merges |
| effect-smoke set members, augments, N_MECH superset, per-kind counts; validators; curated CLI | T19d |
| burst delay, reload-triggered attacks, `unsupported` role, inspiration `p.l` unit (an imported +50 % absolute SC becomes +5,000 %), squadmate augment warning | T18c |
| Primary Compression at L2 (common builds), slide flag, aura strength, rank curves, element param, mproj mode, typed target_vuln, ParamHelper | T13d |
| data fixes and the encodings the above enable | T29b |
| T17 skips feeder and unsupported attacks in its attack lists | T17 (add to its section when T15b's branch has merged) |
| W:Enemy_Body_Parts reader (T29-R2), Exodia zaw attacks (T23-R8) | later data batch |

## 19. T19c, T26, T26b, T27 and T28 requests (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on T19c, T26, T26b, T27 and T28" (triage
`docs/project/inputs/curation-triage-T26-T28.json`).

| Item | Owner |
|---|---|
| 26 requests as 14 spec questions; critical: the melee Incarnon form state (T28-R1: every melee form bonus applies nowhere today); major: missing 04 §5.12 rows for conditional Incarnon lines, "With Melee Weapon Equipped" | next spec round, after T15b merges |
| family files in `curate render`/`rebind` (T26-R2), auto-patch refusal for changed ignored tokens (T26b-R2), `bind_scale` (T26b-R3) | T19d, else the next tools follow-up |
| `incarnon_form` role on form-only melee projectiles (T28-R2) | derive follow-up after the spec round |
| Torid form ΣMS multiplier registry row (T26-R10) | T13d, else the next constructs follow-up |
| stale notes, 39 wiki pins | T29b |

## 20. Spec round B (2026-12-02)

Round A (00, 05, 07, 09; `wip/spec-A`, 91518b5; result `docs/project/inputs/spec-A-result.json` on that branch) settled
the melee Incarnon form (toggle T-44, 07 E-7.46), Conclave-exclusive mods (09 E-9.7a), 05 body-part rules, T-18 without
`covenant`, and 07's M_as, g⁺ and stance-exempt flat X⁰. Round B runs on `wip/spec-B` (the dev branch after T15b, with
round A merged): the 8 open items of §17, round A's 8 handoffs (01 §4.7 X⁰, 04 E-4.6 X⁰, 04 `form_scope` and the melee
form rows, 04 §5.3 Conclave marks, 04 OQ-421, 02 T-18 references, 08 toggle range, 07 D-710 split), and the remaining
spec questions of §18 and §19 (49 items, 31 on 04). Both rounds land with their implementing tasks: T-44 needs
spec-sync's TOGGLE_MAP and the scenario field; TV-07-32 and the extended TV-07-01/04/25 and TV-05-32 need twins.

Result (2026-12-02): round B ran three rounds (54, 16, 14 open issues, wf_dc10fd3f-003; commit 24d9278) and a tail pass
on the 14 (wf_64a957e0-ced; 04122a3) whose recheck found none open. Results: `spec-B-result.json` and
`spec-B-tail-result.json` on `wip/spec-B`. New constructs: trigger ids `External(label)`, `on_full_burst_hit`,
`target_undamaged`; effect fields `form_scope`, `value_cap`, `uses_own_trigger`, `duration = none`; flag
`stance_exempt`; registry rows `beam_length_flat`, `beam_length_pct`, `str_exalted_add`; mult group `battacor_charges`;
the Flensing Spikes Σ_add term; HitFilter `Bodyshot` (`cc_final_mul` multiplies). Twins needed: new TV-01-40, TV-02-27,
TV-03-42, TV-04-57, TV-05-44, TV-06-46, TV-08-36, TV-08-37; changed TV-02-10, -12, -26, TV-04-23, -56, TV-07-04 (plus
round A's). For a later curation triage (round 2's recheck): melee Incarnon lines in the cached pages with no 04 row:
Furax attack speed per enemy within 6 m (L67) and slide-attack CDM 4x (L106), Dual Ichor Neutral combo final move
(L65), initial-combo lines of Ceramic Dagger (L48), Hate (L57) and Sibear (L81), "On First Attack With Primary
Equipped" CDM on Ceramic Dagger (L87) and Sibear (L93). Next: an impact analysis maps rounds A and B onto the code and
the implementing tasks.

## 21. T19d, T13d and T18c requests (2026-12-02)

Rulings: CONTRACTS.md "2026-12-02 · Manager · Rulings on T19d, T13d and T18c".

| Item | Owner |
|---|---|
| Wild Frenzy, Higasa Serration; un-ignore `smoke_full_run_has_no_problems` | T29b (after the spec round's granted-attack rule) |
| slide gate in EV and MC, parity test, remove the L2 guard (R-T13d-1) | T16b |
| effect-smoke probes for the new forms (R-T13d-3); `report.json` 06 §6.4 list (T18c-R6) | next tools follow-up |
| radius carrier for Primary Compression's aimed radius (R-T13d-4) | next constructs follow-up |
| receiver-side aura factor (R-T13d-5); SEMI class of reload-triggered attacks (T18c-R5) | next spec round (after round B) |
| Synth Charge ×3 through the engine (T18c-R3) | T17v |
