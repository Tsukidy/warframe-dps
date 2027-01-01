# Documentation

Finished, reviewed documentation. Unfinished findings live in `research/`.

- `mechanics/` — damage-calculation spec, one file per topic (`00` to `09`). Code follows it.
  - `10-behaviour-profiles-and-overrides.md` — design for effects that differ per weapon or attack: automatic values and user overrides.
  - `audit-2026-12-register.md` — open problems in the spec, with an index by spec document. Read a section's rows before you implement or edit it.
- `architecture/` — system design.
- `data/` — game-data sources and build pipeline.
- `project/` — living documents, not part of the reviewed set.
  - `decisions.md` — what the owner decided about the product, the sources of truth (with the source order in full) and the scope.
  - `game-update.md` — what to do for a new game version, a changed wiki page and a new in-game test result.
  - `handoff-2026-12-30.md` — what the ticket rounds of 2026-12-30 left unresolved, and who has to act.
  - `continuation.md`, `manager-log.md`, `ticket-plan.md`, `open-items.md` — how the project is run, the log, the tickets, the open items of November.

**To look up one weapon**, use the four files of research round two in `../research/findings/`. They are cross-checked findings, not specification:

- `round2-2026-12-co-per-attack.md` — Condition Overload, one row per gun attack.
- `round2-2026-12-community-sheets.md` — what the testers' spreadsheets say about the same attacks. A reading or first-hand verdict there comes first.
- `round2-2026-12-incarnon-catalogue.md` — every Incarnon weapon, form and perk.
- `round2-2026-12-case-studies.md` — Stahlta and Acceltra worked end to end.

**Research round three** (2026-12-29) has fourteen cross-checked files. Of their results only those on `00` to `03` are in the spec yet; `project/ticket-plan.md` section 11 says which ticket carries each.

- By weapon: `round3-kitgun-zaw.md`, `round3-companion-weapons.md` (robotic companions), `round3-beast-companions.md` (claws), `round3-amps.md`, `round3-archmelee-necramech.md`.
- By bonus: `round3-augments.md` (every augment and weapon-specific mod), `round3-flat-and-excluded-bonuses.md` (flat damage, decrees, copies of the weapon, damage to several enemies).
- `round3-energy-cost-and-breakable-parts.md` — what exalted and ability weapons cost, and enemy parts that break or change.
- `round3-warframe-stats.md` — warframe stats worked out from the build.
- `round3-enemies.md` — enemies without a module record, and the units of Fornax and Perita.
- `round3-sheet-notes-crosscheck.md` — the testers' cell notes, each with its place.
- `round3-open-questions-00-03.md`, `-04-06.md`, `-07-10.md` — the open questions of the spec, checked against the wiki.

The other files there are named by topic; `audit-2026-12-<topic>.md` hold the evidence behind the register. Each file starts with a `Status:` line (draft,
cross-checked or superseded).

`../research/test-cases/` holds builds with known expected results, used for golden tests, and `in-game-tests-2026-12.md`, the list of tests to run in the
game and which of them are already answered.
