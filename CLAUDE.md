# warframe-dps

A local Warframe DPS calculator with an automated build optimizer. Rust backend (calculation engine, optimizer, local HTTP server); browser frontend served by that server. Goal: match or exceed the feature set of warframe-damage.com, with damage numbers as close to the game as research allows.

## Layout

- `docs/` — finished, reviewed documentation. Treat it as the source of truth.
  - `docs/mechanics/` — the damage-calculation spec. Code must follow it; if code and spec disagree, one of them is a bug.
    - `audit-2026-12-register.md`: open problems in the spec (the game is one major update ahead of it). **Before implementing or editing a spec section, read that section's rows in the register's index (§3)**; a section with an open row must not be implemented as written.
    - `10-behaviour-profiles-and-overrides.md`: design for effects that differ per weapon or attack.
  - `docs/architecture/` — crate layout, data model, API, frontend design.
  - `docs/data/` — where game data comes from and how it is built.
  - `docs/project/` — project management. `continuation.md`: how to resume as the manager (read it first when resuming the project); `manager-log.md`: user decisions, approved effort levels, manager rulings; `ticket-plan.md`: all remaining work as tickets, with order and issue numbers.
- `tools/orchestration/` — the workflow scripts the manager uses to run agents.
- `research/` — unfinished findings. Anything here may be wrong. Promote to `docs/` only after it has been cross-checked.
  - `research/findings/` — one Markdown file per topic, each starting with a `Status:` line (draft / cross-checked / superseded). `audit-2026-12-<topic>.md` hold the evidence behind the register.
  - `research/test-cases/` — builds with known expected results, used for golden tests; `in-game-tests-2026-12.md` lists the tests to run in the game.
  - `research/external/` — third-party reference material (gitignored, never commit it); it exists only in the container that fetched it (see `docs/project/continuation.md` §4 to rebuild it). `inspiration/min.pretty.js` is the prettified warframe-damage.com bundle v5.07 of 2026-12-28 (sha256 `fcd11c4d…`): all of its data, simulation and optimizer code. `JS L` references without a version point at the older November bundle and are stale: find the code by name, and cite new ones as `JS(v5.07) L<a>-<b>`.

## Decisions (from the user)

- Delivery: a local web app. One Rust binary (Axum) serves the API and the built frontend on localhost and opens the browser. No Tauri.
- Language: English only, but every UI string goes through an i18n layer so languages can be added later as data.
- The optimizer runs locally in Rust and may take a while; use all CPU cores.
- Effects that apply differently per weapon (such as Condition Overload or Primary Compression) get behaviour settings per attack that the user can override in the UI, resolved automatically where possible. Design: `docs/mechanics/10-behaviour-profiles-and-overrides.md`.
- Server-only features of the inspiration (monthly top-20 usage chart, donations, Telegram) are out of scope.

## Conventions

- Cite a source for every damage-mechanic claim: a wiki.warframe.com page, a line range in `research/external/inspiration/min.pretty.js`, a patch note, or a test. Mark anything unsourced as `UNVERIFIED`.
- When the inspiration and the wiki disagree, record both and the reason for the choice in the relevant `docs/mechanics/` file; do not silently pick one.
- Game data is built from open sources (WFCD warframe-items, DE Public Export, wiki.warframe.com data modules). The inspiration bundle is a reference and a test oracle, not a data source to copy.
- Rust: stable toolchain, `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` must pass before a commit.

## Standing corrections

Mistakes that have happened more than once, and the rule that prevents them. Read these before working; the manager adds to this list.

(none yet)
