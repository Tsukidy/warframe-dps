Status: living (project management; ticket plan of 2026-12-28, changed three times the same day, see sections 7 to 9, and on 2026-12-29: after the owner's answers, section 10, and with and after the third research round, section 11; rounds 1 to 3 of the tickets closed on 2026-12-30, section 4)

# Ticket plan

The full set of GitHub issues that takes warframe-dps from its state on 2026-12-28 to completion. Other agents write the
issue bodies from this plan; a later agent creates the issues and fills the "Issue" column here and the "Ticket" column of
the register (section 2 there). "not created yet" marks a ticket whose issue does not exist.

Contents: 1 How to read the plan · 2 Tickets · 3 Clusters per spec ticket and coverage of the other inputs ·
4 Dependency roots · 5 Notes for the ticket writers · 6 Changes after review · 7 Changes after the owner's decision ·
8 Changes after the rules on sources (R-F, R-G) · 9 Changes after the gap analysis · 10 Changes after the owner's answers of 2026-12-29 ·
11 Changes after the third research round

---

## 1. How to read the plan

**Order.** Correct the spec (00 first, then 01 to 09, then a recheck), apply it to the architecture documents, update the
work breakdown, sync the code contracts (T01d), finish wave 0, then run waves 1 to 4. A ticket starts when every ticket in
its "Blocked by" column is closed; direct blockers only are listed.

**Keys.** `SPEC-nn` corrects the spec. `DES-n` applies the design and the corrected spec to the architecture and pipeline
documents. `OPEN-n` is an open item that is not a task. `T..` is a work-breakdown task; T42 to T76 are new, and T02e, T15d and T34b hold
what the parked optimizer took out of T02d, T06, T15c and T34 (section 10). `RES-n` is research, `OPS-n` the operation of the project, `DOC-n` a document for users or
contributors. `HUMAN-n` needs a person.

**Short names.**

| Short name | Document |
|---|---|
| `00` … `10` | `docs/mechanics/<nn>-*.md` |
| REG | `docs/mechanics/audit-2026-12-register.md` (AC and NF ids) |
| DSG | `docs/mechanics/10-behaviour-profiles-and-overrides.md` (BP, SI, BI ids) |
| SH, `round2-…` | `research/findings/round2-2026-12-community-sheets.md` and the other `round2-2026-12-*.md` files |
| WB | `docs/architecture/work-breakdown.md` |
| OI | `docs/project/open-items.md` |
| gap analysis | `docs/project/gap-analysis-2026-12.md` (GAP ids) |
| `round3-…` | `research/findings/round3-*.md`, the third research round: fourteen files, all finished and cross-checked on 2026-12-29. Section 11 says which ticket carries which |

**Sources column.** "primary:" lists the clusters that the ticket corrects and closes. "check:" lists the clusters that touch
the sections a ticket implements or edits: its agent confirms that they are closed and follows the corrected text.

**Labels.**

- `ready-for-agent`: every ticket an agent can do now or after its blockers. `needs-human`: the tickets that need a person.
- `deferred`: parked by the owner; do not pick up. Such a ticket has no `ready-for-agent`, and no other open ticket waits for it. When the owner takes it up, the manager
  replaces `deferred` by `ready-for-agent`.
- One of `documentation` (spec and document work), `enhancement` (implementation) or `bug` (fixes to merged work).

**Dependencies** are GitHub's native "blocked by" links, not a label. The `Blocked by:` and `Blocks:` lines in a ticket are a readable copy
generated from the drafts. A ticket can start when it is open and `ready-for-agent` and GitHub shows no open blocker; closing a blocker is
enough, nothing has to be updated by hand. To read them: `gh api 'repos/tsukidy/warframe-dps/issues/<number>/dependencies/blocked_by?per_page=100'`
(every blocker with its `state`), or `issue_dependencies_summary.blocked_by` in the issue itself, which counts the open ones.

**Branches.** An agent commits on the branch it is given and does not push. The manager merges finished work into `main` and pushes as it lands.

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
of its document, or SPEC-04c, SPEC-06b and SPEC-07c.

### 2.1 Spec

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| SPEC-00 | SPEC-00: Move the master document to Hotfix 45.0.5.1 | `documentation` | high | `00-overview.md` without the parts of SPEC-00b; one sentence in `docs/project/decisions.md` §2 | — | primary: AC-01, AC-131, AC-132, AC-133, AC-139, AC-197; DSG §8 `00-overview.md` items 0-7; DSG §6.1-§6.4, §9.2 (T-44, T-02 exceptions); `docs/project/decisions.md` §2 (rulings R-F, R-G) for `00` §1.4 | #1 (closed, done) |
| SPEC-00b | SPEC-00b: Remove inspiration parity from the master document | `documentation` | medium | `00` §4.6, §5.1, the parity text of §4.1-§4.5, §5.2, §6.1 and §6.3 | SPEC-00 | owner decision of 2026-12-28 (section 7); REG ruling R-E | #112 (closed, done) |
| SPEC-01 | SPEC-01: Correct damage composition for Update 45 | `documentation` | high | `01-damage-composition.md` | SPEC-00 | primary: AC-02, AC-05, AC-12, AC-21, AC-30, AC-34, AC-35, AC-55, AC-112, AC-118, AC-175; DSG §8 `01` | #2 (closed, done) |
| SPEC-02 | SPEC-02: Correct crit, headshot, status chance and multishot rules | `documentation` | high | `02-crit-status-multishot.md` | SPEC-00 | primary: AC-29, AC-56, AC-57, AC-58, AC-87, AC-89, AC-117, AC-119, AC-146, AC-161, AC-173, AC-174, AC-177, AC-179, AC-186, AC-189, AC-190, NF-5; DSG §8 `02` | #3 (closed, done) |
| SPEC-03 | SPEC-03: Add the new statuses and correct the DoT formula | `documentation` | high | `03-status-effects.md` | SPEC-00 | primary: AC-03, AC-18, AC-20, AC-121, AC-123, AC-127; DSG §8 `03` | #4 (closed, done) |
| SPEC-04a | SPEC-04a: Correct the CO rules and the wrong catalogue rows | `documentation` | high | `04` §2.1-§2.10, §2.13, κ in §2.12; in §2.14 the column text and rows 11, 14, 82, 114, 148, 165, 166; tail rows of its clusters | SPEC-00 | primary: AC-59, AC-60, AC-62, AC-64, AC-65, AC-67, AC-113, AC-114, AC-116; DSG §8 `04` items 1-3 | #5 (closed, done) |
| SPEC-04b | SPEC-04b: Complete the CO catalogue for guns | `documentation` | high | `04` §2.11 and every other gun, companion and amp row of §2.14; tail rows of its clusters | SPEC-04a | primary: AC-61, AC-63, AC-68, AC-69, AC-115, AC-172, AC-181; DSG §3.4 (table of CO hand records); `round2-2026-12-co-per-attack.md` §2; `round2-2026-12-community-sheets.md` §4.3, §5 | #6 (closed, done) |
| SPEC-04c | SPEC-04c: Correct buckets, Strength, compression, rivens and sets | `documentation` | high | `04` §1, §3, §4, §7-§10, new §5.14 (Strength sources), §13 except D-057, D-422 and D-423; tail rows of its clusters | SPEC-00 | primary: AC-06, AC-07, AC-13, AC-42, AC-52, AC-93, AC-130, AC-134, AC-164, AC-169; DSG §8 `04` items 4-7 | #7 (closed, done) |
| SPEC-04d | SPEC-04d: Update the weapon mod and arcane catalogue | `documentation` | high | `04` §5.1-§5.5; tail rows of its clusters | SPEC-04c | primary: AC-26, AC-27, AC-28, AC-32, AC-37, AC-38, AC-39, AC-40, AC-165, AC-166, AC-167, AC-168, AC-176, NF-4 | #8 (closed, done) |
| SPEC-04e | SPEC-04e: Update the ability buff and debuff catalogue | `documentation` | medium | `04` §5.6-§5.11; tail rows of its clusters | SPEC-04c | primary: AC-43, AC-44, AC-48, AC-49, AC-50, AC-51, AC-129, AC-135, AC-136, AC-140, AC-141, NF-10; DSG §8 `04` item 8 (debuff reach, BI-04); DSG §5 | #9 (closed, done) |
| SPEC-04f | SPEC-04f: Correct extra hits and add the damage echo | `documentation` | high | `04` §6; tail rows of its clusters | SPEC-04c | primary: AC-46, AC-47, AC-53, AC-54, AC-138, AC-143; DSG §8 `04` item 8 (magazine element, BI-03); BI-05 | #10 (closed, done) |
| SPEC-04g | SPEC-04g: Catalogue the weapon passives | `documentation` | medium | `04` §5.12, weapon passives; tail rows of its clusters | SPEC-04c | primary: AC-08, AC-102, AC-150, NF-3; DSG BP-28, §3.7 | #11 (closed, done) |
| SPEC-04h | SPEC-04h: Catalogue the Incarnon perks | `ready-for-agent`, `documentation` | medium | `04` §5.12, Incarnon perks, and §5.13; tail rows of its clusters | SPEC-04g | primary: AC-33, AC-36, AC-170; `round2-2026-12-incarnon-catalogue.md` §3 | #12 |
| SPEC-04i | SPEC-04i: Correct CO on melee hits, projectiles and finishers | `ready-for-agent`, `documentation` | high | `04` §2.12, the melee rows of §2.14, the CO term of §7.2; `07` §7.6; tail rows of its clusters | SPEC-04b, SPEC-04c | primary: AC-66, AC-192, AC-193, AC-196, NF-11; DSG §3.4 (rule R4a, melee CO records); `round2-2026-12-community-sheets.md` §7; sheet PB23 | #109 |
| SPEC-05 | SPEC-05: Correct the enemy side for Update 45 | `documentation` | high | `05-enemies.md` | SPEC-00 | primary: AC-04, AC-11, AC-14, AC-15, AC-16, AC-17, AC-122, AC-124, AC-125, AC-126, AC-128, AC-185; DSG §8 `05`; OQ-1011 | #13 (closed, done) |
| SPEC-06a | SPEC-06a: Correct ranged fields, timing stats and ramps | `documentation` | high | `06` §1-§5, §7, §8; tail rows of its clusters | SPEC-00 | primary: AC-23, AC-24, AC-71, AC-76, AC-77, AC-78, AC-79, AC-80, AC-81, AC-91, AC-159, AC-160, AC-162, AC-163, AC-180, AC-182, AC-183; DSG §8 `06` (§5.9, §7.1, §7.3) | #14 (closed, done) |
| SPEC-06b | SPEC-06b: Correct ranged schedules, gauges and magazine cycles | `documentation` | high | `06` §6, §10, §14; tail rows of its clusters | SPEC-06a | primary: AC-73, AC-75, AC-83, AC-88, AC-90, AC-145, AC-171, AC-188, AC-195; DSG §8 `06` (§6.6, §6.7) | #15 (closed, done) |
| SPEC-06c | SPEC-06c: Correct ranged child attacks and weapon families | `ready-for-agent`, `documentation` | high | `06` §9, §11, §12; tail rows of its clusters | SPEC-06b | primary: AC-09, AC-70, AC-72, AC-74, AC-82, AC-84, AC-85, AC-86, AC-92, AC-158, AC-187, AC-191, AC-198, NF-1, NF-2, NF-6; DSG §8 `06` (§9.2, recall class) | #110 |
| SPEC-07a | SPEC-07a: Correct melee combo, timing, instances and heavies | `documentation` | high | `07` §1-§8 without §7.6, §9.1; tail rows of its clusters | SPEC-00 | primary: AC-10, AC-45, AC-94, AC-98, AC-99, AC-100, AC-104, AC-105, AC-108, AC-147, AC-148, AC-149, AC-152, AC-155; DSG §8 `07` (E-7.20, E-7.13, §6.10, §7.1, §8.1) | #16 (closed, done) |
| SPEC-07b | SPEC-07b: Correct slams, thrown weapons and table 9-C | `documentation` | high | `07` §9.2-§9.4, §9.6, §9.7; tail rows of its clusters | SPEC-07a | primary: AC-96, AC-97, AC-101, AC-106, AC-107, AC-109, AC-110, AC-111, AC-151, AC-153, NF-7, NF-8; DSG §8 `07` (§9.7) | #17 (closed, done) |
| SPEC-07c | SPEC-07c: Correct gunblades, exalted melee, Incarnon forms and finishers | `ready-for-agent`, `documentation` | high | `07` §9.5, §9.8-§9.11, §10, §12; new rows of table 9-C; tail rows of its clusters | SPEC-07b | primary: AC-95, AC-103, AC-142, AC-154, AC-156, AC-157, AC-178, AC-194, NF-9; DSG §8 `07` (§9.10); `round2-2026-12-incarnon-catalogue.md` §2.4, §3.3 | #111 |
| SPEC-08 | SPEC-08: Add health rounding and the alternatives output | `documentation` | medium | `08-evaluation-and-outputs.md` | SPEC-00 | primary: AC-19, AC-184; DSG §8 `08`; DSG §9.2 first point | #18 (closed, done) |
| SPEC-09 | SPEC-09: Correct the build rules for Update 45 | `documentation` | medium | `09-build-rules.md` | SPEC-00 | primary: AC-25, AC-31, AC-41, AC-120, AC-137; DSG §8 `09` | #19 (closed, done) |
| SPEC-10 | SPEC-10: Settle the open points of the behaviour design | `ready-for-agent`, `documentation` | medium | `10-behaviour-profiles-and-overrides.md`; `research/test-cases/in-game-tests-2026-12.md` (new tests only) | SPEC-01, SPEC-02, SPEC-04d, SPEC-04e, SPEC-04f, SPEC-04i, SPEC-06c, SPEC-07c | DSG Review notes "Not settled" points 2-5; DSG §9.2 (second look at R-G); OQ-1004 (Vinquibus), OQ-1013, OQ-1014; REG §4.1 row 2 | #20 |
| SPEC-11a | SPEC-11a: Apply the checked answers to the open questions of 00 to 03 | `documentation` | high | `00` §8, `01` §9, `02` §8, `03` §18 and the rules behind the questions; session 21 of the in-game test list with the tests IGT-34 and IGT-77; REG §2.4 (new) | SPEC-00b, SPEC-01, SPEC-02, SPEC-03 | `round3-open-questions-00-03.md`; gap analysis GAP-01; OI §5 | #120 (closed, done) |
| SPEC-11b | SPEC-11b: Apply the checked answers to the open questions of 04 to 06 | `ready-for-agent`, `documentation` | high | `04` §14, `05` §23, `06` §15 and the rules behind the questions; session 22 of the in-game test list; REG §2.5 (new) | SPEC-13b | `round3-open-questions-04-06.md`; gap analysis GAP-01; OI §5 | #122 |
| SPEC-11c | SPEC-11c: Apply the checked answers to the open questions of 07 to 10 | `ready-for-agent`, `documentation` | high | `07` §13, `08` §16, `09` §18, `10` §9.3 and the rules behind the questions; session 23 of the in-game test list; REG §2.6 (new) | SPEC-08, SPEC-13b | `round3-open-questions-07-10.md`; gap analysis GAP-01; OI §5 | #123 |
| SPEC-12 | SPEC-12: Add test vectors for the effect constructs that have none | `ready-for-agent`, `documentation` | medium | new vectors in `04` §15 and `02` §9 | SPEC-02, SPEC-04h, SPEC-04i | gap analysis GAP-07 (a); R-2 of `overview.md` §6.2; `pipeline.md` §6.2 | #124 |
| SPEC-13 | SPEC-13: Write the research on kitguns, zaws, companion weapons and the testers' notes into the spec | `ready-for-agent`, `documentation` | high | the sections of `04`, `06`, `07`, `09` and `10` that a finding of its files names; new rows of the register; sessions 19 and 20 of the in-game test list; `research/findings/round2-2026-12-sheet-notes.md` (corrections, status line) | SPEC-04h, SPEC-09, SPEC-10 | `round3-kitgun-zaw.md`, `round3-companion-weapons.md`, `round3-sheet-notes-crosscheck.md`; gap analysis GAP-02, GAP-03, GAP-05 | #121 |
| SPEC-13c | SPEC-13c: Write the research on augments and on enemies without a record into the spec | `ready-for-agent`, `documentation` | high | the sections of `04` to `07` and `09` that a finding of its files names; new rows of the register; session 30 of the in-game test list | SPEC-05, SPEC-13 | `round3-augments.md`, `round3-enemies.md`; gap analysis GAP-04, GAP-06; split from SPEC-13 (section 11) | #162 |
| SPEC-13b | SPEC-13b: Enter the research on excluded weapons and bonuses into the register and the scope | `ready-for-agent`, `documentation` | high | new rows of the register; the sentences of `01` and `04` to `10` that call something out of scope | SPEC-13c | `round3-amps.md`, `round3-archmelee-necramech.md`, `round3-flat-and-excluded-bonuses.md`; gap analysis GAP-22; owner decision of 2026-12-29 (section 10) | #143 |
| SPEC-13d | SPEC-13d: Enter the research on beast companions, energy cost and breakable enemy parts into the register and the scope | `ready-for-agent`, `documentation` | high | new rows of the register; the sentences of `01`, `04` to `07`, `09` and `10` that leave out beast claws, energy or breakable parts | SPEC-13b | `round3-beast-companions.md`, `round3-energy-cost-and-breakable-parts.md`; owner decision of 2026-12-29 (section 10); section 11 | #163 |
| SPEC-13e | SPEC-13e: Enter the research on warframe stats into the register and the scope | `ready-for-agent`, `documentation` | medium | new rows of the register; the sentences of `04`, `09` and `10` that say warframe stats are not worked out | SPEC-13d | `round3-warframe-stats.md`; owner's question of 2026-12-29 (section 11) | #171 |
| SPEC-14 | SPEC-14: Check the spec against the current game before the code follows it | `ready-for-agent`, `documentation` | high | `00` to `10` for changes of the game; new rows of the register; session 25 of the in-game test list; `research/findings/game-changes-<date>.md`; `research/tools/manifest.json` as the procedure says | SPEC-99c, OPS-5, OPS-6 | gap analysis GAP-18 (c); continuation.md §5 | #127 |
| SPEC-15 | SPEC-15: Give flat damage after the base mods a rule | `ready-for-agent`, `documentation` | high | `01` §4.6, OQ-120, EC-01-56; rows of the flat bonuses in `04` §3, §4 and §5; BP-08 in DSG; session 24 of the in-game test list | SPEC-13b | `round3-flat-and-excluded-bonuses.md`; gap analysis GAP-22; owner decision of 2026-12-29 (section 10); R3-AU-09 | #142 |
| SPEC-16 | SPEC-16: Write the rules for operator amps | `ready-for-agent`, `documentation` | high | `06` §11.5 (new), amps in `09` §2.2, §3 and §8, in `04` §5.4, §5.10 and rows 199 to 201 of §2.14; session 27 of the in-game test list | SPEC-13b | `round3-amps.md`; owner decision of 2026-12-29 (section 10) | #144 |
| SPEC-17 | SPEC-17: Write the rules for archmelee and Necramech weapons | `ready-for-agent`, `documentation` | high | `07` §9.12 (new), `06` §11.2 and §11.6 (new), two rows of `01` Table 4.3-A and §4.8, archmelee and Necramechs in `09`; session 28 of the in-game test list | SPEC-13b | `round3-archmelee-necramech.md`; owner decision of 2026-12-29 (section 10) | #145 |
| SPEC-18 | SPEC-18: Write the rules for damage to several targets | `ready-for-agent`, `documentation` | high | `08` §9a (new); short rules on other targets in `03`, `06`, `07`; session 29 of the in-game test list | SPEC-03, SPEC-08, SPEC-13b | `round3-flat-and-excluded-bonuses.md`; `00` §1.3; owner decision of 2026-12-29 (section 10) | #146 |
| SPEC-19 | SPEC-19: Write the rules for decrees, copies of the weapon, added hits and unscheduled attacks | `ready-for-agent`, `documentation` | high | `04` §5.15 and the next free §6.n (new; planned as §6.7, which SPEC-04f has used for damage echoes), rows in `04` §5.3, §5.6, §5.7, §5.11, §6.1, §6.2; `06` §9.4, §9.5; single rules in `02` and `03`; session 26 of the in-game test list | SPEC-03, SPEC-13b | `round3-flat-and-excluded-bonuses.md` §3 to §5, §9; `round3-amps.md` R3-AMP-15; seven findings of `round3-augments.md`; owner decision of 2026-12-29 (section 10) | #147 |
| SPEC-22 | SPEC-22: Write the rules for the claws of beast companions | `ready-for-agent`, `documentation` | high | `07` §9.13 (new); rows in `04` §2.1, §3.4, §5.11, §9; `01` §4.4, §4.10; `02` §4.7 and E-2.19; `05` §11; beasts in `09`; session 31 of the in-game test list | SPEC-13d | `round3-beast-companions.md`; owner decision of 2026-12-29 (section 10); section 11 | #164 |
| SPEC-23 | SPEC-23: Write the rules for the damage from one full pool of energy, shields or gauge | `ready-for-agent`, `documentation` | medium | `06` §11.7 (new), the rows on exalted weapons in §11.3 and one sentence of E-6.7; cost per strike in `07` §8.1, §9.8; `08` §8.14 (new; planned as §8.13, which SPEC-08 has used); two rows in `04` §5.4, §5.6; session 32 of the in-game test list | SPEC-08, SPEC-13d, SPEC-25 | `round3-energy-cost-and-breakable-parts.md`, part A; owner decision of 2026-12-29 (section 10); section 11 | #165 |
| SPEC-24 | SPEC-24: Write the rules for enemy parts, phases and damage caps per instance | `ready-for-agent`, `documentation` | high | `05` §4.7 (new), its fields in §4.1 and §4.3, single rows of §4.3 to §4.5, one sentence of §8; `08` §7; session 33 of the in-game test list | SPEC-08, SPEC-13d | `round3-energy-cost-and-breakable-parts.md`, part B; `round3-amps.md` R3-AMP-09 (b); owner decision of 2026-12-29 (section 10); section 11 | #166 |
| SPEC-25 | SPEC-25: Write the rules for warframe stats worked out from the build | `ready-for-agent`, `documentation` | high | `04` §4.6 and §5.16 (new), single cells of §4.1, §4.4, §5.5, §5.6, §5.9, §5.11, §5.14 and §9; arcane helmet and frames with two bodies in `09`; SI-01, SI-06, E-10.2, §5.1 and BI-01 in DSG; session 34 of the in-game test list | SPEC-13e | `round3-warframe-stats.md`; owner's question of 2026-12-29 (section 11) | #172 |
| SPEC-20a | SPEC-20a: Re-check inspiration rows of 01, 02, 03 and 05 on v5.07 | `documentation` | medium | `00` §4.6, §5.1 and the §5.2 rows of topics 01, 02, 03, 05; "Inspiration differences" of `01`, `02`, `03`, `05`; `03` §13 (inspiration text) | — | AC-22; C-17 of T01c (D-028) moved to SPEC-00 and SPEC-03 | #22 (closed, out of scope) |
| SPEC-20b | SPEC-20b: Re-check inspiration rows of 04 and 06-09 on v5.07 | `documentation` | medium | the other §5.2 rows of `00`; "Inspiration differences" of `04`, `06`, `07`, `08`, `09`; `08` §8.8, §11 | — | second half of AC-22 | #23 (closed, out of scope) |
| SPEC-21a | SPEC-21a: Re-anchor the JS citations of 00, 01 and 02 | `documentation` | medium | `JS L` citations of `00`, `01`, `02` outside the sections of SPEC-20a and SPEC-20b; the `JS` key in `00` §0.2 | — | citations against bundle v5.07 | #24 (closed, out of scope) |
| SPEC-21b | SPEC-21b: Re-anchor the JS citations of 03, 04 and 05 | `documentation` | medium | `JS L` citations of `03`, `04`, `05` outside the sections of SPEC-20a and SPEC-20b | — | citations against bundle v5.07 | #25 (closed, out of scope) |
| SPEC-21c | SPEC-21c: Re-anchor the JS citations of 06-09 and architecture | `documentation` | medium | `JS L` citations of `06`, `07`, `08`, `09`, `optimizer.md`, `overview.md` outside the sections of SPEC-20b | — | citations against bundle v5.07 | #26 (closed, out of scope) |
| SPEC-98a | SPEC-98a: Check the multi-document clusters in documents 00 to 03 | `ready-for-agent`, `documentation` | high | `00`, `01`, `02`, `03` (corrections only); session 16 of the in-game test list | SPEC-03, SPEC-04h, SPEC-05, SPEC-08, SPEC-09, SPEC-10, SPEC-00b, SPEC-11a, SPEC-11b, SPEC-11c, SPEC-12, SPEC-15, SPEC-16, SPEC-17, SPEC-18, SPEC-19, SPEC-22, SPEC-23, SPEC-24, SPEC-25 | the clusters with a follow-up part in these documents (3.1); REG §2.2 | #27 |
| SPEC-98b | SPEC-98b: Check the multi-document clusters in document 04 | `ready-for-agent`, `documentation` | high | `04` (corrections only); session 17 of the in-game test list | SPEC-03, SPEC-04h, SPEC-05, SPEC-08, SPEC-09, SPEC-10, SPEC-11a, SPEC-11b, SPEC-11c, SPEC-12, SPEC-15, SPEC-16, SPEC-17, SPEC-18, SPEC-19, SPEC-22, SPEC-23, SPEC-24, SPEC-25 | the clusters with a follow-up part in these documents (3.1); REG §2.2 | #28 |
| SPEC-98c | SPEC-98c: Check the multi-document clusters in documents 05 to 10 | `ready-for-agent`, `documentation` | high | `05` to `10` (corrections only); session 18 of the in-game test list | SPEC-03, SPEC-04h, SPEC-05, SPEC-08, SPEC-09, SPEC-10, SPEC-11a, SPEC-11b, SPEC-11c, SPEC-12, SPEC-15, SPEC-16, SPEC-17, SPEC-18, SPEC-19, SPEC-22, SPEC-23, SPEC-24, SPEC-25 | the clusters with a follow-up part in these documents (3.1); REG §2.2 | #29 |
| SPEC-99a | SPEC-99a: Recheck documents 00 to 04 | `ready-for-agent`, `documentation` | high | `00` to `04` (corrections only) | SPEC-98a, SPEC-98b, SPEC-98c, SPEC-00b | OI §5 (last converge round); `00` §7.2; `tools/orchestration/spec-converge.js`; DSG against `00`-`04` | #30 |
| SPEC-99b | SPEC-99b: Recheck documents 05 to 10 | `ready-for-agent`, `documentation` | high | `05` to `10` (corrections only) | SPEC-98a, SPEC-98b, SPEC-98c | OI §5 (last converge round); `00` §7.2; `tools/orchestration/spec-converge.js`; DSG against `05`-`09` | #31 |
| SPEC-99c | SPEC-99c: Check all identifiers and close the audit register | `ready-for-agent`, `documentation` | high | any file of `docs/mechanics/` (corrections only); the register (first line, rows closed); the count in the in-game test list | SPEC-00b, SPEC-99a, SPEC-99b | reports of SPEC-00b and SPEC-98a to SPEC-99b; REG §2, §2.3; `00` §1.1 (note "Outdated baseline") | #32 |

### 2.2 Design application and architecture

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| DES-1 | DES-1: Apply the design and Update 45 to the domain model | `ready-for-agent`, `documentation` | high | `docs/architecture/domain-model.md` | SPEC-99c, OPEN-1, SPEC-14 | DSG §8 `domain-model.md` items 1-6; check: AC-01, AC-02, AC-03, AC-04, AC-07, AC-10, AC-12, AC-15, AC-30, AC-42, AC-43, AC-52, AC-59, AC-91, AC-131, AC-132, AC-182, AC-192; owner decision of 2026-12-28 (section 7) | #34 |
| DES-2 | DES-2: Apply the design to the server API | `ready-for-agent`, `documentation` | medium | `docs/architecture/server-api.md` | DES-1 | DSG §8 `server-api.md`; `ui-direction.md` §4 (damage change per card, `server-api.md` §5.7); check: AC-59, AC-184, AC-188; owner decision of 2026-12-28 (section 7) | #35 |
| DES-3 | DES-3: Apply the design to the engine document | `ready-for-agent`, `documentation` | medium | `docs/architecture/engine.md`; one note at the top of `optimizer.md` | DES-1 | DSG §8 `engine.md`; check: AC-17, AC-19, AC-171, AC-184; owner decision of 2026-12-28 (section 7) | #36 |
| DES-4 | DES-4: Apply the design to the frontend document | `ready-for-agent`, `documentation` | medium | `docs/architecture/frontend.md` | DES-2 | DSG §8 `frontend.md`; DSG §7; check: AC-59, AC-184, AC-188; owner decision of 2026-12-28 (section 7) | #37 |
| DES-5 | DES-5: Apply the design and data rules to the pipeline document | `ready-for-agent`, `documentation` | medium | `docs/data/pipeline.md` | DES-1 | primary: AC-144; DSG §8 `pipeline.md`; check: AC-01, AC-03, AC-04, AC-08, AC-09, AC-16, AC-23, AC-60, AC-63, AC-112, AC-114, AC-115, AC-120, AC-126, AC-128, AC-153, AC-177, AC-180, AC-191, AC-195; owner decision of 2026-12-28 (section 7); enemies without a module record and vectors of SPEC-12 (section 9) | #38 |
| DES-6 | DES-6: Apply the design to the testing and overview documents | `ready-for-agent`, `documentation` | medium | `docs/architecture/testing.md`, `overview.md` | DES-1 | DSG §8 `testing.md`; ruling of OPEN-1 on C-22; owner decision of 2026-12-28 (section 7) | #39 |
| DES-7 | DES-7: Update the work breakdown and add the new tasks | `ready-for-agent`, `documentation` | medium | `docs/architecture/work-breakdown.md` | DES-2, DES-3, DES-4, DES-5, DES-6 | DSG §8 `work-breakdown.md`; section 5.3 of this plan; OI §1 (doc-check names, C-18), OI §3 item 15; check: AC-01, AC-23, AC-33; owner decision of 2026-12-28 (section 7); gap analysis §9.2 | #40 |
| DES-8 | DES-8: Apply the approved look to the architecture documents | `ready-for-agent`, `documentation` | medium | `docs/architecture/frontend.md`, `ui-direction.md`; the art parts of `pipeline.md` and `server-api.md`; in WB the sections T59 and T60 and those of the screen tasks | DES-7 | `docs/architecture/ui-direction.md`; gap analysis GAP-08 to GAP-10; owner decision of 2026-12-29 (section 10) | #148 |
| DES-9 | DES-9: Bring the optimizer document in line with the chosen algorithm | `deferred`, `documentation` | medium | `docs/architecture/optimizer.md`; the optimizer parts of `engine.md`, `testing.md` and WB | DES-3, RES-7 | DSG §8 `optimizer.md`; RES-7; taken out of DES-3 | #150 |

### 2.3 Open items

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| OPEN-1 | OPEN-1: Rule on the waiting contract requests | `documentation` | medium | `CONTRACTS.md` | — | OI §2: T01c C-17 to C-22, T01b C-17 to C-21 and C-23 to C-25 (renumbered); C-4 and C-12 stay with T01d | #33 (closed, done) |
| OPEN-2 | OPEN-2: Build the research/external rebuild script | `enhancement` | medium | `research/tools/**`, `research/README.md`; section 4 step 3 of `docs/project/continuation.md`; OI §6 | — | OI §6; `research/external/STATUS.md`; `tools/orchestration/archive/external-rebuild-kit.js`; owner decision of 2026-12-28 (section 7); the five community spreadsheets (ruling R-G) | #21 (closed, done) |

### 2.4 Wave 0

T03, T03b and T03c are wave 1 in WB. They stand here because the contract review T43 must see their files.

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T01d | T01d: Sync the model types to the corrected spec | `ready-for-agent`, `enhancement` | high | WB T01d "Owns"; `xtask/src/spec_sync.rs`, `xtask/src/lint_engine.rs`, two command rows of `xtask/src/main.rs` | DES-7, OPEN-1 | T01d; OI §1, §2 (C-4, C-12), §4 (T01c lint list); check: AC-01, AC-02, AC-03, AC-04, AC-07, AC-10, AC-11, AC-12, AC-15, AC-20, AC-30, AC-42, AC-53, AC-59, AC-64, AC-73, AC-91, AC-130, AC-131, AC-132, AC-133, AC-139, AC-182, AC-192; owner decision of 2026-12-28 (section 7) | #41 |
| T42 | T42: Add behaviour and scenario-state contract types | `ready-for-agent`, `enhancement` | medium | new `crates/wfd-model/src/behaviour.rs`; `crates/wfd-model/src/{build,scenario,enemy,frame,rules,curated}.rs` and `src/{api,message}/**`; the generated TypeScript and schema files | T01d | new; DSG §8 `domain-model.md` items 1-6, `server-api.md`, row T01d; check: AC-43, AC-52, AC-59, AC-131, AC-184 | #42 |
| T02a | T02a: Build the engine skeleton and internal contracts | `ready-for-agent`, `enhancement` | high | WB §8 row T02a | T42 | T02a; check: AC-02, AC-03, AC-45, AC-46, AC-47, AC-54, AC-59, AC-64, AC-73, AC-100 | #43 |
| T02b | T02b: Build the data and build-code skeletons | `ready-for-agent`, `enhancement` | medium | WB §8 row T02b | T42 | T02b | #44 |
| T02c | T02c: Build the datagen skeleton | `ready-for-agent`, `enhancement` | medium | WB §8 row T02c | T42 | T02c; check: AC-23, AC-60, AC-115, AC-144 | #45 |
| T02d | T02d: Build the server skeleton | `ready-for-agent`, `enhancement` | medium | `crates/wfd-server/**` (first version) | T42, T02a, T02b | T02d | #46 |
| T02e | T02e: Build the optimizer skeleton | `deferred`, `enhancement` | medium | `crates/wfd-opt/**` (first version) | T02a, T02b, DES-9 | taken out of T02d | #151 |
| T03 | T03: Fix the review issues of the mini fixtures | `ready-for-agent`, `bug` | high | `data/fixtures/**`, `crates/wfd-model/tests/fixtures.rs` | T01d | T03 (review fixes); OI §3 items 1-15, §4 (T03); check: AC-01, AC-03, AC-04, AC-05, AC-06, AC-20, AC-57 | #47 |
| T03b | T03b: Write the rule tables | `ready-for-agent`, `enhancement` | medium | WB §8 row T03b; new `data/curated/rules/behaviour_fields.toml` | T42 | T03b; DSG §8 row T03b; check: AC-04, AC-06, AC-07, AC-10, AC-12, AC-15, AC-21, AC-28, AC-29, AC-31, AC-36, AC-42, AC-43, AC-50, AC-53, AC-58, AC-59, AC-66, AC-73, AC-75, AC-83, AC-91, AC-93, AC-120, AC-124, AC-125, AC-128, AC-130, AC-131, AC-132, AC-133, AC-137, AC-139, AC-140, AC-144, AC-161 | #48 |
| T03c | T03c: Write the melee hand tables | `ready-for-agent`, `enhancement` | medium | WB §8 row T03c | T01d | T03c; check: AC-35, AC-66, AC-67, AC-93, AC-96, AC-97, AC-98, AC-100, AC-101, AC-109, AC-110, AC-111, AC-142, AC-147, AC-151, AC-152, AC-155, AC-178, AC-192, AC-193, AC-194, AC-196, NF-7, NF-8 | #49 |
| T43 | T43: Review the whole contract before wave 1 | `ready-for-agent`, `enhancement` | high | corrections in files of T01d, T42, T02a-T02d, T03, T03b, T03c, recorded in `CONTRACTS.md` | T02a, T02b, T02c, T02d, T03, T03b, T03c | new; continuation.md §5 step 3 | #50 |

### 2.5 Wave 1

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T04 | T04: Implement game data loading and build legality | `ready-for-agent`, `enhancement` | medium | WB §8 row T04 | T43 | T04; check: AC-05, AC-06, AC-07, AC-13, AC-25, AC-31, AC-32, AC-33, AC-39, AC-41, AC-43, AC-103, AC-105, AC-120, AC-136, AC-137, AC-144, AC-166, NF-4 | #51 |
| T05 | T05: Fetch and parse the game data sources | `ready-for-agent`, `enhancement` | medium | WB §8 row T05 | T43 | T05; DSG §8 row T05 (pages move to T44); check: AC-01, AC-23, AC-24, AC-128, AC-162 | #52 |
| T06 | T06: Implement engine compile levels L0 to L2 | `ready-for-agent`, `enhancement` | high | WB §8 row T06, except `compile/monotone.rs` | T43 | T06; DSG E-10.2; check: AC-02, AC-04, AC-21, AC-27, AC-30, AC-34, AC-40, AC-42, AC-52, AC-118, AC-131, AC-164, AC-168, AC-175 | #53 |
| T07 | T07: Implement the engine enemy side | `ready-for-agent`, `enhancement` | high | WB §8 row T07 | T43 | T07; DSG §8 row T07; check: AC-04, AC-11, AC-14, AC-15, AC-16, AC-17, AC-19, AC-21, AC-28, AC-51, AC-122, AC-124, AC-125, AC-126, AC-128, AC-185 | #54 |
| T08a | T08a: Implement ranged firing stats and schedule | `ready-for-agent`, `enhancement` | high | WB §8 row T08a | T43 | T08a; DSG BP-15, 16, 21, 23; check: AC-07, AC-08, AC-09, AC-23, AC-24, AC-70, AC-71, AC-72, AC-75, AC-76, AC-77, AC-78, AC-80, AC-81, AC-82, AC-83, AC-84, AC-85, AC-90, AC-91, AC-145, AC-158, AC-159, AC-160, AC-161, AC-163, AC-171, AC-179, AC-182, AC-183, AC-187, AC-191, AC-198, NF-2 | #55 |
| T08b | T08b: Implement melee timing, combo and schedule | `ready-for-agent`, `enhancement` | high | WB §8 row T08b | T43 | T08b; DSG BP-07, BP-14, toggle T-11; check: AC-10, AC-35, AC-45, AC-90, AC-94, AC-98, AC-99, AC-102, AC-103, AC-104, AC-105, AC-106, AC-107, AC-108, AC-142, AC-148, AC-149, AC-152, AC-153, AC-154, AC-155, AC-156, AC-157, AC-193, NF-9 | #56 |
| T09 | T09: Write the spec-vector harness and twins | `ready-for-agent`, `enhancement` | medium | WB §8 row T09 | T43 | T09; check: AC-05, AC-07, AC-11, AC-15, AC-17, AC-18, AC-24, AC-41, AC-64, AC-67, AC-75, AC-94, AC-97, AC-98, AC-121, AC-122, AC-171, AC-192 | #57 |
| T10 | T10: Implement build codes | `ready-for-agent`, `enhancement` | medium | WB §8 row T10 | T43, T04 | T10; DSG §7.7, §8 row T10; check: AC-59 | #58 |
| T11 | T11: Implement the server skeleton | `ready-for-agent`, `enhancement` | medium | WB §8 row T11 | T43, T04 | T11 | #59 |
| T12 | T12: Build the frontend foundation | `ready-for-agent`, `enhancement` | medium | WB §8 row T12 | T42, DES-8 | T12 | #60 |
| T44 | T44: Import tables from wiki pages | `ready-for-agent`, `enhancement` | medium | new `crates/wfd-datagen/src/pages/**` with its fixtures; page entries of `data/sources.lock.toml` | T05 | new; DSG §3.6, §8 row T05 and `pipeline.md` §5.4; check: AC-07, AC-60, AC-61, AC-114, AC-115, AC-120, AC-161 | #61 |
| T45 | T45: Resolve behaviour profiles in the engine | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/profile/**` and its tests | T06 | new; DSG §3.1 (E-10.1 step 1), §4 (E-10.2), §6.2, §8 rows T06, T13; check: AC-10, AC-52, AC-59, AC-91, AC-93, AC-131, AC-132, AC-182 | #62 |

### 2.6 Wave 2

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T13 | T13: Implement the per-hit resolve stages | `ready-for-agent`, `enhancement` | high | WB §8 row T13 | T06, T08a, T08b, T45 | T13; DSG BP-01 to BP-10, BP-25; check: AC-02, AC-03, AC-04, AC-05, AC-07, AC-09, AC-12, AC-20, AC-21, AC-23, AC-27, AC-29, AC-30, AC-33, AC-34, AC-35, AC-36, AC-40, AC-50, AC-55, AC-57, AC-58, AC-59, AC-60, AC-61, AC-62, AC-63, AC-64, AC-65, AC-66, AC-67, AC-68, AC-69, AC-75, AC-83, AC-84, AC-87, AC-89, AC-92, AC-93, AC-94, AC-97, AC-110, AC-112, AC-113, AC-114, AC-115, AC-116, AC-117, AC-118, AC-120, AC-130, AC-132, AC-134, AC-140, AC-146, AC-161, AC-172, AC-175, AC-176, AC-181, AC-186, AC-190, AC-192, AC-193, AC-196, AC-197, NF-5, NF-9 | #63 |
| T14 | T14: Implement status effects and mechanics | `ready-for-agent`, `enhancement` | xhigh | WB §8 row T14, except the three modules of T48 | T13, T07 | T14; DSG §8 row T14 (rest in T48), toggle T-44 `tick_count`, `dot_groups`, `extra_hit_order`; check: AC-02, AC-03, AC-05, AC-18, AC-19, AC-20, AC-27, AC-28, AC-46, AC-47, AC-50, AC-53, AC-54, AC-56, AC-119, AC-121, AC-123, AC-127, AC-128, AC-130, AC-133, AC-138, AC-143, AC-173, AC-174, AC-189 | #64 |
| T15a | T15a: Implement the EV kernel and steady metrics | `ready-for-agent`, `enhancement` | high | WB §8 row T15a | T13, T14, T07, T08a, T08b | T15a; check: AC-18, AC-19, AC-47, AC-171 | #65 |
| T15b | T15b: Implement the EV window walk | `ready-for-agent`, `enhancement` | xhigh | WB §8 row T15b | T15a | T15b; check: AC-18, AC-28, AC-40 | #66 |
| T15c | T15c: Implement the expected time to kill | `ready-for-agent`, `enhancement` | high | `crates/wfd-engine/src/ev/ttk.rs`, `tests/properties.rs`, `benches/{steady,window}.rs` | T15b | T15c; toggle T-44 `health_rounding`; check: AC-17, AC-19 | #67 |
| T15d | T15d: Implement the optimizer's bounds, fast window and kernel | `deferred`, `enhancement` | xhigh | `crates/wfd-engine/src/ev/{bound,window_fast,opt_kernel}.rs`, `src/compile/monotone.rs`, `tests/monotone_readers.rs`, `benches/bound.rs` | T06, T15c, DES-9 | taken out of T15c and T06; DSG T-44 `health_rounding` | #152 |
| T16 | T16: Implement the Monte Carlo simulator | `ready-for-agent`, `enhancement` | xhigh | WB §8 row T16 | T13, T14, T07, T08a, T08b | T16; toggle T-44 `health_rounding`; check: AC-17, AC-18, AC-19, AC-40, AC-47, AC-95, AC-145 | #68 |
| T17 | T17: Assemble outputs, traces and probes | `ready-for-agent`, `enhancement` | high | WB §8 row T17 | T09, T15c, T16, T46, T47, T48 | T17 (behaviour rows move to T51); check: AC-19, AC-34, AC-40, AC-171, AC-184 | #72 |
| T18 | T18: Join, derive and emit the game data | `ready-for-agent`, `enhancement` | high | WB §8 row T18 | T04, T05, T03b, T03c | T18 (rules move to T50); check: AC-03, AC-04, AC-08, AC-09, AC-14, AC-16, AC-20, AC-21, AC-23, AC-60, AC-61, AC-62, AC-63, AC-64, AC-65, AC-66, AC-67, AC-68, AC-69, AC-75, AC-84, AC-97, AC-98, AC-108, AC-110, AC-112, AC-115, AC-120, AC-122, AC-126, AC-128, AC-144, AC-152, AC-153, AC-155, AC-172, AC-173, AC-177, AC-178, AC-180, AC-191, AC-195, AC-196 | #74 |
| T19 | T19: Build the effects importer, validators and curation tools | `ready-for-agent`, `enhancement` | medium | WB §8 row T19 | T18 | T19 (behaviour files move to T49); check: AC-02, AC-03, AC-04, AC-08, AC-16, AC-23, AC-28, AC-31, AC-112, AC-120, AC-126, AC-144, AC-153 | #75 |
| T20 | T20: Curate the primary weapon mods | `ready-for-agent`, `enhancement` | medium | WB table of T20-T29, row T20; `data/validation/coverage/T20.toml` | T19 | T20; check: AC-05, AC-20, AC-25, AC-28, AC-31, AC-32, AC-38, AC-39, AC-77, AC-112, AC-159, AC-165, AC-168, AC-176 | #76 |
| T21 | T21: Curate the secondary weapon mods | `ready-for-agent`, `enhancement` | medium | WB table of T20-T29, row T21; `data/validation/coverage/T21.toml` | T19 | T21; check: AC-05, AC-12, AC-13, AC-20, AC-25, AC-28, AC-29, AC-31, AC-32, AC-40, AC-165, AC-168 | #77 |
| T22 | T22: Curate the melee mods and stances | `ready-for-agent`, `enhancement` | medium | WB table of T20-T29, row T22; `data/validation/coverage/T22.toml` | T19 | T22; check: AC-05, AC-20, AC-25, AC-31, AC-105, AC-108, AC-112, AC-168 | #78 |
| T23 | T23: Curate arcanes and set bonuses | `ready-for-agent`, `enhancement` | medium | WB table of T20-T29, row T23; `data/validation/coverage/T23.toml` | T19 | T23; check: AC-07, AC-12, AC-13, AC-26, AC-27, AC-30, AC-37, AC-41, AC-57, AC-144, AC-146, AC-164, AC-166, AC-167, AC-168, AC-169, NF-4 | #79 |
| T24 | T24: Curate shards, auras, warframe mods and the warframe stats they change | `ready-for-agent`, `enhancement` | medium | WB table of T20-T29, row T24; `data/validation/coverage/T24.toml` | T19 | T24; DSG §8 row T24, §5.1 (Strength sources); check: AC-27, AC-32, AC-41, AC-42, AC-52 | #80 |
| T25 | T25: Curate ability buffs and custom stats | `ready-for-agent`, `enhancement` | medium | `data/curated/{buff,custom}/` except `buff/{debuff,amp,decree,copy}/`; `data/validation/coverage/T25.toml` | T19 | T25 (debuffs move to T52); DSG BI-01, BI-02, BI-03, BI-05, BI-06; check: AC-32, AC-43, AC-44, AC-45, AC-46, AC-48, AC-52, AC-53, AC-54, AC-130, AC-131, AC-132, AC-133, AC-136, AC-138, AC-140, NF-10 | #81 |
| T26 | T26: Curate the Incarnon perks of primary weapons | `ready-for-agent`, `enhancement` | medium | WB table of T20-T29, row T26; `data/validation/coverage/T26.toml` | T19 | T26; check: AC-33, AC-34, AC-35, AC-36, AC-162, AC-170, AC-174, AC-176, AC-190 | #82 |
| T27 | T27: Curate the Incarnon perks of secondary weapons | `ready-for-agent`, `enhancement` | medium | WB table of T20-T29, row T27; `data/validation/coverage/T27.toml` | T19 | T27; check: AC-33, AC-34, AC-35, AC-162, AC-170, AC-174, AC-175, AC-190, NF-5 | #83 |
| T28 | T28: Curate the Incarnon perks of melee weapons | `ready-for-agent`, `enhancement` | medium | WB table of T20-T29, row T28; `data/validation/coverage/T28.toml` | T19 | T28; check: AC-33, AC-35, AC-94, AC-103, AC-104, AC-148, AC-170, AC-178, AC-189, AC-194 | #84 |
| T29 | T29: Curate enemies, arch-gun, companion and augment mods | `ready-for-agent`, `enhancement` | medium | WB table of T20-T29, row T29; `data/validation/coverage/T29.toml` | T19 | T29; DSG `W:Parazon` flag list (OQ-1011); check: AC-15, AC-16, AC-28, AC-32, AC-68, AC-124, AC-125, AC-126; findings of RES-6 | #85 |
| T30 | T30: Build the loadout screens | `ready-for-agent`, `enhancement` | medium | WB §8 row T30 | T12, DES-8, T59 | T30 (behaviour panel moves to T57) | #86 |
| T31 | T31: Build the target and results screens | `ready-for-agent`, `enhancement` | medium | WB §8 row T31 | T12, DES-8 | T31 (state inputs move to T58); check: AC-184, AC-188 | #87 |
| T46 | T46: Implement ranged gauges, recalls and form cycles | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/schedule/{gauge,recall,form_cycle}.rs` and their tests | T08a, T45 | new, split from T08a; DSG BP-20, 22, 27, §8 row T08a; check: AC-73, AC-74, AC-76, AC-79, AC-86, AC-88, AC-162, AC-171, AC-195, NF-1, NF-2 | #69 |
| T47 | T47: Implement weapon-unique melee attacks | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/schedule/melee_unique.rs` and its tests | T08b, T45 | new, split from T08b; DSG BP-11 to BP-13, `zenistar_disc`, `slide_loop` charges, §8 row T08b; check: AC-66, AC-67, AC-93, AC-95, AC-96, AC-97, AC-99, AC-100, AC-101, AC-106, AC-109, AC-110, AC-111, AC-147, AC-151, AC-156, AC-178, AC-194, AC-196, NF-7, NF-8 | #70 |
| T48 | T48: Implement magazine elements, echo and melee copies | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/mechanics/{magazine_element,echo,melee_copies}.rs` and their tests | T14 | new, split from T14; DSG BI-02, BI-03, BI-05, §8 row T14; check: AC-45, AC-46, AC-53, AC-54, AC-133, AC-138 | #71 |
| T49 | T49: Load and guard the hand-kept behaviour records | `ready-for-agent`, `enhancement` | medium | new `crates/wfd-datagen/src/behaviour/{records,guards,watch}.rs`; `data/curated/behaviour/README.md` | T18, T44 | new; DSG §3.3, §3.5, §8 row T19, `testing.md` (alternatives, dates); check: AC-08, AC-62, AC-102, AC-114, AC-158 | #88 |
| T50 | T50: Implement the behaviour detection rules | `ready-for-agent`, `enhancement` | high | new `crates/wfd-datagen/src/behaviour/{rules,emit}.rs`; `data/generated/behaviour/**` (generated) | T49 | new; DSG §3.1 to §3.8, §8 row T18, `testing.md` (table 3.8); check: AC-07, AC-23, AC-58, AC-59, AC-60, AC-61, AC-63, AC-65, AC-66, AC-67, AC-68, AC-69, AC-113, AC-114, AC-115, AC-161, AC-172, AC-173, AC-174, AC-175, AC-179, AC-181, AC-191, AC-192, AC-196 | #89 |
| T51 | T51: Report behaviour rows and their alternatives | `ready-for-agent`, `enhancement` | medium | new `crates/wfd-engine/src/behaviour_report.rs`, its tests and benchmark | T17, T45 | new; DSG §7.1, §7.4, §7.5, §7.8, §8 row T17, OQ-1012; check: AC-59 | #90 |
| T52 | T52: Curate debuffs, vulnerabilities and armor strips | `ready-for-agent`, `enhancement` | medium | `data/curated/buff/debuff/`; `data/validation/coverage/T52.toml` | T19 | new, split from T25; DSG BI-04, toggle T-43 presets; check: AC-48, AC-49, AC-50, AC-51, AC-129, AC-135, AC-139, AC-140, AC-141 | #91 |
| T53 | T53: Write behaviour records for primary weapons | `ready-for-agent`, `enhancement` | medium | `data/curated/behaviour/primary/`; `data/validation/coverage/T53.toml` | T19, T50 | new, split from the T20-T29 batches; DSG §3.4, §3.5, §8 row T20 to T22, T29; check: AC-07, AC-08, AC-58, AC-61, AC-62, AC-65, AC-69, AC-76, AC-78, AC-80, AC-81, AC-82, AC-83, AC-84, AC-85, AC-89, AC-91, AC-114, AC-160, AC-172, AC-173, AC-174, AC-179, AC-182, AC-191, NF-1, NF-2, NF-3, NF-6 | #92 |
| T54 | T54: Write behaviour records for secondary weapons | `ready-for-agent`, `enhancement` | medium | `data/curated/behaviour/secondary/`; `data/validation/coverage/T54.toml` | T19, T50 | new, split from the T20-T29 batches; DSG §3.4, §3.5, §8 row T20 to T22, T29; check: AC-07, AC-08, AC-09, AC-50, AC-58, AC-61, AC-64, AC-65, AC-69, AC-72, AC-75, AC-78, AC-79, AC-86, AC-87, AC-88, AC-91, AC-114, AC-160, AC-161, AC-174, AC-175, AC-181, AC-198, NF-1, NF-2, NF-3, NF-5 | #93 |
| T55 | T55: Write behaviour records for melee weapons | `ready-for-agent`, `enhancement` | medium | `data/curated/behaviour/melee/`; `data/validation/coverage/T55.toml` | T19, T50 | new, split from the T20-T29 batches; DSG §3.4, §3.5, §8 row T20 to T22, T29; check: AC-35, AC-66, AC-67, AC-69, AC-93, AC-94, AC-96, AC-97, AC-99, AC-100, AC-101, AC-102, AC-109, AC-110, AC-111, AC-146, AC-149, AC-150, AC-151, AC-153, AC-154, AC-155, AC-156, AC-157, AC-178, AC-194, AC-196, NF-7, NF-8, NF-9 | #94 |
| T56 | T56: Write behaviour records for other weapon classes | `ready-for-agent`, `enhancement` | medium | `data/curated/behaviour/{archgun,exalted,companion}/`; `data/validation/coverage/T56.toml` | T19, T50 | new, split from the T20-T29 batches; DSG §3.4, §3.5, §8 row T20 to T22, T29; check: AC-07, AC-08, AC-55, AC-63, AC-68, AC-69, AC-71, AC-73, AC-74, AC-78, AC-90, AC-92, AC-114, AC-156, AC-158, AC-195, AC-196, NF-1, NF-2 | #95 |
| T57 | T57: Build the weapon behaviour panel | `ready-for-agent`, `enhancement` | medium | new `frontend/src/features/behaviour/**`, `frontend/src/i18n/en/behaviour.json`, `frontend/e2e/behaviour.spec.ts` | T30, T31, DES-8 | new; DSG §7, OD-3, §8 row T30, `frontend.md`; check: AC-59 | #96 |
| T58 | T58: Build the state, buff and enemy override panels | `ready-for-agent`, `enhancement` | medium | new `frontend/src/features/state/**`, `frontend/src/i18n/en/state.json`, `frontend/e2e/state.spec.ts` | T31, DES-8 | new; DSG §4, §5.2, §6.3, §7.1, §8 row T31; check: AC-43, AC-51, AC-52, AC-124, AC-131, AC-132, AC-133, AC-139 | #97 |
| T59 | T59: Build the shared mod card and slot components | `ready-for-agent`, `enhancement` | medium | new `frontend/src/design/modcard/**`, `frontend/src/i18n/en/modcard.json`, `frontend/e2e/modcard.spec.ts` | T12, DES-8 | gap analysis GAP-08; section 5.3; owner decision of 2026-12-29 (section 10) | #154 |
| T60 | T60: Fetch, cache and serve the game art | `ready-for-agent`, `enhancement` | medium | new `crates/wfd-datagen/src/art/**`, `data/art_files.toml`; `crates/wfd-server/src/routes/img.rs` | T05, T11, T59, DES-8 | gap analysis GAP-09; section 5.3; owner decision of 2026-12-29 (section 10) | #155 |

### 2.7 Wave 3

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T32 | T32: Implement the optimizer core | `deferred`, `enhancement` | xhigh | WB §8 row T32 | T04, T15d, T02e | T32; check: AC-06, AC-25 | #98 |
| T33 | T33: Implement the optimizer driver | `deferred`, `enhancement` | high | WB §8 row T33 | T32, T16, T51 | T33; DSG §7.5, §8 row T33; check: AC-06 | #99 |
| T34 | T34: Wire the server to engine and data | `ready-for-agent`, `enhancement` | medium | `crates/wfd-server/src/routes/{calc,timeline,explain,build,data}.rs` | T10, T11, T17, T18, T50, T51 | T34; DSG §8 row T34 (`want.alternatives`); damage change per card (`server-api.md` §5.7) | #100 |
| T34b | T34b: Wire the optimizer into the server | `deferred`, `enhancement` | medium | `crates/wfd-server/src/routes/optimize.rs`, the command `optimize` | T33, T34 | taken out of T34 | #153 |
| T35 | T35: Build the optimizer page | `deferred`, `enhancement` | medium | `frontend/src/features/optimizer/**`, `frontend/src/i18n/en/optimizer.json`, `frontend/e2e/features/FT-{34..39}-*.spec.ts` | T12, T59, T34b, DES-8 | T35 | #101 |
| T69 | T69: Build the data and about pages | `ready-for-agent`, `enhancement` | medium | `frontend/src/features/{data,about}/**`, their i18n files, `frontend/e2e/data.spec.ts` | T12, T34, DES-8 | taken out of T35 | #160 |
| T36 | T36: Record golden results from the inspiration v5.07 | `enhancement` | medium | WB §8 row T36 | — | T36; bundle v5.07 only; check: AC-22 | #102 (closed, out of scope) |
| T37 | T37: Measure and tune performance | `ready-for-agent`, `enhancement` | medium | WB §8 row T37 | T15c, T16 | T37 | #103 |
| T38 | T38: Complete the end-to-end tests | `ready-for-agent`, `enhancement` | medium | WB §8 row T38 | T30, T31, T34, T57, T58, HUMAN-4, T68, T69, T74, T76 | T38 | #104 |
| T39 | T39: Package the release binaries | `ready-for-agent`, `enhancement` | medium | WB §8 row T39 | T34, T38, T61 | T39; nothing is published | #105 |
| T61 | T61: Run the finished app on the real data for one weapon of every class | `ready-for-agent`, `enhancement` | medium | new `frontend/e2e/real/**`, `xtask/src/weapon_sweep.rs`; project "real" in `frontend/playwright.config.ts` | T18, T20, T21, T22, T23, T24, T25, T26, T27, T28, T29, T38, T53, T54, T55, T56, T65, T66, T67, T70, T71, T72, T73, T75 | gap analysis GAP-11; section 5.3 | #132 |
| T62 | T62: Check the optimizer on real weapons | `deferred`, `enhancement` | high | new `crates/wfd-opt/tests/real_pool.rs`, `research/findings/optimizer-check.md`; the optimizer rows of `docs/architecture/performance.md` | T20, T21, T22, T23, T24, T25, T26, T27, T28, T29, T53, T54, T55, T56, T35 | gap analysis GAP-12; section 5.3 | #133 |
| T63 | T63: Model the items that curation had to leave out | `ready-for-agent`, `enhancement` | high | `crates/wfd-model/src/{effect,mechanic}.rs`, `crates/wfd-engine/src/mechanics/**`, the files of the items concerned, their spec rows | T17, T65, T66, T70, T71, T75, T20, T21, T22, T23, T24, T25, T26, T27, T28, T29, T52, T53, T54, T55, T56 | gap analysis GAP-07 (b); section 5.3 | #134 |
| T65 | T65: Implement operator amps | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/schedule/energy.rs`, `crates/wfd-datagen/src/join/amp.rs`, `crates/wfd-data/src/legality/amp.rs`, `data/curated/{weapon_mod,overrides/weapons,arcane,buff}/amp/`; `data/validation/coverage/T65.toml` | T17, T19 | SPEC-16; section 5.3 | #156 |
| T66 | T66: Implement archmelee and Necramech weapons | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/schedule/archmelee.rs`, `crates/wfd-datagen/src/join/necramech.rs`, `crates/wfd-data/src/legality/necramech.rs`, `data/curated/{weapon_mod,overrides/weapons}/{archmelee,necramech}/`, `data/curated/frame_mod/necramech/`; `data/validation/coverage/T66.toml` | T17, T19 | SPEC-17; section 5.3 | #157 |
| T67 | T67: Implement damage to several targets | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/targets/**`, `tests/several_targets.rs`, `benches/targets.rs`; `data/curated/rules/several_targets.toml` | T17, T19 | SPEC-18; section 5.3 | #158 |
| T68 | T68: Build the screens for amps, archmelee, Necramechs and several targets | `ready-for-agent`, `enhancement` | medium | new `frontend/src/features/{amp,necramech,targets}/**`, their i18n files, `frontend/e2e/{amp,necramech,targets}.spec.ts` | T30, T31, DES-8 | SPEC-16 to SPEC-18; section 5.3 | #159 |
| T70 | T70: Implement decrees, copies of the weapon, added hits and stored damage | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/mechanics/{added_hit,weapon_copy,stored_damage,refill}.rs`, `src/schedule/placed.rs`, `data/curated/buff/{decree,copy}/`; `data/validation/coverage/T70.toml` | T17, T19 | SPEC-19, SPEC-15 (refill); section 5.3 | #161 |
| T71 | T71: Implement the claws of beast companions | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/compile/beast.rs`, `crates/wfd-datagen/src/join/beast.rs`, `crates/wfd-data/src/legality/beast.rs`, `data/curated/{weapon_mod,overrides/weapons}/beast/`; `data/validation/coverage/T71.toml` | T17, T19 | SPEC-22; section 5.3 | #167 |
| T72 | T72: Implement the damage from one full pool of energy, shields or gauge | `ready-for-agent`, `enhancement` | medium | new `crates/wfd-engine/src/schedule/resource.rs`, `tests/pool_damage.rs`; `data/curated/rules/weapon_costs.toml` | T65, T75 | SPEC-23; section 5.3 | #168 |
| T73 | T73: Implement enemy parts, phases and damage caps per instance | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/enemy/states.rs`, `tests/enemy_states.rs`; `data/curated/overrides/enemy_states/`; `data/validation/coverage/T73.toml` | T17, T29 | SPEC-24; section 5.3 | #169 |
| T74 | T74: Build the screens for beast companions, damage per full pool and enemy states | `ready-for-agent`, `enhancement` | medium | new `frontend/src/features/{beast,resource,enemystate}/**`, their i18n files, `frontend/e2e/{beast,resource,enemystate}.spec.ts` | T30, T31, DES-8 | SPEC-22 to SPEC-24; section 5.3 | #170 |
| T75 | T75: Work out the stats of the warframe from the build | `ready-for-agent`, `enhancement` | high | new `crates/wfd-engine/src/compile/frame_stats.rs`, `tests/frame_stats.rs`, `crates/wfd-datagen/src/join/frame_stats.rs`; `data/curated/rules/{frame_stats,arcane_helmets}.toml` | T17, T20, T23, T24, T25, T29 | SPEC-25; section 5.3 | #173 |
| T76 | T76: Build the panel for the stats of the warframe | `ready-for-agent`, `enhancement` | medium | new `frontend/src/features/framestats/**`, `frontend/src/i18n/en/framestats.json`, `frontend/e2e/framestats.spec.ts` | T30, T31, T58, DES-8 | SPEC-25; section 5.3 | #174 |

### 2.8 Wave 4

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| T40 | T40: Audit the accuracy against the game | `ready-for-agent`, `enhancement` | xhigh | WB §8 row T40 | T17, T20, T21, T22, T23, T24, T25, T26, T27, T28, T29, T52, T53, T54, T55, T56, T63, T65, T66, T67, T71, T72, T73, T75 | T40; `00` §1.4; in-game test list; owner decision of 2026-12-28 (section 7) | #106 |
| T64 | T64: Fix what the accuracy audit and the closing comments report | `ready-for-agent`, `bug` | high | any file that a finding names, recorded in `CONTRACTS.md` | T40, T61 | gap analysis GAP-13; section 5.3 | #135 |
| T41 | T41: Bring the documents in line with the build | `ready-for-agent`, `documentation` | medium | WB §8 row T41 | T37, T39, T40, T64 | T41; DSG §8 (all applied) | #107 |

### 2.9 Human

The owner answered HUMAN-2 and HUMAN-3 on 2026-12-29 (section 10), and both are closed. HUMAN-1 blocks nothing. HUMAN-4 and HUMAN-5 wait until there is something to try.

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| HUMAN-1 | HUMAN-1: Run the in-game tests | `needs-human`, `documentation` | — | "Result:" lines of `research/test-cases/in-game-tests-2026-12.md` | — | the 145 tests of the test file (61 needed, 15 partly open); DSG §9.3 and Review notes "Not settled" point 1; REG §4.1; OI §5 (`OQ-` items) | #108 |
| HUMAN-2 | HUMAN-2: Owner decisions on licences, releases, scope and four app options | `needs-human`, `documentation` | — | `docs/project/decisions.md`; `docs/project/manager-log.md` §1 | — | DSG §9.1 (OD-3 to OD-6), §9.2 (page against data module); Q-U1 of `overview.md` AD-11; gap analysis §8, questions 2 to 6 | #73 (closed, answered) |
| HUMAN-3 | HUMAN-3: Approve the look of the interface | `needs-human`, `documentation` | — | `docs/project/decisions.md` §1; `docs/project/manager-log.md` §1 | — | `docs/architecture/ui-direction.md` §9; gap analysis GAP-08, GAP-10 | #128 (closed, answered) |
| HUMAN-4 | HUMAN-4: Try the screens | `needs-human`, `documentation` | — | comments on the issue | T30, T31, T60 | gap analysis GAP-14 | #129 |
| HUMAN-5 | HUMAN-5: Try the finished app | `needs-human`, `documentation` | — | comments on the issue | T39, T64 | gap analysis GAP-14 | #136 |

### 2.10 Research

A research ticket is done in two passes: a researcher writes the findings file, and a second agent cross-checks it under the same ticket. RES-5 is
itself the cross-check of an existing file. No ticket uses a file before its status is `cross-checked`. RES-2 to RES-6 were carried out on 2026-12-29 outside the ticket
system and are closed; section 11 says which ticket carries each of the thirteen files into the spec and the register.

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| RES-1 | RES-1: Summarise the terms that apply to game art, game data and our own code | `documentation` | medium | `research/findings/round3-terms.md`, then `docs/project/terms.md` | — | gap analysis GAP-21, GAP-09; `overview.md` AD-11 | #113 (closed, out of scope) |
| RES-2 | RES-2: Audit kitguns and zaws part by part | `documentation` | high | `research/findings/round3-kitgun-zaw.md` | — | gap analysis GAP-02; OQ-617, OQ-719 | #114 (closed, done) |
| RES-3 | RES-3: Work out the rules for companion robotic weapons | `documentation` | medium | `research/findings/round3-companion-weapons.md` | — | gap analysis GAP-03; `06` §11.4; DSG §3.4 R6 | #115 (closed, done) |
| RES-4 | RES-4: Read every augment and weapon-specific mod for its effect on weapon damage | `documentation` | medium | `research/findings/round3-augments.md` | — | gap analysis GAP-04; `04` §5.3, §5.6, §5.7, §5.12 | #116 (closed, done) |
| RES-5 | RES-5: Cross-check the testers' cell notes and place each lead | `documentation` | medium | `research/findings/round2-2026-12-sheet-notes.md`, `round3-sheet-notes-crosscheck.md`; session 19 of the in-game test list | — | gap analysis GAP-05; rulings R-F and R-G | #117 (closed, done) |
| RES-6 | RES-6: Collect base values for enemies without a module record | `documentation` | medium | `research/findings/round3-enemies.md` | — | gap analysis GAP-06; `05` OQ-526, EC-05-73 | #118 (closed, done) |
| RES-7 | RES-7: Choose the optimizer's search algorithm | `deferred`, `documentation` | high | `research/findings/optimizer-algorithm.md` | — | owner's answer 8 of 2026-12-29; `optimizer.md` | #149 |

### 2.11 Operations

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| OPS-1 | OPS-1: Bring the default branch up to date | `documentation` | low | the sentences on branches in `docs/project/continuation.md` §3 and §4 | — | gap analysis GAP-16; HUMAN-2 point 10 | #137 (closed, not planned) |
| OPS-2 | OPS-2: Run the checks on GitHub for every push | `ready-for-agent`, `enhancement` | medium | `.github/workflows/ci.yml` | T01d | gap analysis GAP-15; `testing.md` §10 | #138 |
| OPS-3 | OPS-3: Add the nightly and cross-platform checks | `ready-for-agent`, `enhancement` | medium | `.github/workflows/nightly.yml`, `crates/wfd-engine/tests/cross_platform.rs` | OPS-2, T17, T37 | gap analysis GAP-15; `testing.md` §2.3, §10; AD-19 | #139 |
| OPS-4 | OPS-4: Make the orchestration scripts fit the tickets | `enhancement` | medium | `tools/orchestration/**`; `docs/project/continuation.md` §6 | — | gap analysis GAP-17 | #119 (closed, done) |
| OPS-5 | OPS-5: Report which rules a change of a source touches | `enhancement` | medium | `research/tools/watch/**` | OPEN-2 | gap analysis GAP-18 (a) | #125 (closed, done) |
| OPS-6 | OPS-6: Write the procedure for a game update and for a new test result | `documentation` | medium | `docs/project/game-update.md`, `tools/orchestration/game-update-audit.js`; the last paragraph of `docs/project/continuation.md` §5 | OPS-5 | gap analysis GAP-18 (b), GAP-13 | #126 (closed, done) |
| OPS-7 | OPS-7: Build, check and publish a release for each platform | `deferred`, `enhancement` | medium | `.github/workflows/release.yml`, `CHANGELOG.md`, `crates/wfd-server/tests/upgrade.rs` | T39, T64, OPS-2, DOC-1, HUMAN-5 | gap analysis GAP-19; HUMAN-2 points 6, 7, 9 | #141 |
| OPS-8 | OPS-8: Add the licence and notice files | `documentation` | low | `LICENSE`, `NOTICE.md`, `deny.toml`, the `license` field of the `Cargo.toml` files | — | gap analysis GAP-21; HUMAN-2 points 6, 8 | #140 (closed, out of scope) |

### 2.12 Documentation

| Key | Title | Labels | Effort | Owns | Blocked by | Sources | Issue |
|---|---|---|---|---|---|---|---|
| DOC-1 | DOC-1: Write the README and the user guide | `ready-for-agent`, `documentation` | medium | `README.md`, `docs/guide/**` | T38 | gap analysis GAP-20, GAP-22 | #130 |
| DOC-2 | DOC-2: Write the contributor guide | `ready-for-agent`, `documentation` | medium | `CONTRIBUTING.md`, `data/curated/README.md` | T19, T49 | gap analysis GAP-20 | #131 |

---

## 3. Clusters per spec ticket and coverage of the other inputs

### 3.1 Clusters

The primary ticket belongs to the document that owns the mechanic (`00` §7) and makes the correction there. "Also touches"
means: make the matching change in the sections this ticket owns. The list comes from the index in REG §3, plus a few
sections the index leaves out. SPEC-04i works on `04` and `07` together, because one formula and its table stand in both. DES-5 is here because AC-144 concerns the data build only. AC-22 has no ticket: it is out of scope
(REG §4.3).

| Ticket | Primary clusters | Also touches |
|---|---|---|
| SPEC-00 | AC-01, AC-131, AC-132, AC-133, AC-139, AC-197 | AC-02, AC-03, AC-04, AC-10, AC-11, AC-17, AC-18, AC-19, AC-20, AC-25, AC-30, AC-33, AC-34, AC-42, AC-53, AC-54, AC-56, AC-59, AC-64, AC-69, AC-73, AC-78, AC-91, AC-94, AC-118, AC-119, AC-122, AC-124, AC-130, AC-171, AC-184, AC-185, AC-186 |
| SPEC-00b | — | — |
| SPEC-01 | AC-02, AC-05, AC-12, AC-21, AC-30, AC-34, AC-35, AC-55, AC-112, AC-118, AC-175 | AC-04, AC-06, AC-07, AC-09, AC-27, AC-33, AC-36, AC-56, AC-92, AC-94, AC-120, AC-130, AC-136 |
| SPEC-02 | AC-29, AC-56, AC-57, AC-58, AC-87, AC-89, AC-117, AC-119, AC-146, AC-161, AC-173, AC-174, AC-177, AC-179, AC-186, AC-189, AC-190, NF-5 | AC-02, AC-03, AC-05, AC-20, AC-36, AC-37, AC-40, AC-64, AC-120, AC-132, AC-140, AC-168 |
| SPEC-03 | AC-03, AC-18, AC-20, AC-121, AC-123, AC-127 | AC-05, AC-19, AC-27, AC-28, AC-47, AC-50, AC-119, AC-128, AC-130 |
| SPEC-04a | AC-59, AC-60, AC-62, AC-64, AC-65, AC-67, AC-113, AC-114, AC-116 | AC-03, AC-23, AC-34, AC-61, AC-68, AC-69, AC-84, AC-172, AC-181, AC-197 |
| SPEC-04b | AC-61, AC-63, AC-68, AC-69, AC-115, AC-172, AC-181 | AC-09, AC-23, AC-75, AC-173, AC-191, AC-195, AC-198 |
| SPEC-04c | AC-06, AC-07, AC-13, AC-42, AC-52, AC-93, AC-130, AC-134, AC-164, AC-169 | AC-12, AC-28, AC-36, AC-40, AC-41, AC-47, AC-50, AC-59, AC-66, AC-75, AC-83, AC-131, AC-144, AC-168, AC-176, AC-195, NF-9 |
| SPEC-04d | AC-26, AC-27, AC-28, AC-32, AC-37, AC-38, AC-39, AC-40, AC-165, AC-166, AC-167, AC-168, AC-176, NF-4 | AC-02, AC-07, AC-21, AC-25, AC-31, AC-33, AC-57, AC-112, AC-146, AC-164 |
| SPEC-04e | AC-43, AC-44, AC-48, AC-49, AC-50, AC-51, AC-129, AC-135, AC-136, AC-140, AC-141, NF-10 | AC-08, AC-26, AC-27, AC-32, AC-52, AC-53, AC-92, AC-131, AC-132, AC-139 |
| SPEC-04f | AC-46, AC-47, AC-53, AC-54, AC-138, AC-143 | AC-133 |
| SPEC-04g | AC-08, AC-102, AC-150, NF-3 | AC-84, AC-146, NF-1 |
| SPEC-04h | AC-33, AC-36, AC-170 | AC-13, AC-35, AC-103, AC-146, AC-162, AC-174, AC-189, AC-190, AC-194 |
| SPEC-04i | AC-66, AC-192, AC-193, AC-196, NF-11 | AC-61, AC-68, AC-69, AC-97, AC-110, AC-151, AC-178, AC-194 |
| SPEC-05 | AC-04, AC-11, AC-14, AC-15, AC-16, AC-17, AC-122, AC-124, AC-125, AC-126, AC-128, AC-185 | AC-19, AC-21, AC-28, AC-51 |
| SPEC-06a | AC-23, AC-24, AC-71, AC-76, AC-77, AC-78, AC-79, AC-80, AC-81, AC-91, AC-159, AC-160, AC-162, AC-163, AC-180, AC-182, AC-183 | AC-07, AC-08, AC-09, AC-73, AC-179, AC-191, AC-195, AC-198 |
| SPEC-06b | AC-73, AC-75, AC-83, AC-88, AC-90, AC-145, AC-171, AC-188, AC-195 | AC-08, AC-24, AC-76, AC-79, AC-82, AC-162 |
| SPEC-06c | AC-09, AC-70, AC-72, AC-74, AC-82, AC-84, AC-85, AC-86, AC-92, AC-158, AC-187, AC-191, AC-198, NF-1, NF-2, NF-6 | AC-07, AC-23, AC-73, AC-88, AC-90, AC-161, AC-178, AC-182 |
| SPEC-07a | AC-10, AC-45, AC-94, AC-98, AC-99, AC-100, AC-104, AC-105, AC-108, AC-147, AC-148, AC-149, AC-152, AC-155 | AC-90, AC-101, AC-102, AC-150, AC-168 |
| SPEC-07b | AC-96, AC-97, AC-101, AC-106, AC-107, AC-109, AC-110, AC-111, AC-151, AC-153, NF-7, NF-8 | AC-35, AC-66, AC-67, AC-93, AC-100, AC-147, AC-152, AC-196, NF-9 |
| SPEC-07c | AC-95, AC-103, AC-142, AC-154, AC-156, AC-157, AC-178, AC-194, NF-9 | AC-10, AC-35, AC-193, AC-196 |
| SPEC-08 | AC-19, AC-184 | AC-18, AC-171 |
| SPEC-09 | AC-25, AC-31, AC-41, AC-120, AC-137 | AC-05, AC-06, AC-07, AC-13, AC-32, AC-33, AC-39, AC-43, AC-88, AC-103, AC-105, AC-136, AC-144, AC-166, NF-4 |
| SPEC-10 | — | AC-07, AC-53, AC-59, AC-66, AC-68, AC-69, AC-101, AC-192, AC-196 |
| SPEC-11a | — | — |
| SPEC-11b | — | — |
| SPEC-11c | — | — |
| SPEC-12 | — | — |
| SPEC-13 | — (adds new clusters; enter them here when it closes) | — |
| SPEC-13c | — (adds new clusters, some for SPEC-11a, SPEC-11c, SPEC-15 and SPEC-19; enter them here when it closes) | — |
| SPEC-13b | — (adds new clusters, most of them for SPEC-15 to SPEC-19; enter them here when it closes) | — |
| SPEC-13d | — (adds new clusters for SPEC-22 to SPEC-24; enter them here when it closes) | — |
| SPEC-13e | — (adds new clusters for SPEC-25; enter them here when it closes) | — |
| SPEC-14 | — (adds clusters if the game has changed) | — |
| SPEC-15 | — (its clusters come from SPEC-13b) | AC-30 |
| SPEC-16 | — (its clusters come from SPEC-13b) | — |
| SPEC-17 | — (its clusters come from SPEC-13b) | — |
| SPEC-18 | — (its clusters come from SPEC-13b) | — |
| SPEC-19 | — (its clusters come from SPEC-13b and SPEC-13c) | — |
| SPEC-22 | — (its clusters come from SPEC-13d) | — |
| SPEC-23 | — (its clusters come from SPEC-13d) | — |
| SPEC-24 | — (its clusters come from SPEC-13d) | — |
| SPEC-25 | — (its clusters come from SPEC-13e) | — |
| SPEC-20a | — (closed; its cluster is out of scope) | — |
| SPEC-20b, SPEC-21a, SPEC-21b, SPEC-21c | — (closed) | — |
| SPEC-98a | — | AC-132, AC-02, AC-05, AC-30, AC-34, AC-118, AC-56, AC-119, AC-186, AC-03, AC-18, AC-20, AC-06, AC-07, AC-27, AC-28, AC-33, AC-36, AC-37, AC-40, AC-42, AC-47, AC-50, AC-53, AC-54, AC-59, AC-64, AC-69, AC-130, AC-136, AC-140, AC-168, AC-04, AC-11, AC-17, AC-122, AC-124, AC-128, AC-185, AC-09, AC-73, AC-78, AC-91, AC-92, AC-171, AC-10, AC-94, AC-19, AC-184, AC-25, AC-120 |
| SPEC-98b | — | AC-131, AC-132, AC-133, AC-139, AC-197, AC-02, AC-12, AC-21, AC-34, AC-35, AC-112, AC-57, AC-146, AC-173, AC-189, AC-03, AC-09, AC-23, AC-75, AC-83, AC-84, AC-92, AC-162, AC-191, AC-195, AC-198, NF-1, AC-97, AC-103, AC-110, AC-151, AC-194, NF-9, AC-25, AC-31, AC-41, AC-144 |
| SPEC-98c | — | AC-05, AC-21, AC-35, AC-161, AC-179, AC-18, AC-06, AC-07, AC-08, AC-13, AC-28, AC-32, AC-33, AC-39, AC-43, AC-51, AC-53, AC-59, AC-66, AC-67, AC-68, AC-69, AC-93, AC-102, AC-136, AC-150, AC-166, AC-168, AC-192, AC-193, AC-196, NF-4, AC-88, AC-90, AC-171, AC-101, AC-103, AC-105, AC-178, AC-19, AC-144 |
| SPEC-99a | — | every cluster, in `00` to `04` |
| SPEC-99b | — | every cluster, in `05` to `10` |
| SPEC-99c | — | every cluster (register rows) |
| DES-5 | AC-144 | AC-01, AC-03, AC-04, AC-08, AC-09, AC-16, AC-23, AC-60, AC-63, AC-112, AC-114, AC-115, AC-120, AC-126, AC-128, AC-153, AC-177, AC-180, AC-191, AC-195 |

### 3.2 Where the other inputs are covered

| Input | Ticket |
|---|---|
| DSG §8, changes to `00` to `09` | the ticket that owns the section, see "DSG §8" in the table of 2.1 |
| DSG §8, architecture, pipeline and testing documents | DES-1 to DES-6 |
| DSG §8, table for WB | DES-7 writes it into WB; the tasks named there implement it, with the splits of 5.3 |
| DSG §9.1, OD-3 to OD-6 | settled on 2026-12-29 with the recommended answers; SPEC-10 marks them (OD-1 and OD-2 are settled by rulings R-F and R-G) |
| DSG §9.2, rounding | SPEC-08 confirms it |
| DSG §9.2, applications of R-G that need a second look | SPEC-10 step 4 |
| DSG §9.2, page value against data module | settled on 2026-12-29: the page value, flagged; SPEC-00 and SPEC-10 write it |
| DSG §3.7, nine values that differ from an audit | decided by R-F and R-G; the register rows and DSG agree now |
| Community sheets: 251 results per attack (SH §10) | hand records of T53, T54, T56; changed values in `04` §2.14: SPEC-04b, SPEC-04i |
| Incarnon catalogue: 456 perks | T26 to T28; the rows that need a rule: SPEC-04h |
| DSG §9.2, T-44 and the T-02 exceptions | SPEC-00 |
| DSG §3.6 rule 5, a newer page row wins over `04` §2.14 | T44 imports, T50 applies it and lists the differences |
| DSG §9.3, OQ-1011 (Mercy prompt list) | SPEC-05 records the rule, T29 the flags |
| DSG §9.3, OQ-1012 (cost estimate) | T51 benchmark |
| DSG §9.3, Vinquibus (OQ-1004), OQ-1013 (dagger explosion): no test listed | SPEC-10 writes the tests |
| DSG §9.3, the other questions | HUMAN-1 |
| DSG Review notes "Not settled", point 1 | HUMAN-1 |
| the same, points 2 to 5 (kitgun rows, melee projectiles on "standard", Tennokai bonus; the levels of Vondar and Grimoire are decided) | SPEC-10 |
| OI §1, failing checks | T01d; the owners behind the `doc-check` names: DES-7 |
| OI §2, contract requests | OPEN-1; C-4 and C-12: T01d; D-028 in C-17: SPEC-00 and SPEC-03 |
| OI §3, T03 review issues | T03; item 15 (ownership map): DES-7 |
| OI §4 | T03; the lint-engine list: T01d |
| OI §5 | SPEC-99a, SPEC-99b; the `OQ-` items: the third research round checked them against the wiki, SPEC-11a to SPEC-11c apply the answers, HUMAN-1 runs the tests that are left |
| OI §6 | OPEN-2 |
| REG §4.1, unverifiable findings | HUMAN-1; the Vinquibus row, which has no test: SPEC-10 |
| continuation.md §5 step 3, whole-contract review | T43 |
| continuation.md §5, last paragraph (has the game moved?) | SPEC-14, with OPS-5 and OPS-6 |
| `round2-2026-12-sheet-notes.md`, the testers' cell notes | cross-checked in `round3-sheet-notes-crosscheck.md`; SPEC-13 |
| Gap analysis, GAP-01 to GAP-22 | the tables in sections 9 and 10 |
| `round3-kitgun-zaw.md`, `round3-companion-weapons.md`, `round3-sheet-notes-crosscheck.md` | SPEC-13 |
| `round3-augments.md`, `round3-enemies.md` | SPEC-13c |
| `round3-amps.md`, `round3-archmelee-necramech.md`, `round3-flat-and-excluded-bonuses.md` | SPEC-13b, then SPEC-15 to SPEC-19 |
| `round3-beast-companions.md`, `round3-energy-cost-and-breakable-parts.md` | SPEC-13d, then SPEC-22 to SPEC-24 |
| `round3-warframe-stats.md` | SPEC-13e, then SPEC-25 |
| `round3-open-questions-00-03.md`, `-04-06.md`, `-07-10.md` | SPEC-11a, SPEC-11b, SPEC-11c |
| `ui-direction.md` | DES-8, T59, T60; the configurations A, B and C: DES-1, DES-2, T42, T10, T30 |

---

## 4. Dependency roots

The roots that an agent can do, SPEC-00, OPEN-1, OPEN-2 and OPS-4, were closed as done on 2026-12-30 (round 1), and the twelve tickets that waited for them on the same day (round 2): SPEC-00b,
SPEC-01, 02, 03, 04a, 04c, 05, 06a, 07a, 08 and 09, and OPS-5. Round 3, also on 2026-12-30, closed the nine that these had freed: SPEC-04b, SPEC-04d, SPEC-04e, SPEC-04f, SPEC-04g, SPEC-06b,
SPEC-07b, SPEC-11a and OPS-6. Of the 174 tickets 133 are open and 41 closed.

**HUMAN-1** has no blocker and blocks nothing.

RES-7 has no blocker either, but it is `deferred`.

**Free since round 3:** SPEC-04h (#12), SPEC-04i (#109), SPEC-06c (#110) and SPEC-07c (#111), and nothing else. When they are closed, SPEC-10 (after SPEC-04i, SPEC-06c and SPEC-07c) and SPEC-12 (after SPEC-04h and SPEC-04i) are free.
SPEC-14 waits for SPEC-99c only, now that OPS-5 and OPS-6 are done.

**The spec, from there on:** these four topic tickets and SPEC-10; SPEC-13, SPEC-13c, SPEC-13b, SPEC-13d and SPEC-13e one after the other, because each numbers new clusters, with SPEC-12 beside them; from
SPEC-13b on SPEC-11b, SPEC-11c and SPEC-15 to SPEC-19 in parallel, from SPEC-13d on also SPEC-22 and SPEC-24, from SPEC-13e on SPEC-25 and after it SPEC-23; the recheck SPEC-98a to SPEC-99c; SPEC-14 (has the game moved?); then DES-1.

**The interface:** DES-8 after DES-7, then T12, T59, T30 and T31, T60, HUMAN-4; T57, T58, T68, T69 and T74 beside them, T76 after T58; T38.

**The end:** T65 to T67, T70, T71 and T73 after T17, T75 after T17 and the curation of mods, arcanes and buffs, T72 after T65 and T75; T61 after T38, then T39; T63, then T40; T64; then T41 and HUMAN-5.

**Parked** (`deferred`, by the owner on 2026-12-29): the optimizer with RES-7, DES-9, T02e, T15d, T32, T33, T34b, T35 and T62, in this order; and the release for other systems, OPS-7. No other ticket waits for one of them.

---

## 5. Notes for the ticket writers

### 5.1 Every spec ticket

- Name the register rows to read by id, and the audit file behind them: the register gives the correction, the audit's member
  findings hold the tables of values. Tell the agent to read only the named findings. Large tables:

| Ticket | Tables in `research/findings/audit-2026-12-…` |
|---|---|
| SPEC-01, SPEC-09 | `game-changes`: AUD-GC-02 (40 physical mods); `direct-pipeline`: AUD-DP-04 (recomputed vectors) |
| SPEC-04a, SPEC-04b | `co-family` §3, §4; `round2-…-co-per-attack` §2; `round2-…-community-sheets` §4.3, §5, §10 |
| SPEC-04i | `round2-…-community-sheets` §7; the sheet PB23 (stances, finishers) |
| SPEC-04e, SPEC-04f | `frame-buffs` §3 |
| SPEC-04g | `ranged` Table 3.A and the paragraph after it; `melee` §3 Table A |
| SPEC-04h | `round2-…-incarnon-catalogue` §3 (456 perk rows); `weapon-bonuses` §3.2 (bucket wording) |
| SPEC-05 | `dot-enemy` §3, second table |
| SPEC-06c | `ranged` Tables 3.C and 3.D |
| SPEC-07b | `melee` §3 Table B |
| SPEC-07c | `round2-…-incarnon-catalogue` §2.4, §3.3 |

- Every spec ticket that edits a document carries the source rule in one sentence and links `docs/project/decisions.md` §2: a recent
  tested result first, then the wiki. In a register row the text after "R-G:" beats everything before it, then the text after "R-F:".
  State the ruling where it decides a default. R-H changes AC-78 and the row AUD-DE-04 of REG §4.1 (section 11). R-C no longer holds; R-B holds only where every source is silent (AC-52); R-D covers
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
beside 04c. SPEC-04i follows 04b and 04c. They share the tail sections, so each edits only its own rows there and takes new ids only from its block. Gaps
are fine.

| Ticket | `EC-04-` | `OQ-` | `TV-04-` | `E-4.` | `D-` |
|---|---|---|---|---|---|
| SPEC-04a, 04b | 100-109 | 445-449 | 49-54 | 22-23 | 424-425 |
| SPEC-04c | 110-119 | 450-454 | 55-60 | 24-26 | 426-427 |
| SPEC-04d | 120-129 | 455-459 | 61-64 | 27 | 428-429 |
| SPEC-04e | 130-139 | 460-464 | 65-68 | 28 | 430-431 |
| SPEC-04f | 140-149 | 465-469 | 69-72 | 29-30 | 432-433 |
| SPEC-04g, 04h | 150-159 | 470-474 | 73-76 | 31 | 434-435 |
| SPEC-04i | 160-169 | 475-479 | 77-80 | 32-33 | 436-437 |
| SPEC-13 | 170-179 | 480-483 | 91-95 | 34 | 438-439 |
| SPEC-13c | 180-189, 225-239 | 484-487 | 96-100, 120-124 | 35-36 | 440-441 |
| SPEC-15 | 190-194 | 488-489 | 101-104 | 37 | 442 |
| SPEC-11b | 195-209 | 490-495 | 105-109 | 38-39 | 443-446 |
| SPEC-12 | – | – | 81-90 | – | – |
| SPEC-19 | 210-219 | 496-497 | 110-114 | 40 | 447-448 |
| SPEC-16 | 220-224 | 498-499 | 115-119 | 41 | 449 |
| SPEC-22 | 240-244 | – (in `07`) | 125-129 | 42 | – |
| SPEC-23 | 245-247 | – | – | – | – |
| SPEC-25 | 248-259 | – (in `10`) | 130-139 | 43-55 | – |

SPEC-11a, SPEC-12 and SPEC-15 can edit `01` and `02` at the same time: SPEC-12 has `TV-02-70` to `74`, SPEC-15 `EC-01-90` to `94`, `TV-01-60` to `64` and
`E-1.30` to `E-1.32`.

**Blocks in the other documents.** SPEC-11a to SPEC-11c, SPEC-15 to SPEC-19 and SPEC-22 to SPEC-25 can run at the same time. SPEC-16 to SPEC-19 and SPEC-22 to SPEC-25 take new ids only from these blocks; SPEC-11a to SPEC-11c go on after the highest id in
use below them.

| Doc | Ticket | `EC-nn-` | `TV-nn-` | `E-n.` | `OQ-` | `D-` |
|---|---|---|---|---|---|---|
| `01` | SPEC-17 | 95-97 | 65-67 | – | 190-192 | – |
| `01` | SPEC-22 | 98-102 | 68-69 | – | – | – |
| `02` | SPEC-19 | 120-122 | 75-76 | 40 | 290-291 | – |
| `02` | SPEC-22 | 123-125 | 77-78 | – | – | – |
| `03` | SPEC-18 | 120-124 | 60-62 | 30-31 | 380-382 | 350 |
| `03` | SPEC-19 | 125-127 | 63 | – | 383 | – |
| `05` | SPEC-22 | 150-152 | 55 | – | – | – |
| `05` | SPEC-24 | 155-169 | 60-66 | 40-44 | 580-585 | – |
| `06` | SPEC-16 | 150-159 | 80-84 | 50-54 | 680-684 | 650-651 |
| `06` | SPEC-17 | 160-164 | 85-87 | 55-56 | 685-687 | 652 |
| `06` | SPEC-18 | 165-169 | 88-89 | 57-58 | 688-689 | 653 |
| `06` | SPEC-19 | 170-174 | 90-92 | 59-60 | 690-691 | 654 |
| `06` | SPEC-23 | 175-184 | 93-96 | 61-64 | 692-695 | 655-656 |
| `07` | SPEC-17 | 150-159 | 60-64 | 70-72 | 780-784 | 750-751 |
| `07` | SPEC-18 | 160-164 | 65-66 | 73 | 785-786 | 752 |
| `07` | SPEC-22 | 165-174 | 67-71 | 74-76 | 787-791 | 753-754 |
| `07` | SPEC-23 | 175-177 | 72-73 | – | – | – |
| `08` | SPEC-18 | 100-109 | 50-54 | 40-44 | 880-884 | 850-851 |
| `08` | SPEC-23 | 110-114 | 55-57 | 45-47 | 885-887 | 852 |
| `08` | SPEC-24 | 115-119 | 58-60 | 48-50 | 888-889 | 853 |
| `09` | SPEC-16 | 120-124 | 40-42 | 90-92 | 980-982 | 950 |
| `09` | SPEC-17 | 125-129 | 43-45 | 93-95 | 983-985 | 951 |
| `09` | SPEC-22 | 130-134 | 46-47 | 96 | 986-987 | – |
| `09` | SPEC-25 | 135-139 | 48-49 | 97-98 | 988-989 | – |
| `10` | SPEC-25 | – | – | – | 1040-1049 | – |

**In-game tests.** Each ticket that adds tests has its own session and ids: SPEC-10 IGT-84 to 99 (in the existing sessions); SPEC-98a to 98c sessions 16 to 18, IGT-100 to 159;
SPEC-13 session 19, IGT-160 to 168 (the tests that RES-5 worded), and session 20, IGT-170 to 199; SPEC-11a to 11c sessions 21 to 23, IGT-200 to 259, and SPEC-11b also 380 to 399; SPEC-15 session 24, IGT-260 to 264;
SPEC-14 session 25, IGT-265 to 284; SPEC-19 session 26, IGT-285 to 299; SPEC-16 session 27, IGT-300 to 309 and 400 to 404; SPEC-17 session 28, IGT-310 to 319; SPEC-18 session 29, IGT-320 to 329;
SPEC-13c session 30, IGT-330 to 349; SPEC-22 session 31, IGT-350 to 359; SPEC-23 session 32, IGT-360 to 369; SPEC-24 session 33, IGT-370 to 379; SPEC-25 session 34, IGT-410 to 419. SPEC-11a also corrects IGT-34 and IGT-77 (ruling R-H).

**Documents `06` and `07`.** 06a, 06b and 06c run one after the other, and so do 07a, 07b and 07c. SPEC-04i edits `07` §7.6 and its own
tail rows there while a 07 ticket may be running; those sections belong to no 07 ticket.

### 5.2 Rulings and conflicts that change a cluster's fix

- **The design decides controls; the register and the design now agree on values.** Both were revised after rulings R-F and R-G. Where a
  correction asks for "a toggle", "a switch" or "a per-weapon toggle", use the control of DSG §6.1 and add no new toggle id. Defaults that
  changed since the tickets were first written, by the ruling that decided them:

| Cluster | Default now | Ruling |
|---|---|---|
| AC-69, AC-61, AC-63, AC-172 | Scourge throws add, Scourge primary fire multiplies; the eight open attacks add; Opticor pair and Daikyu 100 %, `conflict`; Gammacor form, Lizzie's waves and Corvas in space multiply; Cortege (Atmosphere) grenade adds | R-G |
| AC-94 | no Genesis melee weapon multiplies the Incarnon flat by the stance (BP-07) | R-G |
| AC-93, AC-151 | Wolf Sledge's throw `two_bucket`; Orvius' ticks 10 with CO on 215 | R-G |
| AC-66 | Hate "Spectral Blade" `adding`, `guess`; Caustacyst's wave `multiplying`, `conflict` | none decides |
| AC-78 | the value a beam's page prints is the level of its first tick, with no ramp interval on top; without one the ramp formula applies (start 0.20, first tick one interval in); Kuva Nukor by a reading | R-F, R-H (R-G for Kuva Nukor) |
| AUD-DE-04 (REG §4.1) | Electricity and Gas get the extra tick at a fractional status duration, flagged | R-H |
| AC-89 | Phage and Phantasma scale from one beam less; the Prime flagged | R-F |
| AC-35 | Destreza's flat is off, as Obex' | R-F, R-G |
| AC-99, AC-100 | mini-slams and Korumm's shockwave off the struck target, settled; Azothane's shockwave on | R-F |
| AC-51, AC-129 | Beguiling Lantern does not reach overguard; Paralysis, Sea Snares and Sentient Wrath do | R-F |
| AC-13, AC-169 | Kinbound pair +0.70 in total; Gladiator set counts the full combo multiplier | R-F |
| AC-119 | headshot bonuses count twice on Electricity and Gas procs | R-F |
| AC-74 | 0 Noctua fragments on the struck target (BP-15), flagged | none decides |
| AC-198 | Tenet Plinx alternate fire: embed delay 0.8 s and reload delay 2 s, as page and module say; the sheet's 0.9 s and 3 s are the alternatives, flagged | none decides |
| AC-17, AC-18, AC-19 | entries of toggle T-44, not toggles of their own | – |
| AC-133 | the magazine-element input BI-03, not a toggle | – |

- **What the community sheets change in the work.** Values that differ go into `04` §2.14 (SPEC-04b, SPEC-04i). Results that only confirm a
  value become hand records in the data (T53, T54, T56), with the date of the test, so that the app can show its age.
- `research/findings/round2-2026-12-sheet-notes.md` (the testers' cell notes) is still marked as a draft: use its cross-check `round3-sheet-notes-crosscheck.md`. SPEC-13 enters the
  corrections. OPEN-2 uses only its list of file ids.
- SPEC-04a corrects rows 11, 14, 82, 114, 148 and 165-166 of `04` §2.14, SPEC-04b rows 68 and 69. The resolver (T45, T50) and the import (T18) must not
  start before they are closed; the plan enforces this through SPEC-99c, DES-7 and T01d.
- AC-01 also asks to re-check register rows and open questions that cite a patch number. SPEC-00 does it for `00`; each other
  spec ticket does it for its own document.
- AC-02, AC-03 and AC-04: SPEC-00 adds the enumeration members and names, the topic tickets the rules.
- AC-22 is out of scope (ruling R-E). Each spec ticket removes the `Compat` switches and the parity text of its own sections,
  marks a rule whose only source is the inspiration as UNVERIFIED, and lists it for the in-game test list.
- NF-1 to NF-10 are to be fixed, not only recorded (manager decision).

### 5.3 New tasks T42 to T76, T02e, T15d and T34b

DES-7 writes a WB section for each (Depends, Owns, Provides, Acceptance) and adds them to WB §1 and §8; for T59 and T60 DES-8 does it. Until then this table
is the brief. Several split work off a task that DSG §8 names, because that task would not fit one session; DES-7 records each
split in the section of the old task.

| Task | Provides | Acceptance (beside the WB definition of done) |
|---|---|---|
| T42 | `BehaviourField` (BP-01 to BP-29), `BehaviourValue`, `EvidenceLevel` (fourteen values), `ProfileEntry` with `tested`, `BuildDoc.behaviour`, `ScenarioDoc.state`, `EnemySetup.overrides`, new `BuffPick` fields, `BehaviourRow`, `want.alternatives`, authoring types of DSG §3.5, `behaviour.*` keys | `cargo test -p wfd-model`; `gen-ts --check`, `gen-schema --check`; the TOML example of DSG §3.5 parses; documents without the new keys still decode |
| T43 | adversarial review of all frozen interfaces against spec and architecture; fixes; list of points for the manager | a finding list with a fix or a reason for each; definition of done passes |
| T44 | fetch by revision, column lookup by title, declared synonyms, row join for the pages of DSG §3.6 | fixture tests: moved column, unknown word, failed join, `none` on a weapon's only firing attack |
| T45 | user override, effective profile per attack at L0, build-dependent fields, order E-10.2, visibility rules | unit test per step of E-10.1 and E-10.2 and per T-02 exception; a build without overrides gives the bundle's values |
| T46 | gauge fill, magazine recall, stacking embeds (Stug), full Incarnon cycle, falling spool | one test per cluster it checks, numbers from `06` |
| T47 | table 9-C attacks with their multiplier and heavy rules, the melee Incarnon sources that only the pages have, slam extras, disc schedule, slide charges, burst shots of gunblades | one test per cluster it checks, numbers from `07` |
| T48 | the one-slot magazine element, echo damage, melee copies | EV and MC test per mechanic, with toggle combinations |
| T49 | loader, guards, watched sentences, list of old known-bug records | each guard has a failing and a passing fixture |
| T50 | rules W1 to W6, R0, R2, R4, R4a, R6, R7, C1 to C5 and the others in order; `data/generated/behaviour/` | every row of DSG §3.8 that needs no hand record passes; the rows that need one are marked pending with T53 to T56; output reproducible |
| T51 | `CalcReport.behaviour`, marks, up to 8 alternatives, 2 ms limit | the six builds of DSG §7.8 give its counts on fixture profiles; benchmark for OQ-1012 |
| T52 | records for `04` §5.7 with reach masks, external-status presets | the acceptance block of T20-T29 |
| T53-T56 | one behaviour file per weapon with an exception, the sheet results of the slot as records, passives as effects; removes its pending rows of DSG §3.8 | the acceptance block of T20-T29; guards of T49 pass for the slot |
| T57 | behaviour panel, rows, marks on attack cards, reset, per-weapon memory (OD-3) | lint, typecheck, unit tests, `e2e/behaviour.spec.ts` against mocks, axe clean |
| T58 | player and target state, buff inputs, enemy overrides, T-44 entries | as T57 with `e2e/state.spec.ts` |
| T61 | `cargo xtask weapon-sweep` over every weapon of the real data; one browser walk per weapon class | the sweep exits 0; `WFD_E2E_REAL=1 npx playwright test --project=real` in `frontend/` passes |
| T62 (parked) | exact and heuristic part of the optimizer measured on about 15 real weapons; builds with and without Viral and Corrosive on armor; `research/findings/optimizer-check.md` | `cargo test --release -p wfd-opt --test real_pool -- --ignored`; every gap above 1 % explained |
| T63 | the constructs that curation lacked, with spec row and vector; the items that waited for them | `cargo xtask effect-smoke` exits 0; no item is left out for a missing construct without a line in the list for the owner |
| T64 | fixes for what T40, T61 and the closing comments report, each with a test | `cargo xtask accuracy-audit --check`, `weapon-sweep` and `ci` pass |
| T59 | `ModCard` (wide, full) and `Slot` with all states, in both themes, with and without art; text of the wide card away from the bottom edge | `e2e/modcard.spec.ts` measures distance, overlap and contrast at 150, 190 and 230 px |
| T60 | list of frame, pip and symbol files; item pictures and card parts fetched on first use, cached, served; one switch | server tests against a mock source; no game art in `git ls-files` |
| T65 | amps: parts, energy in place of ammunition, arcanes, legality, both evaluators | vectors of SPEC-16; `effect-smoke` on `arcane/amp` |
| T66 | archmelee, arch-guns on a Necramech, Ironbride and Arquebex, their mods, both evaluators | vectors of SPEC-17; `effect-smoke` on their mods |
| T67 | a group of targets in both evaluators, state per target, totals | vectors of SPEC-18; a group of one equals the single target bit for bit |
| T68 | pickers for amps and Necramechs, the target group and its results | three e2e specs against mocks, axe clean |
| T70 | decrees, copies of the weapon, added hits, stored damage, refilled bonuses, newly scheduled attacks, in both evaluators | vectors of SPEC-19; `effect-smoke` on `buff/decree` and `buff/copy`; a build without them gives the same report |
| T71 | claws of beast companions: data, formula, link to the player's primary weapon, legality, mods, both evaluators | vectors of SPEC-22; `effect-smoke` on `weapon_mod/beast` |
| T72 | total damage of an exalted or ability weapon from one full pool of energy, shields or gauge, beside damage per magazine; the pool, Efficiency and Duration come from T75 | vectors of SPEC-23; every other number of a report is as before |
| T73 | enemy parts with pools, states, gates, cap per instance, in the steady views and the time to kill | vectors of SPEC-24; an enemy without states gives the same report |
| T74 | picker for beast claws, damage per full pool in the results, switch for enemy states | three e2e specs against mocks, axe clean |
| T75 | base values per frame; Strength, Efficiency, Duration, Range, energy, shields, health, armor, sprint and casting speed from the build, with a typed value as the override; the facts "no shields" and "no energy"; arcane helmets | vectors of SPEC-25; the three frames of the findings file; base values against its table; a scenario without a warframe and its equipment gives the same report |
| T76 | panel with the stats, their sources and the way to type another value; helmet; Sirius and Orion | `e2e/framestats.spec.ts` against mocks, axe clean |
| T69 | data page and about page (from T35) | `e2e/data.spec.ts` against the real binary |
| T02e (parked) | skeleton of `wfd-opt` (from T02d) | `cargo build -p wfd-opt` |
| T15d (parked) | `WindowFast`, `Bound`, `Kernel`, monotone classes (from T15c and T06) | properties `monotone`, `bound`, `fast_error`; reader fixtures; bench `bound` |
| T34b (parked) | optimizer routes, events and command (from T34) | `cargo test -p wfd-server`; the `optimize` command on `opt_rifle.json` |

**Id clash.** Task T42, T43 and T44 are not toggles T-42, T-43 and T-44. In a ticket always write "task T44" or "toggle T-44".

### 5.4 Work-breakdown tickets

- Point at the task's section in WB as the source of truth and do not copy it. DES-7 may change it before the ticket starts.
- WB numbers that Update 45 makes wrong are corrected by DES-7: the counts in T05, "18 modifiers", the toggle range in T03b,
  the vector count in T09.
- WB lets T01d depend on T03. The remaining T03 work is the fix of its review issues, which needs the renumbered toggles, so it
  runs after T01d (OI §3). DES-7 records this.
- T01d numbers the toggles through T-44. T-04, T-06 and T-21 are retired; T01d also removes the merged parity code.
- T02a, T02d, T06, T13, T14, T15c, T17, T18, T19, T25, T30, T31, T34 and T35 each lost a part to a new task (5.3). Say so under "Out of scope".
- The vectors of SPEC-16 to SPEC-19 and SPEC-22 to SPEC-25 stay pending with the reason T65, T66, T67, T70, T71, T72, T73 or T75 in every earlier engine and data ticket.
- T03b, T03c and T18 commit data made from the wiki. Nothing waits for a licence question (owner, 2026-12-29).
- T18 creates `data/generated/` and commits it.
- T40 uses the in-game results that exist by then; missing results do not hold it up. Sheet readings are among its worked examples.
- T26 to T28 take the perks from the round-two Incarnon catalogue, T03c the hit-by-hit CO entries from `07` table 9-D, and T18 authors the
  attacks, forced procs and factors that the module lacks (AC-177, AC-178, AC-191, AC-195).

### 5.5 Gitignored and outside inputs

- `research/external/` is not in the repository, and a fresh container or a worktree does not have it. Mention this, and the
  path of the main checkout, in SPEC-04i (the sheet PB23), SPEC-10 to SPEC-19, SPEC-22 to SPEC-25, OPEN-2 and T40. The other spec tickets need it only to look up a wiki page or module,
  which can be fetched from `https://wiki.warframe.com/w/<Page>?action=raw`.
- No ticket needs a copy of the inspiration's code. `JS L` and `I:` citations in the spec are history: they stay where they
  stand beside a game source and are not re-checked. The findings `research/findings/inspiration-*.md` are background reading.
- Never commit anything from `research/external/`.
- In these sessions `gh issue …` and `gh release …` fail with 403, because GitHub's GraphQL interface is refused; `gh api repos/tsukidy/warframe-dps/…` works.
  A ticket that sends its agent to closing comments gives that command (tried on 2026-12-28).

### 5.6 Reasons for the high and xhigh levels

| Tickets | Reason to state |
|---|---|
| SPEC-00, SPEC-01 to SPEC-03, 04a, 04c, 04d, 04f, 04i, 05, 06a to 06c, 07a to 07c | corrects formulas or buckets; the code copies the text, so an error ships as a wrong number |
| SPEC-04b | adds dozens of catalogue rows that the spec and the data import copy |
| SPEC-98a to SPEC-98c, SPEC-99a to SPEC-99c | last review before the code follows the spec |
| SPEC-11a to SPEC-11c, SPEC-13, SPEC-13b to SPEC-13d, SPEC-15 to SPEC-19, SPEC-22, SPEC-24, SPEC-25 | change or add rules that the code copies; a wrong answer ships as a wrong number |
| DES-1 | designs the types for three configurations, new kinds of weapon and groups of targets, on which every crate builds |
| RES-7 | the choice decides seven tickets |
| SPEC-14 | last moment at which a game change costs a text edit |
| RES-2 | nobody has looked at kitguns and zaws; the rules go from there into the spec |
| T01d, T02a, T43 | every crate builds on these interfaces; a gap found later is expensive |
| T03 | bug fixes in fixtures that hide errors in later tests |
| T06, T07, T08a, T08b, T13, T15a, T15c, T17, T45, T46, T47, T48, T65, T66, T67, T70, T71, T73, T75 | engine code where a wrong number ships |
| T18, T50 | a wrong join or rule changes the numbers of many weapons without an error |
| T62 | a search that misses the best build shows no sign of it |
| T63, T64 | new or corrected engine rules late in the project |
| T33 | the search can return a worse build without any sign of it |
| T14 (xhigh) | every status and mechanic exists twice, in EV and MC, and the two must agree |
| T15b (xhigh) | approximates overlapping timed effects before any simulator exists to compare with |
| T15d (xhigh, parked) | a bound that is too low, or a wrong monotone class, removes the best build without an error. The approval covered this part when it stood in T15c and T06 |
| T16 (xhigh) | the reference for the EV evaluator; event order errors look like noise |
| T32 (xhigh) | exactness proof of the search; errors show only on rare builds |
| T40 (xhigh) | last check; a wrong number that is called confirmed ships |

All other tickets are medium: the brief and its checks are clear, and each one that looks mechanical needs a judgement per item. No open ticket is low. No ticket added after the gap
analysis has an xhigh that was not approved for the same work before.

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

---

## 8. Changes after the rules on sources (R-F and R-G, 2026-12-28)

The owner decided that the wiki has the final say (R-F) and that recent tested data in a reputable spreadsheet is relied on until proven
false (R-G); text and order: `decisions.md` §2, REG §5. The register, the design and the test list were revised, and a second research round
added 28 clusters. The tickets follow now.

1. **New clusters.** AC-171 to AC-198 and NF-11 each have one primary ticket (3.1): SPEC-00 AC-197; SPEC-01 AC-175; SPEC-02 AC-173, 174,
   177, 179, 186, 189, 190; SPEC-04b AC-172, 181; SPEC-04d AC-176; SPEC-04i AC-192, 193, 196, NF-11; SPEC-05 AC-185; SPEC-06a AC-180, 182,
   183; SPEC-06b AC-171, 188, 195; SPEC-06c AC-187, 191, 198; SPEC-07c AC-178, 194; SPEC-08 AC-184.
2. **Three new tickets,** because the old ones would have held up to 22 primary clusters each:
   - SPEC-04i takes the melee part of Condition Overload out of SPEC-04b (AC-66, rows 151 to 169, 188, 189) and adds the hit-by-hit CO of
     stances and finishers, in `04` and `07` §7.6 together. It waits for SPEC-04b and SPEC-04c.
   - SPEC-06c takes the child attacks and weapon families (`06` §9, §11, §12) out of SPEC-06b, which gets `06` §10 from SPEC-06a.
   - SPEC-07c takes gunblades, exalted weapons, Incarnon forms, finishers and the parity sweep out of SPEC-07b.
   SPEC-04b, SPEC-06b and SPEC-07b got new titles. SPEC-10 waits for SPEC-04i, SPEC-06c and SPEC-07c in place of 04b, 06b and 07b. The roots
   (section 4) are the same.
3. **Defaults.** The steps that said "ruling R-B" or "ruling R-C" now give the value and the ruling that decides it (5.2).
4. **Every spec ticket** states the source rule in one sentence and links `decisions.md`. SPEC-00 writes the order into `00` §1.4.
5. **Evidence.** Fourteen levels, the fields BP-01 to BP-29, the rules W1 to W6 and the age of a test are in SPEC-10, DES-1, DES-2, DES-4 to
   DES-6, T03b, T14, T42, T44, T45, T49 to T51, T53 to T57.
6. **Round-two files as sources.** SPEC-04h and T26 to T28: the Incarnon catalogue. SPEC-04b, T50, T53, T54 and T56: the CO table per gun
   attack and the sheet results. OPEN-2 also rebuilds the cached spreadsheets.
7. **HUMAN-1** starts with the two control tests IGT-03 and T-6; 41 of 125 tests are still needed (61 of 145 since SPEC-11a added session 21 on 2026-12-30). **HUMAN-2** lost OD-1 and OD-2, gained the
   question on page value and data module, and records its answers in `decisions.md`.
8. SPEC-98a to SPEC-98c check 105 clusters that stand in more than one spec document (87 before).
9. A review of the changed drafts corrected them the same day: reading lists, two stale acceptance checks (T16, T42), the check that a register
   row is closed (SPEC-04a to SPEC-04i), and who writes the Quassus rows (SPEC-04i) and the gunblade half of `07` OQ-717 (SPEC-07c).
10. **SPEC-00b** takes the removal of inspiration parity from `00` out of SPEC-00, which every other spec ticket waits for and which had grown too
   large. SPEC-00 keeps the source order (`00` §1.4), the D-028 cell and the sentence that retires T-04, T-06, T-21 and `weapon_types`, because
   the topic tickets rely on them. Only SPEC-99c waits for SPEC-00b. SPEC-04b is now high effort.

---

## 9. Changes after the gap analysis (2026-12-28)

**Where this section speaks of waiting for HUMAN-2, HUMAN-3 or a licence, section 10 replaces it.**

[`gap-analysis-2026-12.md`](gap-analysis-2026-12.md) found that closing every ticket would not complete the project and named 22 gaps. The manager ruled on them; 30 tickets are new.

| Gap | Tickets | State |
|---|---|---|
| GAP-01 open questions never checked against the wiki | SPEC-11a, SPEC-11b, SPEC-11c | accepted |
| GAP-02 kitguns and zaws | RES-2, SPEC-13 | accepted |
| GAP-03 companion robotic weapons | RES-3, SPEC-13 | accepted |
| GAP-04 augments and weapon-specific mods | RES-4, SPEC-13 | accepted |
| GAP-05 the testers' notes | RES-5, SPEC-13 | accepted |
| GAP-06 enemies without a module record | RES-6, SPEC-13; DES-5 gives them a place, T29 writes the records | accepted |
| GAP-07 items that stay `draft` or `unmodelled` | SPEC-12, T63 | accepted |
| GAP-08 UI direction, GAP-10 errors and first run | HUMAN-3; DES-8, T59 and the edits of T12, T30, T31, T35, T38, T57 and T58 are **not written** | wait for HUMAN-3 |
| GAP-09 game art | question in HUMAN-2 (point 7); T60 is **not written** | waits for HUMAN-2 and HUMAN-3 |
| GAP-11 real data per class | T61 | accepted |
| GAP-12 optimizer on real items | T62 | accepted |
| GAP-13 after the audit | T64; later test results: OPS-6 | accepted |
| GAP-14 the owner's acceptance | HUMAN-4, HUMAN-5 | his tickets |
| GAP-15 continuous integration | OPS-2, OPS-3 | accepted |
| GAP-16 default branch | OPS-1 | waits for HUMAN-2, point 10 |
| GAP-17 running the tickets | OPS-4 | accepted |
| GAP-18 keeping up with the game | OPS-5, OPS-6, SPEC-14 | accepted |
| GAP-19 installable release | OPS-7 | waits for HUMAN-2, points 6 and 9 |
| GAP-20 documentation | DOC-1, DOC-2 | accepted |
| GAP-21 terms, licences, notices | RES-1, OPS-8; HUMAN-2, points 7 and 8 | accepted |
| GAP-22 scope exclusions | SPEC-15 | waits for HUMAN-2, point 11 |

**Rulings of the manager.**

1. The interface tickets are not written until the owner has approved the mockup. Until then HUMAN-3 blocks T12, T30, T31, T35, T57 and T58, so that nobody builds the
   design of November. These six drafts carry a paragraph that says so; whoever closes HUMAN-3 first writes DES-8, T59 and T60, corrects the six and T34 and T38, and makes the new tickets blockers where the gap
   analysis (§3.2, §9.2) says so. T59 then also blocks HUMAN-4.
2. T03b and T03c commit tables made from the wiki to a public repository and wait for HUMAN-2. The licence answer therefore holds up T43 and wave 1 and is the owner's most urgent point.
3. SPEC-00b also blocks SPEC-98a and SPEC-99a, because they edit the same document.
4. Whether the installed program may download game art on first use and keep it on the user's computer is an open question for the owner (HUMAN-2, point 7), asked with the summary
   of RES-1. No ticket may treat it as decided.
5. Research reaches the spec only through SPEC-13, and only when cross-checked. SPEC-13, SPEC-11a to 11c and SPEC-12 come before SPEC-98a to 98c; SPEC-14 comes before DES-1.
6. No new ticket is xhigh or max.
7. SPEC-15 depends on an answer of the owner and does not hold up the recheck: it blocks nothing. If it lands after SPEC-98a to SPEC-99c, it runs their checks again for the sections it changed.
8. T03 does not wait for the licence answer: it corrects fixtures that are already published.

**Changes to existing tickets.**

- New blockers: SPEC-98a to SPEC-98c, SPEC-99a, DES-1, T03b, T03c, T12, T30, T31, T35, T57, T58, T38 (HUMAN-4), T39 (T61, T62), T40 (T63), T41 (T64). SPEC-14 also waits for OPS-6, whose procedure it follows.
- HUMAN-2 has a new title and the points 7 to 11. HUMAN-1 names the procedure of OPS-6.
- SPEC-98a to SPEC-98c also compare the clusters that SPEC-13 adds. SPEC-10 numbers its tests from IGT-84 to IGT-99. SPEC-99c counts the tests of the new sessions.
- DES-1 and DES-3 read what SPEC-13 to SPEC-15 ask for. DES-5 gives enemies without a module record a place and drops the constructs that have a vector now; T26 and T28 follow. DES-7 has a new
  title, writes the sections of T61 to T64, and gives the paths of the OPS and DOC tickets an owner.
- T29 writes the enemies of RES-6. T39 generates the licence list and refuses game pictures in the program file without the owner's yes. T40 also runs zaw, gunblade, arch-gun and robotic weapons, and leaves larger fixes to T64.

**Changes after the review of these drafts (2026-12-28).**

- 18 drafts, DES-4 and SPEC-99b among them, told the agent to read issues with `gh issue list` and `gh issue view`, which are refused here. They give the REST calls now (5.5).
- SPEC-15 also waits for SPEC-10, which owns the rows of BP-08 in `10`, and through it for the owners of `04` §5.
- OPS-8 also waits for RES-1, whose list of what is public it needs. The owner may answer point 8 before that list exists.
- T34 builds the picture route with the download switched off until the owner says yes (HUMAN-2, point 7); DES-2 corrects `server-api.md` §10 and §12.1, and DES-5 `pipeline.md` §10, to "off by default".
- T61 and T62 have a rule for handing over when one session is not enough.

---

## 10. Changes after the owner's answers of 2026-12-29

The owner answered the questions on the mockup and those of HUMAN-2. His words are in `manager-log.md` §1, the decisions in `decisions.md`.

| Answer | What changes |
|---|---|
| 1, 2, 5, 6: the look is approved; text of small cards higher; exilus on the right for weapons; light and dark | HUMAN-3 closed. New: DES-8 (documents), T59 (mod card), T60 (game pictures). T12, T30, T31, T57 and T58 wait for DES-8 in place of HUMAN-3 |
| 3: Config A, B and C stay | DES-1, DES-2, T42, T10, T12, T30, T31, T38, T61 |
| 4: the damage change under each card | he did not object; it stays, within the budget that DES-8 sets. DES-2 gives it a route (`server-api.md` §5.7), T42 the types, T34 the calculation, T30 the display |
| 7: nothing that changes weapon damage is left out | SPEC-00 rewrites the scope. New: SPEC-13b (register and scope), SPEC-16 and T65 (amps), SPEC-17 and T66 (archmelee, Necramechs), SPEC-18 and T67 (several targets), T68 (their screens), SPEC-19 and T70 (decrees, copies of the weapon, added hits, stored damage, unscheduled attacks). SPEC-04e, T25 and T52 no longer drop Temporal Shot and Contamination Wave (AC-48): both raise the damage of amps, so SPEC-16 and T65 have them. SPEC-15 no longer waits for him and stands before the recheck. SPEC-11a to SPEC-11c apply answers that the research run has found |
| 8: the optimizer is parked | label `deferred`; see below |
| 9: push and merge to `main` | every agent ticket names `main`; OPS-1 closed; the links to `decisions.md` in the spec tickets point to `main`. The default branch is a setting only the owner can change |
| 10: no licence questions | HUMAN-2, RES-1 and OPS-8 closed. T03b, T03c and T18 no longer wait; T18 commits the generated data; the picture download is on by default (the steps in DES-2, DES-5 and T34 that switched it off are gone); T39 has no licence list; OPS-7 is deferred |

**OD-3 to OD-6 and "page value over data module value"** take their recommended defaults; the owner can change them later.

**How the optimizer was separated.**

| Ticket | Keeps | Parked part |
|---|---|---|
| T02d | server skeleton | T02e: skeleton of `wfd-opt` |
| T06 | compile levels L0 to L2 | T15d: monotone classes |
| T15c | time to kill | T15d: bounds, fast window, kernel |
| T34 | all other routes | T34b: optimizer routes and command |
| T35 | the optimizer page only, parked as a whole | the data and about pages went to T69, which is not parked |
| DES-3 | `engine.md` | DES-9: `optimizer.md` |
| T37 | engine | optimizer benchmarks: T15d, T32, T62 |
| T38, T61 | everything but the optimizer page | FT-34 to FT-39: T35; the short run per class: T62 |
| T40, T64, T39 | no longer wait for T33 or T62 | – |

T57 held no optimizer work. T32, T33 and T62 are parked as a whole. RES-7 comes first: it compares search algorithms with damage per second as the objective.

**Viral and Corrosive.** The owner asked that a build without them be scored with what that costs. The damage calculation does that already: Viral in `03` §8.1 and `05` §12, Corrosive in `03` §8.2 and
`05` §9.3 (E-5.10), Heat in `03` §10.4, ability strips and Corrosive Projection in `05` §9.3 with `04` §5.7 and §5.8, flat strips in `05` §9.4; both evaluators follow the stacks over time (`08` §5.3, §5.5). Outside
sources (T-43, T-07, T-23) are off by default. So no ticket for a missing rule was needed. T07, T14, T15a, T15b and T16 implement it, T40 checks it, and RES-7, T32 and T62 carry it as a requirement on the search (reworded, section 11).

**Effort.** T06 and T15c went from xhigh to high, because the reason for xhigh moved to T15d. DES-1 went from medium to high.

---

## 11. Changes after the third research round (2026-12-29)

The round is finished: thirteen files `research/findings/round3-*.md` with 269 findings, each written by a researcher and cross-checked by one verifier. This section replaces what sections 9 and 10 say about RES-2 to RES-6 and about SPEC-13.

**Who carries what.** Every finding id stands in the list "Findings carried by this ticket" of exactly one ticket; the check script of the manager compares these lists with the files.

| File (`round3-…`) | Findings | Into the register and the spec | Rules written by | Built by |
|---|---|---|---|---|
| `kitgun-zaw` | R3-KZ, 19 | SPEC-13 | SPEC-13 | present tasks |
| `companion-weapons` | R3-RB, 13 | SPEC-13 | SPEC-13 | present tasks |
| `sheet-notes-crosscheck` | R3-NT, 14 | SPEC-13 | SPEC-13 | present tasks |
| `augments` | R3-AU, 38 | SPEC-13c | SPEC-13c; single ones SPEC-11a, SPEC-11c, SPEC-15, SPEC-19 | present tasks, T70 |
| `enemies` | R3-EN, 20 | SPEC-13c | SPEC-13c | T29 |
| `amps` | R3-AMP, 18 | SPEC-13b | SPEC-16; single ones SPEC-06a, SPEC-11b, SPEC-13c, SPEC-19, SPEC-24 (phases) | T65, T73 |
| `archmelee-necramech` | R3-AN, 18 | SPEC-13b | SPEC-17 | T66 |
| `flat-and-excluded-bonuses` | R3-FL, 22 | SPEC-13b | SPEC-15, SPEC-18, SPEC-19 | T13, T67, T70 |
| `beast-companions` | R3-BC, 21 | SPEC-13d | SPEC-22 | T71, T74 |
| `energy-cost-and-breakable-parts` | R3-EB, 23 | SPEC-13d | SPEC-23 (cost), SPEC-24 (parts) | T72, T73, T74 |
| `open-questions-00-03` | R3-QA, 16 | SPEC-11a | SPEC-11a | present tasks |
| `open-questions-04-06` | R3-OQ, 32 (one refuted) | SPEC-11b | SPEC-11b | present tasks |
| `open-questions-07-10` | R3-QD, 15 | SPEC-11c | SPEC-11c | present tasks |

SPEC-11a to SPEC-11c enter their findings in sections 2.4 to 2.6 of the register, without cluster numbers, because they run beside the four tickets that number clusters. Where two files found the same thing,
the carrying tickets name both ids and say who writes the rule.

**New tickets.** SPEC-13c (split from SPEC-13, whose five files held 104 findings), SPEC-13d (the two files without a ticket), SPEC-22 and T71 (beast claws), SPEC-23 and T72 (damage from one full pool of energy, shields or gauge),
SPEC-24 and T73 (enemy parts, phases, caps per instance), T74 (their screens; T68 already has three features). Each of the four carrying tickets has a rule for handing over.

**Closed as done.** RES-2, RES-3, RES-4, RES-5 and RES-6: both passes were carried out outside the ticket system. SPEC-13 also takes over what RES-5 left open: session 19 of the test list and the corrections in the notes file.

**Ruling R-H** (REG section 5) reopens two rulings. (a) Gas follows Electricity in getting the extra tick at fractional status duration: SPEC-03 writes it, SPEC-10 changes `tick_count` in DSG §6.3, SPEC-11a the test
IGT-34. (b) The value a beam's page prints is the level of the first tick: SPEC-06a writes it, SPEC-00 and SPEC-10 follow, SPEC-16 no longer owns E-6.15, SPEC-11a changes IGT-77.

**Fresh wiki edits.** `decisions.md` §2.5. The carrying tickets and the rule tickets have the instruction to check again whatever rests only on the unregistered account; the largest case is ruling R-H (a).

**RES-7** is reworded after the owner's correction: his points on the search are the starting approach and not requirements; the method is justified by measured results on real weapons (quality of the builds, time taken); the
objective offers damage per second or the damage of a single shot as a plain choice. DES-9 follows. The words "requirement on the search" in section 10 are replaced by this.

**Scope.** Nothing that changes the damage of the player's weapons is out of scope. In scope since this round, beside the list in section 10: the claws of beast companions, the damage of an exalted weapon from one full pool, enemy parts and phases. Still out, because
it is not damage of the player's weapons or not the game we model:

- damage that an ability deals by itself, without the player's weapon; the operator's abilities included;
- what a companion deals without its weapon or its claws, and specters with weapons of their own;
- the Railjack's own weapons, Conclave;
- damage the player takes, the behaviour and movement of enemies;
- server-only features and parity with the inspiration.

**Order.** The four carrying tickets run one after the other (SPEC-13, SPEC-13c, SPEC-13b, SPEC-13d), which makes the spec's longest chain two tickets longer. The rechecks SPEC-98a to SPEC-98c wait for SPEC-22 to SPEC-24 too.
SPEC-18 also waits for SPEC-03 and SPEC-08, and SPEC-19 for SPEC-03, because they add to documents that those tickets correct.

**Results without a finding id.** Some results of the round stand only in a table or under the open points of a file. Exodia Force on the struck target, Tornado, Antimatter Drop, the explosion of Magnetize and Gaze go to SPEC-19, damage
shared among enemies (Takedown, Strangledome) to SPEC-18. SPEC-13b names them in the register.

**Decided afterwards (2026-12-29): the pool is a magazine.** The owner answered the question whether energy limits an exalted weapon (`decisions.md` §1). SPEC-23, T72 and the energy part of T74 are narrowed to one output, the total damage from one full pool of energy,
shields or gauge; an Incarnon form's full charge is its magazine. Gone are energy income, uptime, downtime, time to empty and damage per energy. Damage per second stays "while active". Both SPEC-23 and T72 went from high to medium, and all three have new titles.
SPEC-23 step 9 says for each of R3-EB-01 to R3-EB-10 what is used. SPEC-13d, DES-1 to DES-3 and the tickets that only name the subject follow.

**Added afterwards (2026-12-29): warframe stats from the build.** The owner asked whether warframes could be implemented as well, and the manager told him that their stats will be worked out (`decisions.md` §1). A fourteenth file, `round3-warframe-stats.md`, has 15 findings (R3-WS), cross-checked in one pass; with it the round has 284 findings.
SPEC-13e carries them into the register, SPEC-25 writes the rules, T75 builds them, T76 shows them. SPEC-13e is a ticket of its own because SPEC-13d already has 44 findings from two files; it makes the chain of carrying tickets one longer.

| Finding | Where the rule goes |
|---|---|
| R3-WS-01, -03, -06, -09 | `04` §4.6 (formulas, innate Strength, order, Efficiency that is set); SI-01 in `10` |
| R3-WS-02, -07 | `10` E-10.2 and `04` §4.1 (facts that beat T-02; the sprint condition) |
| R3-WS-04, -05, -08, -11, -12 | `04` §5.16 and §9, `10` §5.1 and BI-01 (sources with bucket and class, Umbral set, Invigoration, tags, casting speed, shards) |
| R3-WS-10, -15 | `09` (arcane helmet; Sirius and Orion, Sevagoth's Shadow) |
| R3-WS-13, -14 | `04` §5.11 (Reinforced Bond); pages from which no vector is taken |

SPEC-23, T72 and T74 take the size of the pool, Efficiency and Duration from these stats; a typed value replaces them. So SPEC-23 waits for SPEC-25 and T72 for T75. T24 has a new title: Strength is one part of the table of sources. T20, T23, T25 and T29 write the effects
on stats of their own items, T42 the types, T18 leaves the base values to T75, T45 the facts that beat T-02, T58 shows derived values as placeholders. DES-1 to DES-5, DES-7 and DES-8 follow. No ticket is a new root.
