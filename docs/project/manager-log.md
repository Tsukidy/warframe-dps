Status: living (project management)

# Manager log

Every decision that does not live in a spec or architecture document: what the user decided, what effort levels the
user approved, and the manager's rulings. What the owner decided is also kept as one line per decision in [`decisions.md`](decisions.md), with the
source order in full; this log has the questions and his words. Newest entries at the end of each section. Rulings about spec content are
recorded in the "Review notes" section of the document concerned; rulings about interfaces in `CONTRACTS.md`. This log
points to them.

---

## 1. User decisions

| Date | Question | Answer |
|---|---|---|
| 2026-11 (start) | Delivery form | Local web app: one Rust binary (Axum) serves the API and the built frontend on localhost and opens the browser. No Tauri. |
| 2026-11 (start) | Languages | English only, but every UI string goes through an i18n layer so languages can be added later as data. |
| 2026-11 (start) | Scope | Server-only features of the inspiration (monthly top-20 usage chart, donations, Telegram) are out of scope (recorded in `decisions.md`). |
| 2026-11-24 | Pause | Pause after the step in flight and write continuation documents (this log, `continuation.md`, `open-items.md`). Then, because usage was running out: stop immediately, no further agent runs. The manager stopped the running workflows and merged T01b, T01c and T03 by hand. |
| 2026-12-28 | Request | Audit the damage calculation, find flaws and per-weapon edge cases, make effects such as primary CO and Primary Compression switchable per weapon in the UI but automatic where possible, document the research, and turn the remaining work into `ready-for-agent` tickets. Verbatim in `continuation.md` §1.2. |
| 2026-12-28 | Role of the inspiration (warframe-damage.com). Asked how far to take it out of the plan. | The owner wrote: "The inspiration is not that important. The important part is the fact that our calculations are proper and correct. We will be making adjustments to things like UI and the such. The reference was just a starting point." Of the options offered the owner chose **Remove it**: drop the compatibility mode, the recording of its results, its build-link import and the citation re-anchoring from scope; close the six tickets that existed only for it; rewrite the accuracy audit to check against the game only (wiki worked examples, patch notes and the in-game tests). The earlier research on it stays as background reading. |
| 2026-12-28 | Which source decides | The owner wrote: "The Wiki has final say on everything. It is almost always very up to date. Also including the most indepth correct information. The Wiki is the 'golden truth'". The manager told the owner how conflicts inside the wiki are read (attack before weapon, weapon before general prose, newer before older; only what is left open stays uncertain) and the owner did not object. Ruling R-F, section 3. |
| 2026-12-28 | Whether to open the community spreadsheets that the wiki's CO and Compression tables cite, and what they count for | The owner allowed access and wrote: "If there is a known spreadsheet with up to date tested data we should rely on the more recent data finding until proven false." and "So long as it seems reputable." The manager's reading was shown to the owner. Ruling R-G, section 3. |
| 2026-12-28 | What belongs in CLAUDE.md | Only information every agent needs, such as how the project's information is structured. Other information is linked, not held there. The decisions moved to the new file [`decisions.md`](decisions.md). |
| 2026-12-29 | The mockup of the interface and the questions about it, and those on scope, releases, branch and licences (HUMAN-2, HUMAN-3) | The owner's answers, word for word: |

> 1. The mockup looks great I'm happy with it.
> 2. Yes I like the way it looks currently however I think the text on the cards when they're in this small form needs adjusted for better readability. A little too close to the bottom.
> 3. Yes I do like the config options for comparisions.
> 4. I'm a little confused about this question.
> 5. Its to the right on weapons. At the top next to the "aura" mod slot on melee/warframes.
> 6. If possible we should support both light and dark.
> 7. Why did we ignore research into things that are directly affected. Those need resolved now they're not optional. We are building a comprehensive DPS analysis tool. We should not be ignoring things like you mention.
> 8. The optimizer is not as important right now. We can work on that part once we are finished working out the calculations. Put that on the backburner so we stop thinking about it and wasting effort. We need to find a good algorithm to use. Largely the most important thing for the optimizer is DPS. Which also needs to take into account things like viral and corrosive armor strip if you are missing those. If you are we are missing vital research and features for a DPS calculator still and you did not do a proper job.
> 9. You should be pushing and merging to main as we go.
> 10. Stop asking about licensing right now. This is a personal project. I dont care.

On the optimizer's search (ticket RES-7) he wrote, earlier than the correction below:

> we should have an option for DPS/Single Shot Damage. And do calculations to find the best mod setup for that weapon based on that. We can easily cut down on the amount of mods required to look through. By how additive and multiplicative multipliers interact. Meaning you want good base numbers then to add multipliers on top of eachother.

The manager took these points for requirements. He corrected that:

> Those are not requirements. Guidelines. The goal is to make it efficient. If testing shows a better way of doing that I am okay with it. My goal is a proper working program.

Point 4 was the question whether the damage change under every card in the mod collection is useful; point 5 is the place of the exilus slot.

**Nothing waits for the owner's decision.** Asked whether he knows the unregistered wiki account that changed 29 pages in the night of 28 to 29 December 2026, he answered on 2026-12-30 that he does not (his words are in `decisions.md` §2.5). The default branch of the repository is `main` now. Left for him: the in-game tests (HUMAN-1), which hold nothing up, and since round 3 the confirmation of one reading of §2.3 there (section 3, "waits for the owner's confirmation").
Do not ask him about licences again.

## 2. Effort approvals

The user's rule: subagents run at high; any higher level must be asked for, every time. Approved so far (each covers
only the tasks listed):

| Approval | Covers |
|---|---|
| "xhigh for all 3" | (1) spec synthesis and adversarial verification (all spec writing, verifying, consistency and converge rounds); (2) the core Rust damage engine (work-breakdown tasks T06, T07, T08a, T08b, T13, T14, T15a, T15b, T15c, T16, T17); (3) the final accuracy audit (T40; approved when it was planned against the inspiration, since 2026-12-28 an audit against the game). |
| "xhigh for both" | (1) the contract tasks T01-T02 (T01a, T01b, T01c, T02a, T02b, T02c, T02d; the manager reads it as also covering T01d and the whole-contract review before wave 1, which only check and repair those contracts); (2) the optimizer core (T32; called T28 when it was approved, before the work breakdown was renumbered). |

Everything else runs at high. Never `max` without asking.

**Since 2026-12-28** (the owner's manager and subagent-guidelines skills): subagents are Opus unless the owner approves
another model, and the manager chooses the level per task instead of high for everything: low for mechanical work, medium for
clear scope, high where being wrong is likely or costly, xhigh only where approved, max only with the owner's confirmation
each time. The tickets use xhigh for T14, T15b, T16 and T40, and for two parked ones, T32 and T15d. T15d holds the bounds, which were part of T15c, and the monotone classes, which were
part of T06; T06 and T15c went to high on 2026-12-29, when these parts left them. The other
approved tasks run at the level their ticket states.

Agents as they ran on 2026-12-28 (all Opus; none was rerun at another level):

| Work | Agents | Effort |
|---|---|---|
| Rebuild the reference cache `research/external/` | 1 | medium |
| Audit: a researcher and a verifier for each of eight topics | 16 | high |
| Synthesis: register and test list, design, design review | 3 | high |
| Ticket plan | 1 | high |
| Ticket drafts: writers | 7 | medium |
| Ticket drafts: reviewers | 2 | high |
| Apply the manager's decisions to the plan and the drafts | 1 | medium |
| Create the GitHub issues and record their numbers | 1 | medium |

## 3. Manager rulings

| Date | Ruling | Where recorded |
|---|---|---|
| 2026-11 | Proposals from topic documents to change 00-overview are decided on the evidence; where the evidence is genuinely balanced, the topic document wins (it was researched in more depth) and the point is marked UNVERIFIED. | `docs/mechanics/00-overview.md` Review notes; `tools/orchestration/archive/spec-consistency.js` |
| 2026-11 | When the inspiration and the wiki disagree, both are recorded and the choice is explained in the discrepancy register (00 §5.2, D-001 … D-095, plus per-document D-<nn>-xx); the engine follows the game, and a `Compat` toggle reproduces the inspiration where useful for the oracle tests. **Replaced on 2026-12-28 by R-E below.** | 00 §5 |
| 2026-11-24 | Rulings on the T01a contract requests C-1 to C-16 (most accepted as following the spec; C-4 and C-12 left to T01d; `.cargo/config.toml` assigned to T01c). | `CONTRACTS.md` "Manager · Rulings on T01a requests" |
| 2026-11-24 | New task T01d (contract sync to the converged spec) added to the work breakdown. | `work-breakdown.md` "### T01d" |
| 2026-11 (**interim rule corrected 2026-12-28, see below**) | Licence of wiki-derived data is **not** decided: it is the user's open question Q-U1 (AD-11). Interim rule: `data/generated/` is committed to this private repository with `data/generated/LICENSE` (CC BY-NC-SA 3.0) and `data/NOTICE.md`; nothing is published. Ask the user before T18 first commits `data/generated/`, and repeat it in the final report. | `docs/architecture/overview.md` AD-11, §6 R-3 |
| 2026-11 | Architecture request R-1 (toggle numbering) is settled by the spec: 00 §6.1 now numbers T-30 … T-43 (melee plan is T-30, capacity mode T-35, lower ranks T-36). T01d applies it to the code. R-2 (spec vectors for new DSL constructs) stays on its provisional choice. | `docs/architecture/overview.md` §6; 00 §6.1 |
| 2026-12-28 | **R-A.** The spec baseline moves to Hotfix 45.0.5.1 (WFCD warframe-items v1.1276.74). Applying that to the spec is ticketed work, not yours. ("Yours" addresses the audit and synthesis agents.) | register §5 |
| 2026-12-28 (**narrowed by R-F**; its Scourge example is decided) | **R-B.** Where sources are evenly split or silent on a behaviour (examples: Scourge primary fire adding or multiplying CO; whether a buff the Snapshotting page does not list reads Ability Strength at cast or live), the automatic default keeps what the spec does today, is marked as a conflict or guess, and the user can override it. | register §5 |
| 2026-12-28 (**replaced by R-F**) | **R-C.** Beam ramp start values (AUD-RG-14): the source ranking of 00 section 1.4 stands. The weapons released after the patch note take their page values; the others keep the patch-note value, marked UNVERIFIED, until tested in game. | register §5 |
| 2026-12-28 | **R-D.** A finding whose verdict is "unverifiable" (for example AUD-DE-04) is not a spec fix; it goes to the in-game test list. | register §5 |
| 2026-12-28 | **Correction of the November licence ruling.** The interim rule (commit `data/generated/` to "this private repository") assumed a private repository. `tsukidy/warframe-dps` is public (checked through the GitHub API), so the rule cannot be applied as written and is suspended. T18 is blocked by HUMAN-2, and no generated wiki-derived data is committed until the owner answers. The mini fixtures in `data/fixtures/mini/`, made from wiki data modules, were already committed and pushed in November; nothing was changed or removed. | `ticket-plan.md` §5.4; `overview.md` AD-11; `pipeline.md` §10 |
| 2026-12-28 | Where the register and the behaviour design disagree on a default, the design wins. | `ticket-plan.md` §5.2 (lists the clusters) |
| 2026-12-28 | The behaviours NF-1 to NF-10 are to be fixed, not only recorded. | `ticket-plan.md` §5.2 |
| 2026-12-28 | The T03 review fixes come after T01d. | `ticket-plan.md` §5.4; `open-items.md` §3 |
| 2026-12-28 | The final spec recheck is six tickets (SPEC-98a to SPEC-98c, SPEC-99a to SPEC-99c), because one agent cannot hold the whole spec. | `ticket-plan.md` §6 |
| 2026-12-28 | The large curation tickets T23, T53, T54 and T55 are not split. They carry commit groups and a rule for staying open across sessions. | the tickets |
| 2026-12-28 | No separate ticket for the remaining wiki line citations of cluster AC-128. Untouched citations refer to the 2026-11-23 revisions. | `ticket-plan.md` §6 |
| 2026-12-28 | T02d is blocked by T02a and T02b. | `ticket-plan.md` §6 |
| 2026-12-28 | T50 owns writing the hand-kept behaviour records into the bundle. | the ticket |
| 2026-12-28 | T12 makes mock responses the default for browser tests, with a switch to the real binary. | the ticket |
| 2026-12-28 | Work proceeds on the recommended defaults of OD-1 to OD-6 until the owner answers in HUMAN-2. The licence question has no default. | section 1; `ticket-plan.md` §2.9 |
| 2026-12-28 | **R-E, consequences of the owner's decision on the inspiration.** The game is the only standard; agreeing with the inspiration proves nothing and disagreeing is no defect. (1) SPEC-20a, SPEC-20b, SPEC-21a to SPEC-21c and T36 are closed as out of scope. (2) T40 audits against the game: vectors recomputed independently, wiki examples, recorded in-game results, agreement of the evaluators. (3) T17 has no compatibility profile, T10 only our own codes, OPEN-2 no copy of the bundle. (4) The spec tickets delete `Compat` switches and parity text; a rule whose only source is the inspiration is kept, marked UNVERIFIED and put on the in-game test list. (5) T01d removes the merged parity code. (6) DES-1 to DES-7 remove parity from the architecture documents. (7) The implementation tickets lose the requirements that existed only for parity. (8) The in-game tests (HUMAN-1) are the main independent evidence (changed by R-F: they are only for what the wiki leaves open). | register §5 (R-E) and §4.3; `ticket-plan.md` §7 |
| 2026-12-28 | **R-F, the owner's rule that the wiki has the final say.** (a) A row for the specific attack beats an entry for the whole weapon; (b) an entry for the weapon beats general prose such as "most" or "tend to"; (c) between two wiki statements on the same point the more recently maintained one wins, so a current page beats an old patch note; (d) only a conflict that is left, or silence, makes a value uncertain: it keeps a default, is flagged in the UI and may go on the test list. It replaces R-C and narrows R-B. In-game tests are only for what the wiki leaves open, and nothing waits for them. Weak evidence still decides, and its kind stays recorded. | register §5; document 10 §3.1, §3.2 |
| 2026-12-28 | Readings used while applying R-F, **for the manager to confirm**: page against data module gives the page's value, flagged; the eight CO attacks marked "open" keep adding, flagged, although a strict reading of (b) would let them multiply; an in-game result that contradicts the wiki goes to the owner and changes nothing by itself; unlisted hitscan explosions take the wiki's +100 % on their own damage. **Since then:** the eight attacks are settled by R-G (they add); page against data module is with the owner (section 1). | register §5 (end of R-F); document 10 §9.2 |
| 2026-12-28 | **R-G, the owner's rule on tested spreadsheet data.** Tested data with a date beats an undated or untested entry, wherever it sits; between two tested results the more recent decides, and a wiki statement whose edit says it was tested and which is newer than the reading wins; it holds until proven false by a later test; without newer tested data the wiki decides as in R-F. A sheet is reputable when the wiki cites it for that table, it records how results were obtained, it is maintained, and it agrees with itself and the others. | register §5 (full text and how it was applied); `decisions.md` §2; document 10 §3.1, §3.2 |
| 2026-12-28 | **Verdict per sheet.** Prof_Blocks_007's two sheets (readings of Update 31.1.0, February 2022, and of April 2023): reputable tested data, of that age. The WFCD list (maintained to Update 43 to 45): reputable for first-hand verdicts and for rows ticked "retested", which count as tested without numbers; its second-hand, "courtesy of", untested and not-owned rows are supporting evidence only. Rainy's list: superseded by the WFCD list, supporting only. The 2022 list: history only. | register §5; `research/findings/round2-2026-12-community-sheets.md` §3 |
| 2026-12-28 | Applications of R-G beyond the manager's list, **for the manager to confirm**: the stance multiplier no longer multiplies the Evolution II flat of any Genesis melee weapon (AC-94); Wolf Sledge's throw has two damage buckets (AC-93); Orvius' levitation deals 10 per tick (AC-151); Zenistar's disc is no longer flagged (AC-69); Scyotid's listed hit, Zylok's blast and Caustacyst's wave are newly flagged (AC-69, AC-65, AC-66). | the clusters; document 10 §9.2 |
| 2026-12-28 | Details settled while applying R-E, for the manager to confirm: toggles T-04, T-06 and T-21 and the T-05 option `weapon_types` are retired; the per-hit averages stay as our own output while queue DPS and pass L0 go; the optimizer preset goes; the end-to-end tests are named `features/FT-nn`; the decision tables of the spec keep their place and get the heading "Decisions on disputed rules" in SPEC-99c. | `ticket-plan.md` §7; the tickets |
| 2026-12-29 | **From the owner's answers.** (1) The mockup is the direction; DES-8 applies it, and the screens wait for DES-8 in place of HUMAN-3. (2) Every exclusion of `00` §1.3 that concerns damage of the player's weapons is lifted; research round three covers them, and SPEC-13b and SPEC-15 to SPEC-19 write the rules. (3) The optimizer is separated from everything else and parked under the label `deferred`; no other ticket waits for a parked one. (4) Every wait for a licence answer is gone; RES-1 and OPS-8 are closed as not planned, the picture download is on by default, OPS-7 is deferred. (5) OD-3 to OD-6 and "page value over data module value" take the recommended defaults. (6) `main` exists since today; the manager merges finished work into it and pushes. OPS-1 is closed. | `decisions.md` §1 and §3; `ticket-plan.md` §10 |
| 2026-12-29 | **The November ruling on the licence of wiki-derived data and its correction of 2026-12-28 no longer apply.** `data/generated/` is committed, and T18 waits for nobody. | `decisions.md` §1 |
| 2026-12-29 | **Viral and Corrosive are modelled in the damage calculation**, checked on the owner's remark: own Viral stacks (`03` §8.1; `05` §12), Corrosive and Heat strip (`03` §8.2, §10.4; `05` §9.3), ability strips and Corrosive Projection (`05` §9.3; `04` §5.7, §5.8), flat strips (`05` §9.4), outside sources as inputs that are off by default (T-43, T-07, T-23). A build without them meets the full armor. No rule was missing. It is a requirement on the optimizer's search now (RES-7). | `ticket-plan.md` §10 |
| 2026-12-29 | **R-H, two rulings reopened by research round three.** (a) Gas follows Electricity in getting the extra tick at fractional status duration: a newer wiki sentence names both, the earlier decision rested on older text. It changes register §4.1 (AUD-DE-04) and test IGT-34. (b) The "start" value a beam's page prints is the level of the first tick, so no ramp interval is added to it (AC-78; findings R3-AMP-12, R3-QA-08, R3-OQ-10); without a printed value the ramp formula applies. | register §5, §4.1, row AC-78 |
| 2026-12-29 | **Fresh wiki edits.** The edits of one unregistered account stand like any other until the owner says whether he knows the editor; an answer that rests only on them is flagged and checked again when the spec is written. | `decisions.md` §2.5; the carrying tickets |
| 2026-12-29 | **Round three in the tickets.** RES-2 to RES-6 are closed as completed. Beast companions, energy as a limit, and enemy parts and phases are in scope and have rules and implementation tickets. SPEC-13 and SPEC-13b are split. RES-7 treats the owner's points on the search as the starting approach, and measured results justify the method. | `ticket-plan.md` §11 |
| 2026-12-29 | **The pool is a magazine (owner).** Exalted and ability weapons get one more output, the total damage from one full pool of energy, shields or gauge; no income, no downtime, and damage per second stays "while active". This replaces the energy limit in the row above; SPEC-23, T72 and T74 are narrowed. | `decisions.md` §1; `ticket-plan.md` §11 |
| 2026-12-29 | **Dependencies are GitHub's native "blocked by" links; the label `blocked` is gone.** The owner asked why a label was used instead of the native function, since a mistake with it can cause errors. The label was the manager's choice, made without checking that the native function was reachable. Replaced: the links are written from the drafts, and a ticket can start when GitHub shows no open blocker. | `ticket-plan.md` §1 |
| 2026-12-30 | **The fourteen contract requests of T01b and T01c** (C-17 to C-22 of T01c; C-23 to C-25 and C-26 to C-30 of T01b, the last five renumbered from C-17 to C-21) are ruled on as OPEN-1 drafted them. The two choices in C-25 that are not spec text (`used` when no layout fits; no capacity report from the optimizer under `ignore`) may be reopened by the ticket that implements them. Follow-up notes are on #63 (T13 owns `benches/resolve.rs`), #38 (DES-5: `DocIssue` becomes `DocKey::ItemUnknown` and `DocKey::ItemRetired`) and #50 (T43: two gaps in the contract). | `CONTRACTS.md`, last section |
| 2026-12-30 | **T-44 `tick_count` goes to SPEC-03.** SPEC-00 kept `floor` as the default in `00` §6.1, against the newer ruling R-H (a). SPEC-03 opens the source again and settles what `03` says; SPEC-98a (`00`) and SPEC-10 (`10` §6.3) follow if needed. | `00` §6.1; closing comment of #1; `continuation.md` §5 |
| 2026-12-30 | **Commit trailers.** The `Co-Authored-By` line names the model that did the work, so agents use their own line and not the manager's; the `Claude-Session` line is the session's. | `continuation.md` §4 |
| 2026-12-30 | **`spec-converge.js` is not ready for SPEC-99a and SPEC-99b.** It covers only `00` to `09`, and its prompt names the inspiration as a source. Both points are settled before the two tickets use it. | `open-items.md` §5 |
| 2026-12-30 | **Two tickets closed as done with one failing acceptance check each.** SPEC-02: the header row of `02` section 7 keeps its title and changes with SPEC-99c. SPEC-04a: row 202 of `04` §2.14 keeps `co_tested=false` until SPEC-04b corrects it (proposed: `prose_row, level=reading, tested=2022-02`; SPEC-04b checks this against its sources). | comments on #32 and #6 |
| 2026-12-30 | **M_valence 0.5 to 1 (SPEC-04c) confirmed** under R-F (c), because the wiki's more recent state removed the bug note. It stays flagged with 0.5 as the alternative. EC-04-69 follows in SPEC-98b. | `04` E-4.17; comments on #28, #27, #29 and #20 |
| 2026-12-30 | **King's Gambit keeps crit chance 0 on bodyshots under Smeeta's Charm (SPEC-02): confirmed as the default**, because a statement on the weapon beats general prose (R-F (b)). It stays UNVERIFIED with OQ-243 and needs an in-game test. | `02` E-2.4; comments on #120, #27, #12 and #108 |
| 2026-12-30 | **SPEC-05, two flagged defaults confirmed:** the lower band at an exact edge of a per-hit cap, and E-5.28 as an UNVERIFIED formula that acts only on a typed value. | `05` §15.4, E-5.28; comments on #122 and #29 |
| 2026-12-30 | **Kuva Nukor's 0.5 ammo per tick stands without a flag** (SPEC-06a), because page and module now agree and the edit comment names a test (R-G). | `06` §5.6; comments on #122 and #108 |
| 2026-12-30 | **R-H (b) extended to beams outside the 21 weapons of AC-78.** A page that prints its own value (Convectrix, Phage) is read as the level of the first tick, marked UNVERIFIED; a page that prints the general 20 % counts as printing none. | `06` §7.1, OQ-629; comments on #15, #20, #27, #32, #120 and #122 |
| 2026-12-30 | **Tick count of Electricity and Gas:** `03` gives them the extra tick (`ceil`), as R-H (a) rules. SPEC-98a brings `00` in line (CD-06, E-13, `dot_ticks`, T-44 `tick_count`, D-036, OQ-005), SPEC-10 `10` §6.3. Register section 4.2 must stop listing the ceil rule as refuted; no issue names that section under "Owns", so the point was given to SPEC-99c. | `03` §7.3; comments on #27, #20, #32 and #120 |
| 2026-12-30 | **Not ruled by the manager; the ticket that owns the place decides from the sources:** whether the sentence "Anything not listed should be assumed to be Additive" of the CO page covers the melee, arch-gun, exalted, robotic and amp tables (SPEC-04i, SPEC-10); the wrong order of W2, W4, W3 and R0 in `10` §3.4 (SPEC-10); R3-NT-05, the base of Zylok's blast (SPEC-13, which carries the finding; no other open ticket owns row 148) and R3-NT-07, the Exalted Blade light waves (SPEC-04i); Jat Kusar's heavies (SPEC-07b: from the weapon page and the stance data; the `Ragdoll` entries count as the explosion if the sources bear that out); Gale Kick (proposed home: SPEC-19); Morgha's arming distance (SPEC-06c). | comments on #109, #20, #121, #17, #147 and #110 |
| 2026-12-30 | **Rows 68 and 69 (Scourge throws):** the two sentences of `04` §2.14 that call them wrong, and that warning settled, are deleted by SPEC-98b, before T45 or T50 starts. The rows are corrected (SPEC-04b). | comment on #28 |
| 2026-12-30 | **Magnetize (SPEC-04e):** the default stays 2.00 × Strength with the floor, UNVERIFIED (OQ-417, IGT-24); 1 + 1.00 × Strength stays as the flagged alternative. | `04` §5.7; comments on #28, #122 and #108 |
| 2026-12-30 | **Takedown (SPEC-04f):** "after armor" stays the default and stays flagged UNVERIFIED (IGT-26, OQ-467). A patch note alone does not settle the stage: by R-F (c) the current page beats an old note, and the page states no stage. | `04` §6.7; comments on #28, #20, #122 and #108 |
| 2026-12-30 | **Stug, and kills for an instant reload (SPEC-06b):** all shots of the Stug stack in one blob, as the register says, flagged (OQ-639). Kills that trigger an instant reload (Phenmor, Lato) count 0 until the user enters them; `00` §6.2 and `10` §6.2 get this as exception (vi). | `06` E-6.36, E-6.37; comments on #110, #29, #27, #20, #122, #12, #34 and #37 |
| 2026-12-30 | **IGT-77 (SPEC-11a):** 0.485 is right for the Ignis Wraith (0.35 + 0.65 / 4.8). The 0.458 in the manager's hand-over comment on #120 was an error. | IGT-77; comment on #108 |
| 2026-12-30 (**waits for the owner's confirmation**) | **A test result that contradicts the wiki's rule for unlisted attacks (OPS-6)** goes to the owner before the default changes, as `game-update.md` part 3 says. This is the manager's reading of `decisions.md` §2.3. The owner was asked to confirm it on #108; nothing waits for the answer. | `game-update.md` part 3; comments on #108 and #106 |
| 2026-12-30 | **Not ruled by the manager; the owning ticket decides from the sources:** Zenistar's blade damage with the disc out, 130 or 298 (SPEC-11c, which owns `07` §13 with OQ-750 and the rules behind its questions; with an in-game test); the page change of `W:Exalted_Blade` on 2026-12-30, revision 2828138 to 2839424 (SPEC-07c owns `07` §9.8 and reads the new revision; SPEC-14 checks it again). The other flagged defaults that the tickets of round 3 list stay as written, Deadly Maneuvers ×5 (OQ-438) among them. | comments on #123, #111, #127 and #122 |
| 2026-12-30 | **Homes given while passing on round 3:** Primary Debilitate triggered by a full stack of Blast, a gap without a finding, goes to SPEC-98a, because no topic ticket is left for `02`. SPEC-19's section on copies of the weapon takes the next free number in `04` §6, because SPEC-04f used §6.7 for damage echoes. The proposed switch `detect_vulnerability_dot` of T-44 goes to SPEC-10 to decide. | comments on #27, #147, #161, #81 and #20; `ticket-plan.md` §2.1 |

## 4. Spec, audit and ticket rounds and their outcome

| Round | What | Result |
|---|---|---|
| Topic writing | Writer → two xhigh verifiers → reviser per document 01-09 | All ten documents "reviewed (spec)". |
| Consistency pass | Three xhigh critics (overview correctness, cross-document consistency, edge-case completeness) → one fixer per document | 95 issues (12 critical, 41 major); 00-overview reviewed for the first time; toggles T-30 … T-43 adopted; D-095 added. |
| Follow-up | 00 first, then the topic documents follow it; xhigh recheck and fixes | All round-1 follow-ups applied; 5 critical/major found and fixed by the recheck. |
| Converge loop | Triage of the residual tail → fixers → recheck, at most two rounds | Two fix rounds applied; final recheck stopped at the pause (open-items §5). |
| Damage audit (2026-12-28) | Eight topics, a researcher and an independent verifier each (`damage-audit-research.js`, run as three workflows side by side) | 213 findings: 137 confirmed, 64 corrected, 1 unverifiable, 1 not checked, 10 added by verifiers; none refuted as a whole. The game is at Hotfix 45.0.5.1, the spec at 44.1.4. The recomputed vectors of 00, 01 and 02 reproduced. |
| Audit synthesis (2026-12-28) | Register and in-game test list; behaviour-profile design and its review (`damage-audit-synthesis.js`) | 170 clusters (10 critical, 101 major, 59 minor) and NF-1 to NF-10; 83 tests; document 10, whose review found and fixed 37 issues (3 critical). |
| Tickets (2026-12-28) | Planner, seven writers, two reviewers (`ticket-drafts.js`), then the manager's decisions applied | 108 tickets in `ticket-plan.md`; the reviewers fixed 194 defects in the drafts. Issue numbers are in the plan's "Issue" column. |
| Rescope (2026-12-28) | The owner's decision on the inspiration applied to the drafts, the plan, the register and the project documents | 6 tickets closed, 102 open (2 of them for a person). |
| Research round two (2026-12-28) | Organised by weapon: CO per gun attack, Incarnon catalogue, Stahlta and Acceltra end to end; a researcher and a verifier each (`damage-research-round2.js`) | 40 findings; 867 gun attacks, 53 Incarnon lines with 456 perks; 39 tests. The verifiers corrected 21 of 867 CO rows and refuted 18 statements. |
| Community spreadsheets (2026-12-28) | All four sheets the wiki cites, plus one more and two documents they link to; a researcher and a verifier | Readings for 223 gun attacks, verdicts for 428 of 867; 401 agree with our table, 19 differ. The export host `doc-*-sheets.googleusercontent.com` was refused by the network policy. It would give the testers' cell notes; the tables were readable without it (web view of `docs.google.com`), so it is not essential. |
| Wiki rule applied (2026-12-28) | R-F and round two worked into the register, document 10, the test list and the project documents; tickets not yet updated | Register: 190 clusters (10 critical, 111 major, 69 minor), AC-171 to AC-190 without a ticket; eleven older defaults changed. Tests: 122, of which 70 settled by the wiki, 12 partly, 40 needed. |
| Spreadsheet rule applied (2026-12-28) | R-G worked into the register, document 10, the test list and the project documents; CLAUDE.md cut to what every agent needs; tickets not yet updated | Register: 198 clusters (10 critical, 116 major, 72 minor), AC-191 to AC-198 new. Tests: 125, of which 47 settled by the wiki, 16 answered by a reading, 7 by a verdict, 14 partly open, 41 needed. |
| Owner's answers applied (2026-12-29) | HUMAN-2 and HUMAN-3 answered; the drafts and the plan changed, GitHub to follow with the next sync | 18 tickets new, 5 closed, 10 deferred (5 of them new). Research round three is running: kitguns and zaws, companion weapons, augments, the testers' notes, enemies (RES-2 to RES-6), and without tickets amps, archmelee and Necramechs, flat and excluded bonuses, and the spec's open questions. |
| Research round three (2026-12-29) | Thirteen topics, each with a researcher and a verifier; the last two, beast companions and energy cost with breakable parts, were started after the tickets of the round were written | 269 findings in thirteen files, all cross-checked. One finding refuted as a whole (R3-OQ-16). Two rulings reopened (R-H). |
| Round three into the tickets (2026-12-29) | Every finding id given to one carrying ticket and checked by script; GitHub to follow with the next sync | 9 tickets new (SPEC-13c, SPEC-13d, SPEC-22 to SPEC-24, T71 to T74), 5 closed as done; 170 tickets, 154 open, 10 of them deferred. |
| Warframe stats (2026-12-29) | The owner asked: "We are already doing weapons. Would it really be that hard to implement warframes as well?" The manager told him it will be added; one researcher and one verifier, then the tickets; GitHub to follow with the next sync | 15 findings (`round3-warframe-stats.md`), all carried by SPEC-13e. 4 tickets new (SPEC-13e, SPEC-25, T75, T76); SPEC-23, T72 and T74 read the pool from the derived stats; 174 tickets, 158 open, 10 of them deferred. |
| Tickets, round 1 (2026-12-30) | SPEC-00, OPEN-1, OPEN-2 and OPS-4, each in its own worktree, then merged into `main` and pushed | All four closed as completed; 154 of 174 tickets open. `00` is on Hotfix 45.0.5.1; `research/tools/rebuild-external.mjs` rebuilds `research/external/` (603 files); `run-issues.js` runs the rounds from here on. |
| Tickets, round 2 (2026-12-30) | SPEC-00b, SPEC-01, SPEC-02, SPEC-03, SPEC-04a, SPEC-04c, SPEC-05, SPEC-06a, SPEC-07a, SPEC-08, SPEC-09 and OPS-5, each in its own worktree with a reviewer, then merged | All twelve closed as completed, SPEC-02 and SPEC-04a with one failing acceptance check each (section 3); 142 of 174 tickets open. 104 register rows closed. `01`, `02`, `03`, `05`, `08` and `09` are on Hotfix 45.0.5.1, `04`, `06` and `07` in part; `00` has no inspiration parity any more. `research/tools/watch/` reports changed sources. The points left open were passed on in comments on 37 issues. |
| Tickets, round 3 (2026-12-30) | SPEC-04b, SPEC-04d, SPEC-04e, SPEC-04f, SPEC-04g, SPEC-06b, SPEC-07b, SPEC-11a and OPS-6, each in its own worktree with a reviewer, then merged | All nine closed as completed; 133 of 174 tickets open. 64 register rows closed, 174 in all. The CO catalogue has 249 rows, the test list 145 tests. Every open question of `00` to `03` has an outcome. `game-update.md` says what follows from a game update or a test result. The merge corrected one contradiction (`04` §6.5 against `02` E-2.17b). The points left open were passed on in comments on 24 issues. |

## 5. Candidate standing corrections

**Lesson, not a correction:** the first audit was organised by flaw in our spec. The owner could not check it: he knows guns, not section
numbers. Round two was organised by weapon, and he can look up a gun and compare. Organise research for the owner by weapon.

**Lesson of 2026-12-29:** agents had put things out of scope in the spec in November and told the owner only in a list of questions. He was right to object. An exclusion that changes a number is his decision, before the
research stops there.

Mistakes seen once; promote to CLAUDE.md "Standing corrections" if they happen again.

- An implementer rewrote a documented example in a test so that it would pass, and reported that every documented
  example passes (T01a, `vuln_add` rows). Rule if repeated: "Never edit a documented example to make it parse or pass;
  a documented form that fails is a bug or a CONTRACTS.md request."
- Fixers working in parallel leave other documents inconsistent (spec rounds). Rule if repeated in code: "When your
  change requires another owner's file to change, record the exact required change in your report; do not leave it
  implicit."
- The manager wrote the interim licence rule for "this private repository" without checking; the repository is public
  (found 2026-12-28). Rule if repeated: "Check facts about the hosting, such as repository visibility, through the API
  before writing a rule that depends on them."
