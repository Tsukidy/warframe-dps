export const meta = {
  name: 'ticket-drafts',
  description: 'Write the 104 ticket drafts from the ticket plan, then review and fix them',
  phases: [
    { title: 'Write', detail: 'seven writers, one batch of tickets each' },
    { title: 'Review', detail: 'two reviewers check drafts against the plan and the repository' },
  ],
}

const ROOT = '/home/user/warframe-dps'
const OUT = '/tmp/claude-0/s/365773801071/scratchpad/tickets'

const BATCHES = [
  { id: 'spec-core', set: 'A', keys: 'SPEC-00 SPEC-01 SPEC-02 SPEC-03 SPEC-05 SPEC-10 SPEC-98 SPEC-99',
    hint: 'These correct spec documents 00, 01, 02, 03, 05 and 10 and run the final cross-document recheck. SPEC-00 is the root every other spec ticket waits for, so it has to state exactly which identifiers it introduces (types, toggle ids, register rows) for the others to use.' },
  { id: 'spec-04', set: 'A', keys: 'SPEC-04a SPEC-04b SPEC-04c SPEC-04d SPEC-04e SPEC-04f SPEC-04g SPEC-04h',
    hint: 'All eight edit docs/mechanics/04-conditional-bonuses-and-buffs.md, each a different range of sections. State each range by section number and heading so two tickets never edit the same lines.' },
  { id: 'spec-rest', set: 'A', keys: 'SPEC-06a SPEC-06b SPEC-07a SPEC-07b SPEC-08 SPEC-09 SPEC-20a SPEC-20b SPEC-21a SPEC-21b SPEC-21c',
    hint: 'These correct spec documents 06 to 09 and bring the citations and the discrepancy register in line with the rewritten inspiration bundle (v5.07).' },
  { id: 'design-open-human', set: 'A', keys: 'DES-1 DES-2 DES-3 DES-4 DES-5 DES-6 DES-7 OPEN-1 OPEN-2 HUMAN-1 HUMAN-2',
    hint: 'DES tickets apply section 8 of the design document to the architecture and pipeline documents and to work-breakdown.md. OPEN-1 asks an agent to draft the contract rulings that docs/project/open-items.md section 2 reserves for the manager: the ticket must say the rulings are proposals that the manager confirms before they count. HUMAN-1 and HUMAN-2 are for a person: write them for the project owner, in plain language, with what is asked, why it matters and the recommended default for each decision; they carry the label needs-human and no Effort section.' },
  { id: 'wave-0-1', set: 'B', keys: 'T01d T42 T02a T02b T02c T02d T03 T03b T03c T43 T04 T05 T06 T07 T08a T08b T09 T10 T11 T12 T44 T45',
    hint: 'Work-breakdown tasks of waves 0 and 1. The ticket T03 is the fix of the fifteen review issues in docs/project/open-items.md section 3, not a new implementation. T42 to T45 are new tasks: plan section 5.3 and the design document say what they are.' },
  { id: 'wave-2-core', set: 'B', keys: 'T13 T14 T15a T15b T15c T16 T17 T18 T19 T20 T21 T22 T23 T24 T25 T26 T27 T28 T29 T30 T31',
    hint: 'Work-breakdown tasks of wave 2: the engine core, the data pipeline, the ten curation batches T20 to T29 (one ticket each; their shared section in work-breakdown.md is "T20-T29 Curation batches") and the two frontend pages.' },
  { id: 'new-and-late', set: 'B', keys: 'T46 T47 T48 T49 T50 T51 T52 T53 T54 T55 T56 T57 T58 T32 T33 T34 T35 T36 T37 T38 T39 T40 T41',
    hint: 'T46 to T58 are new tasks that work-breakdown.md does not describe yet: take what each is from plan section 5.3 and from the design document sections the plan cites, and write a full brief, because for these the ticket is the only description until ticket DES-7 adds them to work-breakdown.md. T32 to T41 are existing tasks of waves 3 and 4.' },
]

const COMMON = `
## Background

warframe-dps (${ROOT}) is a local Warframe DPS calculator and build optimizer: Rust engine and server, browser frontend. The damage specification is docs/mechanics/00-09; the architecture and the implementation task list are in docs/architecture/ (work-breakdown.md has one section per task with Depends, Owns, Provides and Acceptance, the rules for every task in its section 2 and the ownership map in section 8).

A December 2026 audit found that the game is one major update ahead of the spec and found many gaps. Its results: the register docs/mechanics/audit-2026-12-register.md (clusters AC-01 to AC-170, NF-1 to NF-10; the audit files it cites are research/findings/audit-2026-12-*.md), the design docs/mechanics/10-behaviour-profiles-and-overrides.md, and the test list research/test-cases/in-game-tests-2026-12.md. The plan ${ROOT}/docs/project/ticket-plan.md turns all of it, plus the open items of the November pause and every unfinished task, into 104 tickets with keys, labels, effort levels, owned files, blockers and sources. The plan has been checked: every item is in exactly one ticket and the dependency graph has no cycle. Follow it; do not re-plan.

## Who reads a ticket

A manager agent will later pick each open GitHub issue that is labelled ready-for-agent and for which GitHub shows no open blocker (its native "blocked by" links), and hand it to one subagent with a clean context. That subagent has the repository and its CLAUDE.md and nothing else: not this conversation, not the plan's reasoning. It will do exactly what the ticket says. So a ticket works when that agent can finish it in one session from the ticket and the files the ticket names, and can tell it is finished by running the acceptance check. Naming the exact sections to read, and what it does not need to read, matters as much as the work steps: these documents are long (the spec alone is about 18,000 lines) and an agent that reads all of it has no room left to work.
`

function writePrompt(b) {
  return `Write the GitHub issue drafts for these tickets of the warframe-dps ticket plan, one file each in ${OUT}/: ${b.keys}.
${COMMON}
## Your batch

${b.hint}

## What to read

- The plan: section 1 (template, labels, conventions), the rows of your tickets in section 2, their entries in section 3, and all of section 5 (notes for ticket writers; it tells you what every spec ticket must contain, which rulings change a cluster's fix, what the new tasks are, and how to handle gitignored inputs).
- For the sources each row names: the register rows of its clusters (section 2 of the register, and the reconciliation notes when the plan points to them); the design document sections the plan cites; the task's own section in work-breakdown.md; the items in docs/project/open-items.md.
- To name exact sections of a spec or architecture document, list its headings with grep (\`grep -n '^## \\|^### ' <file>\`) and open only the parts you need to confirm a reference. Every path and section you put in a ticket must exist: check it.

## How to write each ticket

File name: ${OUT}/<KEY>.md. The file starts with these four lines exactly, then the body:

\`\`\`
Title: <KEY> <the title from the plan, without repeating the key>
Labels: <the plan's label set for this ticket, comma separated>
Key: <KEY>
---
\`\`\`

The body uses the template's eight headings in order (Goal, Context, Scope, Work, Acceptance, Dependencies, Effort, Sources):

- Goal: what will exist or be true when the ticket is done, and why the project needs it, in one short paragraph.
- Context: what exists today, then "Read:" with the exact files and sections, and "You do not need:" with the nearby material the agent should leave alone.
- Scope: "Owns:" the files or section ranges the ticket may edit, from the plan. "Out of scope:" what a reasonable agent might be tempted to do that belongs to another ticket; name that ticket by key.
- Work: numbered steps. For a spec ticket, one step per cluster or group of clusters: the cluster id and title, the spec section to change, and a pointer to the register row and the audit finding that hold the verified correction and its evidence. Point to them; do not restate the correction in your own words, because a paraphrase is where errors enter. Where plan section 5.2 says a ruling or the design changes a cluster's fix, state the ruling in the step. For a work-breakdown task, point at the task's section in work-breakdown.md as the source of truth ("read it as it stands when you start; it may have been updated") and add only what that section cannot know: the "check:" clusters from the plan, with the instruction to confirm each is closed in the register and to follow the corrected spec text.
- Acceptance: commands or checks the agent can run and whose result is unambiguous. For code, the definition of done in work-breakdown.md section 2.3 plus the task's own acceptance. For documents, concrete checks: the named identifiers exist, the changed test vectors recompute with python3, the register rows of the ticket's clusters are marked closed, the document-check commands the plan names pass or fail only in the way the plan says to expect.
- Dependencies: two lines, \`Blocked by: <keys, comma separated, or none>\` and \`Blocks: <keys or none>\`, using the plan's keys exactly (a later step replaces keys with issue numbers and sets GitHub's native "blocked by" links from the first line). There is no label for being blocked: do not use or mention one, and give the agent nothing to update when it closes the ticket.
- Effort: \`Opus, <level from the plan>: <reason in a few words>\`.
- Sources: the plan's sources for the ticket.

Write for the agent described above: plain, direct sentences; no reference to "the plan's author", to this conversation or to other drafts. A spec ticket usually needs 60 to 150 lines and a pointer-style task ticket 30 to 70; do not paste spec or register content into a ticket.

Write only files in ${OUT}/. Do not edit the repository, do not commit, do not touch GitHub, and do not use the Agent or Workflow tools. If a row of the plan cannot be turned into a workable ticket (a source that does not exist, a scope that overlaps another ticket, work too large for one session), write the ticket as well as you can and report the problem; do not change the plan.

## Report

Return the list of files written, and one line for each ticket where you hit a problem or had to interpret the plan.`
}

function reviewPrompt(set, keys, writerNotes) {
  return `Review the GitHub issue drafts for these tickets and fix what you find, in the files themselves: ${keys}. The drafts are ${OUT}/<KEY>.md.
${COMMON}
## Your role

Other agents have just written these drafts from the plan. Once the issues are created, each one is handed to an agent that cannot ask questions, so a draft that points at a section that does not exist, leaves out a blocker, or has an acceptance check nobody can run will stall that agent or send it the wrong way. Assume each draft may have such a defect until you have checked it.

Notes from the writers about problems they hit: ${JSON.stringify(writerNotes)}

## What to check

Do the mechanical checks with a script over all your drafts, and fix every mismatch:
1. A file exists for every key above, with the four header lines (Title starting with the key, Labels, Key, a line of three dashes) and the eight headings in order (the two needs-human tickets have no Effort section).
2. Labels, effort level, the "Blocked by" keys and the primary sources equal the plan's row for that ticket (${ROOT}/docs/project/ticket-plan.md section 2 and 3). "Blocks" lists exactly the tickets whose plan row names this one as a blocker.
3. Every repository path a draft names exists, and every section reference to a spec, architecture or project document resolves to a real heading (list headings with grep). Paths under research/external/ are gitignored and absent from a fresh checkout: a draft that needs them must say how the agent obtains them, as plan section 5.5 describes.

Then read each draft as the agent who will receive it:
4. Could that agent do the work from the draft and the files it names, without the plan or any other ticket's text? Is anything it must know missing, or only implied?
5. Is every acceptance check something it can run or inspect with a definite result? Replace wording like "works correctly" or "is consistent" with the concrete check.
6. Does the Scope keep it out of files another ticket owns? Compare the Owns lines across your drafts for overlap.
7. For spec tickets, does each work step point to the register row and audit finding for its correction, and state any ruling from plan section 5.2 that changes it? Spot-check the pointers: the cluster id must be about what the step says.
8. Is the ticket too large for one agent session? Do not split it; report it.

Fix defects in place. Write only files in ${OUT}/; do not edit the repository, do not commit, do not touch GitHub, and do not use the Agent or Workflow tools. If you run short of room before reading every draft, stop and say which keys you did not read rather than passing them unread.

## Report

Return: how many drafts you checked by script and how many you read in full; the number of defects by kind and how many you fixed; the keys you did not read in full, if any; the tickets you judge too large for one session; and anything that needs the manager's decision, one line each.`
}

const WRITE_SCHEMA = {
  type: 'object',
  properties: {
    files: { type: 'array', items: { type: 'string' } },
    problems: { type: 'array', items: { type: 'string' }, description: 'one line per ticket with a problem or an interpretation; empty if none' },
  },
  required: ['files', 'problems'],
}
const REVIEW_SCHEMA = {
  type: 'object',
  properties: {
    script_checked: { type: 'integer' },
    read_in_full: { type: 'integer' },
    defects_found: { type: 'integer' },
    defects_fixed: { type: 'integer' },
    defect_kinds: { type: 'array', items: { type: 'string' }, description: 'one line per kind with its count' },
    not_read: { type: 'array', items: { type: 'string' } },
    too_large: { type: 'array', items: { type: 'string' } },
    manager_decisions: { type: 'array', items: { type: 'string' } },
  },
  required: ['script_checked', 'read_in_full', 'defects_found', 'defects_fixed', 'defect_kinds', 'not_read', 'too_large', 'manager_decisions'],
}

async function chain(set) {
  const batches = BATCHES.filter(b => b.set === set)
  const written = await parallel(batches.map(b => () =>
    agent(writePrompt(b), { label: `write:${b.id}`, phase: 'Write', model: 'opus', effort: 'medium', schema: WRITE_SCHEMA })))
  const failed = batches.filter((b, i) => !written[i]).map(b => b.id)
  if (failed.length) log(`set ${set}: writer(s) failed: ${failed.join(', ')}; their tickets will be reported missing by the reviewer`)
  const notes = written.filter(Boolean).flatMap(w => w.problems)
  const keys = batches.map(b => b.keys).join(' ')
  const review = await agent(reviewPrompt(set, keys, notes), { label: `review:${set}`, phase: 'Review', model: 'opus', effort: 'high', schema: REVIEW_SCHEMA })
  return { set, writers_failed: failed, writer_problems: notes, review }
}

const results = await parallel([() => chain('A'), () => chain('B')])
return results
