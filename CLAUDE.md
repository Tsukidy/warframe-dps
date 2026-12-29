# warframe-dps

A local Warframe DPS calculator with a build optimizer: a Rust backend (calculation engine, optimizer, HTTP server) and a browser
frontend that it serves. The goal is damage numbers as close to the game as research allows.

This file holds only what every agent needs. Everything else is linked.

## Where things are

- [`docs/README.md`](docs/README.md): index of the finished documentation, which is the source of truth.
- [`docs/mechanics/`](docs/mechanics/): the damage spec. Code follows it; if code and spec disagree, one of them is a bug.
- [`docs/mechanics/audit-2026-12-register.md`](docs/mechanics/audit-2026-12-register.md): the open problems in the spec, by section.
- [`docs/architecture/`](docs/architecture/): crates, data model, API, frontend, tests, work breakdown.
- [`docs/data/pipeline.md`](docs/data/pipeline.md): where the game data comes from and how it is built.
- [`docs/project/decisions.md`](docs/project/decisions.md): what the owner decided about the product, the sources and the scope.
- [`docs/project/continuation.md`](docs/project/continuation.md): how the project is run; read it first when you resume as the manager.
- [`CONTRACTS.md`](CONTRACTS.md): changes to frozen interfaces, and the rulings on them.
- [`research/`](research/): findings and test cases. Unfinished, and may be wrong; it moves to `docs/` only after a cross-check.
- `research/external/`: cached third-party material, not in git; `continuation.md` §4 says how to rebuild it.
- [`tools/orchestration/`](tools/orchestration/): the workflow scripts of the manager.

## Rules for every agent

- **Sources.** Cite one for every claim about a damage mechanic: a wiki.warframe.com page or data module, a community sheet the wiki cites, a
  patch note, or a test in the game. Mark anything without a source as `UNVERIFIED`.
- **Which source wins** is decided. Whoever writes or changes a game rule or number follows
  [`docs/project/decisions.md`](docs/project/decisions.md) section 2.
- **Open problems.** Before you implement or edit a spec section, read its rows in the register's index (§3). A section with an open row
  must not be implemented as written.
- **Before a commit**, `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test` pass on the stable toolchain.
- **Never commit** `research/external/`.
- **Converge on `main` before stopping.** No session ends with work that is uncommitted or only on a side branch: it is committed,
  merged into `main` and pushed. An agent working for a manager commits on the branch it was given and reports it; the manager
  merges that work into `main` before the session stops.

## Standing corrections

Mistakes that have happened more than once, and the rule that prevents them. Read these before working; the manager adds to this list.

(none yet)
