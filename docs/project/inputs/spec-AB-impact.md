# Impact of spec rounds A and B on the code (planning input)

Status: draft (impact analysis, 2026-12-02). Not committed. Input for the manager's task definitions.

Scope: `git diff a7e66fa 04122a3 -- docs/mechanics` on `wip/spec-B` (rounds A and B, tail included), mapped onto the
code of the **dev branch head 3e2170e** (`ccr-659c593d-av1db8`). The dev branch moved after `a7e66fa`: T19d, T13d and
T18c merged (59 files under `crates/`, `xtask/`, `data/curated/rules/` and `docs/architecture/`, among them
`compile/{build,lower,scope}.rs`, `wfd-model/src/{effect,mechanic,stats}.rs` and `xtask/src/effect_smoke.rs`). Every
`file:line` below is a line of the dev head, read with `git show ccr-659c593d-av1db8:<path>` from the spec-B
checkout; the implementing tasks start from that tree (spec-B merges dev first). Running work: T15c on `wip/T15c`
(938b0ad plus uncommitted edits) changes `ev/{bound,group,kernel,kernel_tests,opt_kernel,steady,ttk,window_exact,
window_fast}.rs`, `lib.rs`, `spec_constants.rs`, `Cargo.toml`, `tests/{properties,monotone_readers}.rs`,
`tests/spec_vectors/08.toml`, `benches/*` and `crates/wfd-data/tests/legality.rs`. No task below edits those files
before T15c merges.

Nothing was built or run. "Passes today" statements come from reading the code and are marked UNVERIFIED where the
reading is indirect.

Suggested ids used below (section 4): **T42** spec landing, **T13e** compile/resolve/schedule constructs, **T16c** EV,
**T18d** pipeline and tools; existing tasks **T16b** (MC and `mechanics/`), **T17**, **T17v**, **T29b** take the rest.

---

## 1. Change inventory

One row per normative change. Editorial changes (wording, citations, review notes, register rows without a code
effect) are left out. "Kind": construct, toggle, stage formula, EV, MC, pipeline, curation, legality, arch doc.

### 1.1 T42: spec landing (model types, toggles, twins; branch to green)

| Spec § / id | Kind | Current code (dev 3e2170e) | Required change | TVs | Owner |
|---|---|---|---|---|---|
| 00 §6.1 T-44 (round A); 07 §9.10; 09 E-9.60 | toggle | `wfd-model/src/scenario.rs:512` `Toggles` has no form field; `TOGGLE_MAP` (`:942`) ends at T-43 (`:1118`), so `cargo xtask spec-sync --check` fails on the spec-B docs ("T-44 … has no TOGGLE_MAP entry", `xtask/src/spec_sync.rs` `check_toggles`) | `Toggles.incarnon_form: IncarnonFormToggle { Auto (default), On, Off }` (serde default `auto`), `TOGGLE_MAP` row `("T-44", Scenario("toggles.incarnon_form"), Spec)`; `data/curated/rules/toggles.toml` T-44 descriptor (group melee, select auto/on/off); `crates/wfd-model/tests/rules_tables.rs:137` `1..=43` → `1..=44`; i18n `toggle.T-44.*` in `frontend/src/i18n/en/schema.json`; `cargo xtask gen-ts` | TV-07-32 | T42 |
| 00 §6.1 T-34 `ground`; 04 §7.2, E-4.17, OQ-437 | toggle | `scenario.rs:713` `FinisherMode` {Stealth, Back, Front, Universal}; `toggles.toml:380-390` same four options; `data/curated/rules/melee/finishers.toml` already has `kinds.ground` | add `FinisherMode::Ground` (appended), toggles.toml option and `toggle.T-34.opt.ground`; no engine consumer yet (`resolve/melee.rs:73` stores the mode, the finisher schedule of 07 §9.11 is not implemented: `schedule/melee.rs:2569` `finisher: None`) | – | T42 |
| 04 §4.1-§4.2 new fields and trigger ids (section 2) | construct | `wfd-model/src/effect.rs`: `TriggerId` `:1214` (no `External`, `OnFullBurstHit`), `TargetPred` `:1339` (no `Undamaged`), `ShotPos` `:1365` (no final burst), `StackModel` `:1405` (no `value_cap`, no own-trigger flag, gain only `u16`), `EffectDef` `:37` (no `stance_exempt`), `BodyPartSel` `:1765` (no `Bodyshot`); `mechanic.rs:159` `ProcOnEventParams` (no SC scaling); `item.rs:95` `FrameMod { exilus }` (no `ability_source`); `CompatRule` has no `pvp_only` | add every type of section 2 with serde defaults, variants appended (compact indices unchanged); registry rows of section 2 (`N_STATS` and `registry_shape` follow); `BUNDLE_SCHEMA_VERSION` 3 → 4 (`bundle.rs:15`); `cargo xtask gen-schema` (`data/curated/schema.json`), `gen-ts`; `data/fixtures/mini/manifest.json` `schema_version`; regenerate `data/generated/` | all new TVs | T42 |
| every new construct before its evaluator exists | construct | precedent: T13d's guard `compile::lower::unread_gate` / `SLIDE_GATE_UNREAD` makes an unread gate `UnsupportedMechanic` (CONTRACTS.md "T13d", R-T13d-1) | L1 reports each new field whose evaluator is not yet in place as unsupported (`value_cap` on class (b), `uses_own_trigger`, `target_undamaged`, `on_full_burst_hit`, tick trigger units), so EV and MC never disagree silently; the later tasks remove the guard with the evaluator | – | T42 (guard), removed by T13e/T16c/T16b |
| 09 E-9.7a `compat.conclave` | legality | `wfd-model/src/message/legality.rs:69` has `IncarnonForm`; no Conclave key | key `CompatConclave = "compat.conclave"` and its English string (`frontend/src/i18n/en/server.json`) | – | T42 (key), T13e (check) |
| twins of every new or changed TV (section 3) | arch / tests | `crates/wfd-engine/tests/spec_conformance.rs` requires a twin per doc id: on spec-B 9 new ids have none, so `cargo test -p wfd-engine --test spec_conformance` fails | write the 9 new vectors and the new cases of the 10 changed ones in `tests/spec_vectors/{01..08}.toml`, each case `pending` on its implementing task (or `external` naming its unit test); add the new task ids to `ENGINE_TASKS` (`spec_conformance.rs:17`) and `RUNNERS` (`spec_vectors.rs:31`) with an ignored runner each; `08.toml` only after T15c merges | all | T42 |
| 04 §3.2 `battacor_charges` | construct (data) | `data/curated/rules/mult_groups.toml` has no such group | `[[group]] id = "battacor_charges", stage = "G", dot = "inherit"` (×n_ch = 3: member value 2.0 on "Secondary Fire" and "Secondary Fire AoE") | – | T42 (rules row), T29b (Battacor effect) |
| 02 E-2.4 M_cc product | construct | `stats.rs:534` `cc_final_mul` is `SumFactor` (`1 + Σx`); `resolve/point.rs:1198-1204` reads one factor | new `MultStage::CcMul` (`rules.rs:149`) with one group per member (custom p.d, Deadly Maneuvers, King's Gambit): `Π_g (1 + x_g)`; `cc_final_mul` kept for the custom stat only as its own group, or retired | TV-02-27 | T42 (model/rules), T13e (stage) |

### 1.2 T13e: compile, resolve, schedule, enemy stage, legality check, effect smoke

| Spec § / id | Kind | Current code | Required change | TVs | Owner |
|---|---|---|---|---|---|
| 07 E-7.46 form scope; 00 T-44 effect column; 09 E-9.60 | construct | `compile/scope.rs:84-89` decides `FormSel` by the attack role `INCARNON_FORM`, which no melee attack has, so `form = "incarnon"` matches nothing on melee (CONTRACTS.md T28-R1) | on a melee weapon `incarnon = form_on(W)` for every attack: `form_on(W) = T-44 evaluates on ∧ (inc.native ∨ genesis_installed)`, `auto` = on unless T-02 `none`; ranged weapons keep the role rule; same rule mirrored in `xtask/src/effect_smoke.rs:741` | TV-07-32 | T13e |
| 07 §9.10, E-7.46 (form bonuses are the evolution-I lines) | construct | `compile/sources.rs:77-91` turns only `build.incarnon` (tiers 2..) into picks; evolution I has no slot (T18b-R2), so the form bonuses never compile; `effect_smoke.rs:2066-2075` counts them "not probed" | when `form_on(W)`, L1 adds the evolution-I perk(s) of the weapon's line as a pick (e.g. `SlotId::Inc(1)`), its effects `form = "incarnon"`; effect smoke probes them with T-44 on and off | TV-07-32 | T13e |
| 07 E-7.46 form-only attacks; 09 E-9.60 | construct | `compile/scenario.rs:165-180` (`build_attacks`: the magazine sibling of a form attack) and `compile/sources.rs:177, 206` (SEMI tag and trigger requirement skip form attacks) treat `INCARNON_FORM` as the ranged form; the melee spectral projectiles carry no such role (T28-R2) | form-only melee attacks evaluable only while `form_on(W)`: skip them in the unit list and in the attack lists when off; guard the ranged-only paths (`w.magazine.is_some()`) | TV-07-32 (none of its cases) | T13e (engine), T18d (role) |
| 07 E-7.2 M_as | stage formula | `resolve/melee.rs:107` `attack_speed(fr_w, as_sum)` = `max(0.05, FR_w·(1 + ΣAS))`; adapter `melee_timing` reads `sum_as` only (`:363`) | `AS = max(0.05, FR_w·(1 + ΣAS)·Π M_as)`: registry row `melee_as_mult` (product of member factors; one source today, Ruvox 0.65) read at `:223`; adapter input `m_as` | TV-07-01 (new row), TV-07-32 | T13e |
| 07 E-7.13, E-7.30 g⁺ | stage formula | `resolve/melee.rs:145-160` `strike_gain`, `expected_gain(g, p_acc, p_gain)`; schedule adds `p_gain·(g + p_acc·[g>0])` | `c̄ += p_gain·(g + p_acc·[g>0] + g⁺·(1 + p_acc))`; g⁺ = 4 per normal slam instance (Shockwave Synergy, not heavy slams; `slam_loop` too), g⁺ = 5 once per slide input on its first hitting strike (Nimble Scythe); registry rows `combo_gain_perk` (slam, scoped) and a per-input row, read in `schedule/melee.rs` | TV-07-25 (6.0, 10.0) | T13e |
| 07 E-7.20, 01 §4.7, 04 E-4.6, 00 §3.3, 08 E-8.9 stance row: X⁰ | stage formula | `resolve/melee.rs:180-195` `melee_instance_base`: light `S·(Bw+V+X)`; `resolve/base.rs:69-80` one X from `IncarnonFlat` | `B'_t,j = S_j·(Bw_t + V_t + X^s_t) + X^0_t`: a second registry row (`incarnon_flat_exempt`, X⁰ ⊆ X) written by effects with `stance_exempt = true`, split over types like X (`base.rs`), and `melee_instance_base(.., x0)`; callers in `schedule/melee.rs:2740, 3322, 3325, 3365, 3659` | TV-07-04 (1,987.5) | T13e |
| 01 E-1.1, 00 §2.4/E-1, 04 §2.6: m_str = (Str + ΣStr_ex)·R_r | stage formula | `assemble.rs:142-151` `m_str = R_r·Str` (L0, T-20); `assemble.rs:174-179` and `resolve/point.rs:566` multiply by `1 + Σstrength` under `derive` | registry row `str_exalted_add` (Sum, stage "scenario", never Strength-scaled, not in `Strength`); L3: `m_str = (Str + ΣStr_ex)·R_r` for model-1 attacks (add `ΣStr_ex·R_r` at `point.rs:566`) | TV-01-40 | T13e |
| 02 E-2.4 bs_i, King's Gambit; HitFilter `Bodyshot` | construct | `compile/scope.rs:176-197` `part_of`: `body = !headshot && !non_body` with the scaled enemy's part, but the T-03 fallback gives `WeakPoint → body false` and `Part(_) → false`; `data/curated/incarnon/secondary/sicarus.toml:66-68` encodes the zero as `cc_final_mul −1` on `body_part = ["body"]` | `BodyPartSel::Bodyshot` = bs_i (hs = 0, not `non_body`, radial included; a non-head weak point is a bodyshot); fallback fixed; King's Gambit a `CcMul` member −1 gated on it; crit stage multiplies the `CcMul` groups (`resolve/crit.rs:164` unchanged: M_cc inside the floor) | TV-02-27 | T13e |
| 06 §8.4 beam length | stage formula | `resolve/point.rs:1490` passes `atk.range` unchanged to `out_of_range` (`resolve/firing.rs:901-910`, whose doc already says "with the beam-length bonuses of 04"); no registry row | rows `beam_length_pct` (ΣBL), `beam_length_flat` (ΣBL_flat, metres); HELD attacks: `Range = Range0·(1 + ΣBL) + ΣBL_flat` | – | T13e |
| 05 E-5.10, 00 E-15: Flensing Spikes s_pun·n_PUN | stage formula | `enemy/armor.rs:16-51` `ArmorStrips` (ability, aura, toggle, companion, flat, points), `sum_add` without a Puncture term; `effective_armor_with` `:89-92`; adapter `effective_armor` (`stage_registry.rs:741-760`) has no Puncture input | registry row `strip_pun` (s_pun per stack; not gated by 13.1); `ArmorStrips.pun` and `sum_add(n_pun)`; every caller passes n_PUN (EV and MC callers belong to T16c/T16b); adapter inputs `s_pun`, `n_pun` | TV-05-44 | T13e (stage), T16c (EV ARM), T16b (MC) |
| 05 E-5.19 class condition "no DoT ticks" (Beguiling Lantern) | construct | V entries are masked by layer and type (`VulnMask`, `effect.rs:1897`); `scope.rs:94-110` gates `HitKinds` only when the attack's own kind is absent, so a V entry cannot exclude ticks | an instance-class condition on a V entry (`hit.kinds` without `dot_tick` lowered to a per-instance gate that the tick path honours: Blast host hits included, E-13 ticks and Magnetic-break ticks excluded) | – | T13e (L1), T16c/T16b (tick paths) |
| 04 §4.1 "build's own items": frame-mod and frame-arcane §5.7 buckets | construct | `compile/lower.rs:971-997` `ability_gated` reads only `ItemKind::Buff { ability_source }`; `FrameMod { exilus }` has no source kind | `FrameMod.ability_source` (augments of a cast ability; pipeline from `M:Mods` `IsAbilityAugment`), gate extended to frame mods; frame arcanes false | – | T42 (field), T13e (gate), T18d (flag) |
| 04 §4.2 `value_cap`; 08 E-8.15 class (c) linear use | construct | none; class (c) coefficient `u·v·m` (`compile/conditions.rs` around `:585`) | L1 class (c)/(u): `u_e·min(v·m_e, cap)`; class (b): guard until T16c/T16b | TV-04-57 | T13e |
| 04 §4.3, 00 §6.2, 06 §5.9: `on_fire` deterministic schedule trigger; stacking timing buffs; Felarx n_load gain, reset before gain (E-4.8) | construct / stage formula | `compile/conditions.rs:239-247` `schedule_trigger` lacks `OnFire`; `resolve/point.rs:1531-1580` `timing_buffs` maps only reload, reload-from-empty, first, last shot, one buff at full value; `resolve/firing.rs:209-233` `TimingBuff { trigger, duration, add }` has no stacks; `schedule/ranged.rs:710-760` switches a buff on/off | `TimingTrigger::Fire`; per-buff stack state (gain g or `n_load`, `max_stacks` incl. min(99, Mag at that reload), `stack_timer` independent with oldest replaced, `reset_on` applied before the same event's gain); timing stats read `v × stacks`; the `schedule` adapter (`schedule/ranged.rs:1464`) gains `on = "fire"` and stack fields | TV-06-46 | T13e |
| 04 §5.12 Burston Forceful Finality: gate `final_burst` | construct | `ShotPos` has `FirstOfMagazine`, `LastOfMagazine` only; `ShotRec.burst`/`burst_pos` exist (`schedule/mod.rs:163-165`) | `ShotPos::FinalBurst`: the shots of the burst that holds the last-shot mark; a schedule flag, both evaluators read it (MC `mc/sim.rs:4319-4335` `filter_holds`) | – | T13e (schedule/L1), T16b (MC) |
| 09 E-9.7a, E-9.8 legality; 09 §1.5 rule 1 | legality | `crates/wfd-data/src/legality/rules.rs` has no Conclave rule; `compile/sources.rs:194, 279, 305` (`weapon_mod_legal`, `item_legal`, `allocation_pool`) admit every type/tag-compatible mod | `compat.conclave` violation for `pvp_only` items on every item kind; `allocation_pool` drops them (the optimizer never places them); an imported or user mod still evaluates | – | T13e |
| 09 E-9.60 `incarnon.form` with T-44 | legality | `legality/rules.rs:244-262` emits `IncarnonForm` only for perk choices; `legality/ctx.rs:237-249` `form_available` | also when T-44 = `on` on a weapon that is not melee with evolution I available; never blocks evaluation | TV-07-32 (`incarnon.form` shown) | T13e |
| 04 §4.1 `External(label)`, `on_full_burst_hit`, `target_undamaged`, `trigger_cond` at L1 | construct | `TriggerId::class()` (`effect.rs:1298`) drives the T-02 class; L1 condition lowering in `compile/conditions.rs` | `External(_)` → class (c) (no new evaluator); `OnFullBurstHit` → class (b) stack condition; `Undamaged` → a class (a) state variable (`StateVar`) with T-02 `none` = 0; `trigger_cond` = a `Cond::All` gain-event filter (already parsed, `effect.rs:1023` doc) passed to the evaluators | TV-08-37 | T13e (L1), T16c, T16b |
| effect smoke for the new forms | tools | `effect_smoke.rs:741` copies the scope logic; `:2066` skips evolution I | mirror the melee form rule, probe evolution I, probe `Bodyshot`, `final_burst`, Str_ex, beam length | – | T13e |

### 1.3 T16c: EV (after T15c merges)

| Spec § / id | Kind | Current code | Required change | TVs | Owner |
|---|---|---|---|---|---|
| 04 E-4.21, 08 E-8.15, E-8.15b Secondary Enervate | EV | `ev/window_exact.rs:1268-1290` `CounterWalk`: law of (h, b), every instance of an event reads h before the event, extra hits and children see the same h, the kernel reads `E[min(h, cap)]`; `ev/steady.rs:1835-1890` `steady_counters`: one renewal-reward mean (`mechanics/counter_bonus.rs:299` `enervate_mean`) for every unit | chain over (h, b, f) along units in 08 §4.3 order; b at most once per grid time; extra-hit and expiring-Blast units no CC, no b step; crit-rolling instances mix `E[c]`, P(k ≥ 1), the crit-weighted proc mass and P(k = 0) over P_u(h), products over one unit formed at each h; steady: stationary distribution per position of the period, iterated over whole periods to 1e-12 | TV-04-56 (e), (f); TV-04-21 unchanged | T16c |
| 04 §4.1 `target_undamaged`, 08 E-8.9 step 4d, E-8.21, §4.5 views | EV | none | P_U(e) = Π over earlier events of P(no non-derived instance lands); X = X_off + P_U·(X_on\|σ0 − X_off\|σ0) with σ0 = the state with every earlier event removed; overguard view U = 1; steady U = 0 (overguard view 1); EV TTK path rule | TV-08-37 | T16c |
| 04 §4.2 `trigger_cond`, 08 E-8.15 p_i factor | EV | `ev/steady.rs:1897-1910` `gain_trigger` takes the first trigger and treats the filters as always true (A-6) | p_i × P(predicate before unit i) from E-8.4 / E-8.5 / step 4d; 1 at a Heat-pulse unit | – | T16c |
| 08 E-8.15 DoT ticks and Heat pulses as trigger units (Burning Hate) | EV | none: units are pellets, shots, instances, inputs, reloads, schedule marks (`ev/steady.rs` `period_units`) | one unit per tick landing point (union of SLA/TOX/ELE/GAS ticks there) and per Heat pulse point, gain applied after the tick | – | T16c |
| 04 §4.1 `on_full_burst_hit`, E-4.9, 08 E-8.15 | EV | none | one unit per burst at its last shot, P = Π over its shots of (1 − E[(1 − f_a)^n_p]) | – | T16c |
| 04 §4.2 `uses_own_trigger`, E-4.8, 08 E-8.15/E-8.15b | EV | `ReadTiming::AfterShot` (`effect.rs:1461`) only changes the presence factor at L1 (`compile/conditions.rs:604`), not the state walk | the unit's instances read the state after unit i's own step, success given the instance exists; steady `1 − q·(1 − p_i)` for a single stack | – | T16c |
| 04 §4.2 `value_cap` (class (b)); 08 E-8.15, E-8.15b | EV | `ev/cond_stacks.rs` returns E[k] forms | E[min(v·k, cap)] over the stack distribution, never min(v·E[k], cap) | – | T16c |
| 04 §4.2 `duration = none` | EV | `ev/cond_stacks.rs:13-22` (D ≤ 0 → no expiry), `StackModel.duration` doc `effect.rs:1420` "0 = no expiry" | none (covered); only check the window walk's chain with D = ∞ and `reset_on` | – | – |
| 05 E-5.10 s_pun, 08 E-8.9 steps 1, 5, 6; E-8.8; A-5, G-26 | EV | ARM group = (n_COR, k_h, Heat) in `ev/joint.rs` / `ev/kernel.rs` | with s_pun > 0 the PUN group joins ARM: Σ over n_PUN inside E[1 − DR], crit factor multiplied inside that sum, step 6 tiers conditional on n_PUN; Heat pulse factor joint with n_PUN; ticks read n_PUN at u (G-26) | TV-05-44 (stage only) | T16c |
| 02 E-2.17, E-2.18 w_i', P_enc = Σ w_ι·e_i | EV | `ev/distinct.rs:285-320` `encumber_pass`: P_enc = 1 − Π(1 − w·a); w_i' = 1 for the parent chain and the parent's extra hits, else the scalar w; not wired into the kernel (R-T15b-1) | P_enc,e = Σ_i w_ι·e_i; w_i' = w_ι with the factors that i's existence implies set to 1 (needs w split into its factors: T-41, frac(MS), p_dup·P(k=1)); wire `encumber_pass` / `encumber_presence_pass` into the kernel | TV-02-12 (T-41 row, MS 1.9 e_i) | T16c (EV part of T16b's carried item) |
| 03 §9.8, E-3.5; 08 E-8.2, E-8.8, E-8.11: Debilitate seeds, no "+1" on extra-hit and Debilitate procs | EV | `mechanics/proc_after_ticks.rs:85` already registers Debilitate DoTs with seed S·(1+F)·E[c] and no "+1"; `ev/dot.rs:127-154` adds the ELE/GAS group "+1" from π_{s,e} of all procs; `ev/heat.rs` "+1" from the igniter | η^deb/m^deb split; π° (ordinary procs only) for the ELE/GAS group "+1"; Heat o_k = π°/π; extra-hit DoT terms with seed XH and no "+1" | TV-08-36 | T16c |
| 08 E-8.2, E-8.10, E-8.11, `on_plain_hit`: an extra hit's procs are its own instance | EV | per R-T15b, T15b implemented open items 4-6 of open-items §17 (CONTRACTS.md "Rulings on T15b") | verify against the final text (Xata's Whisper `1 − Σ_s e_s,i`) | TV-04-56 (unchanged) | T16c |
| T15c's new files (`window_fast`, `bound`, `opt_kernel`, `ttk`) | EV | written against the old text | follow the same constructs: U = 0 in steady and `Kernel::score`; Enervate per position; `value_cap`; Flensing ARM | – | T16c |

### 1.4 T16b (extended): MC and `mechanics/`, `status/`

| Spec § / id | Kind | Current code | Required change | TVs | Owner |
|---|---|---|---|---|---|
| 04 E-4.21 Enervate in MC | MC | `mechanics/counter_bonus.rs:9-13, 195-235`: every instance of a unit reads h before it, extra hits add units, every unit with a tier ≥ k instance is a reset event | b at most once per grid time (zero-delay children share τ); extra-hit and expiring-Blast units no CC, no b | TV-04-56 (e), (f) MC checks | T16b |
| 04 §4.1 `target_undamaged`, 08 §6.2 flag | MC | none | flag U, cleared after the step in which an instance first damages shields or health; never cleared on the overguard view | TV-08-37 MC | T16b |
| 04 E-4.8 `uses_own_trigger`; 08 §4.3, E-8.18 (a) | MC | gains applied in P4b after procs | gain drawn and applied at the unit's first hitting instance, before its damage | – | T16b |
| 04 E-4.8 reset before gain on one event | MC | `mc/sim.rs:2950` counts reset events; order with the gain not specified | reset step first, then the gain, except Secondary Enervate (gain first) | TV-06-46 (c) via schedule | T16b (generic), T13e (schedule) |
| 08 E-8.15/E-8.18 tick and pulse trigger units; `on_full_burst_hit`; `trigger_cond`; `final_burst`; `value_cap` | MC | `mc/sim.rs:4319-4335` `filter_holds` reads target filters live (trigger_cond covered); no tick-unit gains, no burst units | gains after a tick group or pulse (P2); burst units at the last shot; `ShotPos::FinalBurst` in `filter_holds`; `min(v·k, cap)` | – | T16b |
| 02 E-2.20 Prototype Shock Coils p_ele scaled as SC | MC / EV | `mechanics/proc_on_event.rs:54-62` `chance()` applies only `chance_if` factors (fire rate); `data/curated/weapon_mod/secondary/prototype_shock_coils.toml:15` records the fixed 0.20 | `ProcOnEventParams` chance scaling: `p = min(1, max(0, (b·(1 + ΣSC_rel) + ΣSC_abs)·M_sc))` of the instance, not replaced by SC_set; EV `ev_mass` and MC draw | TV-02-26 (new row 0.55 / 0.49) | T16b |
| 03 §9.8 Encumber proc on an extra hit: seed XH, own type, no "+1" | MC | `mechanics/proc_on_event.rs` Encumber tries pellets; extra hits and copies not tried (T16b's carried item); `status/dot.rs:33-35` `plus_one` flag exists | when the event's Encumber proc lands on an extra hit: seed XH, X_p of its own type, `plus_one = false`; Heat joins the episode; BLA H_p from that seed | TV-03-42, TV-02-12 MC rows | T16b |
| 05 E-5.10 s_pun in MC | MC | MC armor reads `ArmorStrips` | pass live n_PUN before the instance (ticks at tick time) | TV-05-44 (stage) | T16b |
| 05 E-5.19 no-DoT-tick V entries | MC | V applied to every tick | skip the entry on E-13 ticks and Magnetic-break ticks, keep it on Blast hits | – | T16b |
| 08 E-8.16 draw keys `dup/xh/<source>/…` | MC | `mc/keys.rs:20-30` id list; `mechanics/repeat_hit.rs:37-41` | key the duplicated extra hit of 04 E-4.15's bug path as `dup/` + the full extra-hit id | – | T16b |
| 02 E-2.15 Flashing Bleed | MC / EV | `mechanics/proc_on_event.rs:86-105` keys every `on = proc, on_status = IMP` member as draw "ib" and treats it as the Impact family (`:39-42`); no fire-rate factor without `chance_if` | none in code (a `proc_on_event` without `chance_if` is exactly Flashing Bleed); data only | TV-02-10 (Flashing Bleed bullet) | T29b |

### 1.5 T18d: pipeline and data tools

| Spec § / id | Kind | Current code | Required change | TVs | Owner |
|---|---|---|---|---|---|
| 09 E-9.7a `pvp_only` | pipeline | `crates/wfd-datagen/src/wiki/mods.rs:89` lists `Conclave` among the fields; no page read for {{PvPItem}}; `research/tools/` kit has no Template:PvPItem pages | fetch the wiki page of every `M:Mods` record with `Conclave = true` (155 records), set `CompatRule.pvp_only` when it transcludes {{PvPItem}}; unreadable page → false plus a report line (09 §1.5 rule 4); pins in `research/tools/wiki-pins.tsv`; `data/sources.lock.toml` | – | T18d |
| 05 §4.3 rule M Body append; Multis `Body` is general | pipeline | `crates/wfd-datagen/src/derive/enemies.rs:122-145` makes any non-Head name with P > 1 a weak point (Necramite `Body: 2.0x` becomes a weak point); `:170-172` appends Body only when no General part exists; `:236-254` last fallback "first non-`non_body` part" | name `Body` → general whatever P; append `{Body, 1, general}` when neither a general `Body` nor a general part with P = 1 exists; `body` fallback: default part, general Body, first general P = 1, first general part, first part with a data warning; empty table row (Razorback) → rule M or F | TV-05-32 (new cases) | T18d |
| 04 §3.4 rules M2, M3, M3a (`mproj_mode`) | pipeline | `crates/wfd-datagen/src/spec_tables/co.rs:134-139` sets `mproj` only from a catalogue `wdmg_mode` flag (rule M1); M2 and M3 are not applied anywhere (no other `MprojMode` writer in `crates/`) | derive M2 (glaive throws/explosions `two_bucket`), M3 (Exodia Epidemic, Tenet Agendus, Wolf Sledge `single_bucket`), M3a (Ceramic Dagger, Okina, Okina Prime, Ack & Brunt, Hate spectral projectiles and explosions `universal_only`); report every melee projectile left at M4 | – | T18d |
| 07 E-7.46 form-only melee attacks (T28-R2) | pipeline | `data/curated/rules/attack_roles.toml`: the spectral projectiles have `melee_projectile` or `radial, child`, no form role | give them the form role (or a melee-specific role, see section 6 risk 7) | TV-07-32 | T18d |
| 04 §5.1 stat lines "+X m Beam Length", Galvanized Acceleration beam half | pipeline | `data/curated/rules/stat_lines.toml` (T19's) has no beam-length rows | map the lines to `beam_length_flat` / `beam_length_pct` | – | T18d |
| 04 §5.6 augment rows: `FrameMod.ability_source` | pipeline | none | from `M:Mods` `IsAbilityAugment = true` | – | T18d |
| validator rows for the new fields | pipeline | `crates/wfd-datagen/src/validate/checks.rs` | `stance_exempt` only on `incarnon_flat`; `form` ≠ any only on Incarnon perks or melee-scoped effects; `value_cap` never Strength-scaled; frame-mod §5.7 targets allowed | – | T18d |

### 1.6 T29b (extended): curated data

| Spec § / id | Kind | Current data | Required change | Owner |
|---|---|---|---|---|
| 04 §5.12 melee form rows (Genesis +1.00 A, native ΣAS +0.40, Ruvox M_as 0.65 and `convert_base(IMP → PUN, 1.00)`, Furax HAE +0.90 heavy slams), g⁺ rows, Ack & Brunt `stance_exempt` | curation | `data/curated/incarnon/melee/*.toml`: 17 forms `draft`, Ruvox `unmodelled` (CONTRACTS.md T28); Ack & Brunt flats without the flag (`ack_brunt.toml` notes "the engine follows 07") | encode, flip drafts that T13e makes evaluable; Templar's Wrath HAE +0.70 class (c) `armor_level` | T29b |
| 04 §5.12 new Incarnon rows (Sybaris/Stug/Strun Blazing Barrel `duration = none`, Latron Riddled Target, Dera, Felarx Mounting Momentum and Brutal Edge / Racking Wrath split per form (+0.025/+0.05 normal, +0.10/+0.20 form), Ready Retaliation, Vectis distance gate, Burston Forceful Finality and Reaver's Rapture, Kunai, Zylok, Sicarus Feigned Retreat and King's Gambit, Vasto, Laetum, Cestra, Furis Stormburst, Dual Toxocyst, Onos, Angstrum/Atomos/Stug, Destreza, Okina, Ruvox, Innodem, Braton, Paris Vicious Promise, Anku/Skana, Sibear, Obex, Flashing Bleed (no `chance_if`), "With Melee Weapon Equipped" unconditional) and §5.13 per-perk attack filters (Obex and Destreza X = 0, Okina daggers only via `mproj_mode = ["universal_only"]`) | curation | many perks `draft` or excluded lines | encode per row | T29b |
| 04 §5.3 Conclave notes; 04 §5.3 / §5.6 new rows (Eximus Advantage `on_weak_point_hit`, Dreadful Killshot and Necrophagic Vigor `value_cap` 3.60, Leaded Gas `hit_unit = shot` + `uses_own_trigger`, Volatile Variant on the explosion, Shock Coils scaled, Biotic Rounds, Aero Agility, Brain Storm, Skull Shots, Zazvat-Kar, Lohk Canticle, Truth's Flame, Napalm Grenades SC_abs, Burning Hate `trigger_cond` and `duration = none`, Hunter's Bonesaw ground); §5.5 Strength arcanes `external` and Bellicose / Primary Overcharge counts, Theorem Infection; §5.6 augment sub-table (Razorwing Blitz, Tharros, Teeming Virulence, Elusive Retribution, Thrall Pact, Airburst Rounds, Critical Surge, Peaceful Provocation, Blending Talons, Concentrated Arrow, Accumulating Whipclaw and Rubble Heap as `str_exalted_add`); §5.7 Prey of Dynar, Savage Silence, Radiant Finish, Lull, Demonium, Beguiling Lantern (no DoT ticks); §5.8 Rifle and Shotgun Amp scopes; §5.9 shards not on arch-guns, Violet doubling `energy_level`; §5.11 Biting Frost CD +1.00, Provoked, Hunter set; §9 Sacrificial set scales v | curation | various | encode per row | T29b |
| 05 §4.3 hand rows, §4.5 | curation | `data/curated/overrides/enemies/*.toml`, `data/curated/rules/special_dr.toml` | Demolisher Juggernaut `status_ok`; Hemocyte and Lephantis `is_head = false`, Lephantis chest weak spot; Denial and Drover Bursa row L500 with Front default; Auditor (Front 0.5 default, innate DR 0.40 on SH and HP); Scaldra Screamer `part_dr` 0.30 | T29b |
| 06 E-6.15, §7.3 | curation | `overrides/weapons/primary/phantasma.toml` (no `ramp_start`, notes say "spec value stays until 06 §7.1 is amended"); no Phantasma Prime or Aksomati Prime file | Phantasma and Phantasma Prime `ramp_start = 0.15`; Aksomati Prime `spool = { shots = 11, start_frac = 0.25, step = 0.075 }`; Embolist unchanged (0.3) | T29b |
| 06 EC-06-90 Wild Frenzy (open-items §21) | curation | `smoke_full_run_has_no_problems` ignored (T19d-R1) | Wild Frenzy's granted alt-fire is not modelled (EC-06-90): settle the item and un-ignore the test | T29b |

### 1.7 T17 and T17v

| Spec § / id | Kind | Change | Owner |
|---|---|---|---|
| 08 §12 G-26, G-27 | EV outputs | deviation flag lists G-1 … G-27 (engine.md §7.6 L784 says G-25) | T17 |
| 07 D-709, D-710 (User, T-44), D-711 (—); 04 D-425 … D-429; 05 D-515; 06 D-613; 09 D-913 | outputs | touched-row detection (08 §11.4) for the new rows; D-710 touched when form_on(W), D-711 when an incarnon-scoped evolution II-V perk is equipped with form_on false | T17 |
| 08 §4.1, §2 toggle range T-01 … T-44 | outputs | `CalcReport` toggle echo and `ToggleDescriptor`s include T-44 | T17 |
| new scenario cases of section 3 | twins | scenario files with mini-fixture extension pairs; remove `pending = "T17v"` | T17v |

### 1.8 Architecture documents

Listed in section 5 (domain-model.md, engine.md, pipeline.md, testing.md).

---

## 2. Constructs

For each construct: where it is declared (domain-model.md section; Rust file and type), how L1 and L2 compile it,
how EV and MC consume it, the spec-sync and effect-smoke consequences, and whether existing machinery covers it.
"L0/L1/L2/L3" as engine.md §3.

### 2.1 Trigger id `External(label)` (04 §4.1 class (c))

- Declared: domain-model.md §11.1 `TriggerId` list; `wfd-model/src/effect.rs:1214` new variant `External(Box<str>)`
  appended after `OnAnyStatus`; `class()` (`:1298`) returns `External`. TOML `{ external = "landing after a double jump" }`.
- L1/L2: the T-02 class (c) path in `compile/conditions.rs` already handles any external trigger by class (user uptime
  u_e, stack count m_e); the label is display/override key only.
- EV/MC: none beyond class (c) (`u_e·v·m_e`, on/off mixture when nonlinear).
- spec-sync: none. Effect smoke: probes it as class (c) with the default uptime; no new rule.
- Covered: yes, except the variant itself.

### 2.2 Trigger id `on_full_burst_hit` (04 §4.1, E-4.9; 08 E-8.15)

- Declared: §11.1; `TriggerId::OnFullBurstHit`, class (b).
- L1: a class (b) stack condition like any own event (`compile/conditions.rs` stack conditions).
- EV: new unit kind in the window walk and in `ev/steady.rs` `period_units`: one unit per burst of a burst-fire
  attack at its last shot (`ShotRec.burst`, `burst_pos`, `schedule/mod.rs:163-165`), P = Π over the burst's shots of
  (1 − E[(1 − f_a)^n_p]), gain applied in that shot's P4b. MC: per burst, gain when every shot of the burst had a
  hitting pellet.
- Effect smoke: a burst-fire carrier weapon (Burston, Sybaris) for Reaver's Rapture.
- Covered: no (schedule data exists; the unit kind does not).

### 2.3 Target predicate `target_undamaged` (04 §4.1 class (a); 08 E-8.9 step 4d)

- Declared: §11.1 `TargetPred`; `effect.rs:1339` new `Undamaged`. `StateVar` for it in `crate::state`.
- L1: class (a) predicate on a schedule state: under `none` 0; `all_max` and `simulated` read the state (never
  assumed true). Not a status group (step 1).
- EV: step 4d: P_U(e) = Π over earlier proc events of L_e′ (derived instances and headshot-only children excluded),
  X = X_off + P_U·(X_on|σ0 − X_off|σ0) with the conditioned fresh state σ0; overguard view U = 1; steady and
  `Kernel::score` U = 0 (overguard view 1); EV TTK: 1 up to the first event with expected shield or health damage.
- MC: run-state flag cleared after the first P4b (or tick group, pulse) that damages shields or health; per view.
- Effect smoke: probe the first shot with T-41 f_a = 1 (U = 1 at the first event only).
- Covered: no.

### 2.4 Effect field `form_scope` and the melee form state (04 §4.2; 07 E-7.46; 00 T-44)

- Declared: the field already exists as `Scope.form: FormSel` (domain-model.md §11.1 Scope; `effect.rs:1585`, enum
  `:1684`). New: `Toggles.incarnon_form` (domain-model.md §9.3), `TOGGLE_MAP` T-44.
- L1: `compile/scope.rs:84-89` must read `form_on(W)` on melee weapons instead of the attack role; the evolution-I
  perk becomes an L1 pick when form_on(W) (`compile/sources.rs:77-91`); form-only melee attacks are dropped from the
  build's attack list when off (`compile/scenario.rs:165-180` stays for ranged). L2: no change (picks are static).
- EV/MC: nothing new: the form state is static for the window (scope resolved at L1).
- spec-sync: `TOGGLE_MAP` row required (`--check` fails without it). Effect smoke: `effect_smoke.rs:741` mirrors the
  scope (update), evolution I now probeable (`:2066`); T28's 27 unprobed evolution-I effects become probed.
- Covered: partly (the field and ranged form); the melee state and the evolution-I pick are new.

### 2.5 Effect field `value_cap` (04 §4.2, E-4.8; 08 E-8.15, E-8.15b)

- Declared: domain-model.md §11.1 `StackModel`; `effect.rs:1405` new `value_cap: Option<f64>` (never
  Strength-scaled; `max_stacks = ceil(cap/v)` stays data).
- L1: class (c)/(u) linear use `u_e·min(v·m_e, cap)` folded into the coefficient (every `value_cap` row of 04 §5 is
  class (c): Dreadful Killshot, Necrophagic Vigor, Airburst Rounds, Critical Surge, Peaceful Provocation). Class (b):
  a capped stack variable.
- EV: E[min(v·k, cap)] over the stack law (E-8.15, E-8.15b), never min(v·E[k], cap). MC: clamp the value.
- Effect smoke: probe at the cap (`all_max`).
- Covered: no.

### 2.6 Effect field `uses_own_trigger` (04 §4.2, E-4.8; 08 §4.3, E-8.15, E-8.18)

- Declared: §11.1; a `StackModel` (or `Cond::Trigger`) bool. `ReadTiming::AfterShot` (`effect.rs:1461`) is similar
  in intent but only changes the L1 presence factor (`compile/conditions.rs:604`) and is not read by EV or MC state
  walks; reuse would need the semantics below, so a separate flag is clearer.
- L1: stack condition flag.
- EV: in the walk the instances of trigger unit i read the state after unit i's own step, its success taken given the
  instance exists; steady single stack `1 − q·(1 − p_i)`. MC: gain drawn and applied at the unit's first hitting
  instance before its damage (E-8.18 (a)), every instance of the shot (extra hits, children) reads it.
- Covered: no.

### 2.7 `duration = none` (04 §4.2, E-4.8, E-4.9; 08 E-8.15)

- Declared: `StackModel.duration` 0 already means "no expiry, in every class (E-4.9 with D = ∞)" (`effect.rs:1420`
  doc); EV `ev/cond_stacks.rs:13-22` (D ≤ 0 → 1) and `:58-62` (shared_lose_one D ≤ 0 → cap); MC `mc/state.rs:202`
  (`i64::MAX` without duration).
- Change: optionally accept the readable `duration = "none"` as an alias of 0 (domain-model.md §15).
- Covered: yes.

### 2.8 Flag `stance_exempt` (04 §4.2; 01 §4.6, §4.7; 07 E-7.20)

- Declared: §11.1 `EffectDef.stance_exempt: bool` (or a separate stat target). Recommended lowering: an effect on
  `incarnon_flat` with the flag writes registry row `incarnon_flat_exempt` (X⁰) in addition to X (§10).
- L3: `resolve/base.rs` splits X⁰ over types like X; `resolve/melee.rs:180-195` light strikes
  `S·(Bw + V + X^s) + X^0`; heavies unchanged.
- EV/MC: none (base vector is static per attack).
- Validator: only on `incarnon_flat` effects of Incarnon perks.
- Covered: no.

### 2.9 Registry rows `beam_length_flat`, `beam_length_pct`, `str_exalted_add` (and the other new rows)

- Declared: domain-model.md §10 table; `wfd-model/src/stats.rs` `define_stats!` (after `radius` `:619` and after
  `strength` `:653`). Further rows the inventory needs: `melee_as_mult` (07 E-7.2), `combo_gain_perk` (07 E-7.13),
  `incarnon_flat_exempt` (X⁰), `strip_pun` (05 E-5.10 s_pun). Each changes `N_STATS`, `registry_shape` and the
  bundle schema version.
- L1/L2: ordinary `stat` targets (Sum). `melee_as_mult` needs a product aggregate (no `Aggregate::Product` exists,
  `stats.rs:39-52`): with the one catalogue source a `SumFactor` gives 0.65; the spec's Π_e needs either a new
  aggregate or a mult-group stage (decide in T42).
- L3: `beam_length_*` in `resolve/point.rs:1490`; `str_exalted_add` at `:566`; `strip_pun` into `ArmorStrips`;
  `melee_as_mult` in `resolve/melee.rs:223`; `combo_gain_perk` in `schedule/melee.rs`.
- EV/MC: only `strip_pun` (n_PUN, T16c/T16b).
- Covered: machinery yes (adding rows is routine), rows no.

### 2.10 Mult group `battacor_charges` (04 §3.2)

- Declared: `data/curated/rules/mult_groups.toml` row (domain-model.md §14 list); stage `G`, `dot = "inherit"`.
- L1/L2/L3: existing `Target::Mult` path; ×n_ch = 3 is a member value 2.0 on the two Battacor attacks (n_ch from 06
  E-6.14a full gauge, schedule state that is constant).
- Covered: yes.

### 2.11 Flensing Spikes Σ_add term (05 E-5.10)

- Declared: registry row `strip_pun` (§10), `ArmorStrips.pun` (`enemy/armor.rs:16`).
- L1: an effect of the Latron Incarnon perk, `ability_source` false, never gated by 13.1.
- L3 stage: `sum_add(n_pun) = ability + aura + toggle + companion + s_pun·n_pun`; `armor_strip_immune = all` keeps A0.
- EV: n_PUN joins the ARM group when s_pun > 0 (08 E-8.9 steps 1, 5, 6; E-8.8); MC: live n_PUN.
- Covered: no.

### 2.12 Frame-item effects with 05 §5.7 buckets (04 §4.1 "The build's own items")

- Declared: `ItemKind::FrameMod` gains `ability_source: bool` (`item.rs:95`); domain-model.md §6.
- L1: `compile/lower.rs:971-997` `ability_gated` extended to frame mods with the flag (vulnerabilities, ability strips,
  points); frame arcanes stay false. Class (c) `on_ability_cast` with the build's Strength (already the class (c) path).
- Covered: partly (frame mods can carry any target today; the gate is missing).

### 2.13 HitFilter `Bodyshot` and the M_cc product (02 E-2.4)

- Declared: `BodyPartSel::Bodyshot` (`effect.rs:1765`) or a redefinition of `Body` as bs_i; `MultStage::CcMul`
  (`rules.rs:149`) with groups in `mult_groups.toml`.
- L1: `compile/scope.rs:176-197` resolves bs_i statically per attack (radial → 1; direct: not head and not `non_body`;
  T-03 fallback `WeakPoint` → 1). L3: the crit stage multiplies the `CcMul` groups as M_cc inside the CC_min floor
  (`resolve/crit.rs:164` order already matches; a CC_set override ignores M_cc).
- EV/MC: a conditional member (Deadly Maneuvers class (c)) feeds the nonlinear CC: the on/off mixture of E-8.9 step 4c.
- Covered: no (`cc_final_mul` sums, `stats.rs:534`).

### 2.14 Further constructs found in the diff (not in the headline list)

| Construct | Spec | Declared | Compile / evaluators | Covered |
|---|---|---|---|---|
| `trigger_cond` | 04 §4.2, E-4.9; 08 E-8.15 | already expressible as a gain-event `Cond::All([trigger, target filter])` (`effect.rs:1023` doc) | MC reads filters live (`mc/sim.rs:4319-4335`); EV ignores them (`ev/steady.rs:1897-1910`, window walk likewise): T16c | model yes, EV no |
| DoT ticks and Heat pulses as trigger units | 08 E-8.15 (Burning Hate) | `hit_unit = instance` on an `on_hit` whose row names DoT ticks: needs a marker (e.g. `HitKind::DotTick` in the gain filter) | EV tick units (T16c), MC P2 gains (T16b) | no |
| gate `final_burst` | 04 §5.12 Burston | `ShotPos::FinalBurst` | schedule flag; `filter_holds`; EV static per shot | no |
| gain read from the schedule (Felarx n_load) | 04 §5.12, E-4.8; 06 §5.9 | `StackModel.gain` is `u16`; needs `gain_from = "reload_shells"` | schedule timing stacks (T13e) | no |
| stacking timing buffs and `on_fire` timing trigger | 06 §5.9; 04 §4.3 | `TimingBuff` (`resolve/firing.rs:209`) | schedule (T13e) | no |
| Prototype Shock Coils chance scaling | 02 E-2.20 | `ProcOnEventParams` new field | `mechanics/proc_on_event.rs` EV and MC (T16b) | no |
| V entry class "no DoT ticks" | 05 E-5.19 | V entry instance class | L1 gate + tick paths | no |
| `pvp_only` | 09 E-9.7a | `CompatRule.pvp_only` | legality, allocation pool | no |
| `FinisherMode::Ground` | 00 T-34 | `scenario.rs:713` | no consumer yet | trivially |
| class (c) stack counts (Bellicose, Primary Overcharge, Thrall Pact …) | 04 §4.1 stat-level triggers, §5.5 | `StackModel` with `unbounded`/`default_count` | existing class (c) path | yes |
| `attack_gate = mproj_mode(universal_only)` | 04 §4.2, §5.13 rule 3 | `HitFilter.mproj_mode` (T13d) | `compile/scope.rs:132-135` | yes (needs M3a data) |

---

## 3. Twins

Twin files are `crates/wfd-engine/tests/spec_vectors/nn.toml` (format `spec_vectors/twin.rs`). "Today" = the dev head
code; no case was run. A new twin case gets `pending` on the task that makes it pass; `external` cases name a unit
test.

### 3.1 New vectors

| TV | Doc | Twin | Evaluator path | Passes today? | Reason |
|---|---|---|---|---|---|
| TV-01-40 | 01 E-1.1 | new in 01.toml | stage `base_vector` (adapter takes `m_str` as input, `stage_registry.rs:388`) for B', q and totals; the m_str values themselves need L0/L3 (scenario, or an adapter input `str_ex`) | stage cases with m_str given: likely yes (formula unchanged, UNVERIFIED); m_str from Str + Str_ex: no | needs `str_exalted_add` (T13e) |
| TV-02-27 | 02 E-2.4, E-2.11 | new in 02.toml | stage `crit_chance` (`m_cc` input, `stage_registry.rs:645-655`), stage `status_chance` (Felarx: SC_abs given per attack) | yes for stage cases with M_cc given as the product (CC·M_cc and the floor order are unchanged, `resolve/crit.rs:164`); the Crystallize row needs a `cc_set` input; the product of members (custom p.d with King's Gambit → 0) only through L1 | needs `CcMul` and `Bodyshot` (T13e) for a compile test or scenario |
| TV-03-42 | 03 §9.8 | new in 03.toml | stage `dot_tick` (`stage_registry.rs:1029`: `seed`, `plus_one`) for SLA, TOX, BLA; the ELE row needs a two-proc group the adapter has no input for | SLA/TOX: likely yes (seed XH and `plus_one = false` are inputs, UNVERIFIED); BLA and the ELE group: UNVERIFIED / no | engine path that seeds the Encumber proc of an extra hit is T16b |
| TV-04-57 | 04 §4.2, §5.3, §5.6 | new in 04.toml | scenario (curated Necrophagic Vigor, Dreadful Killshot, Airburst Rounds, Critical Surge, Thrall Pact in a fixture pair) | no | needs `value_cap` (T42, T13e) and scenario files (T17v) |
| TV-05-44 | 05 E-5.10 | new in 05.toml | stage `effective_armor` + `armor_dr` (as TV-05-10) | no | adapter and `ArmorStrips` have no Puncture term (T13e) |
| TV-06-46 | 06 §5.9 | new in 06.toml | stage `schedule` (adapter `schedule/ranged.rs:1464`) | no | no `on = fire`, no stacks, no n_load gain (T13e) |
| TV-07-32 | 07 E-7.46 | new in 07.toml | scenario (Genesis melee fixture, T-44 auto/on/off, T-02 modes); AS rows also stage `melee_timing` | no | needs T-44 (T42), form scope, evolution-I pick, M_as (T13e); scenario file T17v |
| TV-08-36 | 08 E-8.2, E-8.11 | new in 08.toml (after T15c merges) | external: an `ev/dot.rs` or `mechanics/proc_after_ticks.rs` unit test of the expected first Toxin tick | TOX value 63.106875: possibly (Debilitate DoTs are registered with seed S·(1+F)·E[c] and no "+1", `mechanics/proc_after_ticks.rs:85`), UNVERIFIED; the "no group +1" (π°) part: no | π°/o_k split (T16c) |
| TV-08-37 | 08 E-8.9 step 4d | new in 08.toml (after T15c merges) | external EV unit test; MC check external in `mc/tests.rs` | no | `target_undamaged` (T16c, T16b) |

### 3.2 Changed vectors (round A and round B)

| TV | Doc | Twin today | Change | Evaluator path | Passes today? | Reason |
|---|---|---|---|---|---|---|
| TV-07-01 | 07 E-7.2 (round A) | 07.toml, 2 stage cases `melee_timing`, not pending | new row ΣAS 1.45 with M_as 0.65 | stage `melee_timing` | no | adapter reads only `sum_as` (`resolve/melee.rs:363`) (T13e) |
| TV-07-04 | 07 E-7.20 (round A, B) | 07.toml, 3 scenario cases `pending = "T17v"` | new case Ack & Brunt X⁰ = 150 → 1,987.5 | scenario | no | `stance_exempt` (T13e), flag in data (T29b), scenario (T17v) |
| TV-07-25 | 07 E-7.13 (round A) | 07.toml, 8 scenario cases `pending = "T17"` | Praedos slam g⁺: 6.0 and 10.0 | scenario `combo.e_gain` | no | g⁺ (T13e); probe (T17) |
| TV-05-32 | 05 §4.3 (round A) | 05.toml, 8 scenario cases (6 `T17`, 2 `T17v`) | Denial Bursa, Auditor, Ancient Protector, Tarask Bursa, Necramite | part derivation is the pipeline's; recommend `external` cases naming a `derive::enemies` test, plus scenario probes | no | rule M append and `Body` general (T18d); hand rows (T29b) |
| TV-02-10 | 02 E-2.15 (round B) | 02.toml, 12 scenario cases `pending = "T17v"` | Flashing Bleed bullet (E[X_SLA] 0.06 / 0.048, 0.485 / 0.388, pair 0.7425) | scenario | code: yes once data exists (a `proc_on_event` without `chance_if` is Flashing Bleed, `mechanics/proc_on_event.rs:54-62, 86-105`), UNVERIFIED | curation (T29b), scenario (T17v) |
| TV-02-12 | 02 E-2.17 (round B) | 02.toml, 15 scenario cases (11 `T17v`, 4 `T16b`) | T-41 row (P_enc 0.14736); MS 1.9 row e_i and P_enc as Σ w_ι·e_i | EV `encumber_pass`; MC | no | `ev/distinct.rs:315-320` forms 1 − Π(1 − w·a) (0.15168 and 0.318760218624 instead) and is not wired (T16c, T16b) |
| TV-02-26 | 02 E-2.20 (round B) | 02.toml, 4 scenario `T17v` + 1 external MC | new row SC0 0.25, ΣSC_rel 1.00: E[N_ELE] 0.55, A_ELE 0.49; SC note on the two old rows | scenario, MC external | no | fixed 0.20 (`mechanics/proc_on_event.rs:54-62`; data note `prototype_shock_coils.toml:15`) (T16b, T29b) |
| TV-04-23 | 04 §5.5 (round B) | 04.toml, 4 scenario cases `pending = "T17"` | note: m_e = 60 (not 54) | scenario | unchanged cases still valid; optional new case | Bellicose becomes a class (c) count in data (T29b) |
| TV-04-56 | 04 E-4.21 (round B) | 04.toml, 4 external cases (T15b `window_exact` tests) | new (e) 1.607273 / 1.507273; (f) 1.593797 / 1.572082 | external EV tests; MC checks | no | per-position chain, extra-hit units without CC, b once per grid time (T16c, T16b) |

All changed vectors only add numbers, so the existing cases keep passing `spec_conformance`'s transcription check
(UNVERIFIED: not run). TV-07-32 is new in round A; TV-07-01, -04, -25 and TV-05-32 are round A's extensions.

### 3.3 Runners

New `pending` values need `ENGINE_TASKS` (`spec_conformance.rs:17-20`) and `RUNNERS` (`spec_vectors.rs:31-34`)
entries and an ignored `pending_<task>` runner each (T42 adds them for T13e, T16c, T18d).

---

## 4. Proposed task split

Order: **T42** first (it carries the branch to green); then **T13e** and **T18d** in parallel; then **T16b** and
**T16c** in parallel (both also after T15c merges); **T29b**, **T17**, **T17v** as planned with the additions below.

### T42 Spec rounds A and B landing (new)

- **Scope**: merge `dev` into `wip/spec-B`; every model type of section 2 (serde defaults, variants appended),
  registry rows, `MultStage::CcMul`, `CompatRule.pvp_only`, `FrameMod.ability_source`, `Toggles.incarnon_form`,
  `FinisherMode::Ground`, `TOGGLE_MAP` T-44, `toggles.toml` T-44 and T-34 `ground`, i18n strings, legality key
  `compat.conclave`; `BUNDLE_SCHEMA_VERSION` 4; `gen-schema`, `gen-ts`, `data/generated` rebuild; mult-group rows
  `battacor_charges` and the `cc_mult` groups; L1 guards that make every not-yet-evaluated construct unsupported
  (T13d precedent); twins of section 3 with `pending` markers and the new runners; `08.toml` (TV-08-36, -37) only
  after T15c has merged; then merge the branch into dev.
- **Depends**: none to start; the `08.toml` step and the merge wait for T15c's merge.
- **Owns**: `crates/wfd-model/**` (src and tests), `data/curated/rules/{toggles,mult_groups}.toml`,
  `data/curated/schema.json`, `frontend/src/api/generated/**`, `frontend/src/i18n/en/{schema,server}.json`,
  `data/fixtures/mini/manifest.json`, `data/generated/**` (this rebuild only), `crates/wfd-engine/tests/{spec_vectors.rs,
  spec_conformance.rs,spec_vectors/*.toml}`, the guard lines in `crates/wfd-engine/src/compile/{lower,conditions}.rs`.
- **Effort**: high: broad but mechanical; every model change ripples through serde forms, the schema, TS types, the
  bundle version and ~60 twin cases whose numbers `spec_conformance` checks against the text.
- **Acceptance**: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test
  --workspace`; `cargo xtask spec-sync --check` (T-44 present, compat flags unchanged: no new `Compat` register row);
  `cargo xtask spec-vectors --check`; `cargo test -p wfd-model --test rules_tables` (T-01 … T-44); `cargo run -p
  wfd-datagen -- build --offline --out target/gen && diff -r target/gen data/generated`; round trip of every new
  readable form (`crates/wfd-model/tests/domain_examples.rs`).

### T13e Spec AB constructs: compile, resolve, schedule, enemy stage (new)

- **Scope**: sections 1.2 and 2: melee form scope and evolution-I pick, form-only attack evaluability, M_as, g⁺, X⁰,
  m_str with Str_ex, Bodyshot and the M_cc product in the crit stage, beam length, Flensing Spikes stage term and
  adapter, V entries without DoT ticks (L1 side), frame-mod `ability_source` gate, `value_cap` for class (c)/(u),
  `on_fire` and stacking timing buffs with n_load gain and reset-before-gain in the schedule, `final_burst` schedule
  flag, `External`/`OnFullBurstHit`/`Undamaged`/`trigger_cond` lowering, Conclave and T-44 legality, allocation pool,
  effect smoke; remove the T42 guards it satisfies; stage adapters (`melee_timing` `m_as`, `effective_armor`
  `s_pun`/`n_pun`, `schedule` stacks, `crit_chance` `cc_set`).
- **Depends**: T42.
- **Owns**: `crates/wfd-engine/src/{compile/**,assemble.rs,state.rs,stats.rs,stage_registry.rs}`,
  `resolve/{base,crit,melee,point,firing,scalar,composition}.rs`, `schedule/{mod,ranged,melee}.rs`,
  `enemy/{armor,scaling,layers,parts}.rs`, `crates/wfd-data/src/legality/**` and its tests,
  `xtask/src/effect_smoke.rs`, twins `01.toml`, `05.toml`, `06.toml`, `07.toml`, `02.toml` (TV-02-27 only; before
  T16b starts), `data/fixtures/mini/extra/T13e.*`.
- **Effort**: high: about fifteen independent constructs across L1-L3 and the schedule, each small, several touching
  shared hot paths (scope, base vector, crit stage).
- **Acceptance**: `cargo test -p wfd-engine -- compile resolve schedule enemy` incl. TV-01-40, TV-02-27, TV-05-44,
  TV-06-46, TV-07-01 as stage cases (`--test spec_vectors`, no `pending = "T13e"` left: `-- --ignored --exact
  pending_t13e`); TV-07-32's numbers as a `compile` unit test (1,590.0 / 2,190.0 / 12,720.0 / 17,520.0, AS 1.9 and
  0.975, `incarnon.form` reported); `cargo test -p wfd-data` (`compat.conclave`, T-44 legality); `cargo xtask
  effect-smoke` (evolution-I perks probed); the DoD set.

### T16c Spec AB EV (new)

- **Scope**: section 1.3: Enervate per-position chain and mixtures, `target_undamaged` step 4d (window, steady, TTK,
  kernel), `trigger_cond` probabilities, tick and pulse trigger units, `on_full_burst_hit` units, `uses_own_trigger`,
  `value_cap` distributions, Flensing Spikes in ARM, Debilitate π°/o_k split, Encumber Σ w_ι·e_i with factorised
  w_i' and its kernel wiring (taken from T16b's carried EV item), the same constructs in T15c's `window_fast`, `bound`,
  `opt_kernel`, `ttk`; removes the T42 EV guards.
- **Depends**: T42, T13e, T15c merged.
- **Owns**: `crates/wfd-engine/src/ev/**`, `spec_constants.rs` (its section), twins `03.toml`, `04.toml`, `08.toml`,
  `benches/{steady,window,bound}.rs`.
- **Effort**: xhigh: the step-4d σ0 conditioning and the per-position Enervate chain are new algorithms in the kernel
  and walk, with exactness claims the vectors pin and a performance budget T15c just set.
- **Acceptance**: TV-04-56 (e), (f), TV-08-36, TV-08-37, TV-02-12's EV rows, TV-04-21 unchanged;
  `cargo test -p wfd-engine -- ev`; `cargo test -p wfd-engine --test properties`; `cargo bench -p wfd-engine --bench
  window -- --quick` within T15c's targets; no `pending = "T16c"` left.

### T18d Spec AB pipeline and data tools (new)

- **Scope**: section 1.5: `pvp_only` from {{PvPItem}} (fetch, pins, lock), rule M Body append and `Body` general,
  `body` fallback order, `mproj_mode` rules M2, M3, M3a, the form role of form-only melee attacks, beam-length stat
  lines, `FrameMod.ability_source`, validator rows; rebuild `data/generated`.
- **Depends**: T42 (fields). Runs in parallel with T13e (no shared file).
- **Owns**: `crates/wfd-datagen/src/{fetch,wiki,join,derive,validate,spec_tables}/**` and tests,
  `data/curated/rules/{attack_roles,stat_lines}.toml`, `research/tools/wiki-pins.tsv`, `data/sources.lock.toml`,
  `data/generated/**` (after T42's rebuild).
- **Effort**: medium: one new fetch class (about 155 pages) and local derive rule changes, each with a datagen test.
- **Acceptance**: `cargo test -p wfd-datagen` (rule M cases of TV-05-32 as `derive::enemies` tests: Ancient Protector
  body P 1, Tarask Bursa, Necramite P 2 general, Denial Bursa and Auditor with their hand rows; `pvp_only` on Kill
  Switch, false on Double Tap; M3a on the spectral projectiles); `wfd-datagen build --offline --out` identical to
  `data/generated`; the DoD set.

### Folded into existing tasks

- **T16b** (MC, `mechanics/`, `status/`): section 1.4 (Enervate MC rules, U flag, `uses_own_trigger` gain order,
  reset-before-gain, tick/pulse gains, burst units, `final_burst`, `value_cap`, Shock Coils scaling, Encumber on extra
  hits with seed XH and no "+1", live n_PUN, no-DoT-tick V entries, `dup/xh/` keys). Its EV part of the Encumber item
  moves to T16c. Depends add T42, T13e and T15c merged (its slide-gate item R-T13d-1 edits `ev/kernel.rs`, a T15c
  file: give that line to T16c, or start T16b after T15c merges). Owns twin `02.toml` after T13e. Effort: xhigh
  (unchanged order of magnitude, more items).
- **T29b**: section 1.6. Depends add T13e (constructs evaluable) and T18d (Conclave flag, roles); it rebuilds
  `data/generated` after T18d.
- **T17**: section 1.7 (G-26, G-27 in the deviation flag; touched rows D-709 … D-711, D-425 … D-429, D-515, D-613,
  D-913; T-44 in the report's toggles).
- **T17v**: the scenario cases of section 3 (TV-01-40 m_str scenario, TV-02-10/12/26 rows, TV-04-57, TV-05-32 probes,
  TV-07-04, TV-07-32) after T13e, T16b, T29b.
- **T15c**: nothing added while it runs; its files go to T16c afterwards.

**Which task carries the branch to green**: T42. It lands the spec commits on dev together with the model, the
toggle map, the guards and twins whose every new case is `pending` or `external`, so `cargo test --workspace`,
`spec-sync --check` and `spec-vectors --check` pass; each later task removes its own `pending` markers.

---

## 5. Architecture-doc updates

### domain-model.md

- §6 Items: `ItemKind::FrameMod.ability_source`; `CompatRule.pvp_only` (09 E-9.7a).
- §9.3 Toggles: row T-44 `toggles.incarnon_form` (auto/on/off, default auto); T-34 gains `ground`; L490/L1942
  "T-01 … T-43" → T-44.
- §10 Registry: rows `beam_length_pct`, `beam_length_flat`, `str_exalted_add`, `melee_as_mult` (with its aggregate),
  `combo_gain_perk` (and the per-input slide row), `incarnon_flat_exempt`, `strip_pun`; `cc_final_mul` reworded
  (M_cc is a product, `CcMul` stage).
- §11.1 Types: `TriggerId::{External, OnFullBurstHit}`; `TargetPred::Undamaged`; `ShotPos::FinalBurst`;
  `StackModel.{value_cap, uses_own_trigger, gain_from}`; `duration = "none"` alias; `EffectDef.stance_exempt`;
  `BodyPartSel::Bodyshot`; `Scope.form` documented as the melee form state on melee weapons (07 E-7.46), the attack
  role on ranged ones; trigger filters of a gain event as `trigger_cond`; tick-unit marker.
- §11.2: `proc_on_event` chance scaling (Shock Coils).
- §12.1/§12.2: class of the new triggers; `target_undamaged` is class (a) but a schedule state (0 under `none`, never
  assumed); `value_cap` in the class (c) row of the compile table.
- §14 Multiplier groups: `battacor_charges` (G), stage `cc_mult` and its groups.
- §16 Examples: Ack & Brunt `stance_exempt`, a Genesis form perk with `form = "incarnon"`, Leaded Gas, Dreadful
  Killshot, Burning Hate, Felarx per-form SC_abs, Accumulating Whipclaw.
- §17 Coverage matrix: the new rows.

### engine.md

- §3 Compile levels: L1 form_on(W) and the synthesized evolution-I pick; form-only attacks dropped when off; X⁰ row;
  Str_ex at L3 beside the `derive` factor; `value_cap` in class (c) coefficients; frame-mod ability gate.
- §4 Resolve: ST-1 X⁰ split; m_str with Str_ex; crit stage M_cc product and bs_i; beam-length range; M_as in the melee
  timing.
- §5 Schedules: stacking timing buffs, `on_fire`, n_load gain, reset before gain; final-burst flag; g⁺.
- §6 Enemy side: s_pun·n_PUN in Σ_add; V entries without DoT ticks.
- §7.3 Window walk: Enervate (h, b, f) per position; tick/pulse/burst units; `trigger_cond`; `uses_own_trigger`;
  `value_cap`; §7.1 kernel step 4d and the PUN-in-ARM grouping; §7.6 gap list G-1 … G-27 (L784-790).
- §8.1/§8.2 MC: U flag; gain order of `uses_own_trigger` and tick units; `dup/xh/` keys.
- §14: test-vector counts and the new runners.

### pipeline.md

- §5 Enemy body parts (L280): rule M Body append, `Body` general, `body` fallback order, empty table row.
- Mod records: `pvp_only` from {{PvPItem}} for `Conclave = true` records, fetch class and failure rule (09 §1.5 rule 4).
- Attack derivation: `mproj_mode` rules M1-M4 incl. M3a (today only M1 exists in code); form role of melee form-only
  attacks; report of melee projectiles left at M4.
- Stat lines: beam-length rows; `FrameMod.ability_source` from `IsAbilityAugment`.
- §7 Validator rows: `stance_exempt`, `form`, `value_cap`, frame-mod §5.7 buckets.

### testing.md

- §1/§2.1: vector counts (L19 says 156; the docs now define more) and the new runners `pending_t13e`, `pending_t16c`,
  `pending_t18d`.
- §2.2: guards for not-yet-evaluated constructs (each removed with a test), EV/MC parity tests for
  `target_undamaged`, `uses_own_trigger`, tick units and the Enervate chain.
- §4 Data pipeline: `derive::enemies` rule M cases, `pvp_only` fixture pages.

---

## 6. Risks and unknowns

1. **Step 4d costs a second state per event.** 08 E-8.9 step 4d: "X_on|σ0 and X_off|σ0 with U true and false given
   that no earlier instance landed: step 4b's conditioning with every event before e removed (every group; Heat by
   E-8.6 with π_f = 0; r_f = 0 in E-8.27; no flat strip)". The kernel must evaluate events with 0 < P_U < 1 twice under
   a different expected state. With f_a = 1 only the first event needs it; with T-41 f_a < 1 every early event does,
   which hits T15c's per-event budget (engine.md §13). Implementable; cost unknown.
2. **Enervate steady state over a period.** 08 E-8.15b: "the chain iterated over whole periods from (0, 0, 0) until
   its distribution at the period start repeats within 1e-12". The state (h, b, f) with h up to the counter cap
   times the period's unit count can be large for multishot shotguns with explosions; convergence is geometric but
   unbounded in the text. T15c's `Kernel::score` (≤ 1 µs target) must precompute it per scenario.
3. **Heat-pulse trigger units may exceed probability 1.** 08 E-8.15: "one per Heat pulse point g … with P = Σ_k
   ι_k·(Σ_live P_l at g) over the ignitions k whose pulse grid holds g". As written this is an expected count of live
   entries, not a probability (a pulse needs only one live episode); several overlapping ignitions can push it above 1.
   I read it as needing a clamp or the probability that an episode is live; ask the spec owner before T16c codes it.
4. **w_i' needs the factors of w_ι.** 02 E-2.17: "w_i' = P(i' exists | i exists): the existence weight w_ι of 08 E-8.2
   with each of its factors that i's existence implies set to 1". `ev/distinct.rs` `EncInstance` carries one scalar
   `w`; the T-41, frac(MS) and duplicate factors must be carried separately.
5. **T-44 `auto` with per-effect T-02 overrides.** 00 T-44: "`auto` is on under T-02 `all_max` and `simulated` and off
   under `none`". `ConditionPolicy.overrides` (domain-model.md §9.4) can set effects to other modes; the text does not
   say whether `auto` follows the global mode only. Assume the global mode; record it.
6. **Evolution I has no slot.** E-7.46 needs the evolution-I effects to apply, but `Build.incarnon` has no tier-1 slot
   (T18b-R2) and `compile/sources.rs:77-91` builds picks from it. A synthesized pick (`SlotId::Inc(1)`) touches pick
   keys, `BuildSum` partial sums and the optimizer's dominance (R-T13d-2's note on picks outside `BuildSum.attacks`).
7. **Reusing the `INCARNON_FORM` role for melee form-only attacks.** On ranged weapons the role means a separate
   attack with its own magazine and scope by role (`compile/scenario.rs:165-180`, `resolve/firing.rs:962, 1038`,
   `schedule/ranged.rs:1890`, `crates/wfd-data/src/legality/ctx.rs:376-385` SEMI tag). Tagging the spectral projectiles
   with it could pull them into those paths; a melee-specific role (or a melee guard everywhere) is safer.
8. **M_cc product versus the registry.** No product aggregate exists (`stats.rs:39-52`); a `CcMul` mult stage works but
   its conditional members (Deadly Maneuvers, class (c)) enter a nonlinear stage, so EV needs the on/off mixture of
   E-8.9 step 4c per member. The same applies to `melee_as_mult` if a second source ever appears.
9. **Class (c) `decay` on a user count.** 04 §5.6 Accumulating Whipclaw: "`decay` `idle(10, 0.025)` … class (c) stack
   count m_e (user input, default 10)", while 04 §4.3 says for user-driven counts "the state machine is not run for
   them". The decay cannot act on a user count; the engine should ignore it (data note), not implement it.
10. **No-DoT-tick V entries in the tick path.** 05 E-5.19 asks V to skip E-13 ticks but keep Blast host hits. Today V
    reaches ticks through the attack's `vuln_add` slots at tick time; a per-entry instance class needs a separate slot
    set or a gate both tick paths honour. The exact current tick path was not traced (UNVERIFIED).
11. **Bundle version and data rebuild contention.** T42 bumps `BUNDLE_SCHEMA_VERSION` and rebuilds `data/generated`;
    T18d and T29b rebuild it again. They must run in that order; T15c's fixture extension pair
    (`data/fixtures/mini/extra/T15c.json`) may need the new `schema_version` at merge.
12. **TV-08-36 may already pass partly.** `mechanics/proc_after_ticks.rs:85` seeds Debilitate DoTs as the spec now
    wants; if the kernel also counts those procs in the ELE/GAS "+1" presence (`ev/dot.rs:127-154`) the TOX value can
    still match while the group "+1" is wrong. Only a run tells; T16c should test both terms.
13. **Twin-file ownership.** Pending markers live in shared twin files. The split above gives each file to one task
    at a time (T13e: 01, 05, 06, 07 and TV-02-27 in 02 before T16b; T16b: 02; T16c: 03, 04, 08); T17v needs them after.

No spec rule was found that cannot be implemented as written, except risk 3 (a probability that the formula does not
bound) and risk 9 (a decay on a count the state machine never runs), both of which need a one-line spec clarification
rather than code.
