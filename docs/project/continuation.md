Status: living (project management; updated at every pause)

# Continuation guide

How to pick this project up in a new session, as the manager that runs it. Read this file first, then
[`manager-log.md`](manager-log.md) (every user decision, effort approval and manager ruling), then the documents it
points to. Everything needed to continue is in the repository; nothing depends on the earlier conversation.

Contents: 1 The assignment · 2 How the work is organised · 3 State · 4 Setting up a fresh container ·
5 Next steps · 6 Running the orchestration · 7 Operational lessons

---

## 1. The assignment

### 1.1 The user's instructions (verbatim)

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
documents. Resuming means continuing the plan in section 5 with the same rules.

### 1.2 Rules that follow from the instructions

- The manager delegates; subagents never start subagents (every agent prompt says "do not use the Agent or Workflow
  tools").
- Subagents run at **high** effort. Any higher level needs the user's permission, asked with AskUserQuestion **every
  time** (each new task or group). Approvals already given are listed in `manager-log.md` §2; they cover only the
  tasks named there.
- Agent prompts follow the prompt-engineering best-practices skill (context and purpose first, explicit scope and
  ownership, the exact acceptance check, a structured final output, evidence for every claim).
- Questions for the user go through AskUserQuestion.
- Repeated agent mistakes become rules in CLAUDE.md "Standing corrections" (none so far; candidates are in
  `manager-log.md` §5).

---

## 2. How the work is organised

| Where | What |
|---|---|
| `CLAUDE.md` | Project rules every agent receives (layout, user decisions, citation and data conventions, DoD). |
| `docs/mechanics/00-09` | The damage spec. Normative for every number and rule. 00 is the master (notation, master formula, evaluators, discrepancy register D-xxx, toggles T-xx, ownership map §7). |
| `docs/architecture/` | Crate layout, domain model, engine, optimizer, server API, frontend, testing, and `work-breakdown.md`: every implementation task with Depends / Owns / Provides / Acceptance, the waves, the rules for every task (§2) and the ownership map (§8). |
| `docs/data/pipeline.md` | Game-data sources and the build pipeline. |
| `CONTRACTS.md` | Every change to a frozen interface, and the manager's rulings on contract requests. |
| `research/findings/` | Research inputs (wiki game truth, reverse-engineering of the inspiration, data-source evaluations). |
| `research/external/` | Gitignored third-party material (inspiration bundle, wiki/WFCD/Public Export caches). Rebuild it by hand (section 4); no script yet. |
| `tools/orchestration/` | The workflow scripts the manager runs (section 6). `archive/` holds the scripts of finished phases for reference. |
| `docs/project/` | This guide and the manager log. |

The project went through these phases (commit history on branch `claude/tender-planck-bpibcq` shows each):

1. **Research**: inspiration reverse-engineering, wiki mechanics, data sources (20 findings files, 2 architecture
   proposals).
2. **Spec**: one writer per topic document, two adversarial verifiers (source fidelity, completeness), one reviser, all
   at xhigh (`archive/spec-topics.js`); then a whole-spec consistency pass with three critics
   (`archive/spec-consistency.js`), a follow-up round (`archive/spec-followup.js`) and a converge loop
   (`spec-converge.js`).
3. **Architecture**: `docs/architecture/*` and `docs/data/pipeline.md` (`archive/architecture.js`).
4. **Implementation**: waves of `work-breakdown.md`, run with `impl-phase.js` (implement in a worktree, adversarial
   review, fix, merge). In progress (section 3).

---

## 3. State

Second session, started 2026-11-27 on branch `ccr-659c593d-av1db8` (same history as `claude/tender-planck-bpibcq`;
each new session is given its own branch). **Open work in detail: [`open-items.md`](open-items.md).**

| Area | State |
|---|---|
| Research | Done: `research/findings/` (21 topic files, 2 architecture proposals). `inspiration-update-2026-11-27.md` (cross-checked) maps the old inspiration line references onto the bundle published that day. |
| `research/external/` | Rebuilt with the committed kit `research/tools/` (571 wiki pins at 2026-11-24, WFCD 1.1276.51, current inspiration and Public Export); tested from an empty directory. |
| Spec `docs/mechanics/00-09` | All "reviewed (spec)". The unrechecked converge round of 2026-11-24 was rechecked and its tail fixed (2026-11-27); then updated for the 2026-11-27 inspiration bundle (D-014, D-056 now `User (T-05) + Compat`). Every recheck ended clean. |
| Architecture | All "reviewed (architecture)"; stale toggle numbers fixed (T-30 melee plan, T-35 capacity mode, T-36 lower ranks). |
| T01a, T01b, T01c | Accepted and merged; all contract requests ruled (`CONTRACTS.md`, rulings of 2026-11-27). |
| T01d contract sync | Done (implemented, reviewed, 11 issues fixed), in the dev branch; manager rulings on it recorded. Full Definition of done green, 75 Compat flags. |
| Wave 0 | Done 2026-11-27: T02a-d, T03b, T03c, T12, T03 fix run; reviewed, fixed, merged (93e1e69). Open requests C-31 … C-40 and task-scoped T02b-n, T02c-Rn, T02d-n, T03b-Rn, T03c-n await rulings (step 2). |
| Wave 1 | Done 2026-12-02 (section 5 step 3). |
| Wave 2 | Stage A running since 2026-12-02 (section 5 step 4). |
| Wave 2 and later | Not started. |

## 4. Setting up a fresh container

1. **Repository**: use the branch the session is given and merge the previous session's branch into it first (the
   second session used `ccr-659c593d-av1db8`). Pass the branch to `impl-phase.js` as `args.dev`.
2. **Rust**: `rust-toolchain.toml` pins the toolchain; `cargo` installs it on first use. Optional build cache, which
   matters because agents build in several worktrees at once:
   `cargo install sccache --locked` (0.20.0 was used), then in `~/.cargo/config.toml`:
   `[build]` `rustc-wrapper = "<path to sccache>"`.
3. **research/external/** (gitignored; needed by agents that check sources, not by the build): rebuild it with the kit,
   `cd research/tools && npm ci && node rebuild-external.js` (about 6-7 minutes; `README.md` there explains pins,
   drift and `--verify-only`). The inspiration cannot be pinned: on 2026-11-27 the site published a new bundle, and
   every older `JS L…` reference in the docs points to the earlier one (CLAUDE.md; the line map is in
   `research/findings/inspiration-update-2026-11-27.md`). If the site changes again, rerun that analysis
   (`tools/orchestration/external-rebuild.js`, its third agent) and a spec update round.
4. **Node** is needed for the frontend (T12 onwards) and for the research tools; Playwright with Chromium is
   preinstalled in Claude Code cloud containers.
5. **Commit trailer**: each session has its own trailer lines (the system tells the session which lines to use).
   Pass them to `impl-phase.js` as `args.trailer`.

---

## 5. Next steps

In order. Efforts: **high** unless a line says otherwise; every xhigh below is already approved by the user
(`manager-log.md` §2). Anything else above high needs a new AskUserQuestion.

1. **Wave 0: done 2026-11-27.** T02a-d, T03b, T03c, T12 and the T03 fix run were implemented, reviewed, fixed and
   merged (merge commit 93e1e69; Definition of done green). `cargo xtask lint-engine` fails on the fixture weapon
   name "Glaive" against spec identifiers (a C-22 extension, handled in step 2); `cargo xtask ci` gates 7-8 fail on
   todo! until T05/T18/T19 (T02c-R4).
2. **Whole-contract review: done 2026-11-27/28.** Pass 1 found 133 items; passes 2, 3 and the pass-3 tail fixed them
   (last commit 9ab5363; every recheck item resolved; full Definition of done green, frontend included). Records:
   `docs/project/inputs/contract-review-*.json`, CONTRACTS.md "Manager · Rulings on the whole-contract review" and
   "Contract review fixes (…)" sections. Session-local cargo config (`~/.cargo/config.toml`, not in the repository):
   sccache wrapper, `incremental = false`, `[profile.dev] debug = "line-tables-only"`, so about nine worktrees fit the
   disk; set it again in a fresh container.
3. **Wave 1, started 2026-11-28** as five `impl-phase.js` runs with `merge: false`: `W1-engine-a` (T06, T07; xhigh,
   run wf_e36d3e27-fac), `W1-engine-b` (T08a, T08b; xhigh, wf_2dd7f5d0-511), `W1-data` (T04, T10; wf_17a27754-023),
   `W1-pipeline-vectors` (T05, T09; wf_c02d0632-2c6), `W1-server` (T11; wf_2aa33795-b53). After all five, one
   `merge_only` run in the order T06, T07, T08a, T08b, T04, T10, T05, T09, T11. All nine finished implement, review and
   fix (2026-12-01; branches wip/<id>); the merge run `W1-merge` (wf_366d33c3-531) merged them 2026-12-01 (9fbf677, Definition of done green). A read-only
   follow-up review (`tools/orchestration/wave-followup-review.js`, run wf_f76d9753-db7) triages the requests and audits
   the engine spec vectors (pending markers that now pass; T08a's 104 vectors that do not run). The manager ruled
   (CONTRACTS.md "Manager · Rulings on wave 1"); `tools/orchestration/wave-followup-fix.js` (run wf_31773ffd-6d9) applies
   the rulings and a spec round (wf_1c448ba9-e35) the spec items. Earlier note: rule on the
   ~50 wave-1 requests to the manager (CONTRACTS.md sections T04 … T11: T04-R1/R2, T05-R1 … R9, T06 requests 1-9,
   T07-R1 … R5, T08a-R1 … R7, T08b A-2, T08b-5/12/13, R-T09-4 … 6, T10-1 … 4, T11-1 … 10) and rule on them before
   wave 2. The user declined to answer Q-U1 on 2026-12-01 when asked mid-wave; ask again before T18 commits
   `data/generated/`.
   Wave 1 closed 2026-12-02 (c1c556b): follow-up fixes, recheck fixes and two spec tails applied; full Definition of
   done green (310 register rows, 76 Compat flags); no spec case pending on a finished task.
4. **Wave 2, stage A, started 2026-12-02**: `W2-engine-T13` (T13, xhigh, merge true; run wf_940b4041-d4e),
   `W2-data-T18` (T18, merge false; wf_918596be-3bd), `W2-frontend` (T30, T31, merge false; wf_6630a66f-f78). Then a
   `merge_only` run for T18, T30, T31 (not while T13's merge agent runs). Next stages: T14 after T13; T15a and T16
   after T14; T15b; T15c; T17. T19 after T18; curation T20-T29 after T19.
   T13 merged 2026-12-02 (3e12b32, run wf_ecef26a4-987; its own run's merge step was skipped by an impl-phase bug,
   fixed in fbb67d8). Rulings on its requests: CONTRACTS.md "2026-12-02 · Manager · Rulings on T13" (new tasks T13b,
   T03d, T17v; 299 cases re-pointed to T17v). A container restart stopped W2-data-T18 (in review) and W2-frontend (in
   fix; the partial fixes were committed as WIP on wip/T30 and wip/T31); both were resumed with resumeFromRunId.
   Stage B: `W2-engine-T14-T13b` (T14 xhigh, T13b high, merge false; run wf_940d7e15-bb1), launched 2026-12-02;
   resumed stage A runs keep their ids (T18 wf_918596be-3bd, frontend wf_6630a66f-f78). Merge every finished branch
   with one `merge_only` run at a time. T03d (high) once stage A is merged; T17v after T17.
   Stage A closed 2026-12-02: T18 merged (8863b54, run wf_a4f9415f-7ce; `data/generated/` committed under the AD-11
   interim rule, the user still has not answered Q-U1; rulings 2af5dae), T30 and T31 merged (8d9a2bf, run
   wf_1da5ecdd-a2c; rulings in CONTRACTS.md "Rulings on T30 and T31"). The fetch cache is in the main tree's gitignored
   `.cache/wfd-sources` (copy it into a worktree to rebuild `data/generated/` offline). Running: `W2-data-T19` (T19
   high, merge false; wf_0e0b2b0e-e69), `W2-engine-T14-T13b` (wf_940d7e15-bb1). Next: the spec round for T18-R12 and
   R15 (`docs/project/inputs/spec-issues-T18.json`, spec-converge.js with `args.issues`), T03d; after T14: T15a, T16.
   The spec round ran (wf_37dc8449-ad9, three rounds, converged; two minor recheck items applied verbatim by the
   manager). Its docs commit 58f3f7d sits on branch `wip/SF18` (not on the dev branch, because the docs alone break
   three wfd-datagen tests and the TV-04-50 twin check); task SF18 (high, manager-assigned, contract in its run's note;
   run wf_d47e4365-99c) adds the code follow-up on that branch, and the two are merged together. T03d runs as
   wf_ddd5faba-d02.
   Stage B merged 2026-12-02: T03d (6a8e649, run wf_1c89c5b7-1e2), T13b and T14 (8cb2a08, run wf_fcaab1ff-d38).
   Rulings: CONTRACTS.md "Rulings on T14 and T13b" and "Rulings on T03d" (new task T13c; engine.md §2.1 and
   domain-model.md §12.2 amended). Stage C: T15a and T16 (xhigh), T13c (high) and a spec round on R-T14-3, R-T13b-1,
   R-T13b-4 (`docs/project/inputs/spec-issues-T14.json`); still running: T19 (wf_0e0b2b0e-e69), SF18 (wf_d47e4365-99c).
   Merged since: SF18 (8af62b8, run wf_c528c116-797), T19 (a1a1f3e, run wf_a5ae571e-61a); rulings in CONTRACTS.md
   "Rulings on T19 and SF18" (new task T18b). The spec round on R-T14-3, R-T13b-1, R-T13b-4 and its tail
   (wf_5b007be4-f70, wf_6d11ac04-825) settled; its docs sit on branch `wip/T13c` (130311f) with task T13c
   (wf_0fe061e7-10e), which adds their code and twins (TV-03-41, TV-04-51, TV-08-33); the dev branch's docs were reset
   to 31ac699 (fb7bb02). Running: T15a and T16 (wf_936c00fd-ce9), T13c. Known follow-ups for them (rule at their
   merge): T15a, `ev/gates.rs` splits class (u) switch gates in every mode; T16, M_tick(τ) in `mc/sim.rs` (Mecha and
   Vauban second dips on ticks, Heat pulses, Blast host hits, detonations), the on/off process only for the uptimes
   E-8.18 allows, the start state at t = 0. Next: T18b, then the curation batches T20-T29 (T23, T25-T28 need T18b).
   Push the dev branch only after a merge workflow has reported (manager-log §5).
   Since: T13c merged (2911c11), T18b (26487ee), T20 and T22 (2b79cc1); rulings in CONTRACTS.md ("Rulings on T13c",
   "Rulings on T18b, T20 and T22"). effect-smoke is red with 34 known problems until T19b. Running: T15a and T16
   (wf_936c00fd-ce9), T21 and T24 (wf_ff712046-2d4), T19b. Disk: keep at most about five Rust builders at once, delete
   finished worktrees' target/ and the idle main target/ (a 290 MB disk-full incident on 2026-12-02).
   Since: T15a and T16 merged (c027c1b), T21 and T24 (d3e8842); rulings "Rulings on T15a and T16" (after the read-only
   triage `tools/orchestration/engine-requests-review.js`, run wf_334221ce-4db) with the new task T16b. effect-smoke: 36
   known problems (T22's 34 tool defect, T21's 2 Eximus), until T19b. Running: T19b (wf_bafa0ba4-1fe), T23 and T29
   (wf_5931fa45-3f6), the spec round on R-T15a-1/6/7/12, R-T16-4 (wf_49292914-0e7; it edits docs/mechanics in the main
   tree). Next: T15b (xhigh) once that round lands; T16b after T15b; T25-T28 curation as slots free; the curation
   requests triage after T23 and T29.
   Since: T19b merged (e133723), T23 and T29 (40836ff), T25 and T26 (54575a6); effect-smoke has 29 known tool gaps
   (T19c). T26's Incarnon perks fail T19b's binding check (75 unbound numbers), so `wfd-datagen check` is red at
   54575a6 until T26b. The spec round on the T15a/T16 requests ran three converge runs and was stopped with 8 open edge
   items (open-items §17; they go to the next spec round with the curation spec questions, after T15b merges); its docs
   sit on `wip/T15b` (a4468f5) with T15b, which adds their twins and EV code. Running: T15b (wf_41b502e3-d72, xhigh),
   T19c (wf_c4b8eac2-566), T26b (wf_5936b91d-a4a), T27 and T28 (wf_3e8e7517-ec0). Merge order: T26b, then T27/T28
   (regenerate data/generated after each), T19c; then the curation requests triage (T20-T29), the next datagen tools
   task (open-items §17), T16b after T15b.
   Since: T26b, T19c, T27 and T28 merged together (15072e6; the integrator built effect-smoke's N_MECH pool from
   `allocation_pool`); rulings "Rulings on the curation batches T20-T25 and T29" with the new tasks T13d, T18c, T19d and
   T29b. The dev branch is red on one test, `smoke_full_run_evaluates_every_kind` (6 T29-R13 problems), until T19d.
   Running: T15b; T19d, T13d and T18c (wf_aeaa6487-7a2); the triage of the T19c and T26-T28 requests
   (wf_9c7b8d90-3c7). Next: merge T19d first (green), then T13d and T18c; after T15b merges, the spec round
   (open-items §17 and §18), then T29b, T16b, T15c.
   Since: T15b merged (74a77c9, with the docs of the T15a/T16 spec round); rulings "Rulings on T15b" and "Rulings on
   T19c, T26, T26b, T27 and T28" (the melee Incarnon form state is critical). Spec round A (00, 05, 07, 09) is on
   `wip/spec-A` (91518b5); spec round B (49 items, open-items §20) runs on `wip/spec-B`, which already holds round A
   (wf_dc10fd3f-003). Both land with their implementing tasks (toggle T-44, twins). Running: T15c (wf_432d7df5-3d1,
   xhigh), T19d, T13d, T18c (wf_aeaa6487-7a2), round B. Next: merge T19d (green), T13d, T18c, T15c; after round B,
   the implementing tasks on `wip/spec-B` and T16b; then T29b, T17, T17v.
   Since: spec round B finished on `wip/spec-B` (04122a3: three rounds and a tail pass, recheck clean; open-items
   §20). A read-only impact analysis maps rounds A and B onto the code (report `docs/project/inputs/spec-AB-impact.md`
   on `wip/spec-B`); from it the manager defines the implementing tasks, which carry `wip/spec-B` to green.
   Since: T15c merged (b378577); rulings "Rulings on T15c and on the landing of spec rounds A and B" (a874731) with
   the new tasks T42, T13e, T18d, T16c, T16d. Running: T42 (wf_78896667-5f7, worktree prepared as the dev branch plus
   `wip/spec-B`), T32 (wf_a92f5857-0c8, xhigh), spec round C (wf_d3acf885-0b1, `wip/spec-C`: C-1 to C-5). Next: merge
   T42; then T13e (merge `wip/spec-C` into its branch first), T18d and T16b together; then T16c (xhigh asked of the
   user), T16d and T29b; then T17, T17v; T33 after T32.
   Do not commit in the main tree while a merge agent runs there (a commit raced the T13 merge's index write).
   **Waves 1-4** of `work-breakdown.md`, honouring each task's Depends. xhigh (approved) for the engine tasks T06, T07,
   T08a, T08b, T13, T14, T15a, T15b, T15c, T16, T17; for T32 (optimizer core); and for T40 (accuracy audit against the
   inspiration). High for everything else. Pass each task the items open-items §4 assigns to it.
4. **Open user decision Q-U1** (licence and publication of wiki-derived data, `overview.md` AD-11): ask with
   AskUserQuestion before T18 first commits `data/generated/`; until then the AD-11 interim rule applies.
5. **Final report to the user** must include: the licence situation of wiki-derived data (CC BY-NC-SA 3.0, AD-11, and
   the user's answer to Q-U1; it matters if the repository goes public or commercial); that the
   inspiration's server-only features (monthly top-20 usage chart, donations, Telegram) are out of scope; that the
   inspiration changed on 2026-11-27 and the oracle tests follow the new bundle; and the spec's open questions that
   need in-game testing (the `OQ-` items marked UNVERIFIED in `docs/mechanics`).

---

## 6. Running the orchestration

### 6.1 `tools/orchestration/impl-phase.js`

Implements a set of independent `work-breakdown.md` tasks. Per task: an implementer (in its own git worktree
`/home/user/wt/<id>` on branch `wip/<id>`, or in the main tree for `mode: "main"`), an adversarial reviewer, and a
fixer for the confirmed issues; then one merge agent merges the branches with `--no-ff`, runs the Definition of done
(`work-breakdown.md` §2.3) and removes the worktrees. Agents commit but never push; the manager pushes.

```text
Workflow({ scriptPath: "<repo>/tools/orchestration/impl-phase.js", args: {
  label: "W1-engine-a", trailer: "<the session's trailer lines>", mode: "worktree", merge: true,
  tasks: [ { id: "T06", effort: "xhigh", review: true, note: "optional manager note" }, ... ] } })
```

`args.dev` names the session's working branch. `merge_only: true` skips implementing and merges existing `wip/<id>`
branches with one integrator: use it after several parallel runs with `merge: false` (each workflow runs at most two
agents at a time on a 4-CPU container, so parallel runs are how a wave gets more agents).
The Workflow tool runs only scripts it can read: `Read` the script once before the first run in a session.
Manager notes are the place for anything an agent cannot find in the documents: what changed since the plan was
written, which files are being edited by someone else at the same time, where gitignored inputs are.

### 6.2 `tools/orchestration/spec-converge.js`

Critic → per-document fixers → recheck loop for `docs/mechanics` (at most two fix rounds). `args.input` is a file that
lists the residual items (the output of a previous review); `args.note` is a manager note appended to every prompt
(use it to turn the triage into a different job, as the 2026-11-27 inspiration update did); `args.issues` passes
already-confirmed issues (the `open` list of a previous run) and skips the triage.

### 6.2b `tools/orchestration/external-rebuild.js`

Builds `research/external/` with the kit, tests the kit from an empty directory, and analyses an inspiration update
(line map and behaviour changes). Rerun its analysis agent whenever the site publishes a new bundle.

### 6.3 Concurrency and safety

- Each workflow runs at most min(16, CPUs − 2) agents at a time: 2 on the 4-CPU containers used so far. Run several
  workflows side by side to use more, but builds then share the 4 cores.
- **Never run two merge agents on the main tree at once.** Put tasks that will finish together in one
  `impl-phase.js` run, or start the next run after the previous merge.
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
- `Bash` refuses `sleep` loops: wait for workflow notifications instead of polling.
- Third-party sources move: the inspiration published a new bundle on the day the second session started. Pin what
  can be pinned (wiki revisions, npm versions), hash what cannot, and keep a line map when it changes.
- Changing the rustc wrapper (sccache) forces a full rebuild: set it before the first build of a session, not while
  agents are building.
