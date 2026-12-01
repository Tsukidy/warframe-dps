export const meta = {
  name: 'wave1-followup-review',
  description: 'After wave 1: verify every wave-1 request to the manager, and audit the engine spec vectors (pending markers, missing adapters, real failures); read-only',
  phases: [{ title: 'Review', detail: 'requests triage; engine spec-vector audit' }],
}
const REPO = '/home/user/warframe-dps'
const COMMON = `Project: warframe-dps (${REPO}, branch ccr-659c593d-av1db8; its CLAUDE.md is in your context), a local Warframe DPS calculator and build optimizer (Rust workspace; docs/mechanics/00-09 is the normative spec; docs/architecture/work-breakdown.md is the task plan; CONTRACTS.md records interface changes, requests to the manager and the manager's rulings). Wave 1 (tasks T04, T05, T06, T07, T08a, T08b, T09, T10, T11) has just been implemented, reviewed, fixed and merged (merge head 9fbf677; full Definition of done green). Wave 2 (T13-T19, T30, T31 and the curation tasks) builds on it next.
Rules: read only; do not edit any file and do not commit. You may build and run tests with CARGO_TARGET_DIR=/tmp/claude-0/w1-<your area> (delete it when done). Do the work yourself; do not use the Agent or Workflow tools. Give evidence for every claim (file:line, command output, spec section or id).`

const REQUESTS = `${COMMON}

Your task: triage the requests to the manager that the wave-1 tasks left in CONTRACTS.md (their sections are the ones headed by T04, T05, T06, T07, T08a, T08b, T09, T10 and T11, dated 2026-11-27 to 2026-12-01). Find every request id (forms such as T04-R1, T05-R9, "request 6" of T06, T07-R3, T08a-R7, A-1/A-2 and T08b-12 of T08b, R-T09-4, T10-4, T11-10) and every "for the manager" item. Already ruled at the merge: T07-R3 (ScaledEnemy.ext, approved) and T08b A-1 (MeleeTables fields, approved); confirm they landed and skip them otherwise. For each other request: verify its factual claim against the code and documents; recommend a ruling (accept / accept with change / reject / spec question / defer to a named later task) with the exact change and the file owner who applies it; say whether it must land before wave 2 (which tasks of wave 2 it affects). Group the requests that are the same question asked by two tasks (for example where game constants live: T07-R1, T08a-R7, T08b A-2). Recommend the least breaking option that keeps the spec as the source of truth.`

const VECTORS = `${COMMON}

Your task: audit the spec-vector status of the engine tasks of wave 1. T09 built the harness (xtask spec-vectors, crates/wfd-engine/tests/spec_vectors*, the twin files) and marks cases \`pending\` with the owning task; T06, T07, T08a and T08b implemented stages in parallel. The merge reported: the pending runners (ignored tests) now pass many cases that are still marked pending (T06 element vectors such as TV-01-01, -07..-11, -19, -21, -23; T07 vectors such as TV-03-07, TV-03-19, TV-05-01..-10; T08b TV-07-01 and TV-07-11); pending_t08a passes 0 of 104 cases and pending_t08b 16 of 101. Run the pending runners for T06, T07, T08a and T08b yourself and classify every case of those four tasks: (a) passes and can lose its pending marker; (b) cannot run because no stage adapter is registered for it (say which stage name and which task should register it; check T08a in particular: did it register adapters in stage_registry.rs at all?); (c) cannot run because its scenario needs fixture data or a later stage (name what is missing and the owner); (d) runs and disagrees with the spec value. For every (d) case, find the cause: an implementation bug (file:line, the spec equation it violates, the corrected value), a wrong twin or expected value (the spec text vs the twin file), or an ambiguity in the spec. Report counts per task and class, and the full list of (b) and (d) cases with evidence.`

const REQ_SCHEMA = { type: 'object', properties: {
  requests: { type: 'array', items: { type: 'object', properties: { id: { type: 'string' }, task: { type: 'string' }, claim_verified: { type: 'boolean' }, recommendation: { type: 'string', enum: ['accept', 'accept_with_change', 'reject', 'spec_question', 'defer'] }, change: { type: 'string' }, owner: { type: 'string' }, before_wave2: { type: 'boolean' }, evidence: { type: 'string' }, group: { type: 'string' } }, required: ['id', 'task', 'claim_verified', 'recommendation', 'change', 'owner', 'before_wave2', 'evidence'] } },
  overall: { type: 'string' } }, required: ['requests', 'overall'] }
const VEC_SCHEMA = { type: 'object', properties: {
  counts: { type: 'array', items: { type: 'object', properties: { task: { type: 'string' }, passes: { type: 'integer' }, no_adapter: { type: 'integer' }, needs_data_or_stage: { type: 'integer' }, disagrees: { type: 'integer' } }, required: ['task', 'passes', 'no_adapter', 'needs_data_or_stage', 'disagrees'] } },
  passing_pending: { type: 'array', items: { type: 'string' }, description: 'case ids that pass and can lose the pending marker' },
  no_adapter: { type: 'array', items: { type: 'object', properties: { cases: { type: 'string' }, stage: { type: 'string' }, owner: { type: 'string' }, note: { type: 'string' } }, required: ['cases', 'stage', 'owner'] } },
  disagreements: { type: 'array', items: { type: 'object', properties: { case: { type: 'string' }, kind: { type: 'string', enum: ['implementation_bug', 'wrong_twin', 'spec_ambiguity', 'unknown'] }, expected: { type: 'string' }, got: { type: 'string' }, cause: { type: 'string' }, fix: { type: 'string' }, owner: { type: 'string' } }, required: ['case', 'kind', 'cause', 'fix', 'owner'] } },
  overall: { type: 'string' } }, required: ['counts', 'passing_pending', 'no_adapter', 'disagreements', 'overall'] }

phase('Review')
const [requests, vectors] = await parallel([
  () => agent(REQUESTS, { label: 'review:requests', phase: 'Review', effort: 'high', schema: REQ_SCHEMA }),
  () => agent(VECTORS, { label: 'review:vectors', phase: 'Review', effort: 'xhigh', schema: VEC_SCHEMA }),
])
return { requests, vectors }
