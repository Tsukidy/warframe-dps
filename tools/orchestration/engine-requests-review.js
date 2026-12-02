export const meta = {
  name: 'engine-requests-review',
  description: 'Triage the requests to the manager that finished engine or curation tasks left in CONTRACTS.md, and check named follow-ups against the merged code and data; read-only',
  phases: [{ title: 'Review', detail: 'one triage agent' }],
}

// args: { tasks: ['T15a', 'T16'], kind?: 'engine' | 'curation' (default engine), followups: 'text of follow-ups to check', note?: string, effort?: 'high' | 'xhigh' }
if (!args || !Array.isArray(args.tasks) || !args.tasks.length) throw new Error('args.tasks is required')
const REPO = '/home/user/warframe-dps'
const TASKS = args.tasks.join(', ')
const NOTE = args.note ? `\n\nManager note: ${args.note}` : ''
const KIND = args.kind === 'curation' ? 'curation' : 'engine'
const WHAT = KIND === 'curation' ? 'curated data (data/curated/, data/validation/coverage/), their tool changes and the regenerated data/generated' : 'code'

const PROMPT = `Project: warframe-dps (${REPO}, branch ccr-659c593d-av1db8; its CLAUDE.md is in your context), a local Warframe DPS calculator and build optimizer (Rust workspace; docs/mechanics/00-09 is the normative spec; docs/architecture/work-breakdown.md is the task plan; CONTRACTS.md records interface changes, the tasks' requests to the manager and the manager's rulings).

Your task: triage the requests to the manager that the ${KIND} tasks ${TASKS} left in CONTRACTS.md (their sections and "Review fixes" subsections; request ids such as R-T15a-3, T20-R5 or T22-R7), now that their ${WHAT} is merged into the dev branch. For each request:
1. Verify its claim against the merged ${WHAT} and the spec (file:line, spec section or equation id, a command you ran). Say whether it holds.
2. Recommend one ruling: accept (the task's provisional choice stands as it is), accept_with_change (state the change), reject (say why), spec_question (the spec is silent or contradicts itself: state the question, the options and the evidence precisely enough for a spec round to decide; name the document that owns the point by 00 §7), or defer (name the task that should do it, from work-breakdown.md §1 and the task sections; for code work give the files and the behaviour).
3. Estimate the effect on damage numbers: none, edge case (name it), or common builds.

Also check these named follow-ups against the merged ${WHAT} and say for each whether it is done, partly done (what remains) or not done, with evidence:
${args.followups || '(none)'}

Rules: read only; do not edit any file and do not commit. You may build and run tests with CARGO_TARGET_DIR=/tmp/claude-0/engine-review-target (delete it when you are done; disk is limited). Do the work yourself; do not use the Agent or Workflow tools. Give evidence for every claim. The gitignored research/external/ (wiki cache, the inspiration bundle) is at ${REPO}/research/external/.${NOTE}

Final response: the structured output.`

const SCHEMA = { type: 'object', properties: {
  requests: { type: 'array', items: { type: 'object', properties: {
    id: { type: 'string' }, task: { type: 'string' }, claim_verified: { type: 'boolean' }, evidence: { type: 'string' },
    recommendation: { type: 'string', enum: ['accept', 'accept_with_change', 'reject', 'spec_question', 'defer'] },
    change: { type: 'string' }, owner: { type: 'string' }, damage_effect: { type: 'string' },
  }, required: ['id', 'task', 'claim_verified', 'evidence', 'recommendation', 'damage_effect'] } },
  followups: { type: 'array', items: { type: 'object', properties: {
    item: { type: 'string' }, status: { type: 'string', enum: ['done', 'partly', 'not_done'] }, evidence: { type: 'string' }, remaining: { type: 'string' },
  }, required: ['item', 'status', 'evidence'] } },
  spec_questions: { type: 'array', items: { type: 'object', properties: {
    doc: { type: 'string' }, severity: { type: 'string', enum: ['critical', 'major', 'minor'] }, location: { type: 'string' },
    problem: { type: 'string' }, evidence: { type: 'string' }, fix: { type: 'string' },
  }, required: ['doc', 'severity', 'location', 'problem', 'evidence', 'fix'] } },
  overall: { type: 'string' },
}, required: ['requests', 'followups', 'spec_questions', 'overall'] }

phase('Review')
const out = await agent(PROMPT, { label: 'review:engine-requests', phase: 'Review', effort: args.effort || 'high', schema: SCHEMA })
return out
