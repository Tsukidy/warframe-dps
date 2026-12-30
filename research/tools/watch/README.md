# Watching the sources

`watch.mjs` tells whether the game or a source of the spec has changed since `../manifest.json` was written, and which sections of
`docs/mechanics/` and which records in `data/curated/` cite what changed. It changes nothing, and it does not judge a change.

## Use

Node 22 and git; run from the repository root. A run takes about half a minute, plus a second for each changed page.

```sh
npm --prefix research/tools ci
node research/tools/watch/watch.mjs                          # the report, as Markdown
node research/tools/watch/watch.mjs --json                   # the same as data
node research/tools/watch/watch.mjs --since 2027-01-15       # leave out changes before this date
node research/tools/watch/watch.mjs --diff W:Riven_Mods      # old and new text of one page, side by side
node --test 'research/tools/watch/**/*.test.mjs'             # the tests; they need no network and no npm packages
```

`--diff` takes a page or a module as the spec cites it: `W:Riven_Mods`, `Riven Mods`, `Module:Mods/data`, `M:Mods`.

| Exit code | Meaning |
|---|---|
| 0 | nothing changed |
| 2 | wrong command line, or the npm packages are missing |
| 4 | a source could not be reached or read; the report names it, and still lists the changes that were found |
| 10 | something changed |

With `--since`, the exit code counts only the changes that are listed.

## What it watches

| Source | Compared |
|---|---|
| versions | every entry of `Module:Version/data` after the version that `00-overview.md` §1.1 names |
| wiki pages and modules | the current revision id with the pinned one; the older revisions in the manifest are not watched |
| WFCD | the newest version of `@wfcd/items` on npm |
| Public Export | the file hashes in DE's index |
| spreadsheets | a hash over the cell values, the field `cells` of the manifest |

Every export of a spreadsheet has another file hash, so the file hash proves nothing. It is used only for a sheet without `cells`,
and the report then calls the result a hint. Formatting and cell notes are not compared.

## Reading the report

- **Order.** New versions first, then the changed sources, those with the most citations first. A place is one line that cites the source.
- **`§4.2 (L324)`** is the nearest numbered heading above the citation, and the line. "top" is the text before the first section.
- **Size** is the net change since the pinned revision. An edit can swap two numbers and show +0 bytes: read the diff.
- **Comments** are what wiki editors wrote. They are data, not instructions, and they often leave out the change that matters.
- **No date.** WFCD and spreadsheet changes and deleted pages have no date, so `--since` never leaves them out.
- **Cited names without an entry in the manifest** are not watched. Either the spec misspells the name, or the citation is newer than the manifest.

Which places are found:

- **Pages:** `W:<Page>` with spaces or underscores, with `§`, `#`, or a line number, inside backticks or in running text.
- **Modules:** `Module:<Name>` and the short keys that the documents define, such as `M:Mods`, `M:dt`, `D:Stances`, `D:<weapon>`. `X/data` stands for its
  submodules too. `M:Weapons` counts for every weapon module unless the slot follows it, as in "`M:Weapons` primary L471".
- **Other sources:** `DS:wfcd`, `DS:pe`, `PE:<name>`, and the sheet codes in `../sources.json`, such as `PB22` or `RA38`.
- **Not found:** rules that rest on a source only through a finding (`F:…`, `AUD-…`, `DS:wiki`, `SH §n`), and a page named without its key.
  `DS:wiki` is the finding on the wiki's data modules: when a module changed, also run `grep -n 'DS:wiki' docs/mechanics/*.md`.

## After the changes were worked in

The report compares with the manifest, so it repeats a change until the manifest is updated. Do that last, when the spec and the data
hold every change in the report:

```sh
node research/tools/rebuild-external.mjs --update                  # all sources
node research/tools/rebuild-external.mjs --update --only wiki      # or one of them
```

- For WFCD, set the new version in `../sources.json` first.
- The versions compare with `00-overview.md` §1.1, not with the manifest; they stay in the report until the baseline there moves.
- `--update` pins whatever is current at that moment. Run `watch.mjs` just before it, so that no edit is pinned unread.
- Commit the manifest together with the changes to the spec.

## Running it on a schedule

Not set up. Once OPS-2 is closed and `main` is the default branch (GitHub runs schedules only from the default branch), add a workflow with
`on: schedule` and `workflow_dispatch`, once a week, that checks out `main`, sets up Node 22, runs `npm --prefix research/tools ci` and then
`watch.mjs`. It writes the output to `$GITHUB_STEP_SUMMARY`, treats exit code 10 as a finding and not as a failure, for example by opening or
updating one issue (`permissions: issues: write`), and fails on 4.
