export const meta = {
  name: 'damage-audit-synthesis',
  description: 'Merge the eight verified audits into a register and in-game test list; design and review per-weapon behaviour profiles and toggles',
  phases: [
    { title: 'Register', detail: 'cluster all findings, index by spec section, merge in-game tests' },
    { title: 'Design', detail: 'behaviour profiles, automatic resolution, consolidated toggles, UI' },
    { title: 'Review', detail: 'adversarial review of the design, fixed in place' },
  ],
}

const ROOT = '/home/user/warframe-dps'
const DATE = (args && args.date) || '2026-12-28'
const TOPICS = ['co-family', 'weapon-bonuses', 'frame-buffs', 'ranged', 'melee', 'direct-pipeline', 'dot-enemy', 'game-changes']
const FILES = TOPICS.map(t => `${ROOT}/research/findings/audit-2026-12-${t}.md`).join('\n- ')
const REGISTER = `${ROOT}/docs/mechanics/audit-2026-12-register.md`
const TESTS = `${ROOT}/research/test-cases/in-game-tests-2026-12.md`
const DESIGN = `${ROOT}/docs/mechanics/10-behaviour-profiles-and-overrides.md`

const OWNER_REQUEST = `"I need you manage and to flesh out the research into the damage calculation side. Find flaws in our calculations. Edge cases for specific weapons and patterns to be able to match them on. Ensuring things like primary CO and other buffs can be taken into account properly. Etc. If we can or cant easily determine which conditional effects (like multiplicative primary co or primary compression). We should add toggles for these to be applied to the calculation. We should also allow the user to adjust them in the ui for the specific weapon. However we should try to find a way to automate this and make it easier for the user where possible. Create documentation for the research done. Once finished go through the research and create workable 'ready-for-agent' issue tickets to flesh out the rest of the project."`

const BACKGROUND = `
## Background

warframe-dps is a local Warframe DPS calculator and build optimizer (Rust engine, browser frontend). Its damage specification is in ${ROOT}/docs/mechanics/ (00-overview.md is the master: notation, master formula, toggles T-01 to T-43 in section 6.1, discrepancy register in 5.2, open questions in 8, and section 7 says which topic document owns which mechanic; 01 to 09 are topic documents). The engine is not written yet and will be implemented strictly from the spec.

On ${DATE} eight auditors each examined one topic of the spec against the live wiki, the wiki data modules and the inspiration site, and a second agent verified each file claim by claim. Every file is now "Status: cross-checked". Each has the same sections: 2 Findings (ids AUD-<XX>-nn, each with a Verification line), 3 Per-weapon and per-attack exceptions, 4 Detection patterns, 5 Toggle candidates, 6 Open questions for in-game testing, 7 Checked and found correct, 8 Refuted during verification. The verifiers corrected many findings and rules in place, so the text as it stands now, including each Verification line, is what counts; where a Verification line narrows or changes a finding, the Verification line wins.

The eight files:
- ${FILES}

The headline result: the spec targets Hotfix 44.1.4 (2026-10-27), but Update 45 shipped on 2026-12-09 (latest 45.0.5.1), adding moddable Tau, the combined physical types Bind, Marrow and Rend, reworked physical mods, new arcanes, two enemy factions and more. The inspiration also published a rewritten bundle (v5.07) on ${DATE}. Many findings from different audits describe the same change from different sides.

The project owner's request, verbatim: ${OWNER_REQUEST}

## Manager rulings that apply to your work

- R-A. The spec baseline moves to Hotfix 45.0.5.1 (WFCD warframe-items v1.1276.74). Applying that to the spec is ticketed work, not yours.
- R-B. Where sources are evenly split or silent on a behaviour (examples: Scourge primary fire adding or multiplying CO; whether a buff the Snapshotting page does not list reads Ability Strength at cast or live), the automatic default keeps what the spec does today, is marked as a conflict or guess, and the user can override it.
- R-C. Beam ramp start values (AUD-RG-14): the source ranking of 00 section 1.4 stands. The weapons released after the patch note take their page values; the others keep the patch-note value, marked UNVERIFIED, until tested in game.
- R-D. A finding whose verdict is "unverifiable" (for example AUD-DE-04) is not a spec fix; it goes to the in-game test list.
`

const RULES = `
Do not commit, and do not use the Agent or Workflow tools. Do not rely on your memory of Warframe for facts; everything you state about the game must come from the audit files or the spec. If something you need is not in them, write that it is unknown rather than filling it in.`

const registerPrompt = `Merge the findings of eight verified audit files into one register that the rest of the project works from, and merge their in-game test proposals into one list.
${BACKGROUND}

## Why this register matters

Two kinds of reader depend on it. First, the agents who will write implementation tickets: they need each distinct problem exactly once, with a severity they can trust, even though it may appear in four audits under four ids with different severities. Second, agents who later implement or correct one spec document: they need to find every open problem against the section in front of them without reading eight files. A finding that is dropped disappears from the project, and two different problems merged into one lose one of their fixes, so the merge has to be exact.

## What to write

Read all eight files in full; they are the whole input.

1. ${REGISTER}, with this shape:
   - First line: \`Status: cross-checked register (${DATE}; one verifier pass per source finding)\`.
   - Purpose and how to use it, in a few sentences, including this rule for implementers: before implementing or editing a spec section, read the rows for that section in "Index by spec document"; an open row means the section must not be implemented as written.
   - 1 Summary: what changed in the game and the inspiration, and counts of clusters by severity.
   - 2 Clusters: one row per distinct problem. Columns: cluster id (AC-01 …, most severe first) | title | severity | kind (rebaseline-U45 / flaw / gap / contradiction / data-pipeline / inspiration-compat / needs-in-game-test) | member finding ids | spec documents and sections affected | correction in one or two sentences, in its verified form | confidence | Ticket (write "—"; the ticket stage fills it in).
     Merge findings only when one fix resolves them all. A cluster may have one member. When members disagree on severity or content, take the position of the latest Verification line that examined the point, and record the disagreement in 2.1.
   - 2.1 Reconciliation notes: each case where members disagreed, what you took and why.
   - 3 Index by spec document: for each of 00 to 09, docs/data/pipeline.md and docs/architecture/*, the affected sections in order with their cluster ids. This is the part implementers read, so every cluster must appear under every document it touches.
   - 4 Not to be acted on: unverifiable findings and every sub-claim the verifiers refuted (the section 8 of each file), each with its reason, so that nobody raises it again.
   - 5 Manager rulings: R-A to R-D above, verbatim.
   - 6 Per-weapon exception index: an alphabetical list of every weapon or attack named in section 3 of any audit, each with the audit file and row or finding id where its behaviour is recorded. One line per weapon; do not copy the behaviour itself.
2. ${TESTS}: the in-game tests from section 6 of all eight files, merged where two tests settle the same question. First line \`Status: draft (tests proposed ${DATE}; no results yet)\`. Order by how much the answer changes damage numbers and how many weapons it affects, and group tests that need the same weapon so they can be run in one Simulacrum session. For each: id (IGT-01 …), the question, what it settles (cluster id, and the spec OQ id if the audit names one), the setup (weapon, mods, enemy, level), the number expected under each hypothesis as the audit gives it, and an empty "Result:" line. Start the file with a short note for the person running the tests on how to record a result.
3. One edit to ${ROOT}/docs/mechanics/00-overview.md: directly under the heading "### 1.1 Target game version", insert a short note (four lines at most) saying that the baseline is outdated since Update 45, that the register lists the affected sections, and that those sections must not be implemented as written until their corrections land. Change nothing else in that file.

## The check to run before you finish

Write and run a script that collects every finding id from the "### AUD-" headings of the eight files and confirms that each id appears in the register exactly once across sections 2 (member column) and 4. Fix the register until the script reports no missing and no duplicated ids, and include the script's final output in your report.
${RULES}

## Report

Return: the three paths; the number of source findings and of clusters by severity; the final output of the completeness script; and at most ten reconciliation cases the manager should look at, one line each.`

const designPrompt = `Design how warframe-dps decides, per weapon and per attack, which variant of a damage rule applies, and how the user can see and override that decision. Write the design to ${DESIGN}.
${BACKGROUND}

## The problem

The game applies many effects inconsistently across weapons. Condition Overload-type bonuses ("primary CO" is Galvanized Aptitude) add on some attacks, multiply on others and do nothing on others; the arcane Primary Compression is additive, multiplicative or bugged depending on the attack; Incarnon flat damage reaches some attacks and not others; melee projectiles take some mod buckets and not others; passives, gauges, hits per projectile and similar cannot be known from data at all. The audits found that some of this can be derived from data by rule (for example the CO default rules matched every hitscan attack tested but were wrong for about one gun projectile in three), some needs a hand-kept record, and some is a genuine unknown.

Between them the eight audits propose about seventy toggles in their sections 5, with heavy overlap. The owner wants these effects controllable per weapon in the UI, and equally wants the tool to work out the right setting itself wherever it can, so that an ordinary user is not asked to understand seventy switches. The current spec has only global toggles (00 section 6.1), and the audit shows the global "CO multiplicative" switch T-04 cannot represent per-attack behaviour (AUD-CO-10).

## What good looks like

A user picks a weapon and gets the right numbers without touching anything. If they open the weapon's behaviour settings they see only the settings that apply to that weapon's attacks, each showing the value the tool chose, where that value came from, and a way to change it and to go back to automatic. The tool draws attention to a setting only when its automatic value is a guess or a conflict between sources. Prefer one general mechanism (a behaviour profile per attack, with a resolution order and an override) over a separate bespoke toggle for each quirk, and add nothing the audits do not call for; where a candidate cannot be expressed by the general mechanism, say so and give it its own toggle.

## Inputs to read

- Sections 3, 4 and 5 of each of the eight audit files, and the findings in section 2 that those rows cite. Use the rules and rows in their verified form: the verifiers changed several (for example CO rules R1, R2, R5 and R5a; the Conclave mod rule D5; rule D8 for Shotgun Chipflip; ranged passive pattern P-12 was replaced).
- Spec 00 section 3.3 (the CO formula) and section 6 (all toggles, the conditions toggle T-02, custom stats); spec 04 sections 2.5 and 2.6 (CO defaults D1 to D6 and the catalogue) and section 4 (condition model).
- Architecture, to see what exists today: grep docs/architecture/domain-model.md, server-api.md, engine.md and frontend.md for "toggle", "scenario", "override", "curated" and "options", and read docs/data/pipeline.md where it describes curated data and how wiki tables are imported.
- ${ROOT}/docs/mechanics/00-overview.md section 0.4 for the template spec documents follow; adapt it where a design document needs different sections.

## What the document must contain

First line: \`Status: draft (design, ${DATE})\`. Then:

1. Purpose and principles.
2. The behaviour profile: every per-weapon or per-attack behaviour field the audits call for (for example CO mode and ratio, Primary Compression mode, headshot behaviour, whether Incarnon flat damage applies, whether the stance multiplier applies to it, which mod buckets a melee projectile takes, hits per projectile, passive active or stack count, gauge use, aim state). For each field: its values, which spec formula or stage it selects, and the audit finding ids behind it.
3. Automatic resolution: the precedence order from user override down to the fallback default; the evidence levels (name them and define each, including one for sources in conflict and one for a known in-game bug with its date); the detection rules, each as a predicate over named data fields with its measured accuracy where an audit measured one and the cases where it is wrong; and where hand-kept records live and how the data pipeline imports wiki tables such as the CO Attack Catalog and the Primary Compression table.
4. Scenario state that is not per weapon: the player-state, target-state and loadout conditions the audits propose, how each relates to the classes of the conditions toggle T-02, and which can default from the selected warframe or build.
5. Buff inputs: which buff values can be derived from the build (warframe identity, Ability Strength, equipped arcanes and shards) and which must be typed in.
6. Consolidated toggle table: every candidate from section 5 of all eight audits, each mapped to exactly one of: an existing toggle T-xx (changed or extended, say how), a behaviour-profile field of section 2, a scenario or buff input of sections 4 and 5, a new toggle (give it a proposed id from T-44 upward), or rejected or merged (with the reason). Keep each candidate's source id so the mapping can be checked. State what happens to T-04.
7. User interface: where the behaviour settings appear, what one row shows, "apply to the whole weapon", reset to automatic, how a guess or conflict is flagged, that every string goes through the i18n layer, and how overrides are saved in the build link (store only values that differ from automatic). Evaluate, and adopt only if it is cheap for the engine, showing the DPS difference between the alternatives of a flagged setting so the user can see whether the guess matters.
8. Changes this design requires in existing documents (00 section 6.1 and section 7, 04, 06, 07, 08, 09, domain-model.md, server-api.md, engine.md, frontend.md, pipeline.md, and tasks in docs/architecture/work-breakdown.md), as a list of precise changes per document. List them; do not make them. Write only ${DESIGN}.
9. Open decisions for the owner, and everything UNVERIFIED.

Cite an audit finding id, an audit section row or a spec section for each rule and each behaviour.
${RULES}

## Report

Return a summary: the path; the number of behaviour-profile fields; how many of the audit toggle candidates mapped to each of the five outcomes in section 6; the proposed new toggle ids with one line each; and the open decisions for the owner, one line each.`

const DESIGN_SCHEMA = {
  type: 'object',
  properties: {
    file: { type: 'string' },
    profile_fields: { type: 'integer' },
    candidate_mapping: {
      type: 'object',
      properties: { existing_toggle: { type: 'integer' }, profile_field: { type: 'integer' }, scenario_or_buff_input: { type: 'integer' }, new_toggle: { type: 'integer' }, rejected_or_merged: { type: 'integer' } },
      required: ['existing_toggle', 'profile_field', 'scenario_or_buff_input', 'new_toggle', 'rejected_or_merged'],
    },
    new_toggles: { type: 'array', items: { type: 'string' } },
    owner_decisions: { type: 'array', items: { type: 'string' } },
  },
  required: ['file', 'profile_fields', 'candidate_mapping', 'new_toggles', 'owner_decisions'],
}

function reviewPrompt(d) {
  return `Review the design document ${DESIGN} and fix what you find, in the file itself.
${BACKGROUND}

## What the document is

Another agent has just written it. It designs how warframe-dps decides per weapon and per attack which variant of a damage rule applies (a behaviour profile resolved automatically from curated records and detection rules), how the user overrides it, and how the roughly seventy toggle candidates of the eight audits are consolidated. Tickets for the engine, the data pipeline, the API and the frontend will be written from it, so an ambiguity here becomes several agents guessing differently, and a wrong rule becomes wrong damage numbers. The author's summary, for orientation only: ${JSON.stringify(d)}

## What to check

1. Completeness of the toggle mapping. Write a script or count by hand: every candidate in section 5 of each of the eight audit files must appear in the document's consolidated table with exactly one outcome. List the missing ones and add them.
2. Fidelity of the rules. Each detection rule, exception and default the document states must match the audit text in its verified form, including the Verification lines. Check every rule; the verifiers changed several and an unrevised copy is the likeliest error.
3. Whether the resolution order gives one definite answer. Walk these cases through the document as written and record, for each, the value and the evidence level it yields, or the point where the document does not say: Vadarya Prime main shot and its lightning (CO); a multishot pellet of Tenet Detron (CO); Trumna with Primary Compression (currently listed as bugged); Scourge primary fire (sources in conflict); the Ceramic Dagger Incarnon projectile (mod buckets, Incarnon flat damage); a Tombfinger kitgun primary (explosion split); Dread's hit combo (a passive resting on an uncited note). Fix every gap you hit.
4. Consistency with the existing spec: the conditions toggle T-02 and its classes, T-04, T-05, T-41 and T-43 in 00 section 6, and the manager rulings above. The document must not silently change the meaning of an existing toggle.
5. Burden on the user. For an ordinary rifle and for one unusual weapon, count the controls the user would see by default and the ones flagged for attention. If an ordinary weapon shows more than a handful, or anything is flagged that is not a guess or a conflict, the design has missed the owner's aim; change it.
6. Excess. Remove or mark as out of scope anything the audits do not call for and the owner did not ask for.

## How to record it

Fix the document in place. Add a final section "Review notes" listing what you changed and why, the result of the seven walk-throughs in check 3, and anything you could not settle. Set the first line to \`Status: reviewed (design, ${DATE}; one review pass; not yet applied to 00 section 6.1 or the architecture documents)\`. Write only that file.
${RULES}

## Report

Return a summary: the number of issues by severity (critical, major, minor) and how many you fixed; the walk-through results, one line per case; the default control counts from check 5; and the open decisions for the owner, one line each, as they stand after your review.`
}

const REVIEW_SCHEMA = {
  type: 'object',
  properties: {
    status_line: { type: 'string' },
    issues: { type: 'object', properties: { critical: { type: 'integer' }, major: { type: 'integer' }, minor: { type: 'integer' }, fixed: { type: 'integer' } }, required: ['critical', 'major', 'minor', 'fixed'] },
    walkthroughs: { type: 'array', items: { type: 'string' } },
    control_counts: { type: 'string' },
    notable_changes: { type: 'array', items: { type: 'string' }, description: 'up to 8 lines' },
    owner_decisions: { type: 'array', items: { type: 'string' } },
    unsettled: { type: 'array', items: { type: 'string' } },
  },
  required: ['status_line', 'issues', 'walkthroughs', 'control_counts', 'notable_changes', 'owner_decisions', 'unsettled'],
}

const REGISTER_SCHEMA = {
  type: 'object',
  properties: {
    paths: { type: 'array', items: { type: 'string' } },
    source_findings: { type: 'integer' },
    clusters: { type: 'object', properties: { critical: { type: 'integer' }, major: { type: 'integer' }, minor: { type: 'integer' } }, required: ['critical', 'major', 'minor'] },
    in_game_tests: { type: 'integer' },
    completeness_output: { type: 'string' },
    critical_clusters: { type: 'array', items: { type: 'string' }, description: 'one line per critical cluster: id and title' },
    reconciliation_cases: { type: 'array', items: { type: 'string' } },
  },
  required: ['paths', 'source_findings', 'clusters', 'in_game_tests', 'completeness_output', 'critical_clusters', 'reconciliation_cases'],
}

const [register, design] = await parallel([
  () => agent(registerPrompt, { label: 'register', phase: 'Register', model: 'opus', effort: 'high', schema: REGISTER_SCHEMA }),
  () => agent(designPrompt, { label: 'design', phase: 'Design', model: 'opus', effort: 'high', schema: DESIGN_SCHEMA })
    .then(d => agent(reviewPrompt(d), { label: 'design-review', phase: 'Review', model: 'opus', effort: 'high', schema: REVIEW_SCHEMA })
      .then(r => ({ design: d, review: r }), e => ({ design: d, review_error: e.message }))),
])

return { register, design }
