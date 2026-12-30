# Rebuilding `research/external/`

`research/external/` holds the third-party material that the spec and the findings cite. It is gitignored and never committed, so a fresh
container or a git worktree does not have it. `rebuild-external.mjs` fetches it again; `manifest.json` records each file's size, sha256 and source.

It serves people and agents who check sources. The data pipeline does not use it: `wfd-datagen` pins and fetches its own inputs in its own
cache (`docs/data/pipeline.md` §3).

## Use

Node 20.18.1 or newer; run from the repository root.

```sh
npm --prefix research/tools ci
node research/tools/rebuild-external.mjs            # fetch what is missing
node research/tools/rebuild-external.mjs --check    # compare with the manifest, download nothing
node research/tools/rebuild-external.mjs --update   # pin the current revisions and rewrite the manifest
```

| Option | Meaning |
|---|---|
| `--target <dir>` | the directory to fill or check; default `research/external` of the checkout that the script is in |
| `--only <source>` | one of `modules`, `wiki`, `wfcd`, `public-export`, `sheets` |

A full rebuild takes about five minutes and 130 MB, because each host gets at most two requests per second. An interrupted run can be
repeated: files that match the manifest are skipped.

| Exit code | Meaning |
|---|---|
| 0 | success; there may be warnings |
| 1 | `--check`: a file is missing or differs |
| 2 | wrong command line |
| 3 | a file in the target differs from the manifest; the run stopped before it downloaded or replaced anything |
| 4 | a download failed, or its content is not what the manifest expects |

After exit code 3, delete the named file and run again, or keep your copy under another name.

## What it holds

| Path under `research/external/` | Source | Pinned by |
|---|---|---|
| `cache/wiki/<Page>.wiki` | every page that a `` `W:<Page>` `` citation in `docs/mechanics/` names | revision id |
| `cache/wiki-modules/raw/Module_<name>.lua` | the wiki's Lua data modules listed in `sources.json` | revision id |
| `cache/wfcd/` | npm package `@wfcd/items` (repository `WFCD/warframe-items`); the data is in `data/json/` | version and integrity hash |
| `cache/public-export/` | DE's Public Export: the index, and the files it lists in `manifests/` | nothing: date and hash only |
| `cache/sheets/xlsx/<id>.xlsx` | the five community spreadsheets of `research/findings/round2-2026-12-sheet-notes.md` §2 | nothing: date, file hash and a hash of the cell values |

- **File names of wiki pages.** Space is `_`, `/` is `__`, `'` is `%27`, `&` is `%26`. In module names `/` is `_`.
- **Older revisions.** `<Page>@<revision>.wiki` and `Module_<name>@<revision>.lua` are older revisions that a finding cites.
- **Names in citations.** `wiki` at the top of the manifest lists cited names that redirect to another page (the file has the name of the
  target), names that lead to no page, and placeholders such as `<Page>`.
- **Line numbers.** The manifest was first written on 2026-12-30 from the revisions of that day, because the copies that the audits
  had read were gone. A line number in an older citation can therefore be off; search for the quoted text, or fetch the revision the citation names.

## Sources without versions

For the Public Export and the spreadsheets, a missing file, a difference from the manifest or a refused host is a warning, and the exit code
stays 0. A copy that is already there is kept.

- **Spreadsheets always warn after a fresh download.** Google orders the contents of the file differently in every export, so two
  downloads of an unchanged sheet have different hashes. The field
  `cells` in the manifest is a hash of the cell values; `--update` writes it, and [`watch/watch.mjs`](watch/README.md) compares it to tell
  whether a sheet changed.
- **Public Export.** The index comes from `content.warframe.com`, as in `docs/data/pipeline.md` §3.2, not from `origin.warframe.com`. When DE publishes
  a new export, files already in the target stay as they are; delete `cache/public-export/` to get a complete new set.

## Updating

`--update` reads the citations in `docs/mechanics/` and the lists in `sources.json`, fetches the current revisions, **replaces** files in the
target that differ, and rewrites `manifest.json`. Run it when the spec cites a new page or you want newer revisions, and commit the
manifest. If it is interrupted, run it again; the manifest is written last.

Edit `sources.json` first to add a module, an older revision or a spreadsheet, or to move to another WFCD version.
