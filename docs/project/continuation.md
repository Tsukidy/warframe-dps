Status: living (project management; updated at every pause; last updated 2026-12-30, after round 3 of the tickets)

# Continuation guide

How to pick this project up in a new session, as the manager that runs it. Read this file first, then
[`manager-log.md`](manager-log.md) (every user decision, effort approval and manager ruling) and [`decisions.md`](decisions.md) (the owner's decisions
in short, with the source order), then the documents they point to. Everything needed to continue is in the repository and its GitHub issues; nothing depends on an earlier
conversation.

"The user" and "the owner" are the same person: the owner of the repository.

Contents: 1 The assignment · 2 How the work is organised · 3 State on 2026-12-30 · 4 Setting up a fresh container ·
5 Next steps · 6 Running the orchestration · 7 Operational lessons

---

## 1. The assignment

### 1.1 The user's instructions of November 2026 (verbatim)

> Manage subagents to complete this full project to completion in one go utilizing ultracode workflows. If you have
> any questions for the user please use the AskUserQuestion tool to properly notify the user.
>
> You are a manager. Delegate where it makes sense and is needed to a subagent with a clean context window for the
> task. Do not allow subagents to continue to spawn their own.
>
> Subagents should be run at the 'High' effort level. If you believe a task requires a higher or would benefit from a
> higher effort level substantially. Inform the user and ask for permission. This must be done every time.
>
> Ensure you utilize the information within the 'Prompt engineering best practices' skill whenever creating prompts
> for subagents.
>
> **Goal:** Create a fully functional DPS calculator with an automated DPS optimizer for the game Warframe.
>
> **Features:**
> - Must at LEAST match the full feature set of the inspiration.
> - Must have a backend written in RUST. Frontend can be whatever would be best.
> - Ensure proper research into the damage calculations that are done.
> - Ensure "edge cases" are not forgotten/missed. (such as condition overload inconsistnetly being a multiplier with
>   others on certain weapons.)
> - Ensure the final DPS is as accurate as possible.
>
> **Setup:** Setup a common docs location alongside a seperate resarch directory for unfinished findings. Include any
> required changes if mistakes continually get made to correct them as we go.
>
> **Resources:**
> - Inspiration: This is the project that inspired this. It is a DPS calculator. However I would like ours to look a
>   bit better and function locally instead. As the automated DPS optimizer takes a while.
>   (A warframe-damage.com link to a Furis build; decoded in `research/test-cases/user-example-furis.json`.)
> - Abandoned Project: This is an abandoned project. It has useful information as it involved gathering information
>   about the game. https://github.com/Tsukidy/warframe-connector

The user's standing preference: **"Verify then act."**

On 2026-11-24 the user asked the manager to pause after the step then in flight and write these continuation
documents.

### 1.2 The user's request of 2026-12-28 (verbatim)

> I need you manage and to flesh out the research into the damage calculation side. Find flaws in our calculations. Edge
> cases for specific weapons and patterns to be able to match them on. Ensuring things like primary CO and other buffs can
> be taken into account properly. Etc.
>
> If we can or cant easily determine which conditional effects (like multiplicative primary co or primary compression).
> We should add toggles for these to be applied to the calculation. We shoild also allow the user to adjust them in the ui
> for the specific weapon. However we should try to find a way to automate this and make it easier for the user where
> possible.
>
> Create documentation for the research done. Once finished go through the research and create workable
> 'ready-for-agent' issue tickets to flesh out the rest of the project.

The research, its documentation and the ticket plan are done (section 3). Resuming means working through the tickets
(section 5).

### 1.3 The owner's decision on the inspiration, 2026-12-28 (verbatim)

> The inspiration is not that important. The important part is the fact that our calculations are proper and correct. We
> will be making adjustments to things like UI and the such. The reference was just a starting point.

Asked how far to take it out, the owner chose to remove it. This replaces the first feature line of 1.1 ("match the full
feature set of the inspiration"). The game is the only standard: the wiki, patch notes, the data modules and in-game tests. There
is no compatibility mode, no comparison with the site's results and no import of its links. The features we planned stay where
they are useful; the owner will adjust the interface. The findings about the site stay as background reading
(`manager-log.md` §1 and ruling R-E).

### 1.4 The owner's rule on the wiki, 2026-12-28 (verbatim)

> The Wiki has final say on everything. It is almost always very up to date. Also including the most indepth correct
> information. The Wiki is the 'golden truth'

How a contradiction inside the wiki is read (ruling R-F, register section 5): (a) a row for the attack beats an entry for the weapon; (b)
an entry for the weapon beats general prose; (c) the more recently maintained statement wins, so a current page beats an old patch
note; (d) only what is then still contradictory, or silent, is uncertain: it keeps a default, is flagged in the UI and may go on
the test list. Weak evidence decides too, but its kind stays recorded (document 10 §3.2). This changes the sentence in 1.3
that names in-game tests beside the wiki: they are now only for what the wiki leaves open.

### 1.5 The owner's rule on tested spreadsheet data, 2026-12-28 (verbatim)

> If there is a known spreadsheet with up to date tested data we should rely on the more recent data finding until proven false.

> So long as it seems reputable.

He said this after he had allowed access to the spreadsheets that the wiki cites. The manager's reading (ruling R-G) and the verdict per sheet are in
[`decisions.md`](decisions.md) §2.2. In short: a dated test beats an untested entry, wherever it sits; the more recent test beats the older one;
without a test the wiki decides (1.4).

### 1.6 The owner's rule on CLAUDE.md, 2026-12-28

CLAUDE.md is only for information every agent needs, such as how the project's information is structured. Other information is linked, not held
there. New decisions go into `decisions.md`, new rules for one kind of work into the document of that work; only a rule that binds every agent goes into
CLAUDE.md.

### 1.7 Rules in force

- The manager delegates and does not do the work itself. Subagents never start subagents (every agent prompt says "do not
  use the Agent or Workflow tools").
- Subagents are Opus unless the owner approves another model.
- The manager chooses each agent's effort level per task. This replaces the November rule "high for everything":
  - low: mechanical work;
  - medium: clear scope;
  - high: being wrong is likely or costly;
  - xhigh: only where the owner has approved it. The tickets use it for T14, T15b, T16 and T40, and for the parked T15d and T32;
  - max: only with the owner's confirmation, each time.
- Each ticket states its effort level. Approvals already given are listed in `manager-log.md` §2. They cover only the
  tasks named there.
- Agent prompts follow the prompt-engineering best-practices skill (context and purpose first, explicit scope and
  ownership, the exact acceptance check, a structured final output, evidence for every claim).
- Questions for the user go through AskUserQuestion. Never about licences (1.8).
- Tickets labelled `deferred` are parked by the owner. No agent gets one, and no other ticket may wait for one.
- The manager merges finished work into `main` and pushes it as it lands; agents commit on their own branch and do not push.
- Repeated agent mistakes become rules in CLAUDE.md "Standing corrections" (none so far; candidates are in
  `manager-log.md` §5).

### 1.8 The owner's answers of 2026-12-29

His ten answers stand word for word in `manager-log.md` §1. In short: the interface as in the mockup, with both themes; nothing that changes weapon damage is out of scope; the optimizer waits until the calculations are finished; push and
merge to `main` as work lands; no more questions about licences, because this is a personal project.

---

## 2. How the work is organised

| Where | What |
|---|---|
| `CLAUDE.md` | What every agent receives: where information lives, the rules that bind everyone, and the standing corrections (1.6). |
| `docs/project/decisions.md` | The owner's decisions on product, sources and scope, and the owner's words behind the source order R-F and R-G; `00` §1.4 holds that order for the spec. |
| `docs/mechanics/00-09` | The damage spec. Normative for every number and rule, except where the register below has an open row. 00 is the master (notation, master formula, evaluators, discrepancy register D-xxx, toggles T-xx, ownership map §7). |
| `docs/mechanics/audit-2026-12-register.md` | Every open problem in the spec, as clusters AC-nn and NF-n, with an index by spec document (§3) and the manager rulings R-A to R-H (§5; R-F is the owner's rule on the wiki, R-G his rule on tested spreadsheet data, R-H reopens two rulings after round three). Before implementing or editing a spec section, read that section's rows in the index. |
| `docs/mechanics/10-behaviour-profiles-and-overrides.md` | The design for effects that differ per weapon and attack: how each value is resolved automatically, shown and overridden. |
| `docs/project/ticket-plan.md` | All remaining work as tickets: order, blockers, effort, owned files, sources, and the issue number of each (column "Issue"). |
| `docs/architecture/` | Crate layout, domain model, engine, optimizer, server API, frontend, testing, and `work-breakdown.md`: every implementation task with Depends / Owns / Provides / Acceptance, the waves, the rules for every task (§2) and the ownership map (§8). |
| `docs/data/pipeline.md` | Game-data sources and the build pipeline. |
| `CONTRACTS.md` | Every change to a frozen interface, and the manager's rulings on contract requests. |
| `research/findings/` | Research inputs (wiki game truth, data-source evaluations, and as background the study of the inspiration) and the eight audit files `audit-2026-12-<topic>.md`, which hold the evidence behind the register. **To look up one weapon** use the four round-two files: `round2-2026-12-co-per-attack.md` (Condition Overload, one row per gun attack), `round2-2026-12-community-sheets.md` (what the testers' spreadsheets say about the same attacks; §10 lists what beats the first file), `round2-2026-12-incarnon-catalogue.md` (Incarnon weapons), `round2-2026-12-case-studies.md` (Stahlta and Acceltra). The thirteen `round3-*.md` files hold the third round, by kind of weapon and by spec document (`docs/README.md` lists them). |
| `research/test-cases/in-game-tests-2026-12.md` | 145 tests, no results of our own yet (HUMAN-1). 46 are settled by the wiki, 16 answered by a reading and 7 by a verdict of a spreadsheet, 15 partly open, 61 needed; each has a "Status" line. IGT-03 and T-6 are the control tests for the readings, which are of 2022 and 2023. Nothing waits for them. |
| `research/external/` | Gitignored third-party material (wiki, WFCD and Public Export caches). A script rebuilds it (section 4). |
| `tools/orchestration/` | The workflow scripts the manager runs (section 6). `archive/` holds the scripts of finished phases for reference. |
| `docs/project/` | This guide, the manager log, the ticket plan, and `open-items.md` (details of what was open at the November pause; tickets point at its sections). |

The project went through these phases (the commit history shows each):

1. **Research**: inspiration reverse-engineering, wiki mechanics, data sources (20 findings files, 2 architecture
   proposals).
2. **Spec**: one writer per topic document, two adversarial verifiers (source fidelity, completeness), one reviser, all
   at xhigh (`archive/spec-topics.js`); then a whole-spec consistency pass with three critics
   (`archive/spec-consistency.js`), a follow-up round (`archive/spec-followup.js`) and a converge loop
   (`spec-converge.js`).
3. **Architecture**: `docs/architecture/*` and `docs/data/pipeline.md` (`archive/architecture.js`).
4. **Implementation**: waves of `work-breakdown.md`, run with `archive/impl-phase.js` (implement in a worktree, adversarial
   review, fix, merge). Started in November; paused in wave 0 (section 3).
5. **Audit of the damage calculation** (2026-12-28): eight topics, each a researcher and an independent verifier
   (`damage-audit-research.js`); then the register, the in-game test list and the behaviour-profile design
   (`damage-audit-synthesis.js`).
6. **Tickets** (2026-12-28): the ticket plan, then a reviewed draft per ticket (`archive/ticket-drafts.js`).
7. **Research round two** (2026-12-28): the same subject organised by weapon (`damage-research-round2.js`), then the owner's rule on the
   wiki (R-F) and the round-two results worked into the register, document 10, the test list and the project documents. Then the community
   spreadsheets were read and verified, and his rule on them (R-G) was worked into the same documents.
8. **Research round three** (2026-12-29, complete): what no audit had looked at (kitguns and zaws, companion weapons, augments, the testers' notes, enemies without a record), everything that was out of scope until then
   (amps, archmelee, Necramechs, flat damage, decrees, several targets, beast companions, the energy cost of exalted weapons, enemy parts that break), and the spec's open questions against the wiki. Findings: thirteen files
   `research/findings/round3-*.md`.
9. **Tickets** (since 2026-12-30): rounds of tickets with `run-issues.js`, one after the other (section 5).

---

## 3. State on 2026-12-30

Permanent branch: `main`, created on 2026-12-29 from the current work, which began at the November head `8cda591`. A session works on its own branch; the manager merges it into `main` and pushes as work lands. `main` is also
the default branch on GitHub. No product code has changed since November, only documents, research files and orchestration scripts.

**The ticket work has begun.** Round 1 is merged into `main` and pushed; it closed SPEC-00 (#1), OPEN-1 (#33), OPEN-2 (#21) and OPS-4 (#119). Round 2 is merged too;
it closed twelve tickets, eleven for the spec and OPS-5. Round 3 closed nine more, eight for the spec and OPS-6. No round is running (section 5).

**Research round three is complete:** fourteen files, 284 findings, each file cross-checked by a second agent. In the spec so far: ruling R-H (below) and the 16 findings on the questions of `00` to `03` (SPEC-11a). Every finding is given to exactly one ticket (`ticket-plan.md` §11):

| Ticket | Takes |
|---|---|
| SPEC-13 | kitguns and zaws, companion weapons, the testers' notes (46 findings) |
| SPEC-13c | augments and weapon-specific mods, enemies without a record (58) |
| SPEC-13b | amps, archmelee and Necramechs, flat and excluded bonuses (58): register and scope; SPEC-15 to SPEC-19 write the rules |
| SPEC-13d | beast companions, energy cost and breakable parts (44): register and scope; SPEC-22 to SPEC-24 write the rules |
| SPEC-13e | warframe stats worked out from the build (15): register and scope; SPEC-25 writes the rules, T75 builds them, T76 shows them |
| SPEC-11a (done), SPEC-11b, SPEC-11c | the open questions of `00` to `03` (16), `04` to `06` (32) and `07` to `10` (15) |

**Two rulings are reopened** (R-H, register section 5): Gas gets the extra tick at fractional status duration as Electricity does, and the value a beam's page prints is the level of the first tick, with no ramp interval on top.

**Fresh wiki edits.** One unregistered account changed 29 pages in the night of 28 to 29 December 2026 and the data modules on 26 and 27 December. The owner answered on 2026-12-30 that he does not know the editor, so the edits are independent.
The tickets keep the step that opens such a page and its history again (`decisions.md` §2.5).

**Scope.** Nothing that changes weapon damage is out of scope. Still out: damage an ability deals by itself; what a companion deals without its weapon or its claws; specters with weapons of their own; the Railjack's own weapons;
Conclave; damage the player takes and the behaviour of enemies; server-only features and parity with the inspiration.

**The spec is moving to Update 45, one document at a time.** The target is Hotfix 45.0.5.1 (2026-12-17) with the data package warframe-items v1.1276.74. A note in `00` §1.1 says that the
documents follow one by one; SPEC-99c removes it. The recomputed test vectors of `00`, `01` and `02` all reproduced before the correction, so the flaws found are game changes and missing coverage, not arithmetic errors.

| Document | Corrected for Update 45 | Still to do in the topic tickets |
|---|---|---|
| `00` | SPEC-00, SPEC-00b (inspiration parity removed); open questions checked (SPEC-11a) | – |
| `01`, `02`, `03` | SPEC-01, SPEC-02, SPEC-03; open questions checked (SPEC-11a) | – |
| `04` | §2.1 to §2.11, §2.13 and the gun, companion and amp rows of the catalogue (SPEC-04a, SPEC-04b); §1, §3, §4, §7 to §10, §5.14, §13 (SPEC-04c); §5.1 to §5.11 (SPEC-04d, SPEC-04e); §6 (SPEC-04f); §5.12 passives (SPEC-04g) | §5.12 perks and §5.13 (SPEC-04h), §2.12, the melee rows and the CO term of §7.2 (SPEC-04i) |
| `05` | SPEC-05 | – |
| `06` | §1 to §5, §7, §8 (SPEC-06a); §6, §10, §14 (SPEC-06b) | §9, §11, §12 (SPEC-06c) |
| `07` | §1 to §8 without §7.6, §9.1 (SPEC-07a); §9.2 to §9.4, §9.6, §9.7 (SPEC-07b) | §9.5, §9.8 to §9.11, §10, §12 (SPEC-07c), §7.6 (SPEC-04i) |
| `08`, `09` | SPEC-08, SPEC-09 | – |
| `10` (design) | – | SPEC-10 |

After the topic tickets the documents still get the rest of research round three (SPEC-13 to SPEC-25, SPEC-11b, SPEC-11c) and the recheck (SPEC-98a to SPEC-99c). Until the recheck some documents contradict each other in known places,
for example two entries of `00` (§2.4, T-44) and `10` §6.3 still round Electricity and Gas ticks down while `03` rounds them up, and `07` §9.1 still counts an explosion of the Jat Kusar as a strike while §9.7 does not. Each known place is in a comment on the ticket that will correct it.

| Area | State |
|---|---|
| November research | Done: 20 topic files, 2 architecture proposals in `research/findings/`. |
| December audit | Done, cross-checked: 213 findings in eight files. |
| Research round two | Done, cross-checked: 40 findings in three files; 867 gun attacks, 53 Incarnon lines with 456 perks, two guns worked end to end. A fourth file compares the community spreadsheets: 428 of the 867 attacks, 223 with a damage reading. |
| Research round three | Done, cross-checked: 284 findings in fourteen files (above). |
| Register | Done and revised under R-F and R-G; R-H changed AC-78 and one row of section 4.1. 198 clusters (10 critical, 116 major, 72 minor) and eleven behaviours NF-1 to NF-11. Every cluster but AC-22 (out of scope) has one ticket that closes it. Many older defaults changed (register section 1 lists them for each rule). A row is open until its correction is in the spec. Rounds 1 to 3 closed 174 rows: 168 of the 198 clusters and NF-3, 4, 5, 7, 8 and 10. Section 2.4 lists the 16 findings of SPEC-11a. |
| Spec `docs/mechanics/00-09` | See the table above. `00` to `03`, `05`, `08` and `09` are on Hotfix 45.0.5.1; `04`, `06` and `07` in part. |
| Behaviour-profile design (document 10) | Reviewed, then revised under R-F and again under R-G without a second review; not implemented; applied to the spec by the topic tickets as they close, and not yet to the architecture documents. Each attack gets a profile of 29 fields. A field is resolved in the order user override, tested result for the attack, wiki on the attack, wiki on the weapon, wiki in general, our own test, inference, fallback, and is shown with its evidence level and the date of a test; only what tests and wiki leave open is flagged. The audits' 82 toggle candidates became 21 existing toggles, 30 profile fields, 20 scenario or buff inputs, one new toggle T-44 (it covers seven of the candidates, all unsettled global rules) and 4 rejected or merged. |
| Architecture `docs/architecture/`, `docs/data/` | Reviewed in November. The design and Update 45 are applied by tickets DES-1 to DES-7. |
| T01a, T01b, T01c | Merged in November. The manager confirmed the rulings on all fourteen contract requests on 2026-12-30 (`CONTRACTS.md`, last section; C-17 to C-22 of T01c, C-23 to C-30 of T01b). The tickets named there still have to apply them. `spec-sync --check`, three of its tests and `doc-check` fail as expected until T01d (open-items §1). |
| T03 mini fixtures | Merged in November; its 15 review issues (2 critical) are not fixed. Ticket T03 is that fix. |
| T01d, T02a-d, T03b, T03c, T04 and later | Not started. |
| Tickets | The drafts and `ticket-plan.md` carry the owner's answers of 2026-12-29 (section 10 there). They also carry research round three (section 11 there). 174 tickets, all with an issue: 133 open, 41 closed (6 because of the decision on the inspiration, 5 by the owner's answers: HUMAN-2, HUMAN-3, RES-1, OPS-1, OPS-8; 30 done: RES-2 to RES-6, the four of round 1, the twelve of round 2 and the nine of round 3). 10 are deferred. 29 of the open ones are spec tickets. Effort of the open ones: high 55, medium 69, xhigh 6; the three human tickets have none. New implementation tasks: T42 to T76, T02e, T15d and T34b. |
| Interface | Approved (`docs/architecture/ui-direction.md`; the mockup is not in the repository because it contains game art). DES-8 applies it to the documents; T59 builds the mod card, T60 fetches the game pictures. |
| Optimizer | Parked by the owner: RES-7 (choose the algorithm), DES-9, T02e, T15d, T32, T33, T34b, T35, T62. |
| Parity with the inspiration | Out of scope since 2026-12-28. `00` to `03`, `05`, `08` and `09` are free of it, apart from history notes and a few references that SPEC-98a and SPEC-98c remove. Parts of `04`, `06`, `07` and `10`, the architecture documents and the merged code (compat flags, link import types, parity outputs) still contain it: the remaining spec tickets, DES-1 to DES-7 and T01d remove it. |
| Tools for the sources | `research/tools/rebuild-external.mjs` (OPEN-2) rebuilds the cache. `research/tools/watch/watch.mjs` (OPS-5) reports whether the game version, a wiki page or module, WFCD, the Public Export or a spreadsheet has changed since the manifest was written, and which spec sections and data records cite it; `research/tools/watch/README.md` explains its use. Its runs on 2026-12-30 found no new game version and three changed sources: `Module:Arcane/data` (only a new text field), WFCD 1.1276.76 and `W:Exalted_Blade` (SPEC-07c reads the new revision). SPEC-14 judges and pins them. [`game-update.md`](game-update.md) (OPS-6) says what to do with such a change. |
| In-game tests | 145 proposed (83, 39 of round two, 3 from the spreadsheets, 20 of SPEC-11a), none run; 61 needed and 15 partly (HUMAN-1). Rounds 2 and 3 left 76 numbered test ideas in two comments on #108. SPEC-11a has written its share into the list; SPEC-11b, SPEC-11c and SPEC-98a to SPEC-98c write the others. SPEC-11b has 40 test ids for more questions than that, so it has to combine them. |

**Issue numbers** are in the "Issue" column of `ticket-plan.md` section 2, and in the "Ticket" column of the register. A dash
in the plan means that no issue number is recorded for that ticket.

---

## 4. Setting up a fresh container

1. **Repository**: work from `main`. If the session gets a branch of its own, merge `main` into it first. The GitHub repository `tsukidy/warframe-dps` is public; that needs no question to the owner (1.8). Game art and downloaded
   pages still stay out of it.
2. **Rust**: `rust-toolchain.toml` pins the toolchain; `cargo` installs it on first use. Optional build cache, which
   matters because agents build in several worktrees at once:
   `cargo install sccache --locked` (0.20.0 was used), then in `~/.cargo/config.toml`:
   `[build]` `rustc-wrapper = "<path to sccache>"`.
3. **research/external/** (gitignored; needed by agents that check sources, not by the build). Rebuild it in the main checkout, about five
   minutes: `npm --prefix research/tools ci`, then `node research/tools/rebuild-external.mjs`. Check it with `--check`.
   [`research/tools/README.md`](../../research/tools/README.md) says what it holds, how files are pinned and how to update them.
   - **The inspiration's code is not needed.** No ticket reads it, so do not fetch it again. The archive of the bundle that was given
     to the owner on 2026-12-28 is no longer needed by any ticket. `JS L<n>` and `I:` citations in the spec are history.
   - **Spreadsheets**: the export links redirect to `doc-*-sheets.googleusercontent.com`; the owner allowed `*.googleusercontent.com` on 2026-12-28.
     The two documents linked from the sheets are not in the script.
4. **Node** is needed for the frontend (T12 onwards) and for the rebuild script (step 3); Playwright with Chromium is
   preinstalled in Claude Code cloud containers.
5. **Commit trailer**: each session has its own trailer lines (the system tells the session which lines to use).
   The `Co-Authored-By` line names the model that did the work, so an agent uses the line of its own model, not the manager's; the
   `Claude-Session` line is the session's. `run-issues.js` takes the lines for its agents as `args.trailer`.

---

## 5. Next steps

The gap analysis is [`gap-analysis-2026-12.md`](gap-analysis-2026-12.md): it lists what the tickets still missed to bring the project to completion, and 30 tickets
came from it (`ticket-plan.md` §9). The owner's answers of 2026-12-29 added 18 more (`ticket-plan.md` §10), and research round three with the warframe stats 13 (§11). The GitHub issues are in line with the plan. Still to do for the manager: confirm the applications of R-G listed in
`manager-log.md` §3.

Run the tickets. `ticket-plan.md` section 1 explains the order, the labels and the short names; section 2 lists every ticket
with its blockers and effort. Work on issues that are open, labelled `ready-for-agent` and have no open blocker in GitHub's native
dependencies ("blocked by"), never on one that is `deferred`. Closing a ticket frees the ones that waited for it; no label has to be changed.

**Done in round 1 (2026-12-30):** SPEC-00, OPEN-1, OPEN-2 and OPS-4.

**Done in round 2 (2026-12-30):** SPEC-00b (#112), SPEC-01 (#2), SPEC-02 (#3), SPEC-03 (#4), SPEC-04a (#5), SPEC-04c (#7), SPEC-05 (#13), SPEC-06a (#14), SPEC-07a (#16), SPEC-08 (#18), SPEC-09 (#19) and OPS-5 (#125).
SPEC-02 and SPEC-04a were closed with one failing acceptance check each (`manager-log.md` §3). What the twelve left open for other tickets stands in one comment per ticket on 37 open issues, posted on 2026-12-30.
An agent reads the comments of its own issue, so do the same after every round.

**Done in round 3 (2026-12-30):** SPEC-04b (#6), SPEC-04d (#8), SPEC-04e (#9), SPEC-04f (#10), SPEC-04g (#11), SPEC-06b (#15), SPEC-07b (#17), SPEC-11a (#120) and OPS-6 (#126). What they left open stands in one comment per ticket on 24 open issues,
posted on 2026-12-30. With these the three rounds of the day closed 25 tickets. All their branches and worktrees are merged and removed.

**Can start now, round 4:** SPEC-04h (#12, medium), SPEC-04i (#109, high), SPEC-06c (#110, high) and SPEC-07c (#111, high). GitHub shows no other open `ready-for-agent` ticket without an open blocker. They can run in one round. SPEC-04h and SPEC-04i share
`04`, SPEC-04i and SPEC-07c share `07`: their sections do not overlap, the ids in `04` come from the blocks in `ticket-plan.md` §5.1, and in `07` SPEC-07c starts right after the last id in use while SPEC-04i leaves a gap.
After them SPEC-10 (#20) and SPEC-12 (#124) are free, then SPEC-13 (#121).

**What a resuming manager does first:** read this file, `manager-log.md` and `decisions.md`; set up the container (section 4), with the rebuild of `research/external/`, which SPEC-04i needs for the sheet PB23; look on #108 for new results
and for the owner's answer on the point below; ask GitHub again which tickets are free; then start round 4 with `run-issues.js` (section 6.1). After the round: push, close, pass the open points on, and update this file, as after rounds 2 and 3.

**Read [`handoff-2026-12-30.md`](handoff-2026-12-30.md) before round 4:** it lists in one place every finding of the three rounds that is still unresolved, who has to act, and what each free ticket must read first.

**Settled in round 2:** entry `tick_count` of T-44. `03` §7.3 gives Electricity and Gas the extra tick (`ceil`), flagged, as ruling R-H (a) asks. SPEC-98a (#27) changes `00` and SPEC-10 (#20) changes `10` §6.3.

**With the owner** (label `needs-human`), no ticket waits for a decision of his. One reading of the manager waits for his confirmation, asked on #108: a test result that contradicts the wiki's rule for unlisted attacks
goes to the owner before the default changes (`game-update.md` part 3; `manager-log.md` §3).

- **HUMAN-1**: the in-game tests. It blocks nothing. Only the tests marked *needed*, *partly settled* or *partly answered* can change a default, and the
  two control tests IGT-03 and T-6 show whether the readings of 2022 and 2023 still hold; the others are checks of what the wiki or a tester states. T40 uses the results that exist.
- **HUMAN-4** and **HUMAN-5**: the owner tries the screens, and later the finished app. Both are blocked until there is something to try.

**Order:**

1. **Correct the spec**: SPEC-00 to SPEC-10 (rounds 1 to 3 did all but SPEC-04h, SPEC-04i, SPEC-06c, SPEC-07c and SPEC-10); the third research round, one ticket after the other because each numbers new clusters: SPEC-13, SPEC-13c, SPEC-13b, SPEC-13d, SPEC-13e, with SPEC-12 beside them (SPEC-11a is done);
   from SPEC-13b on side by side SPEC-11b, SPEC-11c, SPEC-15 (flat damage), SPEC-16 (amps), SPEC-17 (archmelee, Necramechs), SPEC-18 (several targets) and SPEC-19 (decrees, copies, added hits), from SPEC-13d on also SPEC-22
   (beast claws), SPEC-23 (damage from one full pool of energy, shields or gauge) and SPEC-24 (enemy parts and phases); then the final recheck (SPEC-98a to SPEC-99c) and SPEC-14 (has the game moved?).
   Each ticket also removes what served parity with the inspiration from its sections, and lists the rules that had only the inspiration as a source.
   SPEC-98a to SPEC-98c turn these lists into in-game tests: tell the owner when the test list has grown.
   Before SPEC-99a and SPEC-99b use `spec-converge.js`, settle the two points in `open-items.md` §5 (its document list and a source it names).
2. **Apply it**: the architecture documents and the work breakdown (DES-1 to DES-7), then T01d (beside it DES-8, for the interface), then the rest of wave 0. The T03
   review fixes come after T01d.
3. **Whole-contract review** before wave 1: ticket T43. It reviews every frozen interface (`wfd-model`, the engine contracts
   of T02a, the crate APIs, the API DTOs, the curated schema) against the spec and the architecture, then fixes. No script
   exists for it; the critic, fixer, recheck loop of `spec-converge.js` can be adapted.
4. **Waves 1 to 4**, honouring each ticket's blockers. T65 to T68 and T70 to T76 bring the new weapon classes, several targets, the added bonuses, damage per full pool, enemy states and warframe stats from the build after T17. The end: T61 (real data), T39, T63, T40, T64, then T41 and HUMAN-5. The large curation tickets T23, T53, T54 and T55 are not split: they
   carry commit groups and a rule for staying open across sessions.
5. **The optimizer**, when the owner takes it up: RES-7 (his points on the search are guidelines and the starting approach; measured quality and time on real weapons decide), his choice of the algorithm, DES-9, then T02e, T15d, T32, T33, T34b, T35 and T62.
6. **Final report to the user**, which must include:
   - the result of the accuracy audit against the game (T40): what is confirmed in the game or by a wiki example, what is only
     derived, and what waits for a test;
   - the spec's open questions that need in-game testing (the `OQ-` items marked UNVERIFIED in `docs/mechanics`, and the
     tests of `in-game-tests-2026-12.md` that still have no result).

Before starting a new phase, before a release and after each mainline update, check whether the game or a source has moved past the baseline in `00` §1.1, and follow
[`game-update.md`](game-update.md). It also says what to do with a changed wiki page and with a new in-game test result. SPEC-14 is its first full run.

---

## 6. Running the orchestration

Before the first run in a session, `Read` the script: the Workflow tool runs only scripts it can read. All scripts have the
repository path `/home/user/warframe-dps` built in.

### 6.1 `tools/orchestration/run-issues.js`

Runs one round of tickets from their GitHub issues, code and documents alike. The manager chooses the issues of the round (section 5) and
starts one run per round:

```text
Workflow({ scriptPath: "<repo>/tools/orchestration/run-issues.js", args: {
  branch: "<the branch checked out in the main checkout>", trailer: "<the session's trailer lines>",
  issues: [ 119, 21 ], notes: { "119": "optional manager note" } } })
```

| Step | Agent and effort | What it does |
|---|---|---|
| Read | one per issue, low | Returns key, effort, labels, open blockers (GitHub's native links) and kind. The script skips an issue that is closed, blocked, `needs-human`, `deferred`, not `ready-for-agent`, without a usable effort, or that could not be read. The others go on. |
| Implement | one per issue, the effort the issue names | Works in the worktree `/home/user/wt/<key>` on branch `wip/<key>`, which starts from `branch`. |
| Review | a second agent, high | Runs the acceptance list itself. A code ticket also gets the Definition of done (`work-breakdown.md` §2.3), a document ticket a check of its sources, numbers and references. For a research ticket in two passes, the cross-check takes the place of review and fix. |
| Fix | one per issue with review issues, the effort the issue names | Fixes what holds up and lists what it rejects, with the reason. |
| Merge | one for the round, high | Merges the finished branches into `branch` one after the other, in the order of `issues`, runs the checks and removes the merged worktrees. |

All agents are Opus. An issue whose review or fix gave no result is not merged and keeps its worktree. Work with the status `partial` or
`blocked` is merged if something was committed, and its issue stays open.

The result has one entry per issue: `outcome` (`merged`, `not_merged`, `skipped`), the acceptance results, `closing_comment`, `open`, and `todo`, the list
of what is left for the manager. No agent pushes or writes to GitHub, so for a finished ticket the manager:

1. pushes `branch` (and merges it into `main` first, if it is the session's own branch);
2. decides what stands under `open`;
3. posts the comment: `gh api repos/tsukidy/warframe-dps/issues/<number>/comments -F body=@<file>`;
4. closes the issue: `gh api -X PATCH repos/tsukidy/warframe-dps/issues/<number> -f state=closed`;
5. takes the label off: `gh api -X DELETE repos/tsukidy/warframe-dps/issues/<number>/labels/ready-for-agent`.

Put issues that own the same files into different rounds. An issue whose blocker is in the same round is skipped. Manager notes are the place for anything
an agent cannot find in the documents or in the issue: what changed since the ticket was written, which files someone else is editing at the
same time, where gitignored inputs are.

### 6.2 `tools/orchestration/spec-converge.js`

Critic → per-document fixers → recheck loop for `docs/mechanics` 00 to 09 (at most two fix rounds). Its agents edit the main checkout and do not commit.

- `input`: absolute path of a file that lists the residual items (the output of a previous review).
- `wiki_scratch` (optional): one more directory with cached wiki pages.
- `effort` (optional): the level of every agent, `high` by default. Pass `xhigh` only for a task the owner has approved it for (1.7).

The result holds the history of the rounds and the issues still open.

### 6.3 The scripts of 2026-12-28

| Script | What it does | Arguments and reuse |
|---|---|---|
| `damage-audit-research.js` | Per topic, a researcher writes `research/findings/audit-2026-12-<topic>.md` and an independent verifier then checks and corrects it. All high. | `topics`: a list of topic ids (default: all eight); `date`. Not for a newer game version: use `game-update-audit.js` (below), which replaces its topic `game-changes`. |
| `damage-audit-synthesis.js` | Three agents, all high: one merges the audits into the register and the in-game test list, one writes the behaviour-profile design, one reviews and fixes the design. | `date`. It writes the existing register, test list and design files: do not rerun it unchanged. |
| `damage-research-round2.js` | Three topics organised by weapon (CO per gun attack, Incarnon catalogue, worked case studies), each a researcher and a verifier. | Read its prompts before reuse: file names and dates are constants. |
| `game-update-audit.js` (2026-12-30) | One researcher lists what changed in the game between two versions and writes one findings file, one verifier checks and corrects it. Use it for a newer game version, not `damage-audit-research.js`. | `from`, `to`, `date`, `pages` (the changed pages and modules of `watch.mjs`; may be empty), `output` (a new file in `research/findings/`), all required; `effort` (`high` by default; `xhigh` only as in 1.7). When to run it and what follows: [`game-update.md`](game-update.md), part 1. |

Scripts that are history stand in `tools/orchestration/archive/`; do not run them. The two that moved there last: `archive/impl-phase.js`
implemented tasks of `work-breakdown.md` in November and is replaced by `run-issues.js`; `archive/ticket-drafts.js` wrote the issue drafts of
2026-12-28.

### 6.4 Concurrency and safety

- Each workflow runs at most min(16, CPUs − 2) agents at a time: 2 on the 4-CPU containers used so far. Run several
  workflows side by side to use more. Three at once ran without trouble for research agents, which use little CPU; builds
  share the 4 cores.
- **Never run two merge agents on the main tree at once.** Put tasks that will finish together in one
  `run-issues.js` run, or start the next run after the previous merge.
- A container restart kills running workflows but keeps files. Resume with the same `scriptPath`, the same `args`
  (identical, or the cache misses) and `resumeFromRunId`; finished agents are replayed from cache.
- The session has a stop hook that requires a clean, pushed tree at the end of every turn. While agents are editing,
  commit a snapshot of only the tracked files they touch (`git add -u <paths>`), named "WIP: … (snapshot)", and push.
  Never stage `research/external/` or `.cache/`.

---

## 7. Operational lessons

- Worktrees do not contain gitignored files: tell agents in worktrees to read `research/external/` from the main tree
  (`/home/user/warframe-dps/research/external/`).
- The shell's working directory can reset between commands; give agents absolute paths.
- Parallel editing of interdependent documents leaves a tail of "document X must now follow document Y" items. Edit
  the master document first, then the documents that depend on it, then run a converge loop until a recheck is clean.
- Reviewers catch implementers' overstated acceptance claims (T01a claimed every documented encoding parsed; two had
  been rewritten in the test). Keep the review stage on for every contract and engine task.
- Contract changes discovered late are cheaper as one manager-added task (T01d) than as scattered edits by later
  tasks.
- The agents of one run share one scratchpad folder, and helper scripts of the same name were overwritten (round 3). Tell each agent to work in a subfolder named after its ticket.
- `Bash` refuses `sleep` loops: wait for workflow notifications instead of polling.
- Keep the verify stage for research. On 2026-12-28 an independent verifier per findings file corrected 64 of 213 findings and
  lowered several severities.
- Organise research the way the owner thinks. The first audit was organised by flaw in the spec (section numbers, buckets), so the owner,
  who knows the guns, could not check it. Round two was organised by weapon: he can look up a gun and see what we claim and how we know it.
- Record how a value is known apart from the value. Round two showed that a tick on the wiki's checklist was often one editor's word for 190
  guns at once. It still decides the default where nothing was tested (R-F, R-G), but it must not be shown as a measurement.
- Read the sources behind the source. The spreadsheets that the wiki's tables were filled from held readings for a quarter of the gun attacks, and showed
  that one wiki row had been copied with the wrong label (Scourge).
- A wiki page can change a row without a comment (Acceltra, Gladiator set). Keep the revision and the older value beside the new one.
- Review tickets before creating them. The review found 194 defects, mostly acceptance checks that could not run and missing
  commit instructions.
- Check facts about the hosting, such as repository visibility, through the API before writing a rule that depends on them.
- Do not let an agent leave something out of the calculation without asking the owner. The exclusions of November cost a third research round and five spec tickets (`manager-log.md` §5).
- A guideline of the owner is not a requirement. The manager had turned his thoughts on the optimizer's search into requirements; he corrected it (`manager-log.md` §1). Write his goal as the goal and his ideas as the starting point.
- The game and the wiki move. Pin outside sources by revision or checksum, and rerun the game-changes audit before starting a
  new phase.
