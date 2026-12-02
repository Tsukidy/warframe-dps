# Validator fixtures (pipeline.md §7, testing.md §3)

One directory per check of `wfd_datagen::validate` with a passing (`pass.toml`) and a failing (`fail.toml`) curated
file; `validate::tests` runs each check on both. `rank_scaling/ranks.txt` holds the WFCD rank texts of the test item;
`rank_scaling_display/` is Primary Acuity, whose display truncates 254.5 to 254 (09 §5.3: within one display unit the
linear curve passes). Further pairs check one rule each: `ranges_nested_chance/` (a chance inside `all`; only
`pass.toml`, since the TOML reader rejects a chance above 1: the test changes it in memory), `binding_no_upstream/` (a
verified file without `upstream`), `tennokai_named_window/` (Opportunity's Reach 4 s), `fire_charge_rate_const/` (an
unbound `charge_rate`), `rank_scaling_duration/` (Argon Scope's stack duration without `duration_rank`, T20-R17). T13d
adds `rank_scaling_chance/` (Arcane Pistoleer's bound chance without `chance_rank`) and `rank_scaling_curves/`, whose
failing case is split one rule per file (`fail.toml`, `fail_count_text.toml`, `fail_distance.toml`,
`fail_distance_field.toml`; the test checks the effect and reason of each message).
T19b adds `duplicate_ids/` (`a.toml` and `b.toml` share an id, `c.toml` does not; T22-R2) and `incarnon_perks/` (a
family whose verified perk binds a value its `upstream` text does not state, T18b-R1). T19d adds `layer_scope/` (a
layer mask on the critical chance, a draw input, fails, also through a `scope_factor` sub-scope in
`fail_scope_factor.toml`; one on the crit damage multiplier passes; 02 §4.8, EC-02-91),
`fire_charge_rate_wfcd/` (Archgun Ace's WFCD text with literal `\n` breaks, T29-R12) and `tier1_text_loss/` (Measured
Burst's wiki Description `wiki.txt` and two WFCD max-rank texts: `pass.txt` keeps "When Aiming:", `fail.txt` drops it;
T20-R1). `incarnon/` holds Incarnon family files and `coverage/` coverage files
(`data/validation/coverage/<task>.toml`). The checks that read derived records (applicability, rule invariants, spec
anchors, exalted and zoom gates) are tested on the mini fixture bundle and on `data/generated/` in code. Values are
those of the cited spec rows (Serration +165 %, 00 §3.8; Galvanized Aptitude, 04 §5.2; Archgun Ace, 04 §5.3; Mentor's
Legacy, 07 E-7.17; Final Tap, 04 §5.3).
