# warframe-dps

A local Warframe DPS calculator with an automated build optimizer. Rust backend (calculation engine, optimizer, local HTTP server); browser frontend served by that server. Goal: damage numbers as close to the game as research allows, and a clear interface of our own. The site warframe-damage.com ("the inspiration") was the starting point; it is not a standard.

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
    - **To look up one weapon**: `round2-2026-12-co-per-attack.md` (Condition Overload, one row per gun attack), `round2-2026-12-incarnon-catalogue.md` (every Incarnon weapon, form and perk), `round2-2026-12-case-studies.md` (Stahlta and Acceltra worked end to end).
  - `research/test-cases/` — builds with known expected results, used for golden tests; `in-game-tests-2026-12.md` lists the in-game tests and which of them the wiki already settles.
  - `research/external/` — third-party reference material: wiki pages and data modules, WFCD, Public Export (gitignored, never commit it). It exists only in the container that fetched it; `docs/project/continuation.md` §4 says how to rebuild it. `JS L` and `I:` citations in the spec point at the inspiration's code and are kept as history only.

## Decisions (from the user)

- Delivery: a local web app. One Rust binary (Axum) serves the API and the built frontend on localhost and opens the browser. No Tauri.
- Language: English only, but every UI string goes through an i18n layer so languages can be added later as data.
- The optimizer runs locally in Rust and may take a while; use all CPU cores.
- Effects that apply differently per weapon (such as Condition Overload or Primary Compression) get behaviour settings per attack that the user can override in the UI, resolved automatically where possible. Design: `docs/mechanics/10-behaviour-profiles-and-overrides.md`.
- The wiki (wiki.warframe.com) has the final say on every game rule and number (2026-12-28). A value is uncertain, and flagged in the UI, only where the wiki is silent or contradicts itself; how to read a contradiction is ruling R-F, section 5 of the register.
- Inspiration parity is out of scope (2026-12-28): what matters is that our calculations are correct. No compatibility mode, no comparison with its results, no import of its links; the owner will adjust the UI.
- Server-only features (monthly top-20 usage chart, donations, Telegram) are out of scope.

## Conventions

- Cite a source for every damage-mechanic claim: a wiki.warframe.com page, a wiki data module, a patch note, or a test in the game. Mark anything unsourced as `UNVERIFIED`.
- Source order: current wiki page or data module (read by R-F), older patch note, in-game test for what the wiki leaves open, our own inference; the inspiration is no source, its notes (`research/findings/inspiration-*.md`) are background.
- Keep the kind of evidence beside each value, record both sides of a contradiction in the relevant `docs/mechanics/` file, and never override a wiki entry because its evidence looks weak.
- Game data is built from open sources (WFCD warframe-items, DE Public Export, wiki.warframe.com data modules). No other calculator is a data source.
- Rust: stable toolchain, `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` must pass before a commit.

## Standing corrections

Mistakes that have happened more than once, and the rule that prevents them. Read these before working; the manager adds to this list.

(none yet)
