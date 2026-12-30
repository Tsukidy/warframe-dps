Status: living (project management; written 2026-12-30 by ticket OPS-6)

# When the game changes, or a test result arrives

The manager runs these procedures and gives the edits to agents as tickets. Commands run from the repository root.
Which source wins is always [`decisions.md`](decisions.md) §2.

An installed copy refreshes its data by itself ([`pipeline.md`](../data/pipeline.md) §9.2). Rules, effect records and behaviour records are part of the
program: a change to one of them reaches the user only with a release.

**Not built yet.** A step below that names one of these is skipped until its ticket is closed:

| Tool | Ticket | Until then |
|---|---|---|
| `wfd-datagen fetch`; `build`, `diff`; `data/sources.lock.toml`, `data/generated/` | T05 (#52), T18 (#74) | No generated data exists. Read values from the wiki's module. |
| `wfd-datagen check`, `curate`; `cargo xtask effect-smoke` | T19 (#75) | Name the record that is needed in the closing comment. |
| `data/curated/behaviour/`, its lists of stale records and old known bugs | T49 (#88) | Keep the entry in document [`10`](../mechanics/10-behaviour-profiles-and-overrides.md) §3.3 or §3.4, and go through §3.3 by hand. |
| `cargo xtask spec-vectors`; `cargo xtask accuracy-audit`, `research/test-cases/ingame/` | T09 (#57); T40 (#106) | Recompute each new or changed vector with python3. |
| `cargo xtask dist`; the release | T39 (#105), OPS-7 (#141, deferred) | Merging into `main` is the end. |
| Weekly run of the report | OPS-2 (#138) first | Run it by hand. |

## 1. A new version of the game

**Look** before each phase, before a release and after each mainline update.

1. **Run the report.** `npm --prefix research/tools ci`, then `node research/tools/watch/watch.mjs`. Exit code 0: nothing changed, stop. 10: something changed. 4: a
   source was not reached; use the changes it lists, and run it again before step 7. [Its README](../../research/tools/watch/README.md) explains the output. Not everything is in it:
   - rules that cite a source only through a finding: when a data module changed, also run `grep -n 'DS:wiki' docs/mechanics/*.md`;
   - "Cited names without an entry in the manifest" are not compared. Open the history of those that the patch notes touch. A citation of `X/data`, `M:Weapons` or `D:<weapon>` can name a section too many.
2. **Read the patch notes** of every version it lists, in full, on the wiki's update page (now `https://wiki.warframe.com/w/Update_45:_Tau?action=raw`).
   For a mainline update the manager runs a researcher and a verifier, with the changed pages and modules of step 1 as `pages`, and commits the file they write:

   ```text
   Workflow({ scriptPath: "<repo>/tools/orchestration/game-update-audit.js", args: { from: "<version in 00 §1.1>", to: "<new version>",
     date: "<today>", pages: ["W:Riven Mods", "Module:Mods/data"], output: "research/findings/game-changes-<date>.md" } })
   ```

   For a hotfix with a few relevant lines one agent writes the file by hand: one line per change, "no effect on our numbers" included, with the reason.
3. **Sort by effect, not by item**; one line of a patch note can have two kinds. Take values from the data module, because a patch note can misprint them.

   | Kind | What to do | Who decides |
   |---|---|---|
   | no effect | the line in the findings file | the agent |
   | data only: a number from a module, the rule stays | steps 4 (old numbers in the spec) and 5 | the agent |
   | a rule: how a number enters, a condition, a cap, a fixed bug (`10` §3.3) | steps 4 to 6 | the sources; the manager where they are silent |
   | a new item that existing rules cover | a record, `pipeline.md` §6.3; check that it is released, since WFCD also holds unreleased copies | the agent |
   | a new system: weapon class, damage type, screen | a ticket of its own; the release notes say that it is missing | the manager; the owner before anything that changes weapon damage is left out (`decisions.md` §3) |

4. **Spec first.** Find every place: `grep -rn '<name>' docs/mechanics data/curated`. `00` §7.2 names the owning document; read the section's rows in the
   [register](../mechanics/audit-2026-12-register.md) §3 before editing. Correct rule, table and edge case. An old vector stays, with its inputs written out; a new one carries today's
   values. Give each change a cluster after the highest `AC-` number: a row in register §2, its places in §3, the counts in §1. It is closed when the spec is right.
   Move the baseline in `00` §1.1 last; that section says what to re-check before.
5. **Then data and records** (T05, T18, T19). `wfd-datagen fetch --update-lock`, `build --offline` and `diff` (`pipeline.md` §9.1); curate what the report calls `unmodelled` or `stale`
   (§6.3, §7); commit the lock file, `data/generated/` and the records together.
6. **Then code and tests.** Code changes only where no record can express the rule; a frozen interface goes through [`CONTRACTS.md`](../../CONTRACTS.md). Run
   `cargo xtask spec-vectors` (T09), the checks in [`CLAUDE.md`](../../CLAUDE.md), `cargo xtask effect-smoke` (T19) and the accuracy audit, `cargo xtask accuracy-audit --check` (T40). Never change an expected number without
   a newer source.
7. **Then the manifest.** Set the new WFCD version in `research/tools/sources.json`, run the report once more, so that no edit is pinned unread, then
   `node research/tools/rebuild-external.mjs --update`, and commit `research/tools/manifest.json`. This also pins the cited pages that had no entry
   (alone: `--update --only wiki`, which re-pins every other page too). First look at the history of those edited since the snapshot date in `00` §1.1.
8. **Release** when a rule or a record changed: at once if common builds or a whole weapon class show wrong numbers, otherwise with the next batch. Changed data alone
   needs none. The manager proposes it, the owner agrees (OPS-7).

**Example: the physical mods of Update 45** (register row AC-05). The section "IPS Mod Rework" of `W:Update_45:_Tau` gives 40 mods new values. `Module:Mods/data` confirms them, except that the
note prints Impact for four Puncture mods; WFCD also held unreleased +275 % copies, which were left out. The values are *data only*, but the second stats, such as +1 maximum
Puncture stack, touch *rules* in `03`. Findings: AUD-GC-02 and AUD-DP-04 in `research/findings/`. SPEC-01 (#2) put the values into `01` §4.9, kept seven vectors with old numbers as
formula vectors, added TV-01-40 to TV-01-44 and closed the row. Lock file, records and tests wait for T05, T18, T20 to T22 and T09. A finished program would have needed a release at once.

## 2. A changed page without a new version

1. **Run the report** as in part 1 and read each change: `node research/tools/watch/watch.mjs --diff 'W:Exalted_Blade'`. The size and the editor's comment prove nothing.
   For WFCD, compare the JSON files of the two npm versions (`npm pack @wfcd/items@<version>` in an empty directory outside the repository).
   For a spreadsheet only the report counts, which compares cell values, not formatting or notes; judge a changed cell by `decisions.md` §2.2. A warning of
   `rebuild-external.mjs --check` about a sheet that the report does not list is no change: every download has another file hash.
2. **Is it a changed rule?** Yes, if the new text gives another number, condition, exception, list of weapons, or another word for how a bonus combines (adds, multiplies). Yes, if
   it reports a test. No, if it only moves, links or rephrases. A deleted sentence is not the opposite statement: the wiki is now silent there, and the next source in
   `decisions.md` §2.3 decides.
3. **A changed rule** goes through part 1, steps 4 to 8, without a new baseline; the cluster names old and new revision. Keep the older value beside the new one. After a burst of edits, open the page's
   history again before you close the ticket (`decisions.md` §2.5).
4. **An old watched sentence** (`10` §3.5, T49) marks its record stale, and the value stays until someone looks. Rule unchanged: put the new wording into `sentence` and today's date into
   `reviewed`; the build fills in `revision`. Rule changed: also set the value, level and sources. Where the spec quotes the sentence, renew the quote and its revision there too.
   For the game text behind an effect record, `wfd-datagen curate rebind <file>` (T19) does this.
5. **Pin** as in part 1, step 7, when every change in the report is judged.

**Example: two edits of 2026-12-30.** `Module:Arcane/data` (revision 2838308 to 2839425) is cited in 49 places. The comparison shows 107 added lines, all of them the new field
`DescriptionPlain`, and nothing else: *no rule changed*. `W:Exalted_Blade` (2828138 to 2839424) lost only 121 bytes, but with them two statements that `07` §9.8 quotes: waves and slams do not scale with the combo
counter. The editor's comment says that by his testing no part of the weapon does: *possibly a changed rule*. SPEC-14 (#127) judges and pins both.

## 3. A new test result

Results stand on the "Result:" lines of [the test list](../../research/test-cases/in-game-tests-2026-12.md) or in a comment of the owner on HUMAN-1 (#108); copy a comment to the line word for word.

1. **Is it complete?** The introduction of the test list says what the line must hold. If the build, the version or the raw numbers are missing, ask, and change nothing.
2. **Compare.** Compute with python3, from the spec, what each explanation predicts for the build that was really used. Allow for the rounding of the display.
3. **What follows:**

   | The result | What to do |
   |---|---|
   | fits our default | The value stays; its evidence becomes "measured, our test" (`10` §3.2) and the flag goes. |
   | fits another explanation; our default was a guess or an older sheet result | It replaces the default. |
   | contradicts the wiki, also its rule for unlisted attacks | **Owner first** (`decisions.md` §2.3). Record both sides, change no number, and let the manager ask him. |
   | fits nothing | Keep the numbers and the default; look for a difference in the setup and ask for a repeat. |
   | a control test fails (IGT-03, T-6) | As above, and tell the manager at once: the other readings of that sheet need a fresh look. |

   A result speaks for the attack that was tested. Whether it also changes a general rule is a ruling of the manager, recorded in [`manager-log.md`](manager-log.md) §3.
4. **Work it in**, in this order:
   - the test list: "Status: **answered by our test** of" and the date, and the counts in the introduction (the first result needs a new column there);
   - the spec: rule or row with value, date, game version and test id; a vector;
   - the question: the "Settles" line names it. Mark it answered in `00` §8, the topic document and `10` §9.3. If a rule changed, add a cluster as in part 1, step 4;
   - the behaviour record: `value`, `level = "measured"`, `tested`, and the test id in `sources`;
   - the case in `research/test-cases/ingame/` with its tolerance (T40), then code only if no record can express it, and the checks of part 1, step 6.
5. **Release** as in part 1, step 8.

**Example. The result is invented; nobody has run this test.** IGT-01 asks whether the head multiplier applies to the Condition Overload part of an adding attack. Its line says: "2027-01-15, Hotfix 45.0.6.
Scourge, thrown; Serration and Galvanized Aptitude at maximum rank, 2 stacks; no buffs; level 30 target, unarmored, neutral, head ×3; two other statuses or none. Body 397 without
and 637 with statuses, head 1,192 and 1,432; five throws each, no critical hits." It is complete. Base damage is 150, so the head hit with statuses is (150 × 2.65 + 150 × 1.6) × 3 = 1,912.5 by our default and
150 × 2.65 × 3 + 150 × 1.6 = 1,432.5 if the head leaves that part out. The second fits. No page states the general rule (`00` OQ-001: "Decision, UNVERIFIED"), so the owner is not asked first. The throw gets a
record with `co_omit = {body part}`. Innodem's page says the same of that weapon, so the manager rules that all adding attacks follow, flagged `inferred`. To edit: `04` §2.4 with a vector, `00` §3.3 and §8,
`10` §3.4 and §9.3, the register, the test list. The faction half of OQ-001 stays open. Release: at once, because head hits of many weapons change.
