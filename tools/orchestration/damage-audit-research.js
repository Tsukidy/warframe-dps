export const meta = {
  name: 'damage-audit-research',
  description: 'Audit the damage spec per topic: one researcher writes a findings file, one verifier cross-checks it',
  phases: [
    { title: 'Research', detail: 'one researcher per audit topic writes research/findings/audit-2026-12-<topic>.md' },
    { title: 'Verify', detail: 'one adversarial verifier per findings file' },
  ],
}

const ROOT = '/home/user/warframe-dps'
const DATE = (args && args.date) || '2026-12-28'

const OWNER_REQUEST = `"I need you manage and to flesh out the research into the damage calculation side. Find flaws in our calculations. Edge cases for specific weapons and patterns to be able to match them on. Ensuring things like primary CO and other buffs can be taken into account properly. Etc. If we can or cant easily determine which conditional effects (like multiplicative primary co or primary compression). We should add toggles for these to be applied to the calculation. We should also allow the user to adjust them in the ui for the specific weapon. However we should try to find a way to automate this and make it easier for the user where possible."`

const COMMON = `
## Background

warframe-dps is a local Warframe DPS calculator and build optimizer (Rust engine, browser frontend). Its damage specification is in ${ROOT}/docs/mechanics/ (00-overview.md is the master document: notation, master formula, toggles T-xx in section 6.1, discrepancy register D-xxx in section 5.2, open questions OQ-xxx in section 8; 01 to 09 are topic documents). The engine is not written yet. It will be implemented strictly from this spec, so an error in the spec becomes a wrong damage number in the product. The spec was written and reviewed in November 2026 against wiki.warframe.com and against the inspiration site warframe-damage.com, for game version Hotfix 44.1.4 (2026-10-27). Today is ${DATE}.

This audit is one of eight running in parallel, each on its own topic. A second agent will verify your file claim by claim, and a later stage turns the verified findings into implementation tickets and into a design for per-weapon toggles. So each finding has to be checkable by someone who has only your file, and "the spec is right here" is as useful a result as a flaw.

The project owner's request, verbatim, so you can judge what matters: ${OWNER_REQUEST}

## Sources and how to reach them

- Wiki (game truth). Raw page text: \`curl -sS -A 'research-cache/1.0' 'https://wiki.warframe.com/w/<Page_Name>?action=raw'\`. Save each page you use to ${ROOT}/research/external/cache/wiki/<Page_Name>.wiki and look there first, since other agents share the cache. Search: \`https://wiki.warframe.com/api.php?action=query&list=search&srsearch=<terms>&format=json\`. Pause one second between requests. If the proxy refuses a host, do not work around it; note it in your file.
- Wiki data modules (Lua), already downloaded: ${ROOT}/research/external/cache/wiki-modules/raw/Module_*.lua (weapons by category, Mods, Arcane, Stances, Warframes, Ability, Enemies by faction). ${ROOT}/research/external/STATUS.md lists them. These are large: grep them or parse them with a script, do not read them whole.
- Inspiration bundle: ${ROOT}/research/external/inspiration/min.pretty.js (about 32,000 lines; grep it). Important: the site published a new bundle on ${DATE}, so \`JS L<a>-<b>\` line references in the spec and in older findings no longer point at the right lines. Find code by function or string name (STATUS.md maps some), and cite it as \`JS(v5.07) L<a>-<b>\` with the function name.
- Earlier research: ${ROOT}/research/findings/*.md (the files relevant to you are named in your topic brief). They are inputs, not truth.
- Source precedence when sources disagree: spec 00 section 1.4.

## Working rules

- Read the spec sections your brief names; use grep with line numbers to find anything else. Before you claim the spec is missing something, grep all of docs/mechanics/ for the weapon, mod or effect name: mechanics are often owned by a different document than you expect (00 section 7 says which document owns what).
- Every claim about game behaviour needs a source: a wiki page with a short verbatim quote and its section, a data-module field, an inspiration function, or a calculation you ran (use python3 and show the numbers). Mark anything you could not source as UNVERIFIED. If you cannot determine something, say so plainly; a recorded unknown is more useful here than a confident guess.
- Do not rely on your memory of Warframe for facts. The game changes often and your memory may be out of date; use it only to decide where to look.
- Write only your own findings file and wiki cache files. Do not edit docs/, do not commit, and do not use the Agent or Workflow tools.

## Your findings file

Write it in this shape (omit a section only by writing "None found" under it):

\`\`\`
Status: draft

# Audit ${DATE}: <topic title>

## 1. Scope and method
What you read, which sources, how you searched, and what you did not cover.

## 2. Findings
### AUD-<PREFIX>-01 <short title>
- Severity: critical | major | minor
- Kind: flaw | gap | outdated | ambiguity | contradiction
- Spec location: <doc> §<section> (line <n>)
- Spec says: <quote or precise paraphrase>
- Evidence: <quote + citation, or the calculation>
- Proposed correction: <the exact rule, formula or data change>
- Confidence: high | medium | low, and what would settle it

## 3. Per-weapon and per-attack exceptions
Table: weapon / attack | behaviour | source | how it can be detected from data (module field, value pattern) | in the spec today? (where)

## 4. Detection patterns
Rules of the form "predicate over data fields → behaviour", their precedence, an estimate of how many weapons each covers, and where each rule gives the wrong answer.

## 5. Toggle candidates
Effects whose behaviour cannot be decided from data, or that the game applies inconsistently. For each: proposed toggle, scope (global / per weapon / per attack), default value, and how the default could be set automatically.

## 6. Open questions for in-game testing
The exact test (weapon, mods, enemy, level) and the number expected under each hypothesis.

## 7. Checked and found correct
One line each.
\`\`\`

Severity: critical = a wrong number for common builds or for a whole weapon class; major = a wrong number for particular weapons or conditions; minor = wording, a missing citation, or a rare edge.
`

const TOPICS = {
  'co-family': {
    prefix: 'CO',
    title: 'Condition Overload family and per-weapon additive or multiplicative behaviour',
    brief: `
## Your topic: the Condition Overload family

"Primary CO" is what players call Galvanized Aptitude; the family also includes Condition Overload, Galvanized Shot and Savvy, and the other per-status bonuses listed in spec 00 section 3.3. The game applies them differently per weapon and per attack (adding, multiplying, or not at all), which is the owner's headline concern.

Read: spec 00 section 3.3 (E-11) and toggles T-04, T-05, T-43 in section 6.1; spec 04 section 2 (the CO family and its per-attack catalogue, including defaults D1-D6 in 2.5 and 2.6) and the CO items in 04 sections 12 to 14. Earlier research: research/findings/wiki-additive-vs-multiplicative-edge-cases.md and the CO parts of inspiration-stat-pipeline.md. Main wiki page: Condition_Overload_(Mechanic) (its Attack Catalog), plus the page of each family member.

Answer these:
1. Fetch the wiki catalogue as it is today and compare it row by row with what 04 section 2 encodes. Which rows were added, changed or removed, and which rows can the E-11 model (none / adding / multiplying, ratio, multishot factor, fixed reference) not express?
2. Can the behaviour be derived from the weapon data modules by rule instead of by a hand-kept list? Write a script that applies the spec's default rules D1-D6 to the module data and compares the result with the catalogue. Report how many attacks the rules get right, and list every mismatch; those mismatches are the exception table.
3. The owner mentions "multiplicative primary CO" and "primary compression". Establish what each refers to: search the wiki, the data modules (Mods, Arcane) and the inspiration bundle for an item, mechanic or option with that or a similar name. Report exactly what you found. If "primary compression" cannot be identified, say so and list the nearest matches rather than picking one.
4. How does the inspiration decide CO behaviour per weapon: its global option (link key o.md), and any per-weapon or per-attack flag in its data? Describe the pattern it uses to match weapons.
5. T-04 is a single global switch. Work out what a per-weapon or per-attack override needs: the states (for example auto / adding / multiplying / none), where the automatic default comes from (catalogue row, then rule, then fallback), and how confident each source is, so the UI can mark weapons whose behaviour is a guess.`,
  },
  'weapon-bonuses': {
    prefix: 'WB',
    title: 'Weapon-side conditional bonuses: arcanes, conditional mods, Incarnon perks, set bonuses, rivens',
    brief: `
## Your topic: weapon-side conditional bonuses

Weapon arcanes (primary, secondary, melee, kitgun, zaw, arch-gun), conditional mods (Galvanized crit, multishot and status mods; on-kill, on-headshot, on-reload and combo-dependent mods), Incarnon evolution perks, set bonuses and riven stats. The question for each is which bucket of the formula it enters (additive base damage A, the multiplicative groups G_F and G, faction, relative or absolute crit, and so on), its values, stacks and durations, and which weapons or attacks it does not apply to. The Condition Overload family itself belongs to another auditor; skip it.

Read: spec 04 section 3 (membership of G_F and G), section 4 (condition model), the weapon-arcane, mod, Incarnon and set rows of section 5 (effects catalogue), sections 8 and 9; spec 01's base-damage bucket membership and spec 02 section 4.3 (crit buckets) where a bonus lands there. Earlier research: research/findings/wiki-mods-arcanes-rivens.md. Data: Module_Arcane_data.lua, Module_Mods_data.lua, and the wiki page of each item you check.

Answer these:
1. Completeness: write a script that lists every weapon arcane and every mod with a conditional damage-relevant effect from the data modules, and check each name against spec 04. List what the spec does not cover.
2. Correctness: for the items the spec covers, compare bucket, value per rank, maximum stacks, duration and trigger with the current wiki. Arcanes and mods whose bonus is multiplicative with base-damage mods rather than additive deserve particular care.
3. Applicability: which bonuses do not apply to some attack kinds (radial or AoE parts, damage-over-time, exalted weapons, alt-fires, Incarnon forms), and can that be detected from data?
4. Toggle candidates: which bonuses depend on an assumption the user must supply (stacks held, uptime, trigger rate), which of these the conditions toggle T-02 already handles, and which need a per-weapon applicability override.`,
  },
  'frame-buffs': {
    prefix: 'FB',
    title: 'Warframe-side and external buffs',
    brief: `
## Your topic: warframe-side and external buffs

Warframe abilities that change weapon damage (self and squad), Helminth-subsumed abilities, warframe arcanes, archon shards, focus schools, companions, auras, squad buffs, and target debuffs or vulnerabilities applied by abilities.

Read: spec 04 section 3 (membership of G_F and G), section 4.4 (Strength at the caster), the ability, Helminth, warframe-arcane, shard, focus, companion, aura and vulnerability rows of section 5, sections 6 (extra hits) and 7 (stealth and finishers); spec 00 section 6.1 toggles T-13 to T-20, T-33 and T-37. Earlier research: research/findings/wiki-warframe-side-buffs.md. Data: Module_Ability_data.lua, Module_Ability_stats.lua, Module_Warframes_data.lua, Module_Arcane_data.lua, and the wiki page of each buff you check.

Answer these:
1. Completeness: from the ability and warframe data modules, list every ability that changes weapon damage, crit, status, fire rate or multishot, or that makes the target take more damage, and check each against spec 04. List what the spec does not cover, including warframes released or reworked recently.
2. Correctness: for the buffs the spec covers, compare the stage or bucket (for example faction damage applying a second time to damage-over-time, a final multiplier, additive base damage, an extra hit), base values and Strength scaling with the current wiki.
3. Applicability: which buffs apply only to some weapon classes (melee only, guns only, the caster's own weapons, exalted weapons excluded), and how that interacts with weapon-specific exceptions.
4. Toggle candidates: which buffs the UI should offer as switches with a value, which values can be derived automatically from the build (ability strength, equipped arcanes and shards) and which must be typed in, and which existing toggles are missing a case.`,
  },
  'ranged': {
    prefix: 'RG',
    title: 'Ranged weapon edge cases and detection patterns',
    brief: `
## Your topic: ranged weapon edge cases

Primary, secondary, arch-gun, companion and exalted ranged weapons whose mechanics differ from the generic firing model: Incarnon forms, alternate fires, charge and partial charge, beams (ramp-up, chaining), spool-up, burst, battery and recharge magazines, radial and lingering parts, falloff, unusual headshot rules, guaranteed procs, damage ramps and stacking weapon passives.

Read: spec 06 sections 4 (data model and normalisation of wiki module fields), 7 (time-dependent multipliers), 9 (parent and child attacks), 11 (weapon families) and 13 (edge cases); the radial and body-part rules in spec 02 (grep "radial"); the Incarnon flat damage rule in spec 01. Earlier research: research/findings/wiki-weapon-mechanics.md and data-source-wiki-modules.md. Data: the Module_Weapons_data_*.lua files (primary, secondary, archwing, companion, modular, misc) and Module_Modular*.lua.

Method: there are several hundred weapons, so start from the data rather than from a list of famous weapons. Write a script that parses the weapon modules and reports the set of fields used, how often each appears, and the weapons with rare fields or outlier values (attacks per weapon, shot types, multipliers, traits text). Then read the wiki pages only of the weapons that the scan flags, and of weapons whose page describes a unique passive.

Answer these:
1. Which weapon-specific mechanics exist, per weapon and attack, and does the spec model each one? List the ones it misses or gets wrong.
2. For each mechanic, which data-module field or value pattern identifies it, so the data pipeline can detect it automatically, and which mechanics exist only as page text and need a hand-kept per-weapon record?
3. Which behaviours cannot be known from data at all (for example how many pellets or radial instances hit, or whether a passive is active) and need a toggle; propose scope and default for each.
4. Weapons added since the spec's baseline (2026-10-27), if the data modules show any.`,
  },
  'melee': {
    prefix: 'ML',
    title: 'Melee weapon edge cases and detection patterns',
    brief: `
## Your topic: melee weapon edge cases

Melee weapons and stances whose mechanics differ from the generic melee model: glaives, gunblades, exalted melee and ability-driven pseudo-exalted weapons, Incarnon melee, weapons with unique passives or unusual combo rules, Tennokai, heavy attacks per class, slams and their radial parts, stance-specific hit multipliers and forced procs. The Condition Overload ratio math belongs to another auditor; cover only the melee data and mechanics it depends on.

Read: spec 07 sections 4 (data model), 6 (combo counter), 7 (the melee damage instance), 8 (schedule generator), 9 (weapon families) and 11 (edge cases). Earlier research: research/findings/wiki-melee-mechanics.md. Data: Module_Weapons_data_melee.lua, Module_Stances_data.lua, Module_Weapons_data_modular.lua.

Method: start from the data rather than from a list of famous weapons. Write a script that parses the melee and stance modules and reports the fields used, how often each appears, and the weapons or stances with rare fields or outlier values. Then read the wiki pages only of the weapons the scan flags and of weapons whose page describes a unique passive.

Answer these:
1. Which weapon-specific and stance-specific mechanics exist, and does the spec model each one? List the ones it misses or gets wrong.
2. For each mechanic, which data-module field or value pattern identifies it, and which exist only as page text and need a hand-kept per-weapon record?
3. Which behaviours cannot be known from data (for example hits per swing on a target, whether a passive is active, which combo the player uses) and need a toggle; propose scope and default for each, and relate them to the existing melee toggles T-08 to T-11 and T-30.
4. Melee weapons and stances added since the spec's baseline (2026-10-27), if the data modules show any.`,
  },
  'direct-pipeline': {
    prefix: 'DP',
    title: 'Direct-hit pipeline: damage composition, crit, status chance, multishot',
    brief: `
## Your topic: the direct-hit pipeline

Spec 00 section 3 (the master per-hit formulas E-1 to E-12 and the worked example), spec 01 (damage composition) and spec 02 (crit, status chance, multishot). Earlier research: research/findings/wiki-core-damage-formula.md. Wiki pages: Damage, Damage/Calculation, Critical_Hit, Status_Effect (the chance and proc-selection parts), Multishot, and the body-part and headshot pages.

Earlier reviews checked these documents line by line against their cited sources. Take these different angles instead:
1. Derive the direct-hit formula yourself from the current wiki pages, stage by stage, and compare it with E-1 to E-12: order of operations, where quantization happens, which bonuses share a bucket, rounding and clamps.
2. Recompute with python3 the worked example in 00 section 3.8, the worked examples in 01 and 02, and the test vectors TV-01-* and TV-02-*, using only the document's own formulas and inputs. Report every vector that does not reproduce, with your numbers. Say how many you recomputed and how many you did not reach.
3. Look for contradictions between 00 and 01 or 02: the same symbol or rule defined differently in two places.
4. For decisions marked UNVERIFIED and open questions OQ-xxx in these documents, check whether the wiki now has evidence that settles them.
5. Where the inspiration computes a stage differently (find the code by name in the bundle) and the discrepancy register does not record it, report it.`,
  },
  'dot-enemy': {
    prefix: 'DE',
    title: 'Status effects, damage over time and enemy defences',
    brief: `
## Your topic: status effects, damage over time and the enemy side

Spec 03 (status effects), spec 05 (enemies: level scaling, Steel Path, Eximus, armor, shields, overguard, damage attenuation, layer order) and spec 00 sections 3.5 and 3.6. Earlier research: research/findings/wiki-damage-types-and-status-effects.md and wiki-enemy-defenses-and-scaling.md. Wiki pages: Status_Effect and the page of each status type, Armor, Shield, Overguard, Enemy_Level_Scaling, Damage_Attenuation, The_Steel_Path, Eximus, and the faction damage-modifier tables. Data: Module_Enemies_data_*.lua (note that two factions have been added since the spec was written; STATUS.md names them).

Earlier reviews checked these documents line by line against their cited sources. Take these different angles instead:
1. Derive from the current wiki pages the tick formula of each damage-over-time status and each debuff function, and the enemy health, shield, armor and overguard scaling, and compare with the spec's formulas: which modifiers apply once or twice, caps, durations, rounding.
2. Recompute with python3 the worked examples and the test vectors TV-03-* and TV-05-* using only the document's own formulas and inputs, and where the wiki gives a worked number (for example an enemy's health at a stated level), check the spec's formula reproduces it. Report every mismatch with your numbers, and say how many you recomputed and how many you did not reach.
3. Look for contradictions between 00 and 03 or 05.
4. For decisions marked UNVERIFIED and open questions OQ-xxx in these documents, check whether the wiki now has evidence that settles them.
5. The two new enemy factions and any enemy with unusual defences (status caps, immunities, special damage reduction) that the spec's enemy model cannot express.
6. Where the inspiration computes a stage differently (find the code by name in the bundle) and the discrepancy register does not record it, report it.`,
  },
  'game-changes': {
    prefix: 'GC',
    title: 'Game and inspiration changes since the spec baseline',
    brief: `
## Your topic: what changed since the baseline

The spec targets Hotfix 44.1.4 / 44.1.4.1 of 2026-10-27 (spec 00 section 1.1, which also lists the patch-sensitive facts the spec depends on). The research snapshot was taken on 2026-11-23, and the inspiration's changelog was read up to 2026-11-20. Find everything since then that changes a damage number.

Sources: the wiki's update pages (start from the page named in 00 section 1.1, Update_44:_Iceblade_of_Narin, then look for later hotfix entries and any newer update page; the wiki search API and the pages that list updates will lead you there); the inspiration's page at research/external/inspiration/index.html, fetched today, which carries its changelog, and its bundle (version 5.07, published today); the weapon, mod, arcane, warframe and enemy data modules (two enemy factions are new; STATUS.md names them); and the npm registry entry of the package warframe-items for its latest version and date (https://registry.npmjs.org/warframe-items).

Answer these:
1. Every damage-relevant change since 2026-10-27: new or changed weapons, mods, arcanes, warframes and abilities, enemies and factions, and mechanic changes or fixes. For each: the patch and date, a quote, the spec section it touches, and whether the spec must change.
2. Whether each patch-sensitive fact listed in 00 section 1.1 still holds.
3. What the inspiration changed since 2026-11-20 according to its changelog, and which of those changes contradict a decision or a discrepancy-register row in the spec.
4. Whether the spec's baseline should move, and to which version.
New weapons with special mechanics go in section 3 of your file; section 4 may be "None found" for this topic.`,
  },
}

const RESEARCH_SCHEMA = {
  type: 'object',
  properties: {
    file: { type: 'string', description: 'absolute path of the findings file written' },
    counts: {
      type: 'object',
      properties: { critical: { type: 'integer' }, major: { type: 'integer' }, minor: { type: 'integer' } },
      required: ['critical', 'major', 'minor'],
    },
    top_findings: { type: 'array', items: { type: 'string' }, description: 'up to 8 one-line findings, most severe first, each starting with its AUD id' },
    toggle_candidates: { type: 'array', items: { type: 'string' }, description: 'one line each' },
    not_covered: { type: 'array', items: { type: 'string' }, description: 'parts of the brief not completed, and why' },
  },
  required: ['file', 'counts', 'top_findings', 'toggle_candidates', 'not_covered'],
}

const VERIFY_SCHEMA = {
  type: 'object',
  properties: {
    file: { type: 'string' },
    status_line: { type: 'string', description: 'the first line of the file after your edit' },
    confirmed: { type: 'integer' },
    corrected: { type: 'integer' },
    refuted: { type: 'integer' },
    unverifiable: { type: 'integer' },
    not_checked: { type: 'integer' },
    added: { type: 'integer' },
    notable: { type: 'array', items: { type: 'string' }, description: 'up to 8 lines: refutations, corrections and additions the manager should know about' },
    confirmed_critical_major: { type: 'array', items: { type: 'string' }, description: 'one line per confirmed or corrected critical/major finding: id, severity, title' },
  },
  required: ['file', 'status_line', 'confirmed', 'corrected', 'refuted', 'unverifiable', 'not_checked', 'added', 'notable', 'confirmed_critical_major'],
}

function researchPrompt(id) {
  const t = TOPICS[id]
  const file = `${ROOT}/research/findings/audit-2026-12-${id}.md`
  return `Audit one topic of the warframe-dps damage specification and write your findings to ${file}. Finding ids use the prefix AUD-${t.prefix}-. Topic: ${t.title}.
${COMMON}
${t.brief}

## When you finish

Return the structured summary: the file path, the number of findings by severity, up to eight of the most severe findings as one line each, the toggle candidates as one line each, and any part of the brief you did not complete with the reason.`
}

function verifyPrompt(id, res) {
  const t = TOPICS[id]
  const file = `${ROOT}/research/findings/audit-2026-12-${id}.md`
  return `Verify the audit findings file ${file} before the warframe-dps project relies on it, and record your verdicts in the file itself.

## Background

warframe-dps is a local Warframe DPS calculator; its damage specification is in ${ROOT}/docs/mechanics/ (00-overview.md is the master; 00 section 7 says which topic document owns which mechanic). The engine will be implemented strictly from the spec. Another agent has just audited one topic of the spec ("${t.title}") and written the file above. Its findings will be turned into implementation tickets and spec corrections, so a wrong finding costs real work, and a finding that changes the spec wrongly makes the product's numbers wrong. Your role is the independent check: assume each claim may be mistaken until you have looked at its source yourself. Today is ${DATE}.

The researcher's own summary of the file, for orientation only: ${JSON.stringify(res && { counts: res.counts, top_findings: res.top_findings, not_covered: res.not_covered })}

## Sources

- Wiki raw pages: \`curl -sS -A 'research-cache/1.0' 'https://wiki.warframe.com/w/<Page_Name>?action=raw'\`; cached copies are in ${ROOT}/research/external/cache/wiki/ (re-fetch a page when the quote in the finding is not in the cached copy). Pause one second between requests.
- Wiki data modules: ${ROOT}/research/external/cache/wiki-modules/raw/Module_*.lua (grep or script them).
- Inspiration bundle: ${ROOT}/research/external/inspiration/min.pretty.js (version 5.07, published ${DATE}; older \`JS L\` line references in the spec are stale, so find code by name).
- The spec itself, at the lines each finding cites.
- Do not rely on your memory of Warframe for facts; the game changes often.

## What to check

1. Every finding in section 2 rated critical or major, every row of section 3 that says the spec is wrong or missing, and every rule in section 4. For each, open the cited source yourself and decide: confirmed, corrected (partly right; you fix it), refuted, or unverifiable (the source does not settle it).
2. Common ways such findings go wrong, which you should test for: the spec already handles the case in another section or document (grep all of docs/mechanics/ for the weapon, mod or effect name before accepting a "missing" claim); the quote is not in the source or says something narrower; a rule was generalised from one weapon; a calculation used the wrong inputs (rerun it with python3).
3. Minor findings: check the ones that take one lookup; mark the rest "not checked".
4. If you notice something in the topic that the researcher missed while you are in the sources, add it as a new finding with "(added by verifier)" in its title. Do not go looking for more than you come across.

## How to record it

Edit ${file}:
- Add a line \`- Verification: <verdict> (${DATE}): <what you checked and what you saw>\` to each finding, and a verdict column or note to the section 3 rows and section 4 rules you checked.
- Fix corrected findings in place and say what you changed in the Verification line.
- Move refuted findings to a new final section "8. Refuted during verification", each with the reason, so that nobody raises them again.
- Set the first line to \`Status: cross-checked (${DATE}, one verifier pass)\` if every critical and major finding now has a verdict; otherwise leave \`Status: draft\` and add a line under it saying what is still unchecked.

Write only that file and wiki cache files. Do not edit docs/, do not commit, and do not use the Agent or Workflow tools.

## When you finish

Return the structured summary: counts per verdict, up to eight notable lines (refutations, corrections, additions), and one line per confirmed or corrected critical or major finding (id, severity, title).`
}

const ids = (args && args.topics) || Object.keys(TOPICS)
const unknown = ids.filter(id => !TOPICS[id])
if (unknown.length) throw new Error('unknown topics: ' + unknown.join(', '))

const results = await pipeline(
  ids,
  id => agent(researchPrompt(id), { label: `research:${id}`, phase: 'Research', model: 'opus', effort: 'high', schema: RESEARCH_SCHEMA }),
  (res, id) => agent(verifyPrompt(id, res), { label: `verify:${id}`, phase: 'Verify', model: 'opus', effort: 'high', schema: VERIFY_SCHEMA })
    .then(v => ({ topic: id, research: res, verify: v }), e => ({ topic: id, research: res, verify_error: e.message })),
)

return ids.map((id, i) => results[i] || { topic: id, error: 'research stage failed or was skipped' })
