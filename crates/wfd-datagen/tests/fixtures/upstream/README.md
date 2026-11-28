# Upstream fixtures (T05)

Small, hand-abbreviated samples of the three upstream sources (docs/data/pipeline.md §1), shaped like the real
records so the parsers can be tested without the network or the source cache. They are not the upstream files: each
holds one to three records with the fields the wire structs read, the known typos (`Hitscan`, `Ammocost`, `ForcedProc`,
`IsSlilent`, `EximusSHield`; `DS:wiki` §11), `math.huge`, empty tables, sparse tables and code at load
(`DamageTypes/data`, `Stances/data` with `addSharedCombos`).

| Directory | Shaped after | Licence of the source |
|---|---|---|
| `wiki/Module_<Name>.lua` | wiki.warframe.com Lua data modules (pipeline.md §11; one file per module, `:` and `/` as `_`) | CC BY-NC-SA 3.0 |
| `pe/` | DE Public Export: `index_en.txt` (the decompressed index, CRLF lines; the tests compress it), the six manifests | © Digital Extremes |
| `wfcd/` | WFCD warframe-items `data/json/` files at a tag | MIT, Copyright (c) 2017 Kaptard |

Values come from the excerpts quoted in `research/findings/data-source-*.md`. The full inputs are fetched by
`wfd-datagen fetch --from-lock` into `.cache/wfd-sources/` (gitignored) and tested by the ignored `full_cache` test.
