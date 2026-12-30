# Research (unfinished findings)

Everything in this directory is work in progress and may be wrong. Finished, cross-checked material moves to `docs/`.

- `findings/` — one file per topic. First line: `Status: draft | cross-checked | superseded`. Cite sources inline. The eight `audit-2026-12-<topic>.md` files are the damage-calculation audit of 2026-12-28; `docs/mechanics/audit-2026-12-register.md` merges them.
- `test-cases/` — builds with expected results. `user-example-furis.json` is the build from the warframe-damage.com link the project was started from (decoded from its `?p=` parameter). `in-game-tests-2026-12.md` lists 83 tests to run in the game (no results yet).
- `external/` — gitignored third-party references: wiki pages and data modules, the WFCD package, DE's Public Export and the community spreadsheets, all under `cache/`. A fresh container does not have it; `node research/tools/rebuild-external.mjs` fetches it. Its `inspiration/` folder, where it still exists, is no reference for this project.
- `tools/` — the script that rebuilds `external/`, and the manifest that pins each file. See [`tools/README.md`](tools/README.md).
