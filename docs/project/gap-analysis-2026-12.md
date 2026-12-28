Status: draft (gap analysis, 2026-12-28)

# Gap analysis of the ticket set

Question: if every ticket of [`ticket-plan.md`](ticket-plan.md) were closed, would the project be complete? Complete means: a user installs one
binary, picks a weapon, mods, arcanes, a warframe and an enemy, gets numbers that agree with the game as the wiki describes it, has an optimizer
that finds good builds and a UI the owner is happy with, and the project can be kept right as the game changes.

**Answer: no.** The set covers the calculation, the data build and the screens as planned in November. It does not cover the owner's UI decision, an
installable release for the owner's computer, a check on real data for each weapon class, any fixing after the final audit, several weapon groups that
no audit looked at, or keeping up with the game. 22 gaps follow: sections 2 and 3. Nothing here is decided; the manager decides what becomes a ticket.

Contents: 1 How I looked · 2 Overview of the gaps · 3 The gaps · 4 The manager's list · 5 Nice to have · 6 Checked and covered ·
7 Not decided · 8 Questions for the owner · 9 Order and what to change in existing drafts

---

## 1. How I looked

- **Plan.** `ticket-plan.md`, `continuation.md`, `decisions.md`, `manager-log.md` and `work-breakdown.md` in full. The plan was being edited while I read
  it: the version is commit `6b2fa49` plus the then uncommitted SPEC-00b.
- **Drafts.** The Goal, Scope and Work of the implementation drafts (T01d to T58), and in full or in large part SPEC-04g, 04h, 06c, 10, 98a, 99a, 99c, DES-4 to DES-7, OPEN-1,
  OPEN-2, HUMAN-1 and HUMAN-2. The other SPEC drafts and DES-1 to DES-3 only by keyword. "No draft" below means a keyword search over all 111 drafts in the scratch folder.
- **Documents.** `pipeline.md` in full; the relevant sections of `overview.md`, `frontend.md`, `server-api.md`, `testing.md`, `optimizer.md`; the outlines of 00 to 10; 00 §1.2,
  §1.3, §4.5, §8; the register §1, §4 and single rows; section 1 and the open points of the audit and round-two files.
- **Directions.** The user's walk from installing to a game patch for each weapon class; scope items and outputs of the spec; what the research left out;
  how anyone knows that the numbers are right; the life of the project; acceptance checks that depend on something no ticket makes.
- **Counts** marked "script" come from throwaway scripts with simple text rules. They show the size of a gap, not an exact number.

The spec still says "Update 45"; nothing here depends on my own knowledge of the game.

---

## 2. Overview of the gaps

Effort: low, medium, high as in the plan. "Owner" says whether he must decide something before the ticket can start. New keys continue the plan's.

| Id | Gap | Proposed tickets (effort) | Owner first? | When |
|---|---|---|---|---|
| GAP-01 | Open questions of the spec were never checked against the wiki rule | SPEC-11a, 11b, 11c (high) | no | before SPEC-98a to 98c |
| GAP-02 | Kitguns and zaws were audited by nobody | RES-2 (high) | no | now; before SPEC-98 |
| GAP-03 | Companion robotic weapons: one paragraph of rules, no audit | RES-3 (medium) | no | now; before SPEC-98 |
| GAP-04 | Augments and weapon-specific mods were only screened by keyword | RES-4 (medium) | no | now; before SPEC-98 |
| GAP-05 | The testers' notes have no cross-check and no place | RES-5 (medium) | no | now; before SPEC-98 |
| GAP-06 | Liches, Sisters and Technocyte Codas cannot be chosen as enemies | RES-6 (medium) | no | before T29 |
| GAP-07 | Items stay `draft` or `unmodelled` and nobody picks them up | SPEC-12 (medium), T63 (high) | no | SPEC-12 before SPEC-98; T63 after curation |
| GAP-08 | The UI direction has no ticket, and T12 can start without it | HUMAN-3, DES-8 (medium), T59 (medium) | **yes** (the mockup) | before T12 |
| GAP-09 | Game art: source, fetch, cache and rules for tests | T60 (medium), part of DES-8 | **yes** (terms, GAP-21) | before T30 |
| GAP-10 | Error, empty and first-run states are not described or tested | no new ticket: DES-8, T12, T30, T31, T38 | no | with DES-8 |
| GAP-11 | The finished app is never run on real data for each weapon class | T61 (medium) | no | after T38 |
| GAP-12 | Nothing shows that the optimizer finds good builds on real items | T62 (high) | no | after T34 |
| GAP-13 | The accuracy audit reports errors and no ticket fixes them; late in-game results have no path | T64 (high) | no | after T40 |
| GAP-14 | The owner never gets to try and accept the app | HUMAN-4, HUMAN-5 | **yes** (his tickets) | before T38; before the release |
| GAP-15 | No continuous integration; nightly and cross-platform checks have no owner | OPS-2 (medium), OPS-3 (medium) | no | OPS-2 right after T01d |
| GAP-16 | The default branch is a November branch; links in 30 drafts lead nowhere | OPS-1 (low) | **yes** (repository setting) | now |
| GAP-17 | The script that runs implementation tasks does not fit tickets | OPS-4 (medium) | no | before wave 0 |
| GAP-18 | No way to notice that the game or a source changed, and no procedure for it | OPS-5 (medium), OPS-6 (medium), SPEC-14 (high) | no | OPS-5 now; SPEC-14 before DES-1 |
| GAP-19 | No installable release: binaries for one platform only, nothing published | OPS-7 (medium) | **yes** (HUMAN-2 point 6.3, platforms) | after T39 |
| GAP-20 | No documentation for users or contributors | DOC-1 (medium), DOC-2 (medium) | no | with the release |
| GAP-21 | Terms: Digital Extremes' content, the project's own licence, notices for what is already public | RES-1 (medium), OPS-8 (low), HUMAN-2 extended | **yes** (after RES-1) | now |
| GAP-22 | Scope exclusions that agents made, one with an outdated reason | question to the owner; SPEC-15 (high) if he says yes | **yes** | before SPEC-98 |

One more ticket belongs to GAP-01 to GAP-06: **SPEC-13** (high) writes the results of RES-2 to RES-6 into the spec. Research without such a ticket is how the leads of GAP-05 came
to be parked.

In total 30 agent tickets (10 high, 18 medium, 2 low; SPEC-15 is one of the high ones and depends on the owner) and 3 for the owner. The manager may merge some; see 9.3.

---

## 3. The gaps

### 3.1 The numbers: spec and research

**GAP-01 The spec's open questions were never checked against the wiki rule**

- **Missing.** Documents 00 to 09 have 314 rows in their open-question tables, about 260 of them open; 184 of these are named in no in-game test, no register row and no draft (script;
  by document 00 to 09: 21, 17, 21, 21, 12, 30, 19, 20, 2, 21). They were written in November, before the owner's rules that the wiki has the final say and that recent tested sheets count.
  `open-items.md` §5 says what to do: "first check whether the wiki answers them". Nobody does.
- **Why completion needs it.** Each row is a default that may contradict a page. Examples: OQ-719 (slam, slide and wind-up of zaws), OQ-617 (kitgun loaders), OQ-526 (enemies
  without a record), OQ-901 (rounding of mod drain), OQ-714 (a stance field that is ignored).
- **Evidence.** `ticket-plan.md` §3.2 sends "the `OQ-` items" to HUMAN-1, but HUMAN-1 only runs the tests that exist, and the list names 23 question ids. Each topic ticket (SPEC-01 to SPEC-09)
  treats the questions of its own clusters and those that cite a patch number. SPEC-99a and 99c rule out "new research"; SPEC-99c only checks that ids are defined.
- **Documents.** 00 to 09 (question tables and the rules behind them), the in-game test list.
- **Tickets.** SPEC-11a "Check the open questions of 00 to 03 against the wiki", SPEC-11b (04 to 06), SPEC-11c (07 to 09). Each question gets one of: answered by the wiki or a tested sheet (correct
  the rule, close), testable (write the test), changes no result, or unanswerable (stays, with the size of its effect). Owner files: the question tables and the rules concerned; test sessions of their own.
  Blocked by the last ticket of each document (11a: SPEC-00b, 01, 02, 03; 11b: SPEC-04a to 04i, 05, 06c; 11c: SPEC-07c, 08, 09), 11b and 11c also by SPEC-13. Blocks SPEC-98a to 98c. **High**: a wrong answer ships as a wrong number.
- **Owner first:** no.

**GAP-02 Kitguns and zaws were audited by nobody**

- **Missing.** Every audit left them out: "kitgun, zaw and companion attack data" (direct pipeline), "Zaw parts beyond checking that no `WindUp` field exists" (melee). Two guides that the wiki's
  Kitgun page cites (a kitgun comparison, a kitgun and zaw guide) are unread (community sheets §11). In the spec the additive loader model is UNVERIFIED (`06` §11.1), and the zaw slam,
  heavy slam and wind-up are our own synthesis (`07` §9.9, OQ-719).
- **Why.** Both are in scope (00 §1.2), a user builds them from parts, and the only thing found so far by accident was a critical error (AC-09).
- **Evidence.** SPEC-06c (AC-09, AC-198) covers the explosion of two chambers and gilding; SPEC-10 three Compression rows; T13 implements the assembly as written; T18 compares it with 1,200 combinations from
  the same wiki module, which cannot find a wrong model. T40 names a kitgun but no zaw.
- **Documents.** `06` §11.1, `07` §9.9, `09` §2.2, `04` (Pax, Residual, Exodia arcanes), tables 9-A and 9-C.
- **Ticket.** RES-2 "Audit kitguns and zaws part by part". Owner file: `research/findings/round3-kitgun-zaw.md`. No blocker. One researcher and one verifier, as in December. **High.** Organise it by chamber and strike.
- **Owner first:** no.

**GAP-03 Companion robotic weapons**

- **Missing.** `06` §11.4 is one paragraph ("the rules of sections 5-10 unchanged"). `07` says nothing about robotic weapons, although some are melee: Deconstructor, Akaten, Batoten and Lacerten have
  no stance slot (`09` §2.2), so it is undefined which combo, speed and multiplier they use. The behaviour rule for their projectiles is a guess (R6). The module now has 25 robotic and hound records
  (script), `09` counts 24; the new one, Stena-Zix, is named in one audit and not in the spec.
- **Why.** The spec declares them in scope, and the user can pick one.
- **Evidence.** T29 curates their mods and T56 their behaviour records, both from rules that do not exist. No draft names a robotic melee weapon.
- **Documents.** `06` §11.4, `07` §4 and §8, `09` §2.2 and §3.
- **Ticket.** RES-3 "Work out the rules for companion robotic weapons". Owner file: `research/findings/round3-companion-weapons.md`. No blocker. **Medium.**
- **Owner first:** no. Operator amps are out of scope (00 §1.3), so they need no research; see GAP-22.

**GAP-04 Augments and weapon-specific mods**

- **Missing.** Ranged and Incarnon research left augments out, and November found conditional lines "in `Module:Mods/data`" by their wording. Script over that module: 74 weapon augments, of which 10 with a
  damage-related word are named neither in the spec nor in any finding (among them Bhisaj-Bal, Efficient Beams, Spontaneous Singularity, Amalgam Javlok Magazine Warp); 227 ability augments, 64 likewise.
  Most of the 64 do not touch weapons, but some may (Spectral Spirit: "100% chance for weapons and abilities to apply Doom"; Elemental Sandstorm). How weapon-specific mods act on Incarnon forms was read for two mods only
  (Incarnon catalogue, open point 9).
- **Why.** A missed conditional line gives no bonus; a missed exception (the augment changes how the weapon fires) gives a wrong number.
- **Evidence.** T29 curates weapon augments, T24 warframe mods, T25 buffs. Plain stat lines come in automatically (T19). But the drafts take buckets from `04`, forbid spec changes, and leave what `04` lacks
  `unmodelled`. AC-32 adds six rows. No draft screens the rest.
- **Documents.** `04` §5.3, §5.6, §5.7, §5.12; `06` §4.3.
- **Ticket.** RES-4 "Read every augment and weapon-specific mod for its effect on weapon damage". Owner file: `research/findings/round3-augments.md`, one row per mod, "no effect on weapon damage" included.
  No blocker. **Medium.**
- **Owner first:** no.

**GAP-05 The testers' notes**

- **Missing.** `research/findings/round2-2026-12-sheet-notes.md` is a draft of one pass. The register, the design and the drafts do not use it (only OPEN-2, for file ids). State of its leads:

| Lead | State today |
|---|---|
| Clouds and pulses hit the attached target twice per tick, once without CO (Alternox, Mutalist Cernos, Torid, Pox) | **nowhere**: `04` D5 has one tick; no register row, no test. Doubles cloud damage if it still holds |
| Angstrum: every rocket is multiplied by the number loaded | **half**: NF-1 and EC-06-44 record that a full charge fires the whole magazine; the multiplier is nowhere |
| Zylok pair, base of the blast | **known as a conflict** (AC-65, flagged). The notes add formulas that show how the wiki's row mixes two weapons, which could settle it |
| Exalted Blade waves | **covered** in the main (AC-196, AC-156; SPEC-04i, 07c). New is only that the sheet's percentages are "not properly representative" |
| Charged shots deal twice the listed damage even at the smallest charge (Miter, Ballistica Prime, Epitaph, Staticor) | **nowhere** beside OQ-607 |
| Full-magazine throw of Javlok: +360 explosion damage | **not found** in `04` or `06` |
| Finishers: stealth 4x for Desert Wind and Valkyr's Talons; gunblade finisher bases | **not found** beside the finisher rows of AC-193 |
| Which Ferrox hit takes CO; Scourge, Acceltra, Opticor, Despair, Castanas | agree with the register and add evidence |

- **Ticket.** RES-5 "Cross-check the testers' cell notes and place each lead". Owner files: the notes file (status), `research/test-cases/in-game-tests-2026-12.md` (tests for the first two leads), new register rows
  AC-199 and up. No blocker; needs the five cached files (OPEN-2 rebuilds them). **Medium.** SPEC-13 puts the results into the spec.
- **Owner first:** no.

**GAP-06 Enemies that the data does not have**

- **Missing.** Kuva Lich, Sister of Parvos, Technocyte Coda, their Thralls and Hounds, and Skittergirl have no record in the wiki modules (`05` OQ-526, EC-05-73). `05` §4.4 and §4.5 hold rules for
  them that "attach to nothing". The two factions of Update 45 have no body parts in the modules (dot-enemy audit §1), so their weak points are missing.
- **Why.** The user cannot choose them, and the optimizer cannot aim at them.
- **Evidence.** T29 writes overrides for enemies that exist; the pipeline takes enemies from the wiki modules only (`pipeline.md` §5.1). No draft names OQ-526.
- **Documents.** `05` §4.1, §4.4, §4.5, §6; `pipeline.md` §5.1 and §6.1 (a place for hand-written enemies).
- **Ticket.** RES-6 "Collect base values for enemies without a module record". Owner file: `research/findings/round3-enemies.md`. T29 then writes the records. No blocker. **Medium.** What no source gives stays out and is
  listed; the enemy overrides of T58 let a user type values until then.
- **Owner first:** no.

**GAP-07 Items that stay `draft` or `unmodelled`**

- **Missing.** Two holes.
  (a) Five constructs of the effect language have no test vector in the spec (overview R-2), and the validator keeps every item that uses one at `draft` "until the spec adds the vector". T26 and T28 therefore leave perks such as
  Phenmor's at `draft`. No spec ticket adds the vectors.
  (b) The ten curation drafts (T20 to T29) say: if an item needs a construct that the language lacks, "leave it `unmodelled`" and name it in the closing comment. Nobody reads those comments. The Incarnon
  catalogue has 36 perk rows marked "not covered anywhere", such as instant reload by chance, set heavy efficiency or combo gain on a pickup; SPEC-04h gives them rows and rules, not constructs.
- **Why.** An unmodelled item counts for nothing in the result and is left out of the optimizer (AD-23).
- **Documents.** `04` §15, `02` §9, `domain-model.md` §11 and §17, `engine.md` §2.1, `CONTRACTS.md`.
- **Tickets.** SPEC-12 "Add test vectors for the effect constructs that have none". Owner: new vectors in `04` §15 (and `02`). Blocked by SPEC-04h, 04i. Blocks SPEC-98b. **Medium.**
  T63 "Model the items that curation had to leave out": collect them from the coverage report and the closing comments, add the missing constructs with spec text and vector, curate the items. Owner:
  `crates/wfd-model/src/{effect,mechanic}.rs`, `crates/wfd-engine/src/mechanics/**`, the item files. Blocked by T17, T20 to T29, T52 to T56. Blocks T40. **High.** It ends with a list for the owner of what stays out and why.
- **Owner first:** no.

### 3.2 The interface

**GAP-08 The UI direction**

- **Missing.** The owner wants a modern version of the game's mod screen. `frontend.md` §3 (three panes), §4 (component tree) and §10 (visual direction, "calm, dark instrument panel", "No DE artwork or branding beyond item icons")
  say something else. DES-4 updates that document for the behaviour panel only. T12 (tokens, shell, primitives) waits for T42 and nothing else, so it would build the November design.
- **Evidence.** No draft mentions a mod card or the game's mod screen. The owner's request has no row in `decisions.md` §1 either (2026-12-28).
- **Documents.** `frontend.md` §2 to §5, §10 to §12; `decisions.md` §1; DES-7's sections of T12, T30, T31, T35, T57, T58.
- **Tickets.**
  - **HUMAN-3** "Approve the look of the interface": the owner sees the mockup and `ui-direction.md`, and answers its open choices. Blocks DES-8.
  - **DES-8** "Apply the UI direction to the architecture documents". Owner: `frontend.md`, the art parts of `pipeline.md` (§3.1, §3.2, §10) and `server-api.md` (§10). It also adds the
    sections of T59 and T60 to `work-breakdown.md`. Blocked by DES-7 (which waits for DES-2, DES-4 and DES-5) and HUMAN-3. Blocks T12. **Medium.** It must not block DES-7 or T01d: a late answer on the look then holds up only the frontend.
  - **T59** "Build the mod card and slot components": card with frame by rarity, rank, polarity, drain, set and Riven form; a compact form; a form without art; keyboard, focus and text contrast on top of art. Owner: `frontend/src/design/modcard/**`.
    Blocked by T12, DES-8. Blocks T30, T35. **Medium.** Without it the grid, picker, optimizer results and build comparison would each draw their own.
  - Drafts to change: 9.2.
- **Owner first:** yes, HUMAN-3.

**GAP-09 Game art**

- **Missing.** Three holes.
  (a) *Source.* The design covers item pictures from the Public Export (`textureLocation`). The parts of a mod card (frames, rank line, polarity backers) are not there: the wiki's page `Mod_Assets` says they come from the companion app or the Twitch extension.
  No document says where we fetch them, at which revision, or what happens if they disappear.
  (b) *When.* The manager told the owner that art is fetched when the game data is built and kept in a local cache. `pipeline.md` §10 and `server-api.md` §10 say: by the installed program, on first use, into its data folder. If art is
  only on the build machine and neither committed nor put into the binary, **an installed copy has none**. The program has to fetch it on the user's computer, or the art is published with the binary.
  (c) *Leaks into the public repository.* T38 commits screenshots (`frontend/e2e/__screenshots__/`), T12 commits mocks, a README wants pictures. All must be made without game art, or the terms must allow it.
- **Evidence.** T11 and T34 build a proxy for one picture per item. No draft names frames, polarity symbols or a rule for screenshots.
- **Ticket.** T60 "Fetch, cache and serve the game art". Owner: new `crates/wfd-datagen/src/art/**` (list of art files with source and hash), `crates/wfd-server/src/routes/img.rs` (taken from T34). One switch turns art off; without network the app shows our
  own drawn cards. Tests: no request to a host off the list; no art file in `git ls-files`; none in the release binary unless the owner allows it. Blocked by T05, T11, DES-8. **Medium.**
- **Owner first:** yes: the terms (GAP-21).

**GAP-10 Errors, empty states and the first run**

- **Missing.** `frontend.md` has an `EmptyState` primitive and maps API errors to messages. It does not say what the user sees when he opens the app for the first time, when the server has been closed while the
  page is open, when a calculation fails (500 `api.internal`), when a saved build no longer decodes, or when art or a refresh cannot reach the network.
- **Evidence.** No draft of T12, T30, T31, T35 or T38 has a check for one of these; the tests cover server errors on the API side only (`testing.md` §7).
- **Ticket.** None of its own. DES-8 describes the states; T12 builds the "server not reachable" banner and the page for an unexpected error; T30 the first run; T31 the failed calculation; T38 tests all.
- **Owner first:** no.

### 3.3 Knowing that it is right

**GAP-11 The app is never run on real data for each class**

- **Missing.** The browser tests run on the mini fixture bundle, also in T38 (`testing.md` §8: `--bundle <mini bundle>`). The release smoke test calculates one Braton Prime. T18 compares records by hand for six classes, T40 compares the two evaluators on
  twelve; both leave out companion weapons, T40 also zaws and arch-guns. Nobody takes a kitgun, a zaw, a stance weapon or an arch-gun through picking, modding, calculating, optimizing and sharing with the real data.
- **Why.** Class-specific faults (a zaw without a combo table, an arch-gun without mods in the picker, an item without a name) only show there.
- **Ticket.** T61 "Run the finished app on the real data for one weapon of every class": rifle, shotgun, sniper, bow, beam, launcher, speargun, pistol, kitgun (primary, secondary), stance melee, glaive, gunblade, zaw, exalted ranged and melee,
  Incarnon form, arch-gun (both records), robotic weapon. For each: pick, fill the slots, calculate, short optimizer run, share code there and back; no unexpected warning, no zero, time within budget. A command that calculates **every** weapon of
  the bundle once and lists panics, zeros and NaN belongs to it. Owner: `frontend/e2e/real/**`, `xtask/src/weapon_sweep.rs`. Blocked by T38, T18, T20 to T29, T53 to T56. Blocks T39. **Medium.** T40 step 5 gets zaw, arch-gun, gunblade and robotic weapon.
- **Owner first:** no.

**GAP-12 The optimizer on real items**

- **Missing.** T32 and T33 prove exactness on small random problems and run fixtures. The only check on real weapons was the comparison with the inspiration, which was rightly removed; nothing replaced it. T40 does not mention the optimizer's results.
- **Why.** The proof holds for the eight main slots in a given context. Arcanes, stance, Incarnon perks, shards and frame mods are searched by a heuristic, whose quality on the real pool nobody measures. Wrong effect records also show here first: an optimizer
  picks the item that is ten times too strong.
- **Ticket.** T62 "Check the optimizer on real weapons". About 15 weapons of different classes: (a) full enumeration on reduced real pools, same best build; (b) long search with many random starts against the normal search, gap reported; (c) read each best
  build: every item belongs there, no item with a suspicious share of the damage; (d) time on a normal computer. Owner: `crates/wfd-opt/tests/real_pool.rs`, `research/findings/optimizer-check.md`. Blocked by T34, T20 to T29, T53 to T56. Blocks T39. **High.**
- **Owner first:** no.

**GAP-13 After the audit**

- **Missing.** T40 classifies every disagreement, "proposes" spec changes, fixes only small errors and "reports a larger one". The next and last ticket is T41, documents only, "no code". So the errors that the audit finds stay in the product. The same holds for HUMAN-1:
  "An agent does that from your results", but T40 uses only the results that exist when it starts, and no ticket takes the later ones. In general, 39 implementation drafts ask for findings in the closing comment; only the spec tickets have a
  collector (SPEC-98a to 99c).
- **Ticket.** T64 "Fix what the accuracy audit and the closing comments report": spec, records and code, each fix with its case as a regression test, then `accuracy-audit --check` again. Owner: any file that a finding names, recorded in `CONTRACTS.md`. Blocked by T40, T61, T62. Blocks T41 and the
  release. **High.** Later in-game results: a short procedure in OPS-6 (result line, case, spec row, record, release), used each time.
- **Owner first:** no.

**GAP-14 The owner's own acceptance**

- **Missing.** Completion includes "a UI the owner is happy with". No ticket shows him the running app before the end; `continuation.md` §5 ends with a report.
- **Tickets.** HUMAN-4 "Try the screens": when T30, T31 and T59 work against mocks, because changes are cheap then. Blocked by T30, T31. Blocks T38, which freezes the screenshots.
  HUMAN-5 "Try the app": with a trial build for his own computer from T39's build job. Two or three builds he knows well are the best test of the numbers. Blocked by T39, T64. Blocks OPS-7. His remarks become tickets.
- **Owner first:** they are his.

### 3.4 The life of the project

**GAP-15 Continuous integration**

- **Missing.** There is no `.github` folder. `testing.md` relies on it throughout: §10 gates, "1,000 runs in PR CI, 10,000 nightly", property tests with 10,000 cases nightly, and in §2.3 "the CI matrix (Linux, macOS, Windows) produces equal hashes", the only test of invariant AD-19
  across platforms. The ownership map gives none of this to a task. No draft mentions a nightly run, macOS, Windows or a `.github` file; T38 only makes `cargo xtask ci` pass locally.
- **Why.** Around 100 merges by agents, each checked only by the agent's own report. `continuation.md` §7 records an overstated claim already.
- **Tickets.** OPS-2 "Run the checks on GitHub for every push": `.github/workflows/ci.yml`, calling `cargo xtask ci`; caches; frontend part once T12 is in. Blocked by T01d (until then the tests fail as expected) and OPS-1. **Medium.**
  OPS-3 "Add the nightly and cross-platform checks": `.github/workflows/nightly.yml`, `crates/wfd-engine/tests/cross_platform.rs`. Blocked by OPS-2, T17, T37. **Medium.**
- **Owner first:** no, but workflows must be allowed for the repository.

**GAP-16 The default branch**

- **Missing.** The default branch on GitHub is `claude/tender-planck-bpibcq` at `8cda591`, the November head (`git ls-remote`, 2026-12-28). The work is on `claude/loving-hypatia-6ftbc6`; there is no `main`. `docs/project/decisions.md` and `ticket-plan.md` do not
  exist on the default branch, and 30 spec drafts link to `../blob/HEAD/docs/project/decisions.md`: a dead link in each issue. Anyone who opens the repository sees the November state. GitHub runs scheduled workflows and closes issues by commit message
  only from the default branch.
- **Ticket.** OPS-1 "Bring the default branch up to date": fast-forward (the November head is an ancestor of the work), agree on a permanent name such as `main`, say in `continuation.md` how branches of sessions are merged. **Low.** Do it before the first ticket starts.
- **Owner first:** yes, a repository setting; one question.

**GAP-17 Running the tickets**

- **Missing.** `impl-phase.js` has the November branch as a constant, reads tasks from `work-breakdown.md`, does not read issues, does not fit SPEC, DES and research tickets, and names no model. `spec-converge.js` runs every agent at xhigh. `ticket-drafts.js` holds the keys and the
  temporary folder of 2026-12-28, before SPEC-98 and SPEC-99 were split. `continuation.md` §6 describes all this and nobody repairs it. The drafts of the tickets exist only in a temporary folder and as issues.
- **Ticket.** OPS-4 "Make one script that runs a list of issues": arguments branch, trailer and issue numbers; reads the issue, its effort and blockers; implement, review, fix, merge; closes the issue, removes `blocked` where due, saves the closing comment. Move `ticket-drafts.js` to
  `archive/`. Owner: `tools/orchestration/**`, `continuation.md` §6. No blocker. **Medium.** The owner's own skill for working through tickets may already do this: check it first, then the ticket may shrink to the archive move.
- **Owner first:** no.

**GAP-18 Keeping up with the game**

- **Missing.** Three things.
  (a) *Noticing.* The app's data check (T34, T35) and the watched sentences (T49) notice changed **data** and changed **weapon pages**. Nobody watches the rule pages the spec cites (`W:Damage/…`, `W:Melee`, …), patch notes or the spreadsheets. The spec
  fell one update behind in six weeks, and wiki tables changed on the day of the audit.
  (b) *Acting.* `pipeline.md` §9.1 regenerates data. No procedure leads from a patch note to spec, records, tests and a release.
  (c) *Now.* The spec work itself will take time. `continuation.md` §5 says "before starting a new phase, check whether the game has moved", but no ticket does, and T01d freezes interfaces from that spec.
- **Refresh in an installed copy** is planned (T34, T35, T44, T49, DES-5) and is not a gap. Its limit: curated effects, behaviour records and rules are built into the binary, so a new mod stays `unmodelled` and a changed rule stays old until a new release. That makes the release routine (GAP-19) part of keeping up.
- **Tickets.**
  - **OPS-5** "Report which rules a wiki, module, sheet or patch change touches": a script over the manifest of OPEN-2 that compares revisions, the module and export versions, the hotfix list and the sheet hashes, and prints for each change the spec sections and records that cite it. Owner: `research/tools/watch/**`. Blocked by
    OPEN-2. **Medium.** Run it by schedule once OPS-1 and OPS-2 are done.
  - **OPS-6** "Write the procedure for a game update and for a new test result": owner `docs/project/game-update.md`, a reusable form of `damage-audit-research.js` with version, dates and output file as arguments. Blocked by OPS-5. **Medium.**
  - **SPEC-14** "Check the spec against the current game before the code follows it": run both; correct what changed since Hotfix 45.0.5.1. Owner: `docs/mechanics/**`. Blocked by SPEC-99c, OPS-5. Blocks DES-1. **High.** Repeat before T40 and before the release, as a step in OPS-7.
- **Owner first:** no.

**GAP-19 An installable release**

- **Missing.** T39 builds on the machine it runs on, gives "the build command or job" for the other platforms, and publishes nothing. The agents run on Linux. So no ticket produces a program that anyone, the owner included, can install on Windows or macOS. No version
  scheme, changelog, checksums or upgrade test (does an older data folder survive a newer binary?).
- **Evidence.** T39 "Out of scope: Publishing"; HUMAN-2 point 6.3 asks whether the file may be given to others, and no ticket follows a "yes".
- **Ticket.** OPS-7 "Build, check and publish a release for each platform": `.github/workflows/release.yml`, `CHANGELOG.md`, upgrade test. Blocked by T39, T64, OPS-2, OPS-8, DOC-1, HUMAN-2, HUMAN-5. **Medium.** Files built by a public repository's
  workflow can be downloaded by others, so even a test build needs the answer to 6.3; if it is "no", the ticket becomes instructions for building on one's own computer.
- **Owner first:** yes: 6.3, and which platforms count.

**GAP-20 Documentation for users and contributors**

- **Missing.** There is no README in the root of a public repository. No ticket writes one: T41 brings architecture and data documents in line, and the About page (T35) "links to our docs", which do not exist for users.
- **Tickets.** DOC-1 "Write the README and the user guide": what it is, install and first start (with the system's warning about unsigned programs), a first build, how to read the results (window, burst, sustained, arsenal value), what the marks and evidence levels mean, optimizer,
  data refresh, where files are stored, how to report a wrong number. Owner: `README.md`, `docs/guide/**`. Blocked by T38. **Medium.** DOC-2 "Write the contributor guide": setup, commands, how to curate an item or a behaviour record, how to change a rule, sources and evidence.
  Owner: `CONTRIBUTING.md`, `data/curated/README.md`. Blocked by T19, T49. **Medium.**
- **Owner first:** no.

**GAP-21 Terms, licences and notices**

- **Missing.** HUMAN-2 covers the licence of wiki-derived **data**. Open beside it:
  (a) Digital Extremes' terms: for mod art and card frames, and for numbers and texts of the Public Export, whose licence is "none stated" (`pipeline.md` §1). The wiki's licensing page says that its licence "does not grant rights to third-party intellectual property". The manager promised the owner a summary.
  (b) The project's own licence: `Cargo.toml` says `UNLICENSED`, there is no `LICENSE`. Whether that fits files under a share-alike licence is part of the question.
  (c) What is already public: the fixtures and the tables in `docs/` and `research/` that come from the wiki carry no notice in the root. The wiki changed its licence on 2025-01-31 (before: CC BY-SA 3.0), which matters for pinned old revisions.
  (d) T03b and T03c commit wiki-derived tables without waiting for HUMAN-2, as HUMAN-2 itself points out. They are not `blocked` by it.
  (e) The licences of the libraries in the binary, fonts included: T39 says "NOTICE and licences next to the binary", without a tool or a check.
- **Tickets.** RES-1 "Summarise the terms that apply to game art, game data and our own code": sources with date, plain language, options, no legal advice. Owner: `docs/project/terms.md`. No blocker. **Medium.** Its questions go into HUMAN-2 before the owner answers it, so that he decides once.
  OPS-8 "Add the licence and notice files": `LICENSE`, `NOTICE.md`, the field in `Cargo.toml`, a check of dependency licences. Blocked by HUMAN-2. **Low.**
- **Owner first:** yes, after RES-1.

**GAP-22 Scope exclusions made by agents**

- **Missing.** 00 §1.3 excludes things that no decision of the owner mentions: archmelee, the two exalted weapons of Necramechs, operator amps, damage to several enemies, and flat damage added after the base mods (Ballistic Battery, Volt's passive, Energy Channel). The reason for the last one was that "no stage
  can express" it. Since then Secondary Dauntless got such a stage (`after_damage_mods`, BP-08), and SPEC-01 closes OQ-120 "for this source" only.
- **Why.** The flat additions raise the damage of ordinary weapons on one target, which is what the app promises. The single-target limit decides which builds the optimizer calls best for explosive weapons.
- **Ticket.** Ask first. If the owner wants the flat additions: SPEC-15 "Give flat damage after the base mods a rule" (`01` §4.6, `04` §3 and §5; **high**; blocked by SPEC-01, SPEC-04c; blocks SPEC-98a, 98b). The others would be larger; I recommend leaving them out for the first release and saying so in the user guide.
- **Owner first:** yes.

### 3.5 SPEC-13, the ticket that lands the research

"SPEC-13: Write the third research round into the spec." Owner: the sections that RES-2 to RES-6 name, and their register rows. Blocked by RES-2 to RES-6 and by the last ticket of `04`, `05`, `06`
and `07`. Blocks SPEC-11b, SPEC-11c (they edit the same documents afterwards) and SPEC-98a to 98c. **High.**

---

## 4. The manager's list

| Item | Result |
|---|---|
| 1 UI direction | **Confirmed, larger than listed.** T12 can start before the design exists; a shared mod card needs its own ticket; the art plan told to the owner does not work for an installed copy; card frames are not in the planned source; screenshots would carry art into the repository (GAP-08 to GAP-10). |
| 2 Kitgun and zaw parts | **Confirmed** (GAP-02). |
| 2 CO on melee per single hit and on finishers | **Already covered:** AC-192, AC-193 in SPEC-04i, data in T03c, engine in T13. Left open: whether the stance values still hold after Update 35.5; the test list says that it has no usable test. |
| 2 Arch-guns in space | **Mostly covered:** AC-63 in SPEC-04b, records in T56, shown as `inferred`. The missing piece is a test: the list tests arch-guns on foot only. SPEC-11b can add one. |
| 2 Amps | **Not a gap:** out of scope by 00 §1.3. Only the owner can change that (GAP-22). |
| 2 Companion weapons | **Confirmed** for robotic weapons (GAP-03). Beast claws are out of scope. |
| 2 Augments | **Corrected:** curation has tickets (T24, T25, T29) and simple lines import themselves; what is missing is the complete reading behind them (GAP-04). |
| 2 Open points of the research files | Most went into the register or the test list. The rest is GAP-01 to GAP-07 and section 7. |
| 3 Sheet notes | **Confirmed, but half of the leads have a place** (table in GAP-05). New are the double tick of clouds, the factor per Angstrum rocket and three smaller ones. |
| 4 Keeping up | **Confirmed** for noticing and acting. **Refreshing an installed copy is ticketed**, with the limit described in GAP-18. |
| 5 Plumbing | **Confirmed.** The default branch is worse than "behind": 30 drafts link to a file it lacks (GAP-16). Of the scripts of 2026-12-28 only `ticket-drafts.js` holds ticket keys; the others hold dates and versions. |
| 6 Terms | **Confirmed and extended** by the project's own licence, notices for what is already public, and the two tickets that do not wait for the answer (GAP-21). |

---

## 5. Nice to have

Not needed for completion. No ticket proposed unless the owner asks.

- **Named saved builds.** The app keeps the last build; everything else is a share code that the user stores himself. If the mockup shows build slots as the game does, this becomes part of GAP-08.
- **A hint that a newer version exists.** Today the app promises no network request that the user did not start.
- **A link to the wiki page** on each item and mark.
- **Signed programs** for Windows and macOS (costs money).
- **A second language.** The text layer is there.
- **Watching the two videos** cited by the CO page, and the forum thread on the Tenet Detron.

---

## 6. Checked and covered

| What | Ticket |
|---|---|
| Rifle, shotgun, bow, beam and launcher loadout and schedule | T08a, T13, T20, T30, T53 |
| Gauges, recalls, falling spools, full Incarnon cycle | T46; form perks T26 to T28 |
| Melee weapon with stance, combos, heavy attacks, slams | T08b, T47, T22, T30, T55 |
| Glaives, gunblades, shield throws | SPEC-07b, SPEC-07c, T08b, T47 |
| Exalted weapons and Ability Strength | SPEC-01, SPEC-07c, T13, T22, T24, T56 |
| Arch-gun mods, two arcane slots, both records | T04, T29, T56 |
| CO per attack, with reading, date and override | SPEC-04a, 04b, 04i, T44, T45, T49 to T51, T53 to T57 |
| Primary Compression | SPEC-04c, SPEC-10, T44, T50 |
| Rivens: values, legality, editor, search | SPEC-04c, SPEC-09, T04, T30, T33 |
| Buffs, debuffs, armor strips, player and target state | SPEC-04e, T25, T52, T58 |
| Enemy choice, Eximus, Steel Path, overguard, overrides | SPEC-05, T07, T29, T31, T58 |
| Status effects, the three combined types of Update 45 | SPEC-03, T14 |
| Outputs of 00 §4.5: DPS forms, series, breakdown, stacks, uptime, crit tiers, per shot and magazine, TTK, deviation flag | T15a to T17, T31 |
| The value to compare with the arsenal | SPEC-08 (AC-184), DES-4, T31 |
| Explaining a number | T17 (probes), T31 (drawer) |
| Toggles T-01 to T-44 | SPEC-00, T01d, T03b, T31, T58 |
| Recomputing vectors, wiki examples, sheet readings as cases | T09, T40 |
| Agreement of the two evaluators | T17, T40 |
| Effect smoke run that curation tickets may skip | T40 step 1 |
| Speed | T37 (engine, optimizer), T51 (alternatives) |
| Keyboard, screen reader, contrast, zoom | T12, T30, T57, T58, T38; the new look needs the same checks (DES-8, T59) |
| Share codes, also after an item vanished | T10, T30, T38 |
| Data refresh in the app, rollback, changed wiki tables | T34, T35, T44, DES-5 |
| Known bugs older than the newest hotfix, changed page sentences | T49 |
| Local safety (loopback only, foreign origins, size limits) | T11 |
| Notice of the data licence in data, bundle and About page | T18, T35, T39 |
| Rebuilding the reference material | OPEN-2 |
| Removing the inspiration from spec, documents and code | SPEC-00b and the spec tickets, DES-1 to DES-7, T01d |

Two dependencies that looked wrong are handled: `effect-smoke` needs T17, which does not block the curation tickets (the drafts say so, T40 runs it again); T09's `pending` marks are cleared by T17.

---

## 7. Not decided

1. **How many of the 184 unplaced open questions matter.** I did not read them one by one. Some change nothing. GAP-01 starts by sorting them.
2. **Whether the double tick of clouds still holds.** One tester, April 2023. Under R-G it would count until proven false, which would double the cloud damage of four weapon families on the attached target. The cross-check has to say whether a cell note counts as a tested result.
3. **Which of the 64 ability augments touch weapon damage.** I read only the short descriptions of about 25.
4. **What Digital Extremes' terms say.** Not read; RES-1.
5. **Whether GitHub workflows may run here** and whether the session's token may add workflow files. Not tried.
6. **Whether the owner's ticket skill replaces OPS-4.** I did not open it.
7. **Whether the tickets are the right size.** T38 is a likely bottleneck: five spec files, all screens, repairs, and the first full `cargo xtask ci`.
8. **What the UI direction will ask for.** `ui-direction.md` did not exist yet. If it changes the panes, T30 and T31 may need new drafts, not edits.
9. **Not read:** the readings behind the findings, the archived scripts, the merged Rust code beyond file names, `domain-model.md` and `engine.md` beyond their outlines and single sections, most SPEC drafts in full, the GitHub issues themselves (I worked from the drafts).

---

## 8. Questions for the owner

1. **Look of the app** (GAP-08): do you approve the mockup? Needed before any frontend ticket starts.
2. **Game art** (GAP-09, GAP-21): with the summary of the terms in hand, may the installed program download mod art from Digital Extremes' servers and card frames from the wiki when it first runs, and keep them on the user's computer? It is not committed and not packed into the program. Off by default, on by default, or a
   question at first start?
3. **Licence of our own code** (GAP-21): under which licence, if any, may others use it? Today none is given.
4. **Passing the program on** (GAP-19, HUMAN-2 point 6.3): do you want releases that others can download, or is it for you alone? Which systems must work: Windows, macOS, Linux?
5. **Default branch** (GAP-16): may the current work become the default branch, with a permanent name such as `main`?
6. **Scope** (GAP-22): are these fine to leave out of the first release: archmelee, Necramech exalted weapons, operator amps, damage to groups of enemies? And should flat bonuses such as Ballistic Battery be added now?
7. **Trying it out** (GAP-14): can you look at it twice, at the first working screens and before the release, with two or three builds whose damage you know?

Question 5 can be answered at once; 2 to 4 belong into HUMAN-2 when RES-1 is done.

---

## 9. Order and changes to existing drafts

### 9.1 What to do first

1. **Now, beside SPEC-00:** OPS-1, OPS-4, RES-1 to RES-6 (they own only research files), OPEN-2 then OPS-5. Give HUMAN-2 the results of RES-1.
2. **Before SPEC-98a to 98c:** SPEC-13, SPEC-11a to 11c, SPEC-12, and SPEC-15 if wanted.
3. **Before DES-1:** SPEC-14.
4. **Before T12:** HUMAN-3, DES-8. **After T01d:** OPS-2.
5. **Late:** T62 after T34, T61 after T38, T63 after curation, then T40, T64, T41; HUMAN-5, OPS-7.

### 9.2 Drafts that must change

| Draft | Change |
|---|---|
| T12 | blocked by DES-8 too; tokens and shell from the new `frontend.md`; the "server not reachable" and unexpected-error states |
| T30, T31, T35, T57, T58 | use the card and slot components of T59; layout from the new `frontend.md`; T30 also the first run |
| T34 | gives `routes/img.rs` to T60 |
| T38 | blocked by HUMAN-4; screenshots without game art; tests for the states of GAP-10 |
| T39 | the smoke test checks that no game art is in the binary unless allowed; list of dependency licences |
| T40 | blocked by T63 too; step 5 also covers zaw, arch-gun, gunblade and robotic weapon |
| T41 | blocked by T64 |
| T29 | records for the enemies of RES-6 |
| T03b, T03c | wait for HUMAN-2, or the manager states that they need not |
| SPEC-98a to 98c | blocked by SPEC-11a to 11c, SPEC-12, SPEC-13 |
| DES-1 | blocked by SPEC-14 |
| DES-7 | sections and owners for T61 to T64 and the OPS tickets that touch code (T59 and T60 come with DES-8) |
| HUMAN-1 | names the procedure of OPS-6 for later results |
| HUMAN-2 | the questions 2 to 4 of section 8 |
| 30 drafts with `blob/HEAD` | nothing, once OPS-1 is done |

`decisions.md` §1 needs a row for the UI decision and one for the use of game art.

### 9.3 If fewer tickets are wanted

RES-3 can join RES-2, and RES-6 can become a step of T29. OPS-3 can wait for the release. DOC-2 can follow the first release if nobody else contributes yet. OPS-5 and OPS-6 can be one ticket. **I would not drop** GAP-01, GAP-08, GAP-11, GAP-12, GAP-13, GAP-18 (c) and GAP-19: without them the
set can be finished while the product is wrong, not what the owner asked for, or not installable.
