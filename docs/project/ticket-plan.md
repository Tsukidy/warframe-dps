Status: living (project management; ticket plan of 2026-12-28, rescoped the same day, see section 7)

# Ticket plan

The full set of GitHub issues that takes warframe-dps from its state on 2026-12-28 to completion. Other agents write the
issue bodies from this plan; a later agent creates the issues and fills the "Issue" column here and the "Ticket" column of
the register (section 2 there).

Contents: 1 How to read the plan · 2 Tickets · 3 Clusters per spec ticket and coverage of the other inputs ·
4 Dependency roots · 5 Notes for the ticket writers · 6 Changes after review · 7 Changes after the owner's decision

---

## 1. How to read the plan

**Order.** Correct the spec (00 first, then 01 to 09, then a recheck), apply it to the architecture documents, update the
work breakdown, sync the code contracts (T01d), finish wave 0, then run waves 1 to 4. A ticket starts when every ticket in
its "Blocked by" column is closed; direct blockers only are listed.

**Keys.** `SPEC-nn` corrects the spec. `DES-n` applies the design and the corrected spec to the architecture and pipeline
documents. `OPEN-n` is an open item that is not a task. `T..` is a work-breakdown task; T42 to T58 are new. `HUMAN-n` needs a
person.

**Short names.**

| Short name | Document |
|---|---|
| `00` … `10` | `docs/mechanics/<nn>-*.md` |
| REG | `docs/mechanics/audit-2026-12-register.md` (AC and NF ids) |
| DSG | `docs/mechanics/10-behaviour-profiles-and-overrides.md` (BP, SI, BI ids) |
| WB | `docs/architecture/work-breakdown.md` |
| OI | `docs/project/open-items.md` |

**Sources column.** "primary:" lists the clusters that the ticket corrects and closes. "check:" lists the clusters that touch
the sections a ticket implements or edits: its agent confirms that they are closed and follows the corrected text.

**Labels.**

- `ready-for-agent`: every ticket an agent can do. `needs-human`: the two tickets that need a person.
- `blocked`: in addition, while any blocker is open.
- One of `documentation` (spec and document work), `enhancement` (implementation) or `bug` (fixes to merged work).

**When a ticket closes, whoever closes it removes `blocked` from every ticket whose blockers are now all closed.** An agent
picks only tickets that are `ready-for-agent` and not `blocked`.

**Effort.** Every ticket states its level. Low: mechanical work with one obvious result. Medium: clear scope, the ticket says
what to build and how to tell it is done. High: work where being wrong is likely or costly. Xhigh: only tasks the owner
approved for it (`manager-log.md` §2) that also have a named risk (section 5.6). Never max.

**Ticket template.**

```
## Goal
## Context          (what exists; the exact files and sections to read, and what not to read)
## Scope            (Owns: the files or sections this ticket may edit. Out of scope: ...)
## Work             (numbered, concrete steps)
## Acceptance       (the exact commands or checks that show it is done)
## Dependencies     (Blocked by: ... Blocks: ...)
## Effort           (Opus, <level>: the reason in a few words)
## Sources          (register cluster ids, design sections, task id)
```

---

## 2. Tickets

"Tail rows" are the rows of the edge-case, open-question and test-vector sections that belong to the ticket's own clusters. The
decision table of each document (section "Inspiration differences" until SPEC-99c renames it) belongs to one ticket: the only one
of its document, or SPEC-04c, SPEC-06b and SPEC-07b.

### 2.1 Spec

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| SPEC-00 | SPEC-00: Move the master document to Hotfix 45.0.5.1 | `ready-for-agent`, `documentation` | high | `00-overview.md` | — | primary: AC-01, AC-131, AC-132, AC-133, AC-139; DSG §8 `00-overview.md` items 1-7; DSG §6.1-§6.4, §9.2 (T-44, T-02 exceptions); owner decision of 2026-12-28 (section 7) | #1 |
| SPEC-01 | SPEC-01: Correct damage composition for Update 45 | `ready-for-agent`, `blocked`, `documentation` | high | `01-damage-composition.md` | SPEC-00 | primary: AC-02, AC-05, AC-12, AC-21, AC-30, AC-34, AC-35, AC-55, AC-112, AC-118; DSG §8 `01` | #2 |
| SPEC-02 | SPEC-02: Correct crit, headshot, status chance and multishot rules | `ready-for-agent`, `blocked`, `documentation` | high | `02-crit-status-multishot.md` | SPEC-00 | primary: AC-29, AC-56, AC-57, AC-58, AC-87, AC-89, AC-117, AC-119, AC-146, AC-161, NF-5; DSG §8 `02` | #3 |
| SPEC-03 | SPEC-03: Add the new statuses and correct the DoT formula | `ready-for-agent`, `blocked`, `documentation` | high | `03-status-effects.md` | SPEC-00 | primary: AC-03, AC-18, AC-20, AC-121, AC-123, AC-127; DSG §8 `03` | #4 |
| SPEC-04a | SPEC-04a: Correct the CO rules and the wrong catalogue rows | `ready-for-agent`, `blocked`, `documentation` | high | `04` §2.1-§2.10, §2.12, §2.13; in §2.14 the column text and rows 11, 14, 82, 114, 148, 165, 166; tail rows of its clusters | SPEC-00 | primary: AC-59, AC-60, AC-62, AC-64, AC-65, AC-67, AC-113, AC-114, AC-116; DSG §8 `04` items 1-3 | #5 |
| SPEC-04b | SPEC-04b: Complete the CO attack catalogue | `ready-for-agent`, `blocked`, `documentation` | medium | `04` §2.11 and every other row of §2.14; tail rows of its clusters | SPEC-04a | primary: AC-61, AC-63, AC-66, AC-68, AC-69, AC-115; DSG §3.4 (table of CO hand records) | #6 |
| SPEC-04c | SPEC-04c: Correct buckets, Strength, compression, rivens and sets | `ready-for-agent`, `blocked`, `documentation` | high | `04` §1, §3, §4, §7-§10, new §5.14 (Strength sources), §13 except D-057, D-422 and D-423; tail rows of its clusters | SPEC-00 | primary: AC-06, AC-07, AC-13, AC-42, AC-52, AC-93, AC-130, AC-134, AC-164, AC-169; DSG §8 `04` items 4-7 | #7 |
| SPEC-04d | SPEC-04d: Update the weapon mod and arcane catalogue | `ready-for-agent`, `blocked`, `documentation` | high | `04` §5.1-§5.5; tail rows of its clusters | SPEC-04c | primary: AC-26, AC-27, AC-28, AC-32, AC-37, AC-38, AC-39, AC-40, AC-165, AC-166, AC-167, AC-168, NF-4 | #8 |
| SPEC-04e | SPEC-04e: Update the ability buff and debuff catalogue | `ready-for-agent`, `blocked`, `documentation` | medium | `04` §5.6-§5.11; tail rows of its clusters | SPEC-04c | primary: AC-43, AC-44, AC-48, AC-49, AC-50, AC-51, AC-129, AC-135, AC-136, AC-140, AC-141, NF-10; DSG §8 `04` item 8 (debuff reach, BI-04); DSG §5 | #9 |
| SPEC-04f | SPEC-04f: Correct extra hits and add the damage echo | `ready-for-agent`, `blocked`, `documentation` | high | `04` §6; tail rows of its clusters | SPEC-04c | primary: AC-46, AC-47, AC-53, AC-54, AC-138, AC-143; DSG §8 `04` item 8 (magazine element, BI-03); BI-05 | #10 |
| SPEC-04g | SPEC-04g: Catalogue the weapon passives | `ready-for-agent`, `blocked`, `documentation` | medium | `04` §5.12, weapon passives; tail rows of its clusters | SPEC-04c | primary: AC-08, AC-102, AC-150, NF-3; DSG BP-28, §3.7 | #11 |
| SPEC-04h | SPEC-04h: Catalogue the Incarnon perks | `ready-for-agent`, `blocked`, `documentation` | medium | `04` §5.12, Incarnon perks, and §5.13; tail rows of its clusters | SPEC-04g | primary: AC-33, AC-36, AC-170 | #12 |
| SPEC-05 | SPEC-05: Correct the enemy side for Update 45 | `ready-for-agent`, `blocked`, `documentation` | high | `05-enemies.md` | SPEC-00 | primary: AC-04, AC-11, AC-14, AC-15, AC-16, AC-17, AC-122, AC-124, AC-125, AC-126, AC-128; DSG §8 `05`; OQ-1011 | #13 |
| SPEC-06a | SPEC-06a: Correct ranged fields, timing stats and ramps | `ready-for-agent`, `blocked`, `documentation` | high | `06` §1-§5, §7, §8, §10; tail rows of its clusters | SPEC-00 | primary: AC-23, AC-24, AC-71, AC-76, AC-77, AC-78, AC-79, AC-80, AC-81, AC-91, AC-159, AC-160, AC-162, AC-163; DSG §8 `06` (§5.9, §7.1, §7.3) | #14 |
| SPEC-06b | SPEC-06b: Correct ranged schedules, children and weapon families | `ready-for-agent`, `blocked`, `documentation` | high | `06` §6, §9, §11, §12, §14; tail rows of its clusters | SPEC-06a | primary: AC-09, AC-70, AC-72, AC-73, AC-74, AC-75, AC-82, AC-83, AC-84, AC-85, AC-86, AC-88, AC-90, AC-92, AC-145, AC-158, NF-1, NF-2, NF-6; DSG §8 `06` (§6.6, §6.7, §9.2, recall class) | #15 |
| SPEC-07a | SPEC-07a: Correct melee combo, timing, instances and heavies | `ready-for-agent`, `blocked`, `documentation` | high | `07` §1-§8, §9.1; tail rows of its clusters | SPEC-00 | primary: AC-10, AC-45, AC-94, AC-98, AC-99, AC-100, AC-104, AC-105, AC-108, AC-147, AC-148, AC-149, AC-152, AC-155; DSG §8 `07` (E-7.20, E-7.13, §6.10, §7.1, §8.1) | #16 |
| SPEC-07b | SPEC-07b: Correct the melee weapon families and table 9-C | `ready-for-agent`, `blocked`, `documentation` | high | `07` §9.2-§9.11, §10, §12; tail rows of its clusters | SPEC-07a | primary: AC-95, AC-96, AC-97, AC-101, AC-103, AC-106, AC-107, AC-109, AC-110, AC-111, AC-142, AC-151, AC-153, AC-154, AC-156, AC-157, NF-7, NF-8, NF-9; DSG §8 `07` (§9.7, §9.10) | #17 |
| SPEC-08 | SPEC-08: Add health rounding and the alternatives output | `ready-for-agent`, `blocked`, `documentation` | medium | `08-evaluation-and-outputs.md` | SPEC-00 | primary: AC-19; DSG §8 `08`; DSG §9.2 first point | #18 |
| SPEC-09 | SPEC-09: Correct the build rules for Update 45 | `ready-for-agent`, `blocked`, `documentation` | medium | `09-build-rules.md` | SPEC-00 | primary: AC-25, AC-31, AC-41, AC-120, AC-137; DSG §8 `09` | #19 |
| SPEC-10 | SPEC-10: Settle the open points of the behaviour design | `ready-for-agent`, `blocked`, `documentation` | medium | `10-behaviour-profiles-and-overrides.md`; `research/test-cases/in-game-tests-2026-12.md` (new tests only) | SPEC-01, SPEC-02, SPEC-04b, SPEC-04d, SPEC-04e, SPEC-04f, SPEC-06b, SPEC-07b | DSG Review notes "Not settled" points 2-5; DSG §9.2; OQ-1003, OQ-1004 (Vinquibus), OQ-1013, OQ-1014; REG §4.1 row 2 | #20 |
| SPEC-20a | SPEC-20a: Re-check inspiration rows of 01, 02, 03 and 05 on v5.07 | `documentation` | medium | `00` §4.6, §5.1 and the §5.2 rows of topics 01, 02, 03, 05; "Inspiration differences" of `01`, `02`, `03`, `05`; `03` §13 (inspiration text) | — | AC-22; C-17 of T01c (D-028) moved to SPEC-00 and SPEC-03 | #22 (closed, out of scope) |
| SPEC-20b | SPEC-20b: Re-check inspiration rows of 04 and 06-09 on v5.07 | `documentation` | medium | the other §5.2 rows of `00`; "Inspiration differences" of `04`, `06`, `07`, `08`, `09`; `08` §8.8, §11 | — | second half of AC-22 | #23 (closed, out of scope) |
| SPEC-21a | SPEC-21a: Re-anchor the JS citations of 00, 01 and 02 | `documentation` | medium | `JS L` citations of `00`, `01`, `02` outside the sections of SPEC-20a and SPEC-20b; the `JS` key in `00` §0.2 | — | citations against bundle v5.07 | #24 (closed, out of scope) |
| SPEC-21b | SPEC-21b: Re-anchor the JS citations of 03, 04 and 05 | `documentation` | medium | `JS L` citations of `03`, `04`, `05` outside the sections of SPEC-20a and SPEC-20b | — | citations against bundle v5.07 | #25 (closed, out of scope) |
| SPEC-21c | SPEC-21c: Re-anchor the JS citations of 06-09 and architecture | `documentation` | medium | `JS L` citations of `06`, `07`, `08`, `09`, `optimizer.md`, `overview.md` outside the sections of SPEC-20b | — | citations against bundle v5.07 | #26 (closed, out of scope) |
| SPEC-98a | SPEC-98a: Check the multi-document clusters in documents 00 to 03 | `ready-for-agent`, `blocked`, `documentation` | high | `00`, `01`, `02`, `03` (corrections only); session 16 of the in-game test list | SPEC-03, SPEC-04h, SPEC-05, SPEC-08, SPEC-09, SPEC-10 | the clusters with a follow-up part in these documents (3.1); REG §2.2 | #27 |
| SPEC-98b | SPEC-98b: Check the multi-document clusters in document 04 | `ready-for-agent`, `blocked`, `documentation` | high | `04` (corrections only); session 17 of the in-game test list | SPEC-03, SPEC-04h, SPEC-05, SPEC-08, SPEC-09, SPEC-10 | the clusters with a follow-up part in these documents (3.1); REG §2.2 | #28 |
| SPEC-98c | SPEC-98c: Check the multi-document clusters in documents 05 to 10 | `ready-for-agent`, `blocked`, `documentation` | high | `05` to `10` (corrections only); session 18 of the in-game test list | SPEC-03, SPEC-04h, SPEC-05, SPEC-08, SPEC-09, SPEC-10 | the clusters with a follow-up part in these documents (3.1); REG §2.2 | #29 |
| SPEC-99a | SPEC-99a: Recheck documents 00 to 04 | `ready-for-agent`, `blocked`, `documentation` | high | `00` to `04` (corrections only) | SPEC-98a, SPEC-98b, SPEC-98c | OI §5 (last converge round); `00` §7.2; `tools/orchestration/spec-converge.js`; DSG against `00`-`04` | #30 |
| SPEC-99b | SPEC-99b: Recheck documents 05 to 10 | `ready-for-agent`, `blocked`, `documentation` | high | `05` to `10` (corrections only) | SPEC-98a, SPEC-98b, SPEC-98c | OI §5 (last converge round); `00` §7.2; `tools/orchestration/spec-converge.js`; DSG against `05`-`09` | #31 |
| SPEC-99c | SPEC-99c: Check all identifiers and close the audit register | `ready-for-agent`, `blocked`, `documentation` | high | any file of `docs/mechanics/` (corrections only); the register (first line, rows closed); the count in the in-game test list | SPEC-99a, SPEC-99b | reports of SPEC-98a to SPEC-99b; REG §2, §2.3; `00` §1.1 (note "Outdated baseline") | #32 |

### 2.2 Design application and architecture

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| DES-1 | DES-1: Apply the design and Update 45 to the domain model | `ready-for-agent`, `blocked`, `documentation` | medium | `docs/architecture/domain-model.md` | SPEC-99c, OPEN-1 | DSG §8 `domain-model.md` items 1-6; check: AC-01, AC-02, AC-03, AC-04, AC-07, AC-10, AC-12, AC-15, AC-30, AC-42, AC-43, AC-52, AC-59, AC-91, AC-131, AC-132; owner decision of 2026-12-28 (section 7) | #34 |
| DES-2 | DES-2: Apply the design to the server API | `ready-for-agent`, `blocked`, `documentation` | medium | `docs/architecture/server-api.md` | DES-1 | DSG §8 `server-api.md`; check: AC-59; owner decision of 2026-12-28 (section 7) | #35 |
| DES-3 | DES-3: Apply the design to the engine and optimizer documents | `ready-for-agent`, `blocked`, `documentation` | medium | `docs/architecture/engine.md`, `optimizer.md` | DES-1 | DSG §8 `engine.md`, `optimizer.md`; check: AC-17, AC-19; owner decision of 2026-12-28 (section 7) | #36 |
| DES-4 | DES-4: Apply the design to the frontend document | `ready-for-agent`, `blocked`, `documentation` | medium | `docs/architecture/frontend.md` | DES-2 | DSG §8 `frontend.md`; DSG §7; check: AC-59; owner decision of 2026-12-28 (section 7) | #37 |
| DES-5 | DES-5: Apply the design and data rules to the pipeline document | `ready-for-agent`, `blocked`, `documentation` | medium | `docs/data/pipeline.md` | DES-1 | primary: AC-144; DSG §8 `pipeline.md`; check: AC-01, AC-03, AC-04, AC-08, AC-09, AC-16, AC-23, AC-60, AC-63, AC-112, AC-115, AC-120, AC-126, AC-128, AC-153; owner decision of 2026-12-28 (section 7) | #38 |
| DES-6 | DES-6: Apply the design to the testing and overview documents | `ready-for-agent`, `blocked`, `documentation` | medium | `docs/architecture/testing.md`, `overview.md` | DES-1 | DSG §8 `testing.md`; ruling of OPEN-1 on C-22; owner decision of 2026-12-28 (section 7) | #39 |
| DES-7 | DES-7: Update the work breakdown and add tasks T42 to T58 | `ready-for-agent`, `blocked`, `documentation` | medium | `docs/architecture/work-breakdown.md` | DES-2, DES-3, DES-4, DES-5, DES-6 | DSG §8 `work-breakdown.md`; section 5.3 of this plan; OI §1 (doc-check names, C-18), OI §3 item 15; check: AC-01, AC-23, AC-33; owner decision of 2026-12-28 (section 7) | #40 |

### 2.3 Open items

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| OPEN-1 | OPEN-1: Rule on the waiting contract requests | `ready-for-agent`, `documentation` | medium | `CONTRACTS.md` | — | OI §2: T01c C-17 to C-22, T01b C-17 to C-21 and C-23 to C-25 (renumbered); C-4 and C-12 stay with T01d | #33 |
| OPEN-2 | OPEN-2: Build the research/external rebuild script | `ready-for-agent`, `enhancement` | medium | `research/tools/**`, `research/README.md`; section 4 step 3 of `docs/project/continuation.md`; OI §6 | — | OI §6; `research/external/STATUS.md`; `tools/orchestration/archive/external-rebuild-kit.js`; owner decision of 2026-12-28 (section 7) | #21 |

### 2.4 Wave 0

T03, T03b and T03c are wave 1 in WB. They stand here because the contract review T43 must see their files.

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T01d | T01d: Sync the model types to the corrected spec | `ready-for-agent`, `blocked`, `enhancement` | high | WB T01d "Owns"; `xtask/src/spec_sync.rs`, `xtask/src/lint_engine.rs`, two command rows of `xtask/src/main.rs` | DES-7, OPEN-1 | T01d; OI §1, §2 (C-4, C-12), §4 (T01c lint list); check: AC-01, AC-02, AC-03, AC-04, AC-07, AC-10, AC-11, AC-12, AC-15, AC-20, AC-30, AC-42, AC-53, AC-59, AC-64, AC-73, AC-91, AC-130, AC-131, AC-132, AC-133, AC-139; owner decision of 2026-12-28 (section 7) | #41 |
| T42 | T42: Add behaviour and scenario-state contract types | `ready-for-agent`, `blocked`, `enhancement` | medium | new `crates/wfd-model/src/behaviour.rs`; `crates/wfd-model/src/{build,scenario,enemy,frame,rules,curated}.rs` and `src/{api,message}/**`; the generated TypeScript and schema files | T01d | new; DSG §8 `domain-model.md` items 1-6, `server-api.md`, row T01d; check: AC-43, AC-52, AC-59, AC-131 | #42 |
| T02a | T02a: Build the engine skeleton and internal contracts | `ready-for-agent`, `blocked`, `enhancement` | high | WB §8 row T02a | T42 | T02a; check: AC-02, AC-03, AC-45, AC-46, AC-47, AC-54, AC-59, AC-64, AC-73, AC-100 | #43 |
| T02b | T02b: Build the data and build-code skeletons | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T02b | T42 | T02b | #44 |
| T02c | T02c: Build the datagen skeleton | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T02c | T42 | T02c; check: AC-23, AC-60, AC-115, AC-144 | #45 |
| T02d | T02d: Build the optimizer and server skeletons | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T02d | T42, T02a, T02b | T02d | #46 |
| T03 | T03: Fix the review issues of the mini fixtures | `ready-for-agent`, `blocked`, `bug` | high | `data/fixtures/**`, `crates/wfd-model/tests/fixtures.rs` | T01d | T03 (review fixes); OI §3 items 1-15, §4 (T03); check: AC-01, AC-03, AC-04, AC-05, AC-06, AC-20, AC-57 | #47 |
| T03b | T03b: Write the rule tables | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T03b; new `data/curated/rules/behaviour_fields.toml` | T42 | T03b; DSG §8 row T03b; check: AC-04, AC-06, AC-07, AC-10, AC-12, AC-15, AC-21, AC-28, AC-29, AC-31, AC-36, AC-42, AC-43, AC-50, AC-53, AC-58, AC-59, AC-66, AC-73, AC-75, AC-83, AC-91, AC-93, AC-120, AC-124, AC-125, AC-128, AC-130, AC-131, AC-132, AC-133, AC-137, AC-139, AC-140, AC-144, AC-161 | #48 |
| T03c | T03c: Write the melee hand tables | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T03c | T01d | T03c; check: AC-35, AC-66, AC-67, AC-93, AC-96, AC-97, AC-98, AC-100, AC-101, AC-109, AC-110, AC-111, AC-142, AC-147, AC-151, AC-152, AC-155, NF-7, NF-8 | #49 |
| T43 | T43: Review the whole contract before wave 1 | `ready-for-agent`, `blocked`, `enhancement` | high | corrections in files of T01d, T42, T02a-T02d, T03, T03b, T03c, recorded in `CONTRACTS.md` | T02a, T02b, T02c, T02d, T03, T03b, T03c | new; continuation.md §5 step 3 | #50 |

### 2.5 Wave 1

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T04 | T04: Implement game data loading and build legality | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T04 | T43 | T04; check: AC-05, AC-06, AC-07, AC-13, AC-25, AC-31, AC-32, AC-33, AC-39, AC-41, AC-43, AC-103, AC-105, AC-120, AC-136, AC-137, AC-144, AC-166, NF-4 | #51 |
| T05 | T05: Fetch and parse the game data sources | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T05 | T43 | T05; DSG §8 row T05 (pages move to T44); check: AC-01, AC-23, AC-24, AC-128, AC-162 | #52 |
| T06 | T06: Implement engine compile levels L0 to L2 | `ready-for-agent`, `blocked`, `enhancement` | xhigh | WB §8 row T06 | T43 | T06; DSG E-10.2; check: AC-02, AC-04, AC-21, AC-27, AC-30, AC-34, AC-40, AC-42, AC-52, AC-118, AC-131, AC-164, AC-168 | #53 |
| T07 | T07: Implement the engine enemy side | `ready-for-agent`, `blocked`, `enhancement` | high | WB §8 row T07 | T43 | T07; DSG §8 row T07; check: AC-04, AC-11, AC-14, AC-15, AC-16, AC-17, AC-19, AC-21, AC-28, AC-51, AC-122, AC-124, AC-125, AC-126, AC-128 | #54 |
| T08a | T08a: Implement ranged firing stats and schedule | `ready-for-agent`, `blocked`, `enhancement` | high | WB §8 row T08a | T43 | T08a; DSG BP-15, 16, 21, 23; check: AC-07, AC-08, AC-09, AC-23, AC-24, AC-70, AC-71, AC-72, AC-75, AC-76, AC-77, AC-78, AC-80, AC-81, AC-82, AC-83, AC-84, AC-85, AC-90, AC-91, AC-145, AC-158, AC-159, AC-160, AC-161, AC-163, NF-2 | #55 |
| T08b | T08b: Implement melee timing, combo and schedule | `ready-for-agent`, `blocked`, `enhancement` | high | WB §8 row T08b | T43 | T08b; DSG BP-07, BP-14, toggle T-11; check: AC-10, AC-35, AC-45, AC-90, AC-94, AC-98, AC-99, AC-102, AC-103, AC-104, AC-105, AC-106, AC-107, AC-108, AC-142, AC-148, AC-149, AC-152, AC-153, AC-154, AC-155, AC-156, AC-157, NF-9 | #56 |
| T09 | T09: Write the spec-vector harness and twins | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T09 | T43 | T09; check: AC-05, AC-07, AC-11, AC-15, AC-17, AC-18, AC-24, AC-41, AC-64, AC-67, AC-75, AC-94, AC-97, AC-98, AC-121, AC-122 | #57 |
| T10 | T10: Implement build codes | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T10 | T43, T04 | T10; DSG §7.7, §8 row T10; check: AC-59 | #58 |
| T11 | T11: Implement the server skeleton | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T11 | T43, T04 | T11 | #59 |
| T12 | T12: Build the frontend foundation | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T12 | T42 | T12 | #60 |
| T44 | T44: Import tables from wiki pages | `ready-for-agent`, `blocked`, `enhancement` | medium | new `crates/wfd-datagen/src/pages/**` with its fixtures; page entries of `data/sources.lock.toml` | T05 | new; DSG §3.6, §8 row T05 and `pipeline.md` §5.4; check: AC-07, AC-60, AC-61, AC-114, AC-115, AC-120, AC-161 | #61 |
| T45 | T45: Resolve behaviour profiles in the engine | `ready-for-agent`, `blocked`, `enhancement` | high | new `crates/wfd-engine/src/profile/**` and its tests | T06 | new; DSG §3.1 (E-10.1 step 1), §4 (E-10.2), §6.2, §8 rows T06, T13; check: AC-10, AC-52, AC-59, AC-91, AC-93, AC-131, AC-132 | #62 |

### 2.6 Wave 2

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T13 | T13: Implement the per-hit resolve stages | `ready-for-agent`, `blocked`, `enhancement` | high | WB §8 row T13 | T06, T08a, T08b, T45 | T13; DSG BP-01 to BP-10, BP-25; check: AC-02, AC-03, AC-04, AC-05, AC-07, AC-09, AC-12, AC-20, AC-21, AC-23, AC-27, AC-29, AC-30, AC-33, AC-34, AC-35, AC-36, AC-40, AC-50, AC-55, AC-57, AC-58, AC-59, AC-60, AC-61, AC-62, AC-63, AC-64, AC-65, AC-66, AC-67, AC-68, AC-69, AC-75, AC-83, AC-84, AC-87, AC-89, AC-92, AC-93, AC-94, AC-97, AC-110, AC-112, AC-113, AC-114, AC-115, AC-116, AC-117, AC-118, AC-120, AC-130, AC-132, AC-134, AC-140, AC-146, AC-161, NF-5, NF-9 | #63 |
| T14 | T14: Implement status effects and mechanics | `ready-for-agent`, `blocked`, `enhancement` | xhigh | WB §8 row T14, except the three modules of T48 | T13, T07 | T14; DSG §8 row T14 (rest in T48), toggle T-44 `tick_count`, `dot_groups`, `extra_hit_order`; check: AC-02, AC-03, AC-05, AC-18, AC-19, AC-20, AC-27, AC-28, AC-46, AC-47, AC-50, AC-53, AC-54, AC-56, AC-119, AC-121, AC-123, AC-127, AC-128, AC-130, AC-133, AC-138, AC-143 | #64 |
| T15a | T15a: Implement the EV kernel and steady metrics | `ready-for-agent`, `blocked`, `enhancement` | high | WB §8 row T15a | T13, T14, T07, T08a, T08b | T15a; check: AC-18, AC-19, AC-47 | #65 |
| T15b | T15b: Implement the EV window walk | `ready-for-agent`, `blocked`, `enhancement` | xhigh | WB §8 row T15b | T15a | T15b; check: AC-18, AC-28, AC-40 | #66 |
| T15c | T15c: Implement EV bounds, fast window and time to kill | `ready-for-agent`, `blocked`, `enhancement` | xhigh | WB §8 row T15c | T15b | T15c; toggle T-44 `health_rounding`; check: AC-17, AC-19 | #67 |
| T16 | T16: Implement the Monte Carlo simulator | `ready-for-agent`, `blocked`, `enhancement` | xhigh | WB §8 row T16 | T13, T14, T07, T08a, T08b | T16; toggle T-44 `health_rounding`; check: AC-17, AC-18, AC-19, AC-40, AC-47, AC-95, AC-145 | #68 |
| T17 | T17: Assemble outputs, traces and probes | `ready-for-agent`, `blocked`, `enhancement` | high | WB §8 row T17 | T09, T15c, T16, T46, T47, T48 | T17 (behaviour rows move to T51); check: AC-19, AC-34, AC-40 | #72 |
| T18 | T18: Join, derive and emit the game data | `ready-for-agent`, `blocked`, `enhancement` | high | WB §8 row T18 | T04, T05, T03b, T03c, HUMAN-2 | T18 (rules move to T50); Q-U1 (the owner's answer in HUMAN-2); check: AC-03, AC-04, AC-08, AC-09, AC-14, AC-16, AC-20, AC-21, AC-23, AC-60, AC-61, AC-62, AC-63, AC-64, AC-65, AC-66, AC-67, AC-68, AC-69, AC-75, AC-84, AC-97, AC-98, AC-108, AC-110, AC-112, AC-115, AC-120, AC-122, AC-126, AC-128, AC-144, AC-152, AC-153, AC-155 | #74 |
| T19 | T19: Build the effects importer, validators and curation tools | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T19 | T18 | T19 (behaviour files move to T49); check: AC-02, AC-03, AC-04, AC-08, AC-16, AC-23, AC-28, AC-31, AC-112, AC-120, AC-126, AC-144, AC-153 | #75 |
| T20 | T20: Curate the primary weapon mods | `ready-for-agent`, `blocked`, `enhancement` | medium | WB table of T20-T29, row T20; `data/validation/coverage/T20.toml` | T19 | T20; check: AC-05, AC-20, AC-25, AC-28, AC-31, AC-32, AC-38, AC-39, AC-77, AC-112, AC-159, AC-165, AC-168 | #76 |
| T21 | T21: Curate the secondary weapon mods | `ready-for-agent`, `blocked`, `enhancement` | medium | WB table of T20-T29, row T21; `data/validation/coverage/T21.toml` | T19 | T21; check: AC-05, AC-12, AC-13, AC-20, AC-25, AC-28, AC-29, AC-31, AC-32, AC-40, AC-165, AC-168 | #77 |
| T22 | T22: Curate the melee mods and stances | `ready-for-agent`, `blocked`, `enhancement` | medium | WB table of T20-T29, row T22; `data/validation/coverage/T22.toml` | T19 | T22; check: AC-05, AC-20, AC-25, AC-31, AC-105, AC-108, AC-112, AC-168 | #78 |
| T23 | T23: Curate arcanes and set bonuses | `ready-for-agent`, `blocked`, `enhancement` | medium | WB table of T20-T29, row T23; `data/validation/coverage/T23.toml` | T19 | T23; check: AC-07, AC-12, AC-13, AC-26, AC-27, AC-30, AC-37, AC-41, AC-57, AC-144, AC-146, AC-164, AC-166, AC-167, AC-168, AC-169, NF-4 | #79 |
| T24 | T24: Curate shards, auras, warframe mods and Strength | `ready-for-agent`, `blocked`, `enhancement` | medium | WB table of T20-T29, row T24; `data/validation/coverage/T24.toml` | T19 | T24; DSG §8 row T24, §5.1 (Strength sources); check: AC-27, AC-32, AC-41, AC-42, AC-52 | #80 |
| T25 | T25: Curate ability buffs and custom stats | `ready-for-agent`, `blocked`, `enhancement` | medium | `data/curated/{buff,custom}/` except `buff/debuff/`; `data/validation/coverage/T25.toml` | T19 | T25 (debuffs move to T52); DSG BI-01, BI-02, BI-03, BI-05, BI-06; check: AC-32, AC-43, AC-44, AC-45, AC-46, AC-48, AC-52, AC-53, AC-54, AC-130, AC-131, AC-132, AC-133, AC-136, AC-138, AC-140, NF-10 | #81 |
| T26 | T26: Curate the Incarnon perks of primary weapons | `ready-for-agent`, `blocked`, `enhancement` | medium | WB table of T20-T29, row T26; `data/validation/coverage/T26.toml` | T19 | T26; check: AC-33, AC-34, AC-35, AC-36, AC-162, AC-170 | #82 |
| T27 | T27: Curate the Incarnon perks of secondary weapons | `ready-for-agent`, `blocked`, `enhancement` | medium | WB table of T20-T29, row T27; `data/validation/coverage/T27.toml` | T19 | T27; check: AC-33, AC-34, AC-35, AC-162, AC-170, NF-5 | #83 |
| T28 | T28: Curate the Incarnon perks of melee weapons | `ready-for-agent`, `blocked`, `enhancement` | medium | WB table of T20-T29, row T28; `data/validation/coverage/T28.toml` | T19 | T28; check: AC-33, AC-35, AC-94, AC-103, AC-104, AC-148, AC-170 | #84 |
| T29 | T29: Curate enemies, arch-gun, companion and augment mods | `ready-for-agent`, `blocked`, `enhancement` | medium | WB table of T20-T29, row T29; `data/validation/coverage/T29.toml` | T19 | T29; DSG `W:Parazon` flag list (OQ-1011); check: AC-15, AC-16, AC-28, AC-32, AC-68, AC-124, AC-125, AC-126 | #85 |
| T30 | T30: Build the loadout screens | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T30 | T12 | T30 (behaviour panel moves to T57) | #86 |
| T31 | T31: Build the target and results screens | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T31 | T12 | T31 (state inputs move to T58) | #87 |
| T46 | T46: Implement ranged gauges, recalls and form cycles | `ready-for-agent`, `blocked`, `enhancement` | high | new `crates/wfd-engine/src/schedule/{gauge,recall,form_cycle}.rs` and their tests | T08a, T45 | new, split from T08a; DSG BP-20, 22, 27, §8 row T08a; check: AC-73, AC-74, AC-76, AC-79, AC-86, AC-88, AC-162, NF-1, NF-2 | #69 |
| T47 | T47: Implement weapon-unique melee attacks | `ready-for-agent`, `blocked`, `enhancement` | high | new `crates/wfd-engine/src/schedule/melee_unique.rs` and its tests | T08b, T45 | new, split from T08b; DSG BP-11 to BP-13, `zenistar_disc`, `slide_loop` charges, §8 row T08b; check: AC-66, AC-67, AC-93, AC-95, AC-96, AC-97, AC-99, AC-100, AC-101, AC-106, AC-109, AC-110, AC-111, AC-147, AC-151, AC-156, NF-7, NF-8 | #70 |
| T48 | T48: Implement magazine elements, echo and melee copies | `ready-for-agent`, `blocked`, `enhancement` | high | new `crates/wfd-engine/src/mechanics/{magazine_element,echo,melee_copies}.rs` and their tests | T14 | new, split from T14; DSG BI-02, BI-03, BI-05, §8 row T14; check: AC-45, AC-46, AC-53, AC-54, AC-133, AC-138 | #71 |
| T49 | T49: Load and guard the hand-kept behaviour records | `ready-for-agent`, `blocked`, `enhancement` | medium | new `crates/wfd-datagen/src/behaviour/{records,guards,watch}.rs`; `data/curated/behaviour/README.md` | T18, T44 | new; DSG §3.3, §3.5, §8 row T19, `testing.md` (alternatives, dates); check: AC-08, AC-62, AC-102, AC-158 | #88 |
| T50 | T50: Implement the behaviour detection rules | `ready-for-agent`, `blocked`, `enhancement` | high | new `crates/wfd-datagen/src/behaviour/{rules,emit}.rs`; `data/generated/behaviour/**` (generated) | T49 | new; DSG §3.1 to §3.4, §3.7, §3.8, §8 row T18, `testing.md` (table 3.8); check: AC-07, AC-23, AC-58, AC-59, AC-60, AC-61, AC-63, AC-65, AC-66, AC-67, AC-68, AC-69, AC-113, AC-114, AC-115, AC-161 | #89 |
| T51 | T51: Report behaviour rows and their alternatives | `ready-for-agent`, `blocked`, `enhancement` | medium | new `crates/wfd-engine/src/behaviour_report.rs`, its tests and benchmark | T17, T45 | new; DSG §7.1, §7.4, §7.5, §7.8, §8 row T17, OQ-1012; check: AC-59 | #90 |
| T52 | T52: Curate debuffs, vulnerabilities and armor strips | `ready-for-agent`, `blocked`, `enhancement` | medium | `data/curated/buff/debuff/`; `data/validation/coverage/T52.toml` | T19 | new, split from T25; DSG BI-04, toggle T-43 presets; check: AC-48, AC-49, AC-50, AC-51, AC-129, AC-135, AC-139, AC-140, AC-141 | #91 |
| T53 | T53: Write behaviour records for primary weapons | `ready-for-agent`, `blocked`, `enhancement` | medium | `data/curated/behaviour/primary/`; `data/validation/coverage/T53.toml` | T19, T50 | new, split from the T20-T29 batches; DSG §3.4, §3.5, §8 row T20 to T22, T29; check: AC-07, AC-08, AC-58, AC-61, AC-62, AC-65, AC-69, AC-76, AC-78, AC-80, AC-81, AC-82, AC-83, AC-84, AC-85, AC-89, AC-91, AC-160, NF-1, NF-2, NF-3, NF-6 | #92 |
| T54 | T54: Write behaviour records for secondary weapons | `ready-for-agent`, `blocked`, `enhancement` | medium | `data/curated/behaviour/secondary/`; `data/validation/coverage/T54.toml` | T19, T50 | new, split from the T20-T29 batches; DSG §3.4, §3.5, §8 row T20 to T22, T29; check: AC-07, AC-08, AC-09, AC-50, AC-58, AC-61, AC-64, AC-69, AC-72, AC-75, AC-78, AC-79, AC-86, AC-87, AC-88, AC-91, AC-160, AC-161, NF-1, NF-2, NF-3, NF-5 | #93 |
| T55 | T55: Write behaviour records for melee weapons | `ready-for-agent`, `blocked`, `enhancement` | medium | `data/curated/behaviour/melee/`; `data/validation/coverage/T55.toml` | T19, T50 | new, split from the T20-T29 batches; DSG §3.4, §3.5, §8 row T20 to T22, T29; check: AC-35, AC-66, AC-67, AC-69, AC-93, AC-94, AC-96, AC-97, AC-99, AC-100, AC-101, AC-102, AC-109, AC-110, AC-111, AC-146, AC-149, AC-150, AC-151, AC-153, AC-154, AC-155, AC-156, AC-157, NF-7, NF-8, NF-9 | #94 |
| T56 | T56: Write behaviour records for other weapon classes | `ready-for-agent`, `blocked`, `enhancement` | medium | `data/curated/behaviour/{archgun,exalted,companion}/`; `data/validation/coverage/T56.toml` | T19, T50 | new, split from the T20-T29 batches; DSG §3.4, §3.5, §8 row T20 to T22, T29; check: AC-07, AC-08, AC-55, AC-63, AC-68, AC-69, AC-71, AC-73, AC-74, AC-78, AC-90, AC-92, AC-156, AC-158, NF-1, NF-2 | #95 |
| T57 | T57: Build the weapon behaviour panel | `ready-for-agent`, `blocked`, `enhancement` | medium | new `frontend/src/features/behaviour/**`, `frontend/src/i18n/en/behaviour.json`, `frontend/e2e/behaviour.spec.ts` | T30, T31 | new; DSG §7, OD-3, §8 row T30, `frontend.md`; check: AC-59 | #96 |
| T58 | T58: Build the state, buff and enemy override panels | `ready-for-agent`, `blocked`, `enhancement` | medium | new `frontend/src/features/state/**`, `frontend/src/i18n/en/state.json`, `frontend/e2e/state.spec.ts` | T31 | new; DSG §4, §5.2, §6.3, §7.1, §8 row T31; check: AC-43, AC-51, AC-52, AC-124, AC-131, AC-132, AC-133, AC-139 | #97 |

### 2.7 Wave 3

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T32 | T32: Implement the optimizer core | `ready-for-agent`, `blocked`, `enhancement` | xhigh | WB §8 row T32 | T15c, T04 | T32; check: AC-06, AC-25 | #98 |
| T33 | T33: Implement the optimizer driver | `ready-for-agent`, `blocked`, `enhancement` | high | WB §8 row T33 | T32, T16, T51 | T33; DSG §7.5, §8 row T33; check: AC-06 | #99 |
| T34 | T34: Wire the server to engine, optimizer and data | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T34 | T10, T11, T17, T18, T33, T50, T51 | T34; DSG §8 row T34 (`want.alternatives`) | #100 |
| T35 | T35: Build the optimizer and data pages | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T35 | T12, T34 | T35 | #101 |
| T36 | T36: Record golden results from the inspiration v5.07 | `enhancement` | medium | WB §8 row T36 | — | T36; bundle v5.07 only; check: AC-22 | #102 (closed, out of scope) |
| T37 | T37: Measure and tune performance | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T37 | T15c, T16, T32 | T37 | #103 |
| T38 | T38: Complete the end-to-end tests | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T38 | T30, T31, T34, T35, T57, T58 | T38 | #104 |
| T39 | T39: Package the release binaries | `ready-for-agent`, `blocked`, `enhancement` | medium | WB §8 row T39 | T34, T38 | T39; Q-U1 (nothing is published) | #105 |

### 2.8 Wave 4

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T40 | T40: Audit the accuracy against the game | `ready-for-agent`, `blocked`, `enhancement` | xhigh | WB §8 row T40 | T17, T33, T20, T21, T22, T23, T24, T25, T26, T27, T28, T29, T52, T53, T54, T55, T56 | T40; `00` §1.4; in-game test list; owner decision of 2026-12-28 (section 7) | #106 |
| T41 | T41: Bring the documents in line with the build | `ready-for-agent`, `blocked`, `documentation` | medium | WB §8 row T41 | T37, T39, T40 | T41; DSG §8 (all applied) | #107 |

### 2.9 Human

HUMAN-2 blocks T18: the repository is public, so the owner decides on the data licence before `data/generated/` is committed.
HUMAN-1 blocks nothing, and for OD-1 to OD-6 work proceeds on the automatic values and the recommended defaults.

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| HUMAN-1 | HUMAN-1: Run the in-game tests | `needs-human`, `documentation` | — | "Result:" lines of `research/test-cases/in-game-tests-2026-12.md` | — | the 83 tests of the test file; DSG §9.3 and Review notes "Not settled" point 1; REG §4.1; OI §5 (`OQ-` items) | #108 |
| HUMAN-2 | HUMAN-2: Owner decisions OD-1 to OD-6 and the data licence | `needs-human`, `documentation` | — | `CLAUDE.md` "Decisions"; `docs/project/manager-log.md` §1 | — | DSG §9.1 (OD-1 to OD-6); Q-U1 of `overview.md` AD-11 | #73 |

---

## 3. Clusters per spec ticket and coverage of the other inputs

### 3.1 Clusters

The primary ticket belongs to the document that owns the mechanic (`00` §7) and makes the correction there. "Also touches"
means: make the matching change in the sections this ticket owns. The list comes from the index in REG §3, plus a few
sections the index leaves out. DES-5 is here because AC-144 concerns the data build only. AC-22 has no ticket: it is out of scope
(REG §4.3).

| Ticket | Primary clusters | Also touches |
|---|---|---|
| SPEC-00 | AC-01, AC-131, AC-132, AC-133, AC-139 | AC-02, AC-03, AC-04, AC-10, AC-11, AC-17, AC-18, AC-19, AC-20, AC-25, AC-30, AC-33, AC-34, AC-42, AC-53, AC-54, AC-56, AC-59, AC-64, AC-69, AC-73, AC-78, AC-91, AC-94, AC-118, AC-119, AC-122, AC-124, AC-130 |
| SPEC-01 | AC-02, AC-05, AC-12, AC-21, AC-30, AC-34, AC-35, AC-55, AC-112, AC-118 | AC-04, AC-06, AC-07, AC-09, AC-27, AC-33, AC-36, AC-56, AC-92, AC-94, AC-120, AC-130, AC-136 |
| SPEC-02 | AC-29, AC-56, AC-57, AC-58, AC-87, AC-89, AC-117, AC-119, AC-146, AC-161, NF-5 | AC-02, AC-03, AC-05, AC-20, AC-36, AC-37, AC-40, AC-64, AC-120, AC-132, AC-140, AC-168 |
| SPEC-03 | AC-03, AC-18, AC-20, AC-121, AC-123, AC-127 | AC-05, AC-19, AC-27, AC-28, AC-47, AC-50, AC-119, AC-128, AC-130 |
| SPEC-04a | AC-59, AC-60, AC-62, AC-64, AC-65, AC-67, AC-113, AC-114, AC-116 | AC-03, AC-23, AC-34, AC-61, AC-68, AC-69, AC-84 |
| SPEC-04b | AC-61, AC-63, AC-66, AC-68, AC-69, AC-115 | AC-09, AC-23, AC-75, AC-97, AC-110 |
| SPEC-04c | AC-06, AC-07, AC-13, AC-42, AC-52, AC-93, AC-130, AC-134, AC-164, AC-169 | AC-12, AC-28, AC-36, AC-40, AC-41, AC-47, AC-50, AC-59, AC-66, AC-75, AC-83, AC-131, AC-144, AC-168, NF-9 |
| SPEC-04d | AC-26, AC-27, AC-28, AC-32, AC-37, AC-38, AC-39, AC-40, AC-165, AC-166, AC-167, AC-168, NF-4 | AC-02, AC-07, AC-21, AC-25, AC-31, AC-33, AC-57, AC-112, AC-146, AC-164 |
| SPEC-04e | AC-43, AC-44, AC-48, AC-49, AC-50, AC-51, AC-129, AC-135, AC-136, AC-140, AC-141, NF-10 | AC-08, AC-26, AC-27, AC-32, AC-52, AC-53, AC-92, AC-131, AC-132, AC-139 |
| SPEC-04f | AC-46, AC-47, AC-53, AC-54, AC-138, AC-143 | AC-133 |
| SPEC-04g | AC-08, AC-102, AC-150, NF-3 | AC-84, AC-146, NF-1 |
| SPEC-04h | AC-33, AC-36, AC-170 | AC-13, AC-35, AC-103, AC-146, AC-162 |
| SPEC-05 | AC-04, AC-11, AC-14, AC-15, AC-16, AC-17, AC-122, AC-124, AC-125, AC-126, AC-128 | AC-19, AC-21, AC-28, AC-51 |
| SPEC-06a | AC-23, AC-24, AC-71, AC-76, AC-77, AC-78, AC-79, AC-80, AC-81, AC-91, AC-159, AC-160, AC-162, AC-163 | AC-07, AC-08, AC-09, AC-73 |
| SPEC-06b | AC-09, AC-70, AC-72, AC-73, AC-74, AC-75, AC-82, AC-83, AC-84, AC-85, AC-86, AC-88, AC-90, AC-92, AC-145, AC-158, NF-1, NF-2, NF-6 | AC-08, AC-23, AC-24, AC-76, AC-79, AC-161, AC-162 |
| SPEC-07a | AC-10, AC-45, AC-94, AC-98, AC-99, AC-100, AC-104, AC-105, AC-108, AC-147, AC-148, AC-149, AC-152, AC-155 | AC-90, AC-101, AC-102, AC-150, AC-168 |
| SPEC-07b | AC-95, AC-96, AC-97, AC-101, AC-103, AC-106, AC-107, AC-109, AC-110, AC-111, AC-142, AC-151, AC-153, AC-154, AC-156, AC-157, NF-7, NF-8, NF-9 | AC-10, AC-35, AC-66, AC-67, AC-93, AC-100, AC-147, AC-152 |
| SPEC-08 | AC-19 | AC-18 |
| SPEC-09 | AC-25, AC-31, AC-41, AC-120, AC-137 | AC-05, AC-06, AC-07, AC-13, AC-32, AC-33, AC-39, AC-43, AC-103, AC-105, AC-136, AC-144, AC-166, NF-4 |
| SPEC-10 | — | AC-07, AC-53, AC-59, AC-66, AC-68, AC-101 |
| SPEC-20a | — (closed; its cluster is out of scope) | — |
| SPEC-20b, SPEC-21a, SPEC-21b, SPEC-21c | — (closed) | — |
| SPEC-98a | — | AC-132, AC-02, AC-05, AC-30, AC-34, AC-118, AC-56, AC-119, AC-03, AC-18, AC-20, AC-06, AC-07, AC-27, AC-28, AC-33, AC-36, AC-37, AC-40, AC-42, AC-47, AC-50, AC-53, AC-54, AC-59, AC-64, AC-69, AC-130, AC-136, AC-140, AC-168, AC-04, AC-11, AC-17, AC-122, AC-124, AC-128, AC-09, AC-73, AC-78, AC-91, AC-92, AC-10, AC-94, AC-19, AC-25, AC-120 |
| SPEC-98b | — | AC-131, AC-132, AC-133, AC-139, AC-02, AC-12, AC-21, AC-34, AC-35, AC-112, AC-57, AC-146, AC-03, AC-09, AC-23, AC-75, AC-83, AC-84, AC-92, AC-162, NF-1, AC-97, AC-103, AC-110, NF-9, AC-25, AC-31, AC-41, AC-144 |
| SPEC-98c | — | AC-05, AC-21, AC-35, AC-161, AC-18, AC-06, AC-07, AC-08, AC-13, AC-28, AC-32, AC-33, AC-39, AC-43, AC-51, AC-53, AC-59, AC-66, AC-67, AC-68, AC-93, AC-102, AC-136, AC-150, AC-166, AC-168, NF-4, AC-90, AC-101, AC-103, AC-105, AC-19, AC-144 |
| SPEC-99a | — | every cluster, in `00` to `04` |
| SPEC-99b | — | every cluster, in `05` to `10` |
| SPEC-99c | — | every cluster (register rows) |
| DES-5 | AC-144 | AC-01, AC-03, AC-04, AC-08, AC-09, AC-16, AC-23, AC-60, AC-63, AC-112, AC-115, AC-120, AC-126, AC-128, AC-153 |

### 3.2 Where the other inputs are covered

| Input | Ticket |
|---|---|
| DSG §8, changes to `00` to `09` | the ticket that owns the section, see "DSG §8" in the table of 2.1 |
| DSG §8, architecture, pipeline and testing documents | DES-1 to DES-6 |
| DSG §8, table for WB | DES-7 writes it into WB; the tasks named there implement it, with the splits of 5.3 |
| DSG §9.1, OD-1 to OD-6 | HUMAN-2 |
| DSG §9.2, rounding | SPEC-08 confirms it |
| DSG §9.2, nine values that differ from an audit | settled by ruling R-B; the catalogue tickets follow DSG §3.7 (note 5.2) |
| DSG §9.2, T-44 and the T-02 exceptions | SPEC-00 |
| DSG §9.2, `04` §2.14 wins over newer page rows | T44 imports, T50 lists the differences |
| DSG §9.3, OQ-1011 (Mercy prompt list) | SPEC-05 records the rule, T29 the flags |
| DSG §9.3, OQ-1012 (cost estimate) | T51 benchmark |
| DSG §9.3, OQ-1003, Vinquibus (OQ-1004), OQ-1013: no test listed | SPEC-10 writes the tests |
| DSG §9.3, the other questions | HUMAN-1 |
| DSG Review notes "Not settled", point 1 | HUMAN-1 |
| the same, points 2 to 5 (kitgun rows, melee projectiles on "standard", levels of Vondar and Grimoire, Tennokai bonus) | SPEC-10 |
| OI §1, failing checks | T01d; the owners behind the `doc-check` names: DES-7 |
| OI §2, contract requests | OPEN-1; C-4 and C-12: T01d; D-028 in C-17: SPEC-00 and SPEC-03 |
| OI §3, T03 review issues | T03; item 15 (ownership map): DES-7 |
| OI §4 | T03; the lint-engine list: T01d |
| OI §5 | SPEC-99a, SPEC-99b; the `OQ-` items: HUMAN-1 |
| OI §6 | OPEN-2 |
| REG §4.1, unverifiable findings | HUMAN-1; the Vinquibus row, which has no test: SPEC-10 |
| continuation.md §5 step 3, whole-contract review | T43 |

---

## 4. Dependency roots

These tickets have no blocker and can start at once, in parallel:

- **SPEC-00**: everything else in the spec waits for it, so it goes first.
- **OPEN-1** and **OPEN-2**: OPEN-1 blocks DES-1 and T01d; OPEN-2 blocks nothing.
- **HUMAN-1** and **HUMAN-2**: HUMAN-2 blocks T18, and through it every task that needs the real game data.

When SPEC-00 closes, SPEC-01, 02, 03, 04a, 04c, 05, 06a, 07a, 08 and 09 can run in parallel. The recheck (SPEC-98a to SPEC-98c)
starts as soon as these and their successors are closed; it no longer waits for any ticket about the inspiration.

---

## 5. Notes for the ticket writers

### 5.1 Every spec ticket

- Name the register rows to read by id, and the audit file behind them: the register gives the correction, the audit's member
  findings hold the tables of values. Tell the agent to read only the named findings. Large tables:

| Ticket | Tables in `research/findings/audit-2026-12-…` |
|---|---|
| SPEC-01, SPEC-09 | `game-changes`: AUD-GC-02 (40 physical mods); `direct-pipeline`: AUD-DP-04 (recomputed vectors) |
| SPEC-04a, SPEC-04b | `co-family` §3, §4 |
| SPEC-04e, SPEC-04f | `frame-buffs` §3 |
| SPEC-04g | `ranged` Table 3.A and the paragraph after it; `melee` §3 Table A |
| SPEC-04h | `weapon-bonuses` §3.2 (84 perk rows) |
| SPEC-05 | `dot-enemy` §3, second table |
| SPEC-06b | `ranged` Tables 3.C and 3.D |
| SPEC-07b | `melee` §3 Table B |

- State the rulings of REG §5 that apply: R-B for AC-47, AC-51, AC-52, AC-66, AC-69, AC-89 and AC-94; R-C for AC-78; R-D for
  REG §4.1. Point to the REG §2.1 row of a cluster where there is one, and to §2.2 for parts covered elsewhere. REG §4.2 lists
  refuted claims, which must not come back.
- Acceptance is a check of the text: each primary and "also touches" cluster is applied in the owned sections; every new or
  changed vector is recomputed with python3; ids stay stable; nothing outside "Owns" is edited. The cargo checks do not apply:
  `spec-sync` and its pinned counts fail until T01d.
- Four tables are read by the data pipeline by heading and column title: `03` §4.1, `04` §2.14, `05` §5.1 and §6.1. Keep both.
  A needed change (for example the Tau column in `05` §5.1) goes into the ticket's report, and DES-5 lists it for
  `data/spec_tables.toml`.
- Cite wiki pages by section and revision id, not by line (AC-128).
- A topic ticket that finds `00` or another document wrong does not edit it: it states the exact change in its report. SPEC-98a
  (`00` to `03`), SPEC-98b (`04`) and SPEC-98c (`05` to `10`) collect these.

**Parallel tickets on document `04`.** After SPEC-04c the tickets 04d, 04e, 04f and 04g run in parallel, and 04a and 04b run
beside 04c. They share the tail sections, so each edits only its own rows there and takes new ids only from its block. Gaps
are fine.

| Ticket | `EC-04-` | `OQ-` | `TV-04-` | `E-4.` | `D-` |
|---|---|---|---|---|---|
| SPEC-04a, 04b | 100-109 | 445-449 | 49-54 | 22-23 | 424-425 |
| SPEC-04c | 110-119 | 450-454 | 55-60 | 24-26 | 426-427 |
| SPEC-04d | 120-129 | 455-459 | 61-64 | 27 | 428-429 |
| SPEC-04e | 130-139 | 460-464 | 65-68 | 28 | 430-431 |
| SPEC-04f | 140-149 | 465-469 | 69-72 | 29-30 | 432-433 |
| SPEC-04g, 04h | 150-159 | 470-474 | 73-76 | 31 | 434-435 |

### 5.2 Rulings and conflicts that change a cluster's fix

- **The design decides automatic values and controls; the register decides facts and formulas.** The register was written
  before the design merged the audits' toggle proposals. Where a correction asks for "a toggle", "a switch" or "a per-weapon
  toggle", use the control of DSG §6.1 and add no new toggle id. Where DSG §3.7 or §3.4 gives another default, it wins:

| Cluster | Register | Follow the design |
|---|---|---|
| AC-66 | Hate "Spectral Blade" multiplies, untested | `adding`, level `guess` |
| AC-74 | four Noctua fragments with a user hit count | 0 fragments on the struck target by default (BP-15) |
| AC-94 | global toggle for the new form | per weapon (BP-07) |
| AC-99, AC-100 | mini-slams and shockwaves count | off by default (BP-13), subject to OD-2 |
| AC-129 | Paralysis reaches overguard | does not by default (BI-04), level `guess` |
| AC-17, AC-18, AC-19 | own toggles | entries of toggle T-44 |
| AC-133 | a Resupply toggle | the magazine-element input BI-03 |

- SPEC-04a corrects rows 11, 14, 82, 114, 148 and 165-166 of `04` §2.14. The resolver (T45, T50) and the import (T18) must not
  start before it is closed; the plan enforces this through SPEC-99c, DES-7 and T01d.
- AC-01 also asks to re-check register rows and open questions that cite a patch number. SPEC-00 does it for `00`; each other
  spec ticket does it for its own document.
- AC-02, AC-03 and AC-04: SPEC-00 adds the enumeration members and names, the topic tickets the rules.
- AC-22 is out of scope (ruling R-E). Each spec ticket removes the `Compat` switches and the parity text of its own sections,
  marks a rule whose only source is the inspiration as UNVERIFIED, and lists it for the in-game test list.
- NF-1 to NF-10 are to be fixed, not only recorded (manager decision).

### 5.3 New tasks T42 to T58

DES-7 writes a WB section for each (Depends, Owns, Provides, Acceptance) and adds them to WB §1 and §8. Until then this table
is the brief. Several split work off a task that DSG §8 names, because that task would not fit one session; DES-7 records each
split in the section of the old task.

| Task | Provides | Acceptance (beside the WB definition of done) |
|---|---|---|
| T42 | `BehaviourField`, `BehaviourValue`, `EvidenceLevel`, `ProfileEntry`, `BuildDoc.behaviour`, `ScenarioDoc.state`, `EnemySetup.overrides`, new `BuffPick` fields, `BehaviourRow`, `want.alternatives`, authoring types of DSG §3.5, `behaviour.*` keys | `cargo test -p wfd-model`; `gen-ts --check`, `gen-schema --check`; the TOML example of DSG §3.5 parses; documents without the new keys still decode |
| T43 | adversarial review of all frozen interfaces against spec and architecture; fixes; list of points for the manager | a finding list with a fix or a reason for each; definition of done passes |
| T44 | fetch by revision, column lookup by title, declared synonyms, row join for the pages of DSG §3.6 | fixture tests: moved column, unknown word, failed join, `none` on a weapon's only firing attack |
| T45 | user override, effective profile per attack at L0, build-dependent fields, order E-10.2, visibility rules | unit test per step of E-10.1 and E-10.2 and per T-02 exception; a build without overrides gives the bundle's values |
| T46 | gauge fill, magazine recall, stacking embeds (Stug), full Incarnon cycle, falling spool | one test per cluster it checks, numbers from `06` |
| T47 | table 9-C attacks with their multiplier and heavy rules, slam extras, disc schedule, slide charges, burst shots of gunblades | one test per cluster it checks, numbers from `07` |
| T48 | the one-slot magazine element, echo damage, melee copies | EV and MC test per mechanic, with toggle combinations |
| T49 | loader, guards, watched sentences, list of old known-bug records | each guard has a failing and a passing fixture |
| T50 | rules R0 to R7, C1 to C4 and the others in order; `data/generated/behaviour/` | every row of DSG §3.8 that needs no hand record passes; the rows that need one are marked pending with T53 to T56; output reproducible |
| T51 | `CalcReport.behaviour`, marks, up to 8 alternatives, 2 ms limit | the four builds of DSG §7.8 give its counts on fixture profiles; benchmark for OQ-1012 |
| T52 | records for `04` §5.7 with reach masks, external-status presets | the acceptance block of T20-T29 |
| T53-T56 | one behaviour file per weapon with an exception, passives as effects; removes its pending rows of DSG §3.8 | the acceptance block of T20-T29; guards of T49 pass for the slot |
| T57 | behaviour panel, rows, marks on attack cards, reset, per-weapon memory (OD-3) | lint, typecheck, unit tests, `e2e/behaviour.spec.ts` against mocks, axe clean |
| T58 | player and target state, buff inputs, enemy overrides, T-44 entries | as T57 with `e2e/state.spec.ts` |

**Id clash.** Task T42, T43 and T44 are not toggles T-42, T-43 and T-44. In a ticket always write "task T44" or "toggle T-44".

### 5.4 Work-breakdown tickets

- Point at the task's section in WB as the source of truth and do not copy it. DES-7 may change it before the ticket starts.
- WB numbers that Update 45 makes wrong are corrected by DES-7: the counts in T05, "18 modifiers", the toggle range in T03b,
  the vector count in T09.
- WB lets T01d depend on T03. The remaining T03 work is the fix of its review issues, which needs the renumbered toggles, so it
  runs after T01d (OI §3). DES-7 records this.
- T01d numbers the toggles through T-44. T-04, T-06 and T-21 are retired; T01d also removes the merged parity code.
- T02a, T06, T13, T14, T17, T18, T19, T25, T30 and T31 each lost a part to a new task (5.3). Say so under "Out of scope".
- T18 creates `data/generated/`. The repository is public (checked 2026-12-28), so the interim rule of AD-11, which assumed a
  private one, cannot be applied. T18 waits for HUMAN-2, commits nothing generated before that, and follows the owner's answer.
- T40 uses the in-game results that exist by then; missing results do not hold it up.

### 5.5 Gitignored and outside inputs

- `research/external/` is not in the repository, and a fresh container or a worktree does not have it. Mention this, and the
  path of the main checkout, in SPEC-10, OPEN-2 and T40. The other spec tickets need it only to look up a wiki page or module,
  which can be fetched from `https://wiki.warframe.com/w/<Page>?action=raw`.
- No ticket needs a copy of the inspiration's code. `JS L` and `I:` citations in the spec are history: they stay where they
  stand beside a game source and are not re-checked. The findings `research/findings/inspiration-*.md` are background reading.
- Never commit anything from `research/external/`.

### 5.6 Reasons for the high and xhigh levels

| Tickets | Reason to state |
|---|---|
| SPEC-00 to SPEC-03, 04a, 04c, 04d, 04f, 05, 06a, 06b, 07a, 07b | corrects formulas or buckets; the code copies the text, so an error ships as a wrong number |
| SPEC-98a to SPEC-98c, SPEC-99a to SPEC-99c | last review before the code follows the spec |
| T01d, T02a, T43 | every crate builds on these interfaces; a gap found later is expensive |
| T03 | bug fixes in fixtures that hide errors in later tests |
| T07, T08a, T08b, T13, T15a, T17, T45, T46, T47, T48 | engine code where a wrong number ships |
| T18, T50 | a wrong join or rule changes the numbers of many weapons without an error |
| T33 | the search can return a worse build without any sign of it |
| T06 (xhigh) | a wrong monotone class makes the optimizer drop good builds silently |
| T14 (xhigh) | every status and mechanic exists twice, in EV and MC, and the two must agree |
| T15b (xhigh) | approximates overlapping timed effects before any simulator exists to compare with |
| T15c (xhigh) | a bound that is too low removes the best build without an error |
| T16 (xhigh) | the reference for the EV evaluator; event order errors look like noise |
| T32 (xhigh) | exactness proof of the search; errors show only on rare builds |
| T40 (xhigh) | last check; a wrong number that is called confirmed ships |

All other tickets are medium: the brief and its checks are clear. No ticket is low: each one that looks mechanical needs a
judgement per item.

---

## 6. Changes after review (2026-12-28)

- A: SPEC-98 is split into SPEC-98a to SPEC-98c and SPEC-99 into SPEC-99a to SPEC-99c; each was too large for one session.
- B: T02d is also blocked by T02a and T02b, whose types it uses.
- C: The repository is public, so HUMAN-2 (data licence) now blocks T18; HUMAN-2, T18 and T39 no longer assume a private one.
- D: Every agent ticket says that the agent commits on its branch and does not push or merge.
- E: DES-5, DES-6 and DES-7 carry the owners, command corrections and the weapon-page fetch that the reviews found missing.
- F: No new ticket for the remaining line citations of AC-128; SPEC-03 and SPEC-05 note that they refer to the 2026-11-23 revisions.

---

## 7. Changes after the owner's decision of 2026-12-28

The owner decided that the inspiration site is no longer a reference: the game (wiki, patch notes, data modules, in-game tests) is
the only standard (`manager-log.md` §1, REG ruling R-E). The findings about the site stay as background reading.

1. Closed as out of scope: SPEC-20a, SPEC-20b, SPEC-21a, SPEC-21b, SPEC-21c and T36. SPEC-98a to SPEC-98c now wait directly for
   SPEC-03, SPEC-04h, SPEC-05, SPEC-08 and SPEC-09 beside SPEC-10. The D-028 rows moved to SPEC-00 and SPEC-03, the comparison of
   rows that two documents state stays in SPEC-98b and SPEC-98c, and the question on Magnetic breaks (IGT-39) stays with SPEC-03.
2. T40 audits the accuracy against the game: vectors recomputed independently, worked examples of the wiki, recorded in-game
   results, agreement of the evaluators. It waits for T17 in place of T36.
3. T17 has no compatibility profile, T10 only our own build codes, OPEN-2 no copy of the inspiration.
4. Each spec ticket removes parity from the sections it owns and lists the rules that had only the inspiration as a source.
   SPEC-98a to SPEC-98c turn these lists into tests; SPEC-99a to SPEC-99c check that no `Compat` switch and no oracle procedure
   is left. Toggles T-04, T-06 and T-21 and the T-05 option `weapon_types` are retired.
5. T01d also removes the merged code that served parity (compat flags, the generated file, the flag check of `spec-sync`, link
   import and export, parity outputs, the optimizer preset).
6. DES-1 to DES-7 remove the compatibility profile, the recordings, the link import and task T36 from the architecture documents.
   The end-to-end tests are named `frontend/e2e/features/FT-nn-*` in place of `parity/PAR-nn-*`.
7. The engine, data, server and frontend tickets lost the requirements that existed only for parity.
8. HUMAN-1 says that the in-game tests are now the main independent evidence. HUMAN-2 needed no change.
9. T02a: the line on the lint `missing_docs` in the draft matches the issue on GitHub.
