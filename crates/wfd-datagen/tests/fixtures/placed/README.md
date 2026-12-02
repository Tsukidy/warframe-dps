# Placement fixtures (T18b)

`curated/` is a curated tree (pipeline.md §6.1 layout) with one non-catalogue file of each kind that
`join::placed::place_noncatalogue` places in the bundle (T19-R8; CONTRACTS.md "2026-12-02 · Manager · Rulings on T19
and SF18", ruling 2): a buff (`buff/ability/`), a custom stat (`custom/`), a set bonus (`set/`) and an Incarnon family
(`incarnon/primary/`). `tests/placement.rs` joins them with a hand-made catalogue (one rifle, `Placement Rifle`, and
the three members of the mod set `Placement Test Set`), runs the merge, validation and derive with the committed
`data/curated/rules/` and the spec tables, writes the `data/generated/` files of the result and loads them with
`wfd-data`.

The records are test data, not game data: their names say so, and their numbers are arbitrary values chosen to be
visible in the derived records (no source is cited because none describes them; they never enter `data/curated/`).
