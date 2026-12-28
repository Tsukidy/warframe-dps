export const meta = {
  name: 'damage-research-round2',
  description: 'Per-weapon research round: CO table for every gun attack, Incarnon catalogue, worked case studies (Stahlta, Acceltra); each verified',
  phases: [
    { title: 'Research', detail: 'one researcher per topic writes research/findings/round2-2026-12-<topic>.md' },
    { title: 'Verify', detail: 'one independent verifier per file' },
  ],
}

const ROOT = '/home/user/warframe-dps'
const DATE = (args && args.date) || '2026-12-28'

const OWNER_WORDS = `
- "I believe you are wrong. To my knowledge primary condition overload should apply to pretty much every gun that is a projectile and not hitscan. Alongside not affecting explosive damage. But does on direct hits for guns like the acceltra. We need to include things like incarnons and the such. They are a direct factor in the DPS calculations no? Do they not affect the final number? So why would we ignore them? I dont think enough research was done into these edge cases. There should be a wiki page for each of these alongside entire tables of the guns that things apply to on the wiki.warframe.com."
- "I believe the gun the stalhta uses a lot of different odd multiplicatives together. It may be worth looking into its damage. To better understand things."
- "https://wiki.warframe.com/w/Damage/Calculation Also I assume this was checked. However if this is not one of our sources used already not enough good research was done. Meaning it did not target the right topics or view good sources."
- Earlier the same day: "The inspiration is not that important. The important part is the fact that our calculations are proper and correct."`

const COMMON = `
## Background

warframe-dps is a local Warframe DPS calculator and build optimizer (Rust engine, browser frontend). Its damage specification is in ${ROOT}/docs/mechanics/ (00-overview.md is the master: notation, master formula; 00 section 7 says which topic document owns which mechanic; 01 to 09 are topic documents; 10 is a design for per-attack behaviour profiles). The engine is not written yet and will be built strictly from the spec, so what the spec gets wrong ships as a wrong number. Today is ${DATE}; the game is at Update 45 (Hotfix 45.0.5.1), one major update ahead of the spec.

Earlier today eight audits compared the spec with the wiki. Their results are in ${ROOT}/research/findings/audit-2026-12-*.md and merged in ${ROOT}/docs/mechanics/audit-2026-12-register.md (clusters AC-nn with an index by spec document in section 3, and an index of weapons in section 6). Those audits were organised by flaw in the spec. The project owner, an experienced player, then read the summary and was not convinced, in these words:
${OWNER_WORDS}

The owner has a point that the first round cannot answer: its evidence is spread over eight files, so nobody can look up one weapon and see every rule that applies to it, and a person who knows the game cannot check it. This round is organised by weapon for that reason. Its results must let the owner open one table, find a gun, and see what we believe, on what evidence, and how sure we are. Where the owner's knowledge and a wiki table disagree, the honest result is to show both and name the test that settles it; do not decide the matter by preferring the wiki.

## Sources

- Game sources only: wiki.warframe.com pages and data modules, and patch notes quoted on the wiki. The site warframe-damage.com ("the inspiration") is no longer a reference for this project by the owner's decision; do not use it as evidence.
- Wiki raw page text: \`curl -sS -A 'research-cache/1.0' 'https://wiki.warframe.com/w/<Page_Name>?action=raw'\`. Many pages are already in ${ROOT}/research/external/cache/wiki/<Page_Name>.wiki (a "/" in a page name is stored as "__"); look there first and save what you fetch. Search: \`https://wiki.warframe.com/api.php?action=query&list=search&srsearch=<terms>&format=json\`. Pause one second between requests. If the proxy refuses a host, record that in your file and move on; do not work around it.
- Wiki data modules (Lua): ${ROOT}/research/external/cache/wiki-modules/raw/Module_*.lua. Parse them with a script; do not read them whole.
- The page the owner names, Damage/Calculation, is cached as Damage__Calculation.wiki (787 lines: quantization, mods, armor, modded stats, total damage, average shot, AoE and weak-point hits, burst and sustained DPS, melee DPS, damage over time). The spec already cites it 77 times; treat it as a primary source.
- Do not rely on your memory of Warframe for facts: the game changes often. Use memory only to decide where to look.

## Working rules

- Every statement about the game needs its source: page and section with a short verbatim quote, a data-module field, or a calculation you ran with python3 (show inputs and result). Mark what you could not source UNVERIFIED. If you cannot determine something, say so plainly.
- Keep three kinds of evidence apart in every table: tested (a wiki table or page says it was tested, or gives measured numbers), stated (a page states it without a test), and assumed (a default, a pattern, or the absence of an entry).
- Before saying the spec lacks something, grep all of docs/mechanics/ and the register for the weapon or effect name.
- Write only your own findings file and wiki cache files. Do not edit docs/, do not commit, and do not use the Agent or Workflow tools.
`

const TOPICS = {
  'co-per-attack': {
    title: 'Condition Overload on guns: one row per attack, with evidence',
    brief: `
## Your topic: how Condition Overload-type bonuses apply to every gun attack

"Primary CO" is Galvanized Aptitude; Galvanized Shot and Savvy are its secondary and shotgun counterparts. The question is, for each attack of each primary, secondary and arch-gun: does the bonus apply, and does it add to base-damage mods such as Serration ("additive") or multiply with them ("multiplicative")?

What is already known, which you should confirm from the pages and not take from here: the wiki page Condition_Overload_(Mechanic) says the bonus applies to hitscan and projectile hits and not to a projectile's explosion radius; its prose says "Most projectile-based weapons/attacks" stack multiplicatively; its Attack Catalog lists "only discrepant attacks" and says anything not listed should be assumed additive; and its sub-page Condition_Overload_(Mechanic)/Testing (cached as Condition_Overload_(Mechanic)__Testing.wiki) is a checklist of weapons with a "Tested by the community?" column and a result. That checklist lists many projectile guns as tested and additive (for example Acceltra, Boltor, Attica), which is at odds with the page's own prose and with the owner's experience. The first audit counted gun projectile attacks as 182 additive, 89 multiplicative, 4 none, but it spread each weapon-level checklist entry over all of that weapon's attacks by a rule of its own and rated its confidence medium (finding AUD-CO-11 in audit-2026-12-co-family.md, with its method in that file's section 4).

Produce:
1. The table. One row per attack of every primary, secondary and arch-gun in the weapon data modules: weapon | attack | attack kind from the data (hit-scan, projectile, beam, area, and whether it is a child or explosion of another attack) | CO result (additive / multiplicative / none / mixed, with the ratio where the catalogue gives one) | evidence kind (tested / stated / assumed) | source (catalogue row, checklist entry with its tested mark and exact wording, weapon page quote) | note. Build it with a script from the data modules and the two wiki tables, and keep the script's logic in the file so it can be rerun. Where a checklist entry is for the whole weapon and the weapon has several attacks, do not guess which attack it means: mark the per-attack result as assumed and say what the entry says.
2. The reckoning the owner asked for, using tested rows only and then all rows: for direct projectile hits, how many are multiplicative, additive and none; the same for hitscan, beams and explosions; and the same split by weapon class and trigger type, to see whether some property separates additive projectiles from multiplicative ones (for example bolt weapons, launchers, charge triggers, weapons released before or after a given update). Test three candidate rules against the tested rows and report each one's hits and misses with the missed weapons named: the owner's rule (projectile direct hit multiplies, explosions get nothing, hitscan adds), the wiki's stated default (unlisted means additive), and the spec's defaults D1 to D6 (04 section 2.5).
3. The contradiction. Quote the wiki's prose and its table where they disagree, check the page histories for when each was last edited and by what kind of edit (the wiki API gives revisions: \`api.php?action=query&prop=revisions&titles=<Page>&rvlimit=20&rvprop=timestamp|comment|user&format=json\`), and say which is more recent and whether edit comments mention testing. Do not resolve it by preference.
4. The wiki's sources. The catalogue cites four community spreadsheets (the links are in the page's references). Try each once as a CSV export (\`https://docs.google.com/spreadsheets/d/<id>/export?format=csv\`). If you can read one, compare it with the wiki table and report differences; if the network refuses, record that, since the owner can decide to open access.
5. The tests. For the ten gun attacks where our table is least certain and the damage difference largest, and for the two guns the owner named (Acceltra and Stahlta), write the in-game test: the weapon, the mods, the enemy and level, the number of statuses on the target, and the damage number expected if the bonus is additive and if it is multiplicative, computed with python3. Choose builds where the two numbers differ clearly.
6. What this changes: the rows of spec 04 section 2 (catalogue and defaults) and the register clusters that your table contradicts or confirms.`,
  },
  'incarnon-catalogue': {
    title: 'Incarnon weapons: one record per weapon',
    brief: `
## Your topic: every Incarnon weapon, completely

Incarnon weapons (those evolved with an Incarnon Genesis adapter, and those that are Incarnon natively) change form in combat and carry evolution perks. Both change the final damage number: the form replaces the attack and its stats, the perks add base damage, crit, status, multishot, fire rate, magazine and conditional bonuses, and the owner asks why we would ignore them. We do not intend to: the spec models the form (06 section 6.6, 07 section 9.10), the flat damage (01 section 4.6), the perks (04 sections 5.12 and 5.13, 09 section 13), and the first audit extracted 84 conditional perk rows from 53 evolution tables (finding AUD-WB-01 in audit-2026-12-weapon-bonuses.md). But that work is scattered, the ranged audit checked only each form's basic behaviour, melee forms and perks are a recorded gap (register cluster AC-103), and no one has checked that every Incarnon weapon is covered. Register clusters AC-33, AC-34, AC-35, AC-65, AC-76, AC-85, AC-94, AC-103 and AC-162 are the known problems.

Produce:
1. The list of every Incarnon weapon, from the data modules and the wiki (the Incarnon page, the Incarnon Genesis page and its per-weapon adapter pages, many of which are cached as <Weapon>_Incarnon_Genesis.wiki, and the native Incarnon weapons), with how you established that the list is complete.
2. One record per weapon, in a fixed layout so the records can be compared and later turned into data:
   - how the form is charged (what fills it, how much per hit or headshot, from the page and from fields such as IncarnonChargeGain), how long it lasts or how much ammunition it has, and how it ends;
   - the form's attacks: for each, the stats from the data module (damage by type, crit chance and multiplier, status chance, fire rate, magazine, multishot, attack kind, radial parts and falloff), next to the base weapon's attack so the change is visible;
   - every evolution tier and every perk in it, conditional or not: the exact effect text, the value, the condition, the stacking and duration, and the bucket of the damage formula it belongs to according to the spec's bucket definitions (spec 04 section 3 for multiplier groups, 01 for base damage, 02 section 4.3 for crit); say "bucket not stated by any source" where that is the case;
   - which of the weapon's attacks receive a perk's flat base damage, where a page says;
   - how Condition Overload-type bonuses apply in each form (the checklist page Condition_Overload_(Mechanic)/Testing has entries such as "Additive, Incarnon is Multiplicative");
   - known bugs and notes that change damage.
3. For each record, where it stands in our documents: the spec section or register cluster that covers each item, or "not covered anywhere".
4. Findings, in the form used by the first round (id R2-IN-nn, severity, spec location, evidence, proposed correction, confidence): everything the spec or the register has wrong or lacks for these weapons.
5. A worked check on three Incarnon weapons of different kinds (one rifle, one secondary, one melee): compute with python3 the damage of one hit before and after the form change with a stated perk set and no mods, from the data, and show that the numbers follow from the record. Where a wiki page gives a number for the same situation, compare.
6. In-game tests for what the sources leave open, each with the number expected under each hypothesis.`,
  },
  'case-studies': {
    title: 'Worked case studies: Stahlta and Acceltra, against the wiki\'s own formulas',
    brief: `
## Your topic: two guns computed end to end

The owner suggests studying the Stahlta because it combines several unusual multipliers, and names the Acceltra as a gun whose rockets take Condition Overload on direct hits but not on the explosion. A complete calculation of real weapons is the best test of whether our spec describes the game, and it gives the owner numbers to compare with what the game shows.

What the first round holds on these two, to be confirmed from the pages: the Condition Overload catalogue lists Stahlta "Auto" (projectile, multiplying, base 52) and "Alt-Fire" (projectile, multiplying, base 600), and Acceltra "Rocket Impact" (projectile, adding, CO base 26 of 35, 74.3 %); the Update 45 notes say Primary Compression was fixed for weapons with an area-of-effect alternate fire and name the Stahlta (findings AUD-GC-15, AUD-WB-13 and AUD-CO-13).

Produce:
1. A coverage map of the wiki page Damage/Calculation (cached as Damage__Calculation.wiki). For each section and each formula on the page: the spec equation that corresponds to it (00 section 3 has the master formulas E-1 to E-14; 01, 02, 03, 05, 06 and 08 own the parts), and one of: same, differs (show both and the consequence), or not in the spec. Also the reverse for the direct-hit and damage-over-time pipeline: stages the spec has that the page does not mention. This map answers the owner's question whether the page was really used.
2. For the Stahlta, then the Acceltra, a full record of the weapon: every attack with its stats from the data module (the automatic fire, the charged alternate fire, direct and radial parts, falloff, charge time, ammunition use, reload), every special mechanic stated on its page, and for each damage bonus that can be put on it, how it applies to each attack: base-damage mods, Galvanized Aptitude or its counterpart, multishot, crit, elemental and status, faction, Primary Compression, the common primary arcanes, punch-through and headshots. Name each multiplier and say which bucket of the spec's formula it enters and whether it adds to or multiplies the others, with the source.
3. The calculation, with python3, shown step by step with every intermediate value, twice: once with the formulas of the wiki page Damage/Calculation and once with the spec's formulas (use the spec as corrected by the register where a cluster touches the weapon). Do it for each attack, for three builds: no mods; a plain damage build (base damage, multishot, crit chance, crit damage, one element); and that build with Galvanized Aptitude at full stacks against a target carrying three statuses, plus Primary Compression where it applies. State the enemy (choose one unarmoured and one armoured target the wiki documents, at a stated level) and give per-hit damage for a non-crit and a crit, the average hit, and burst and sustained DPS by the wiki's formulas. The two calculations must be reconciled: every difference between the wiki formula result and the spec formula result is a finding with its cause.
4. Where the sources do not settle how a bonus applies to these guns, compute the number under each reading and present it as an in-game test: the build, the enemy and level, and the damage number the game should show under each reading. Make the first test for each gun the one that distinguishes additive from multiplicative Galvanized Aptitude.
5. Findings, in the form used by the first round (id R2-CS-nn, severity, spec location, evidence, proposed correction, confidence): everything these two weapons show the spec cannot express or gets wrong.
6. A short list of other guns that combine unusual multipliers and would repay the same treatment, each with one line on why, taken from what you saw in the data and the pages. Do not work them out.`,
  },
}

const RESEARCH_SCHEMA = {
  type: 'object',
  properties: {
    file: { type: 'string' },
    headline: { type: 'array', items: { type: 'string' }, description: 'up to 8 lines: the results the owner most needs, with numbers' },
    owner_claims: { type: 'array', items: { type: 'string' }, description: 'one line per claim of the owner that your topic touches: the claim, what the sources say, and whether it is supported, contradicted or unsettled' },
    findings: { type: 'object', properties: { critical: { type: 'integer' }, major: { type: 'integer' }, minor: { type: 'integer' } }, required: ['critical', 'major', 'minor'] },
    in_game_tests: { type: 'integer' },
    not_covered: { type: 'array', items: { type: 'string' } },
  },
  required: ['file', 'headline', 'owner_claims', 'findings', 'in_game_tests', 'not_covered'],
}

const VERIFY_SCHEMA = {
  type: 'object',
  properties: {
    status_line: { type: 'string' },
    checked: { type: 'string', description: 'what was checked by script and what by hand, with counts' },
    confirmed: { type: 'integer' },
    corrected: { type: 'integer' },
    refuted: { type: 'integer' },
    unverifiable: { type: 'integer' },
    notable: { type: 'array', items: { type: 'string' }, description: 'up to 8 lines: corrections and refutations the manager must know' },
    headline_after_review: { type: 'array', items: { type: 'string' }, description: 'the headline results as they stand after your corrections, with numbers' },
    owner_claims_after_review: { type: 'array', items: { type: 'string' } },
  },
  required: ['status_line', 'checked', 'confirmed', 'corrected', 'refuted', 'unverifiable', 'notable', 'headline_after_review', 'owner_claims_after_review'],
}

function file(id) { return `${ROOT}/research/findings/round2-2026-12-${id}.md` }

function researchPrompt(id) {
  const t = TOPICS[id]
  return `Research one topic for the warframe-dps damage specification and write the result to ${file(id)}. Topic: ${t.title}.
${COMMON}
${t.brief}

## Your file

Start it with \`Status: draft\`, then a title, then a section "1. Scope and method" (what you read, how you built the tables, what you did not cover), then the items your topic asks for in the order given, each under its own heading, and end with "Open points". Put large tables in the file itself as Markdown tables so that a person can search for a weapon by name.

## When you finish

Return the structured summary: the file path; up to eight headline results with their numbers; one line for each of the owner's claims that your topic touches (the claim, what the sources say, and whether they support it, contradict it or leave it unsettled); the number of findings by severity; the number of in-game tests; and what you did not cover, with the reason.`
}

function verifyPrompt(id, res) {
  const t = TOPICS[id]
  return `Verify the research file ${file(id)} before the warframe-dps project and its owner rely on it, and record your verdicts in the file.
${COMMON}
## Your role

Another agent has just written the file on the topic "${t.title}". The owner will read its tables and may test its predictions in the game, and spec corrections and tickets will be written from it. A wrong row misleads a person who knows the game well and will notice, and a wrong predicted number wastes a test. Assume each claim may be mistaken until you have seen its source yourself. The researcher's summary, for orientation only: ${JSON.stringify(res && { headline: res.headline, owner_claims: res.owner_claims, not_covered: res.not_covered })}

## What to check

1. Tables built from wiki tables and data modules: rebuild them with a script of your own from the same sources and compare row by row; report the number of rows that differ and correct them. Do not reuse the researcher's script.
2. Every calculation: recompute it with python3 from the stated inputs, and check each input against the data module or page it is said to come from.
3. Every quote and every statement that carries a conclusion (a headline, a finding, a line about one of the owner's claims, a rule with its hits and misses, a predicted test number): open the source and confirm it says that, no more and no less. Check in particular that "tested" is used only where the source says something was tested, and that nothing the sources leave open has been presented as settled.
4. Every "the spec lacks" or "not covered anywhere": grep all of docs/mechanics/ and the register for the name first.
5. If you notice something in the topic that the researcher missed while you are in the sources, add it, marked "(added by verifier)".

## How to record it

Edit the file: correct wrong rows and numbers in place; add a \`- Verification: <verdict> (${DATE}): <what you checked>\` line to each finding and each headline conclusion; add a final section "Verification" that says what you rebuilt, how many rows and numbers differed, and what you could not check; move refuted statements to a section "Refuted during verification" with the reason. Set the first line to \`Status: cross-checked (${DATE}, one verifier pass)\` if every finding, every headline conclusion and every predicted test number has been checked; otherwise leave \`Status: draft\` and say under it what remains.

Write only that file and wiki cache files.

## When you finish

Return the structured summary: what you checked by script and by hand, with counts; verdict counts; up to eight notable corrections; and the headline results and the lines on the owner's claims as they stand after your corrections.`
}

const ids = (args && args.topics) || Object.keys(TOPICS)
const results = await pipeline(
  ids,
  id => agent(researchPrompt(id), { label: `research:${id}`, phase: 'Research', model: 'opus', effort: 'high', schema: RESEARCH_SCHEMA }),
  (res, id) => agent(verifyPrompt(id, res), { label: `verify:${id}`, phase: 'Verify', model: 'opus', effort: 'high', schema: VERIFY_SCHEMA })
    .then(v => ({ topic: id, research: res, verify: v }), e => ({ topic: id, research: res, verify_error: e.message })),
)
return ids.map((id, i) => results[i] || { topic: id, error: 'research stage failed or was skipped' })
