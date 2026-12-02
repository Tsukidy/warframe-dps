# Validator fixtures (pipeline.md §7, testing.md §3)

One directory per check of `wfd_datagen::validate` with a passing (`pass.toml`) and a failing (`fail.toml`) curated
file; `validate::tests` runs each check on both. `rank_scaling/ranks.txt` holds the WFCD rank texts of the test item.
`incarnon/` holds Incarnon family files and `coverage/` coverage files (`data/validation/coverage/<task>.toml`). The
checks that read derived records (applicability, rule invariants, spec anchors, exalted and zoom gates) are tested on
the mini fixture bundle and on `data/generated/` in code. Values are those of the cited spec rows (Serration +165 %,
00 §3.8; Galvanized Aptitude, 04 §5.2; Archgun Ace, 04 §5.3; Mentor's Legacy, 07 E-7.17; Final Tap, 04 §5.3).
