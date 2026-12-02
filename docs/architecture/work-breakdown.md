Status: reviewed (architecture)

# Work breakdown

Ordered implementation tasks, one agent each. Every task lists what it depends on, the files it owns (only the owner
writes them), the public interfaces it must provide or honour, the spec sections it implements, and the commands that
must pass for acceptance. Tasks in the same wave run in parallel; a later task starts when its own dependencies are
accepted, not when the whole previous wave is.

Read first: `overview.md` (decisions), `domain-model.md` (types), and the document of your area. The spec
(`docs/mechanics/00-09`) is normative for every number and rule; all ten documents exist, so every engine and data task
names the spec sections it implements, and no code is written against research findings where a spec section exists
(section 2.4).

Contents: 1 Waves and critical path · 2 Rules for every task · 3 Wave 0 · 4 Wave 1 · 5 Wave 2 · 6 Wave 3 · 7 Wave 4 ·
8 Ownership map

---

## 1. Waves and critical path

```text
Wave 0  T01a workspace + model types ─► T01b API DTOs + TS/JSON schema ─┐
                                    └─► T01c xtask (spec-sync, lints)   ├─► T02a engine skeleton · T02b data + buildcode
                                                                        │   skeletons · T02c datagen skeleton ·
                                                                        └   T02d optimizer + server skeletons
Wave 1  T03 mini fixtures · T03b rule tables · T03c melee hand tables · T04 wfd-data · T05 datagen sources ·
        T06 engine compile · T07 engine enemy · T08a ranged schedule · T08b melee (07) · T09 spec-vector twins ·
        T10 build codes · T11 server skeleton · T12 frontend foundation
Wave 2  T13 resolve · T13b gated elements · T03d fixture round · T13c L2/L3 follow-ups · T14 status + mechanics · T15a EV kernel + steady ·
        T15b EV window walk · T15c EV bound, fast, TTK, Kernel · T16 MC · T17 outputs, compat, probes ·
        T17v vector scenarios · T18 datagen join/derive/emit · T19 effects machinery ·
        T20-T29 curation (ten batches) · T30 frontend loadout · T31 frontend target + results
Wave 3  T32 optimizer core · T33 optimizer driver · T34 server integration · T35 frontend optimizer + data pages ·
        T36 oracle harness · T37 performance · T38 end-to-end completion · T39 packaging
Wave 4  T40 accuracy audit · T41 documentation pass
```

| Task | Name | Depends on |
|---|---|---|
| T01a | Workspace and model types | — |
| T01b | API DTOs, message keys, TypeScript and JSON-schema generation | T01a |
| T01c | xtask foundation: spec-sync, lint-engine, ci, doc-check | T01a |
| T01d | Contract sync to the final spec (manager-added) | T01a, T01b, T01c, T03 |
| T02a | Engine skeleton and internal contracts | T01a, T01b |
| T02b | `wfd-data` and `wfd-buildcode` skeletons | T01a, T01b |
| T02c | `wfd-datagen` skeleton | T01a, T01b |
| T02d | `wfd-opt` and `wfd-server` skeletons | T01a, T01b |
| T03 | Mini fixture bundle and scenarios | T01a |
| T03b | Rule tables (real data) | T01a |
| T03c | Melee hand tables 9-A to 9-E (real data) | T01a |
| T04 | `wfd-data` and legality (09) | T02b (T03 for tests) |
| T05 | Data pipeline: sources, fetching, parsing | T02c |
| T06 | Engine compile L0-L2, monotone classes, elements | T02a (T03 for tests) |
| T07 | Engine enemy side (05) | T02a (T03 for tests) |
| T08a | Engine ranged firing stats and schedule (06) | T02a (T03 for tests) |
| T08b | Engine melee: tables, timing, combo, plans, schedule (07) | T02a (T03 for tests) |
| T09 | Spec-vector harness and twins (00-09) | T02a, T03 |
| T10 | Build codes and inspiration links | T02b (T04 for import; T03 for tests) |
| T11 | Server skeleton | T02d (T04 for real data) |
| T12 | Frontend foundation | T01b |
| T13 | Engine resolve (ST-1..ST-7) and assembly | T06, T08a, T08b |
| T13b | Gated element outcomes (manager-added) | T13 |
| T03d | Fixture round (manager-added) | T13 |
| T13c | L2/L3 follow-ups (manager-added) | T13b, T14 |
| T13d | Effect constructs follow-up (manager-added) | T13c, T19c |
| T13e | Spec rounds A and B: compile, resolve, schedule, enemy, legality (manager-added) | T42; spec round C |
| T14 | Status effects and mechanics | T13, T07 |
| T15a | EV kernel and steady metrics | T13, T14, T07, T08a, T08b |
| T15b | EV window walk | T15a |
| T15c | EV bound, fast window, TTK, optimizer kernel | T15b |
| T16 | Monte Carlo simulator | T13, T14, T07, T08a, T08b |
| T16b | Monte Carlo follow-ups (manager-added) | T15b, T42 |
| T16c | Spec rounds A and B: EV (manager-added) | T42, T13e |
| T16d | Spec rounds A and B: Monte Carlo constructs (manager-added) | T42, T13e, T16b |
| T17 | Outputs, compatibility profile, traces, probes, EV vs MC | T15c, T16 |
| T17v | Spec-vector scenarios (manager-added) | T17, T13b |
| T18 | Data pipeline: join, derive, spec tables, emit, bundle | T04, T05, T03b, T03c |
| T19 | Effects machinery, validators, curation tools, effect smoke | T18 |
| T18b | Bundle placement of curated buffs, custom stats, sets and Incarnon families (manager-added) | T19 |
| T18c | Derive and import follow-up (manager-added) | T19c |
| T18d | Spec rounds A and B: pipeline and data tools (manager-added) | T42 |
| T19b | Curation tools follow-up (manager-added) | T18b, T20, T22 |
| T19c | Effect-smoke coverage (manager-added) | T19b |
| T19d | Curation tools follow-up 2 (manager-added) | T19c, T27, T28 |
| T20-T29 | Curation batches | T19 (authoring may start after T01a against `data/curated/schema.json`) |
| T29b | Curation fixes (manager-added) | T13d, T18c, T19d, T13e, T18d, T16b |
| T30 | Frontend loadout | T12 (MSW mocks; live API once T34 is accepted) |
| T31 | Frontend target and results | T12 (as T30) |
| T32 | Optimizer core | T15c, T04 |
| T33 | Optimizer driver | T32, T16 |
| T34 | Server integration | T11, T17, T33, T10, T18 |
| T35 | Frontend optimizer and data pages | T12, T34 (mocks before) |
| T36 | Oracle harness and golden recordings | T17, T10 |
| T37 | Performance | T15c, T16, T32 |
| T38 | End-to-end completion | T30, T31, T35, T34 |
| T39 | Packaging | T34, T38 |
| T40 | Accuracy audit | T36, T33, T20-T29 |
| T41 | Documentation pass | all |
| T42 | Spec rounds A and B landing (manager-added) | T15c, spec round B |

Critical path: T01a → T01b → T02a → T06 → T13 → T14 → T15a → T15b → T15c → T32 → T33 → T34 → T38 → T39. Curation
(T20-T29) is the largest effort and runs alongside waves 2-3; the mini fixture bundle lets every other task proceed
before it finishes, and coverage thresholds ratchet per batch instead of blocking anything (pipeline.md §7).

---

## 2. Rules for every task

### 2.1 Contract freeze

- T01a-T01c and T02a-T02d define every shared interface: `wfd-model` types, crate public APIs, engine internal types,
  stage and mechanic signatures, MC state and event types, API DTOs, message keys, the curated TOML schema, the bundle
  JSON layout, the xtask command list. Each is frozen when its task is accepted.
- A task that needs a change to a frozen interface records it in `CONTRACTS.md` (date, task, change, reason,
  affected tasks), makes the smallest backward-compatible change (new optional field, new enum variant with
  `#[serde(other)]` fallback, new function), and regenerates TypeScript types. A breaking change needs the manager's
  approval before it is merged.
- Workspace dependencies are declared once by T01a in `[workspace.dependencies]`; crates use `dep = { workspace = true }`.
  A new dependency is a `CONTRACTS.md` entry. Frontend dependencies are declared by T12 in `frontend/package.json`
  with the exact versions of frontend.md §1.

### 2.2 File ownership

Only a file's owner (section 8) edits it. To avoid conflicts on shared collections:

- Message keys: Rust `MessageKey` variants live in `crates/wfd-model/src/message/<area>.rs`, one file per area owned
  by the area's task; frontend strings live in `frontend/src/i18n/en/<feature>.json`, one file per feature folder,
  merged at build time.
- Fixture data: `data/fixtures/mini/` is owned by T03; a later task that needs more fixture entries adds a new file
  `data/fixtures/mini/extra/<task-id>.json` (the loader merges `extra/*.json`). Extension files come in pairs:
  `extra/<task>.json` plus `extra/<task>.SOURCES.md`, which cites each of its records the way `mini/SOURCES.md`
  does; `every_record_cites_a_source` reads both (`data/fixtures/README.md` "Extension files"; ruling on R-T09-7 and
  T10-4, CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"). A task that removes the `pending` marker of a
  scenario spec vector (`crates/wfd-engine/tests/spec_vectors/*.toml`) writes the vector's scenario file under
  `data/fixtures/scenarios/` and the records it needs as its own pair, or restates the case as a stage case of its
  own function (R-T09-7).
- Server routes: one module per route group (`crates/wfd-server/src/routes/<group>.rs`).
- xtask: `xtask/src/main.rs` (T01c) registers every subcommand of overview §3 from the start; each subcommand is its
  own module owned by the task named in section 8 (a stub prints the owning task until then). The owning task of a
  command may add its `mod x;` line and its `run: Some(x::run)` entry to `xtask/src/main.rs`, nothing else
  (CONTRACTS.md C-21). `xtask/Cargo.toml` is owned by T01c; other tasks change it through a CONTRACTS.md entry.
- Shared crate files (the C-21 pattern, contract review C-31, T02c-R2, T02d-6, ENG-17): a crate manifest and the
  shared files of a crate have one owner (section 8), and another task changes them only through a CONTRACTS.md entry,
  adding exactly what it needs: `crates/wfd-engine/{Cargo.toml, src/error.rs, src/cancel.rs}` (T17; any engine task
  adds its dev-dependencies, `[[bench]]` entries and `EngineError` variants, T09 first),
  `crates/wfd-engine/src/instance.rs` (T14; changed by T15a and T16; ENG-R5), `crates/wfd-datagen/
  {Cargo.toml, src/{lib,config,error,progress,cli}.rs, tests/cli.rs, tests/fixtures/{input_tree,curated_binary,
  curated_bad_toml}/**}` (T18; changed by T05 and T19), `crates/wfd-opt/Cargo.toml` (T32; changed by T33).
  `crates/wfd-engine/src/spec_constants.rs` (T13): the formula constants of overview.md I-1 (domain-model.md §7);
  every engine task appends its own section, headed `// ---- <doc> (<task>) ----`, with each constant's equation id,
  and records it in its CONTRACTS.md entry (ruling on T07-R1, T08a-R7, T08b A-2).
  `crates/wfd-engine/src/stage_registry.rs` (T09): T09 registers the stage functions that exist when it runs; a task
  that writes a stage function later (T08b, T13, T14, T15a, T15b, T16: the stage names of engine.md §14, where
  `heat_strip` (03 E-3.8) is T14's and `heat_strip_counter` (08 E-8.6, E-8.7) T15a's and T15b's) adds its own
  registry entry the same way. `heat_strip_counter` is one entry: T15a adds it (steady, E-8.7) and T15b extends its
  adapter for the window inputs (E-8.6) through a CONTRACTS.md entry (registry names are unique; P3-5).
- Curated data: each curation task owns disjoint directories of `data/curated/` and its own coverage file
  `data/validation/coverage/<task>.toml` (section 8).
- `data/generated/` is a build output: any data task regenerates it with `wfd-datagen build --offline` and commits the
  diff with the source change that caused it; conflicts are resolved by regenerating, never by hand.

### 2.3 Definition of done (every task)

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                     # plus the task's own acceptance commands
cargo xtask spec-sync --check              # once T01c is accepted
```

Frontend tasks add `npm --prefix frontend run lint && npm --prefix frontend run typecheck && npm --prefix frontend test -- --run`.
`cargo xtask ci` is not a merge gate before T38 (its datagen gates run `todo!` bodies until T05, T18 and T19 land):
merges run this list plus the task's own acceptance, and `cargo xtask ci --keep-going` is informational (ruling on
T02c-R4).
Data tasks first run `cargo run -p wfd-datagen -- fetch --from-lock` once per fresh worktree (pipeline.md §3.3; it
needs network access to the allowed hosts of pipeline.md §3.1); no task depends on the gitignored
`research/external/cache/`. Code cites the spec (`// E-12`, `// D-026`, `// 03 §10.4`) where it implements a rule.
Unsourced mechanics are not added (CLAUDE.md). No commits of `research/external/` or `.cache/`.

### 2.4 Spec alignment

- Every topic document 00-09 exists; each engine and data task below names the sections it implements, and the spec
  wins over research findings and over this architecture where they differ (overview §6.2).
- Spec conflicts and proposals are requests to the manager (overview §6.2, R-1 to R-3) with a provisional choice; a
  toggle a topic document proposes before spec 00 §6.1 lists it is a `Proposed` entry of `TOGGLE_MAP`
  (domain-model.md §9.3). R-1 is settled: 00 §6.1 numbers T-30 … T-43 (T-30 melee plan, T-35 capacity mode, T-36
  lower ranks), and T01d made every entry `Spec` (CONTRACTS.md T01d).
- DSL constructs added by the architecture review without a spec vector yet (`count_within`, `counter_bonus.reset_on
  = heavy`, hit-outcome gates; `Per::Resolved` power curves and `Per::ReloadedFraction` beyond the Plated Round form
  of TV-04-16; R-2) are implemented with unit tests built from the 04 catalogue rows that describe them; items that use
  them stay `draft` (pipeline.md §6.2).

---

## 3. Wave 0

### T01a Workspace and model types

**Depends**: none. **Owns**: `Cargo.toml`, `rust-toolchain.toml`, `.gitignore` (adds `.cache/`, `frontend/dist`,
`frontend/node_modules`, `target/`), `CONTRACTS.md`, `crates/wfd-model/**` except `src/api/**`, `src/message/**` and
`src/compat_generated.rs` (an empty placeholder is created here and handed to T01c).

**Provides**:

- Workspace with the members of overview.md §3 (empty `lib.rs`/`main.rs` for the other crates), `[workspace.dependencies]`
  for every crate of overview.md §3.1 and dev tools (proptest, insta, criterion), `[workspace.lints]`
  (`unsafe_code = "forbid"`, `clippy::float_cmp = "warn"` in engine crates), release profile (`lto = "fat"`,
  `codegen-units = 1`, `panic = "unwind"`).
- `wfd-model` exactly as `domain-model.md` §2-§15 (types, serde, `ts` and `schema` features): ids incl. `LOCAL_KEY_BASE`,
  enums incl. `N_TIER_BINS`, `ComboType`, `StrikeType`, weapons, attacks (`lingering`, `synthesized`, `zoom`), melee
  data (`MeleeData`, `HeavyDef`, `ComboTable`, `Combo`, `Strike`, `MeleeRules`, `MeleeTables`), enemies with
  `BodyPart.tier_add`, `Frame`, items with `Caster`, sets, Incarnon, rivens, `Rules`, `Bundle`, documents
  (`BuildDoc`, `ScenarioDoc`, `CalcInput { x }`, `SeedSel`, `Toggles` with `melee_plan`, `zoom_level`, `capacity`),
  resolved forms, `TOGGLE_MAP`, the effect DSL (`Per::Resolved { curve: ResolvedCurve }`, `Per::ReloadedFraction`,
  `TriggerId::CountWithin`, `OutcomeFilter`, `VulnMask`), mechanic kinds, `MultGroupDef`.
  - `src/stats.rs`: the `define_stats!` registry of domain-model.md §10 with metadata accessors
    `StatKey::meta(self) -> &'static StatMeta { toml: &str, symbol: &str, aggregate: Aggregate, monotone: Monotone, owner: &str }`
    and `StatKey::parse(&str) -> Option<StatKey>` (handles `"forced.SLA"`, `"stack_cap.COR"`, `"vuln_add.HP.HEA"` …).
  - `src/curated.rs` (feature `curated`): the authoring form of curated files (`CuratedItemFile`,
    `IncarnonFamilyFile`, rule-table files of pipeline.md §6.1 incl. `rules/melee/*`, header fields of
    domain-model.md §15.1, binding fields), `deny_unknown_fields`, and `load_curated_dir(&Path)`.
  - `pub mod api; pub mod message;` declared with empty modules for T01b.

**Acceptance**:

```text
cargo build --workspace && cargo clippy --workspace --all-targets -- -D warnings
cargo test -p wfd-model --features curated   # every TOML block of domain-model.md §16 parses into the authoring types;
                                             # serde round trip of every document type; SeedSel accepts "auto" and
                                             # 0 … 2^53 − 1 and rejects 2^53; StatKey::parse round-trips every key
```

### T01b API DTOs, message keys, TypeScript and JSON-schema generation

**Depends**: T01a. **Owns**: `crates/wfd-model/src/{api,message}/**`, `xtask/src/{gen_ts,gen_schema}.rs`,
`frontend/src/api/generated/**` (generated output only), `data/curated/schema.json` (generated).

**Provides**:

- `src/api/{calc,opt,data,catalog,schema,buildcode,error}.rs`: every request/response shape of `server-api.md`
  (`CalcRequest`, `CalcReport` and its parts incl. `ViewEv`, `TtkEv`, `ViewMc`, `TtkDist`, `ParityOut`, `Timeline` with
  `heat_episodes`, `TimelineRequest`, `ExplainRequest`, `Explanation`, `CandidatesRequest`, `Candidate`, `Meta`,
  `Catalog` with `frames`, `WeaponDetail`, `ItemDetail`, `EnemyDetail`, `ScenarioSchema` with `melee_plans`,
  `EncodeResponse { code, path }`, `DecodeResponse`, `OptRequest`, `OptEvent`, `OptResult`, `RankedBuild`, `Score`,
  `Proof`, `JobStatus`, `DataStatus`, `DataCheck`, `DataEvent`).
- `src/message/mod.rs`: `pub struct Message { pub key: MessageKey, pub args: BTreeMap<Box<str>, MsgArg>, pub severity: Option<Severity> }`,
  `MessageKey` assembled from per-area enums (`message/{api,doc,engine,opt,data,import,legality}.rs`).
- `cargo xtask gen-ts [--check]` (ts-rs export to `frontend/src/api/generated/`; every `u64` field carries
  `#[ts(type = "number")]`; `CompatFlags` is not exported, domain-model.md §1) and `gen-schema [--check]`.

**Acceptance**:

```text
cargo test -p wfd-model --features ts,schema  # every JSON example of server-api.md parses into its type; serde round
                                              # trip of every API type; the generated .ts files contain no `bigint`
cargo xtask gen-ts --check && cargo xtask gen-schema --check
```

### T01c xtask foundation: spec-sync, lint-engine, ci, doc-check

**Depends**: T01a. **Owns**: `xtask/src/{main,spec_sync,lint_engine,ci,doc_check}.rs`,
`crates/wfd-model/src/compat_generated.rs` (generated).

**Provides**: `xtask` with every subcommand of overview §3 registered (stubs name their owning task, section 8);
`spec-sync [--check]`: parses spec 00 §5.2 and the "Inspiration differences" register of every topic document 01-09,
generates `CompatFlags` (one flag per row whose switch kind is `Compat`, spec 00 §5.1 rule 3; the count follows the
registers, 74 flags when T01d landed; domain-model.md §9.5), checks `TOGGLE_MAP` against spec 00 §6.1 (`Proposed` rows
allowed) and fails on a stale file; `lint-engine` (I-1, I-2; passes on empty crates); `ci` (runs the testing.md §10
gates that exist); `doc-check` (every path, type, command and task id named in `docs/architecture/` and `docs/data/`
exists or is listed as planned; every document's first line is a status line).

**Acceptance**:

```text
cargo xtask spec-sync --check            # one flag per Compat row (74 when T01d landed); a test copy of a register
                                         # with one extra Compat row fails the check
cargo test -p xtask                      # register parser on every docs/mechanics register; lint-engine fixtures
cargo xtask lint-engine && cargo xtask doc-check
```

### T01d Contract sync to the final spec (manager-added)

Added by the manager after T01a-T01c: the spec consistency rounds (docs/mechanics Review notes, "Follow-up round")
renumbered and added toggles and input flags after T01a froze the model types.

**Depends**: T01a, T01b, T01c, T03 accepted and merged; the converged spec. **Owns**, for this change only and with
`CONTRACTS.md` entries: `crates/wfd-model/src/**` (T01a's and T01b's files), the generated files
(`frontend/src/api/generated/**`, `data/curated/schema.json`, `crates/wfd-model/src/compat_generated.rs`, regenerated
with their xtask commands, never edited by hand), `data/fixtures/**` where a renamed type or toggle requires it, and
edits to `domain-model.md`, `server-api.md` and section 2.4 of this document that bring them in line with the spec.

**Provides**:

- `Toggles` and `TOGGLE_MAP` exactly as 00 §6.1 now numbers them: T-01 … T-43 (T-30 melee plan, T-31 exalted ability
  rank, T-32 weak spots, T-33 Strength sources, T-34 finisher mode, T-35 capacity mode, T-36 lower mod ranks, T-37
  caster of T-13 … T-16, T-38 aiming and zoom, T-39 Incarnon switch time, T-40 timed reload, T-41 pellet hit fraction,
  T-42 gauge uses per minute, T-43 external statuses; T-06 stays for link import as T-43 restricted to Viral), each
  with the status 00 gives it.
- Every input field, flag and enum value the spec added during the consistency rounds that `wfd-model` cannot express
  yet. Find the complete list by diffing the input and symbol tables of 00-09 against the model; known examples are
  02 `radial_parent_part` and `torso_only`, 05 part flags `non_body`, `crit_disabled`, `wp_bonus_ok`, `is_object` and
  `cc_immune`, the T-23 options (Eximus kind, auras, external strip rate), 04 `hit_unit = input` and the exclusion rule
  for uncatalogued conditional lines, the 06 `DUPLEX` firing class, the 07 wave attack ids (`Light Waves`,
  `Heavy Waves`) and the 03 / 08 external-status state of T-43.
- Rulings on the open requests C-4 (unbounded stacks, 04 §5.5) and C-12 (two CO specs for one data attack, 04 §2.14),
  each with the smallest backward-compatible change.
- `domain-model.md` and `server-api.md` updated for C-14, C-15 and every change above; all changes recorded in one
  `CONTRACTS.md` section "T01d · Contract sync".

**Acceptance**:

```text
cargo xtask spec-sync --check          # TOGGLE_MAP matches 00 §6.1; CompatFlags match the registers
cargo xtask gen-ts --check && cargo xtask gen-schema --check
cargo test --workspace && cargo xtask doc-check
```

### T02a Engine skeleton and internal contracts

**Depends**: T01a, T01b. **Owns** (until handed over to the implementing tasks of section 8): the initial version of
every `crates/wfd-engine/src/**` file. Bodies are `todo!("Txx")` naming the implementing task; tests that need them
are `#[ignore = "Txx"]`.

**Provides** (exact public signatures; the implementing task may add private items but not change these without a
`CONTRACTS.md` entry; the block below is current as of the contract review: CONTRACTS.md "Contract review fixes
(engine)" and "(pass 3)" changed `ratios`, `base_scalar`, `scale_enemy`, `route_layered` and added the functions and
types named in the Provides lines of T06-T17, so the frozen code and engine.md §1-§8 are the reference where they
differ from this list): `Engine` API of engine.md §1; the mechanic traits of engine.md §2.1 (`MechanicEv`,
`MechanicMc`, `MechInst`, `PointState`, `EvAcc`, `ProcMass`, `McState`, `McEvent`, `McEventKind`, `Anchor`, `Phase`,
`McRng`, `McSink`, `MechanicId`) and

```rust
pub struct StageCtx<'a> { pub rules: &'a Rules, pub compat: CompatFlags, pub trace: &'a dyn TraceSink }
pub trait MechanicImpl: MechanicEv + MechanicMc + Sync {}
pub fn mechanic_impl(kind: &Mechanic) -> &'static dyn MechanicImpl;                                          // T14
// compile/ (T06; compile/melee.rs T08b)
pub fn monotone_classes(cs: &CompiledScenario, pool: &[CompiledItem]) -> ([Monotone; N_STATS], SmallVec<[Reader; 4]>); // domain-model §10
pub fn resolve_combo_tables<'b>(b: &'b Bundle, w: &Weapon, stance: Option<StanceId>) -> MeleeTables<'b>;     // 07 E-7.0b
pub fn melee_plan(sel: &MeleePlanSel, atk: &Attack, toggles: &Toggles, combo: ComboType, md: &MeleeData) -> MeleePlan; // 07 §8.1, E-7.31
// resolve/ (T13; firing.rs T08a; melee.rs T08b)
pub fn base_vector(ctx: &StageCtx, atk: &Attack, w: &AssembledWeapon, sv: &StatVecF) -> BaseVector;          // E-1
pub fn combine_elements(entries: &[OrderedElem]) -> ElemOutcome;                                              // 01 §4.11
pub fn ratios(ctx: &StageCtx, base: &BaseVector, sv: &StatVecF, stance_phys: [f64; 3], el: &ElemOutcome,
              conv: &[ConvResolved], tw: &TargetWeakness) -> DamageVec;                                        // E-2 (ENG-4)
pub fn quantize(ctx: &StageCtx, ratio: &DamageVec) -> DamageVec;                                             // E-3
pub fn base_scalar(ctx: &StageCtx, base: &BaseVector, a: ABuckets, g_f: f64, co: &CoSpec) -> ScalarY;         // E-11 (ENG-6)
pub fn crit_multiplier(cdm0: f64, cd_base_add: f64, cd_rel: f64, cd_abs: f64, m_cdf: f64) -> CritMult;        // E-4, NP-1
pub fn crit_chance(cc0: f64, cc_base_add: f64, cc_rel: f64, cc_abs: f64, cc_floor: f64, final_mul: f64) -> f64; // E-5
pub fn crit_tiers(cc: f64, p_vig: f64, tier_add: u8) -> TierDist;                                             // E-6, 02 E-2.6
pub fn part_factor(p_part: f64, k_wp: f64, wp: f64, hs: f64, m_son: f64) -> f64;                              // E-7
pub fn status_chance(sc0: f64, sc_base_add: f64, sc_rel: f64, sc_abs: f64, m_sc: f64) -> f64;                 // E-8
pub fn proc_weights(q: &DamageVec, immune: StatusSet) -> [f64; N_ST];                                         // E-9
pub fn multishot(ms0: f64, ms_base_add: f64, sum_ms: f64, locked: bool) -> f64;                               // E-10
pub fn firing_stats(ctx: &StageCtx, atk: &Attack, w: &AssembledWeapon, sv: &StatVecF) -> FiringResolved;      // 06 §5
pub fn melee_resolved(ctx: &StageCtx, md: &MeleeData, sv: &StatVecF, t: &MeleeTables) -> MeleeResolved;      // 07 §5-§7
// enemy/ (T07)
pub fn scale_enemy(ctx: &StageCtx, e: &Enemy, setup: &EnemyInstance, toggles: &Toggles) -> ScaledEnemy;      // 05 §6-§8 (ENG-9)
pub fn np2_blend(f1: f32, f2: f32, s: f32) -> f32;                                                            // NP-2
pub fn effective_armor(a0: f64, strips: &ArmorStrips, heat_strip: f64, n_cor: u8) -> f64;                     // E-15
pub fn armor_dr(a: f64) -> f64;
pub fn instance_on_layer(ctx: &StageCtx, w: &DamageVec, layer: Layer, st: &TargetStateView, en: &ScaledEnemy) -> f64; // E-12, vuln[ℓ][t]
pub fn route_layered(ctx: &StageCtx, dmg: &LayeredHit, pools: &mut Pools, t: f64, en: &ScaledEnemy,
                     thresholds: &[f64], gate: bool) -> RouteOut;                                             // ST-9, CD-08 (ENG-9)
// status/ (T14)
pub fn dot_tick(ctx: &StageCtx, snap: &ProcSnapshot, s: StatusType) -> f64;                                   // E-13
pub fn extra_hit(ctx: &StageCtx, parent: &HitWeaponSide, xh: &ExtraHitResolved) -> ExtraHitOut;              // E-14
// schedule/ (ranged T08a, melee T08b)
pub fn ranged_schedule(ctx: &StageCtx, ra: &ResolvedAttack, horizon: f64) -> Schedule;                       // 06 E-6.11
pub fn melee_schedule(ctx: &StageCtx, ra: &ResolvedAttack, plan: &MeleePlan, tables: &MeleeTables, horizon: f64) -> Schedule; // 07 E-7.30
// ev/ (T15a-c)
pub fn capped_poisson_mean(mu: f64, cap: u8) -> f64;                                                          // 08 E-8.3
// mc/ (T16)
pub fn philox4x32_10(ctr: [u32; 4], key: [u32; 2]) -> [u32; 4];                                              // 08 E-8.16
pub fn rng_mech(name: &str) -> u32;                                                                           // FNV-1a, E-8.16
pub fn oracle_compare(x: &[f64], y: &[f64]) -> OracleVerdict;                                                 // 08 E-8.25 C2
// stage registry for spec vectors (T09 fills it)
pub fn stage_registry() -> &'static [(&'static str, fn(&serde_json::Value) -> Result<serde_json::Value, StageError>)];
```

Engine internal types are created with their fields as in engine.md §2.1-§8 (`CompiledScenario` with `slot_class`,
`readers`, `mech_ids`, `melee`; `CompiledItem`, `SparseContrib`, `Coeff`, `StatVec`, `StatVecF`, `MechSet`,
`ElemOutcome`, `ResolvedAttack` and its parts, `Schedule`, `ShotRec`, `ReloadRec`, `Segment`, `CycleStats`,
`MeleePlan`, `CompiledMelee`, `MeleeTrack`, `ScaledEnemy`, `Workspace`, `EvalUnit`, `Pick`, `Kernel`, `ObjectiveSpec`,
`Metric`, `Fidelity`, `BuildPoint`, `Score`, `EvOut`/`McOut` re-exports, `ProbePath`, `TraceSink`, `EngineError`).

**Acceptance**:

```text
cargo build -p wfd-engine --no-default-features && cargo build -p wfd-engine
cargo clippy -p wfd-engine --all-targets -- -D warnings && cargo test -p wfd-engine
cargo doc -p wfd-engine --no-deps        # every public item documented with its spec reference or owning task
```

### T02b `wfd-data` and `wfd-buildcode` skeletons

**Depends**: T01a, T01b. **Owns** (until handed over): initial `crates/wfd-data/**`, `crates/wfd-buildcode/**`.

**Provides**:

```rust
// wfd-data (T04)
pub struct GameData { /* bundle + indexes */ }
impl GameData {
    pub fn embedded() -> Result<GameData, DataError>;
    pub fn from_bytes(bytes: &[u8]) -> Result<GameData, DataError>;
    pub fn from_json_dir(dir: &Path) -> Result<GameData, DataError>;      // merges extra/*.json
    pub fn bundle(&self) -> &Bundle;
    pub fn by_key(&self, k: StableKey) -> Option<Entity<'_>>;             // Weapon | Item | Enemy | Frame
    pub fn by_unique_name(&self, n: &str) -> Option<Entity<'_>>;
    pub fn search(&self, q: &SearchQuery) -> Vec<SearchHit>;
    pub fn catalog(&self) -> Catalog;                                     // /api/catalog incl. frames
    pub fn weapon_detail(&self, k: StableKey) -> Option<WeaponDetail>;    // and item_detail, enemy_detail
    pub fn schema(&self) -> ScenarioSchema;
    pub fn candidates(&self, input: &CalcInput, slot: SlotId, query: Option<&str>, stat: Option<&str>) -> Vec<Candidate>;
    pub fn resolve(&self, input: &CalcInput) -> Result<(Resolved, Vec<Message>), Vec<Message>>;  // x map first (AD-18);
                                                  // violations inside; Ok carries the dropped-with-warning issues (T02b-3)
    pub fn to_doc(&self, b: &Build, s: &Scenario) -> CalcInput;                   // adds x for every local key
    pub fn image_path(&self, k: StableKey) -> Option<&str>;                       // textureLocation (server-api §10)
    pub fn is_retired(&self, k: StableKey) -> bool;                               // Bundle.retired_keys (API-5)
}
pub mod legality {                                                                  // spec 09
    pub fn check(gd: &GameData, b: &Build, s: &Scenario) -> Vec<Violation>;
    pub fn check_slot(gd: &GameData, b: &Build, slot: SlotId, pick: &Pick) -> Vec<Violation>;
    pub fn min_forma(gd: &GameData, b: &Build, mode: CapacityMode) -> FormaReport;    // E-9.14-9.19
    pub fn min_forma_with(gd: &GameData, b: &Build, mode: CapacityMode, forma: FormaTypes) -> FormaReport; // T-35 (T02b-1)
    pub fn set_counts(gd: &GameData, b: &Build) -> SmallVec<[(SetId, u8); 4]>;        // E-9.40, wfd_model::sets (API-6)
    pub fn riven_range(gd: &GameData, weapon: WeaponId, riven: &Riven) -> Vec<TraitRange>;   // §12
    // contract review (CONTRACTS.md "Contract review fixes (crates)"): API-12, API-13, API-16
    pub fn riven_class(gd: &GameData, weapon: WeaponId) -> Option<RivenClass>;       // E-9.50
    pub fn riven_traits_for(gd: &GameData, weapon: WeaponId) -> Vec<&RivenTraitDef>; // E-9.55 T2, T5; §12.3
    pub fn slot_cost(gd: &GameData, b: &Build, slot: SlotId, pick: &Pick) -> Option<SlotCost>; // E-9.12, E-9.59
    pub fn slot_charge(cost: SlotCost, slot_polarity: Option<Polarity>) -> i16;      // E-9.14, E-9.15
    pub struct CapacityModel<'a>;  // new(gd, context: &Build, mode, forma); report(&[(SlotId, SlotCost)]) -> FormaReport
    pub fn fuse_valence(a10: u16, b10: u16) -> u16;                                  // E-9.71
    pub fn shard_cav(gd: &GameData, b: &Build) -> u8;                                // E-9.31 N_cav
}
pub fn encode_bundle(b: &Bundle) -> Vec<u8>;  pub fn decode_bundle(bytes: &[u8]) -> Result<Bundle, DataError>;
pub fn read_header(bytes: &[u8]) -> Result<BundleHeader, DataError>;          // header only (API-2)

// wfd-buildcode (T10)
pub fn encode(input: &CalcInput) -> String;                                  // "wfd1-…"
pub fn decode(text: &str) -> Result<(CalcInput, DecodeReport), CodeError>;   // our codes and URLs only
pub fn migrate(v: u16, raw: serde_json::Value) -> Result<CalcInput, CodeError>;
pub fn import_inspiration(url_or_param: &str, data: &GameData) -> Result<(CalcInput, CodeSource, ImportReport), CodeError>; // T02b-4
pub fn export_inspiration(input: &CalcInput, data: &GameData) -> Result<String, CodeError>;
```

**Acceptance**: `cargo build -p wfd-data -p wfd-buildcode && cargo test -p wfd-data -p wfd-buildcode && cargo doc -p
wfd-data -p wfd-buildcode --no-deps`.

### T02c `wfd-datagen` skeleton

**Depends**: T01a, T01b. **Owns** (until handed over): initial `crates/wfd-datagen/**`.

**Provides**: the library API of pipeline.md §2 (`PipelineConfig`, `InputTree`, `SpecSource`, `LockMode`, `fetch`,
`build`, `diff`, `Progress`, `BuildOutput`), the CLI of pipeline.md §2 with every subcommand (bodies `todo!`), and the
module signatures the data tasks share:

```rust
pub fn fetch_from_lock(cfg: &PipelineConfig, p: &dyn Progress, cancel: &AtomicBool) -> Result<FetchReport, DatagenError>; // T05
pub fn eval_wiki_modules(sources: &[WikiSource], limits: &LuaLimits) -> Result<BTreeMap<Box<str>, serde_json::Value>, DatagenError>; // T05
pub fn join(w: &WikiRecords, pe: &PeRecords, wfcd: &WfcdRecords) -> Result<Joined, DatagenError>;          // T18
pub fn normalise_stances(raw: &serde_json::Value, stance_ids: &BTreeMap<Box<str>, StanceId>, report: &mut Report) -> Vec<ComboTable>; // T18, 07 E-7.0 (API-22)
pub fn heavy_def(w: &JoinedWeapon, tables: &[ComboTable], rules: &MeleeRules, report: &mut Report) -> Option<HeavyDef>; // T18, 07 E-7.40, E-7.41 (API-22)
pub fn ingest_spec_tables(spec: &SpecSource, cfg: &SpecTablesConfig) -> Result<SpecTables, DatagenError>;   // T18
pub fn attach_effects(j: &mut Joined, tiers: &EffectInputs, report: &mut Report) -> Result<(), DatagenError>; // T19
pub fn validate(j: &Joined, v: &ValidationConfig, report: &mut Report) -> Result<(), DatagenError>;         // T19
```

**Acceptance**: `cargo build -p wfd-datagen && cargo test -p wfd-datagen && cargo run -p wfd-datagen -- --help`.

### T02d `wfd-opt` and `wfd-server` skeletons

**Depends**: T01a, T01b. **Owns** (until handed over): initial `crates/wfd-opt/**`, `crates/wfd-server/**`.

**Provides**:

```rust
// wfd-opt (T32, T33): optimizer.md §1
pub fn optimize(engine: &Engine, data: &GameData, req: &OptRequest, ctl: &JobControl, sink: &dyn EventSink) -> Result<OptResult, OptError>;
pub fn validate(engine: &Engine, data: &GameData, req: &OptRequest) -> Result<(), OptError>;  // T33, 422 before a job (API-19)
pub fn solve_main(kernel: &Kernel, problem: &MainProblem, batch: &BatchCtx, ctl: &JobControl) -> MainSolution; // T32, §5, §8
pub struct BatchCtx { pub theta: Score /* θ_b, optimizer.md §8 */, pub budget: Option<u64> }
// wfd-server (T11, T34)
pub fn router(state: Arc<AppState>) -> axum::Router;                         // every route of server-api.md §3, 501 until wired
pub async fn serve(cfg: Config) -> anyhow::Result<()>;
```

**Acceptance**: `cargo build -p wfd-opt -p wfd-server && cargo test -p wfd-opt -p wfd-server`.

---

## 4. Wave 1

### T03 Mini fixture bundle and scenarios

**Depends**: T01a. **Owns**: `data/fixtures/**`.

**Provides**: `data/fixtures/mini/` in the `data/generated/` JSON layout (pipeline.md §8.1) with the content of
testing.md §11 (weapons incl. a melee weapon with a stance, a stanceless table and a unique override, its synthesized
heavy; about 70 items covering every row of domain-model.md §17; enemies; two frames incl. Jade), `stable_keys.json`,
`rules.json` (the subset of every rule table its scenarios need, transcribed from the spec with citations),
`combo_tables.json`, `frames.json`, `names/en.json`; `data/fixtures/scenarios/*.json` (`CalcInput`s: at least
`braton_prime_lancer_l100_sp.json` = spec 00 §3.8, a Furis Incarnon scenario, a melee stance scenario with a
`MeleePlan`, a Kuva scenario, a shielded Corpus scenario, an overguard Eximus scenario, and
`real/braton_prime_lancer_l100_sp.json` whose items are referenced through `x` uniqueNames so it decodes on the real
bundle); `data/fixtures/reference_weapons.toml` (uniqueNames). Every fixture item cites its source.

**Acceptance**:

```text
cargo test -p wfd-model --test fixtures     # every fixture file deserializes into model types; the spec 00 §3.8 inputs
                                            # (Braton Prime, Lancer, the 8 mods) have exactly the spec values
```

### T03b Rule tables (real data)

**Depends**: T01a. **Owns**: `data/curated/rules/{mult_groups,slot_layout,riven_traits,riven_formula,body_parts,special_dr,toggles,factions,categories,helminth,frames,game_constants}.toml`.

**Provides**: the rule tables of pipeline.md §6.1 that wave-1 code needs, transcribed with citations: slot layouts and
accepted kinds per equipment class (09 §2, E-9.1-9.3), multiplier groups with stages, DoT inheritance and vulnerability
masks (04 §3, 05 E-5.19), toggle descriptors for T-01 … T-43 (00 §6.1),
riven trait mapping and formula constants (04 §8, 09 §12), body-part defaults and head-crit rules (02 §4.5, 05 §4.3),
special DR (05 §4.5, §15), faction-table exceptions (05 §5.1), category bits (wiki `Mods/itemCompatibility/data`),
Helminth restrictions and hosts (09 E-9.32), aura slot overrides (Jade, 09 §2.2), frame passives (`[[frame.passive]]`,
04 §5.11; DC-14), game constants (`game_constants.toml`: Steel Path factor, Eximus steps and the other
`Rules.game_constants` values, each with its spec source; DC-19).

**Acceptance**:

```text
cargo test -p wfd-model --features curated --test rules_tables   # every file loads into the authoring types; every
                                                                 # toggle id of spec 00 §6.1 has a descriptor; every
                                                                 # slot id of 09 §2.1 appears in a layout
```

### T03c Melee hand tables (real data)

**Depends**: T01a. **Owns**: `data/curated/rules/melee/{heavy_class,heavy_kappa,attack_triggers,stance_co,finishers,combo_specials}.toml`.

**Provides**: 07 §4.4 tables as data: 9-A class heavy table (07 §9.1, `W:Melee` §Heavy Attack Damage), 9-B weapon
heavy factors κ_w (E-7.41 members), 9-C melee attack triggers (07 §9.7), 9-D stance CO ratios r_in (63 rows, 07 §7.6,
04 §2.12), 9-E finisher class multipliers (07 §9.11), combo specials (07 §6: k_tier, M_cap, M_bcap, D0_cb overrides,
innate Initial Combo); each row cites its source line.

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1" and "2026-12-02 · Wave-1 recheck
fixes"; `docs/project/open-items.md` §7): T08b-8, with T18, the combo-specials marks of 07 §4.4 and 9.8: Desert Wind
(family) slam gain 0 (E-7.13; `W:Serene_Storm` line 41) and Hysteria heavy 1, the opening heavy's Slam entry that is an
instance (9.8); T18 adds the `MeleeData` field they fill.

**Acceptance**:

```text
cargo test -p wfd-model --features curated --test melee_tables   # files load; 63 stance CO rows; every 9-A class is a
                                                                 # MeleeClass; TV-07-10 inputs present in 9-A
```

### T04 `wfd-data` and legality (09)

**Depends**: T02b (T03 for tests). **Owns**: `crates/wfd-data/**`.

**Provides**: bundle codec (pipeline.md §8.2; header-only `read_header`; run-time encoder `ruzstd`, `build.rs` zstd
level 19), `build.rs` embedding (source directory `WFD_DATA_DIR`, default `data/generated/` when it exists, else
`data/fixtures/mini/` with a `cargo:warning`, overview.md AD-11), `GameData` and the API of T02b with the contract
review's additions (CONTRACTS.md "Contract review fixes (crates)"), indexes by key and unique name (local keys of user
bundles included; retired keys through `Bundle.retired_keys`, `is_retired`), `x`-map resolution by uniqueName (AD-18),
search, catalogue (frames included)/detail/schema assembly, `resolve` (with the `abilityCombo` alias into T-11 converted
as the `ScenarioDoc.custom` doc states: 0 = off, round and clamp to 1..12; M-18, N-8) and `to_doc`, and `legality`
implementing spec 09 in full: slot counts and kinds (E-9.1-9.3), compatibility (§3), exclusion and duplicates (§4),
ranks and drain (§5), capacity, polarity and minimum Forma under the capacity modes (§6, E-9.14-9.19; `slot_cost`,
`slot_charge` and `CapacityModel`, which `min_forma_with` and the optimizer share), exilus (§7), arcane families (§8),
shards (§9; `shard_cav`), Helminth with the frame's host rules (§10, E-9.32), set counting (§11, E-9.40-9.41;
`set_counts` delegates to `wfd_model::sets`), rivens (§12; `riven_class`, `riven_traits_for` for the optimizer's riven
mode), Incarnon (§13), valence (§14, E-9.70; `fuse_valence`, E-9.71). Every rule returns a `Violation` with the 09 rule
key and severity; validation never blocks evaluation (09 §1.5).

**Acceptance**:

```text
WFD_DATA_DIR=data/fixtures/mini cargo test -p wfd-data      # round trip JSON → bundle → GameData; legality cases
                                                            # (incompatible pair, Semi-only mod, second riven, illegal slot,
                                                            # Jade's second aura, Helminth host rule); x-map decode;
                                                            # every TV-09-* vector (tests/spec_vectors_09.rs): TV-09-01
                                                            # through slot_cost/slot_charge, TV-09-06 through
                                                            # wfd_model::RankCurve::value, TV-09-12 through fuse_valence,
                                                            # TV-09-13 through shard_cav
cargo bench -p wfd-data --bench load -- --quick             # decode < 100 ms (fixture size reported)
```

### T05 Data pipeline: sources, fetching, parsing

**Depends**: T02c. **Owns**: `crates/wfd-datagen/src/{fetch,lua,wiki,pe,wfcd}/**`,
`crates/wfd-datagen/tests/fixtures/upstream/**`, `data/sources.lock.toml`.

**Provides**: `PoliteClient` (pipeline.md §3.1, allowed hosts only), cache layout and index, lock file read/write,
the three fetchers, `fetch --from-lock` (wiki by revid, PE by hash, WFCD by tag; `data.lock_input_gone` on a missing
input), WFCD version discovery through `registry.npmjs.org`, the mlua sandbox and Lua → JSON conversion (§4.1, incl.
`Stances/data` with `addSharedCombos` and `Warframes/data`), typed wire structs with typo aliases and `rest` maps, PE
LZMA index and manifest parsing (incl. `ExportWarframes`, `ExportManifest`), WFCD parsing. `wfd-datagen fetch` CLI.
`fetch::check_updates` (pipeline.md §9.2 "Check", `POST /api/data/check`; request T02c-R3).

**Acceptance**:

```text
cargo test -p wfd-datagen --lib -- fetch lua wiki pe wfcd  # local HTTP mock (ETag, revid, 429 + Retry-After, 404, cancel,
                                                           # --from-lock by revid and hash; check_updates against the
                                                           # mock); sandbox limits; typo aliases; every fixture module
                                                           # converts
cargo run -p wfd-datagen -- fetch --from-lock              # fills an empty cache; every input matches the lock
cargo test -p wfd-datagen -- --ignored full_cache          # on that cache: all modules convert; counts 911 weapons,
                                                           # 1,984 attacks, 1,019 enemies, 1,550 mods, 166 arcanes,
                                                           # 132 stances, 126 warframes (DS:wiki)
```

### T06 Engine compile L0-L2, monotone classes, elements

**Depends**: T02a (T03 for tests). **Owns**: `crates/wfd-engine/src/{compile/ (except melee.rs),stats.rs,state.rs,elements.rs}`.

**Spec**: 04 §4 (conditions, T-02 compile rules, E-4.8 classes), 01 §4.10-4.11, domain-model.md §10-§13 and §18.

**Provides**: `Engine::compile_scenario`, `compile_pick`, `compile_build`; the per-attack `CompiledBuild` (`attacks`,
`sv`, `elements`, `coeffs`, `mechanics` per build attack, `point()`, `position()`; ENG-7); the condition table
(`CompiledScenario.conditions` with `CompiledCondition` and `CondKind`, `SparseContrib.conditions`,
`CompiledBuild.conditions`; ENG-2) and the `mech.<n>` slots, both allocated by the rule of engine.md §3 (fixed sources
plus the build's picks, or with an objective every bundle item legal in some position of the build's search (the
weapon's slots, Incarnon tiers and modular parts, plus the build frame's mods, aura, arcanes and shards, by 09
legality), at every rank the optimizer may pick; more than `N_MECH` signatures fail L0; ENG-R8, P3-1); `StatVec`
fixed point (1e-9 units, saturating checks in debug), `SparseContrib`, `Coeff`, `MechSet`, `StatMask`; scope
resolution per attack and hit kind (incl. `layers`, `outcome`); vulnerability masks (`vuln_add` per layer and type); the T-02 compile table and class derivation (domain-model.md §12; class (c) under `simulated` is the
constant `u·v·m`); per-effect overrides; finalizers (sets with `member_scale`, shard counts, Strength incl. caster
Strength of buffs, `Per::Resolved` with `Step` and `Pow` curves and cycle detection); riven, buff, custom-stat and
passive compilation; mech and mult slot allocation; MC mechanic id registration with FNV-1a collision check (engine.md
§8.2); `monotone_classes` (readers and downgrades, domain-model.md §10); `combine_elements` and `ElementSolver` (01
§4.10-4.11, OQ-024).

**Acceptance**:

```text
cargo test -p wfd-engine -- compile elements            # every example of domain-model.md §16 and §18 compiles to the
                                                        # stated contributions in all three T-02 modes (Galvanized
                                                        # Aptitude under simulated: constant 0.80, no CondStacks);
                                                        # TV-01-01, -07..-11, -19, -21, -23 element vectors pass;
                                                        # monotone_classes downgrades each reader kind of domain-model §10
cargo test -p wfd-engine --test properties -- incremental permutation
```

### T07 Engine enemy side (05)

**Depends**: T02a (T03 for tests). **Owns**: `crates/wfd-engine/src/enemy/**`.

**Spec**: 05 §4-§15 (records, faction modifiers, scaling NP-2, Steel Path, Eximus, overguard, armor E-15, layers E-12,
vulnerabilities E-5.19, routing ST-9 and E-5.25, shield gate CD-08, special DR, T-28).

**Provides**: `scale_enemy`, `effective_armor`, `armor_dr`, `instance_on_layer` (φ, Viral, Magnetic, `vuln[ℓ][t]` with
masks, armor floor of 1, innate DR, attenuation) and `instance_on_layer_types` (its per-type form, ENG-9),
`route_layered`, special DR and T-28; compat flags of 05.

**Acceptance**:

```text
cargo test -p wfd-engine enemy                 # spec 00 §3.8 step 1 (HP 73,621.375; A0 1355; DR 0.637574) and step 5
                                               # (per-type values); all TV-05-* stage vectors; one test per compat flag of 05
```

### T08a Engine ranged firing stats and schedule (06)

**Depends**: T02a (T03 for tests). **Owns**: `crates/wfd-engine/src/schedule/{mod,ranged,segment}.rs`,
`crates/wfd-engine/src/resolve/firing.rs`.

**Spec**: 06 §4-§10 (trigger classes, modded timing stats, E-6.11 schedule, Incarnon form, beam ramp, spool, sniper
combo, Kohm, Peacemaker, children and lingering children E-6.25, reload-triggered attacks, steady means).

**Provides**: `firing_stats` (fire rate incl. bow ×2, semi cap, Cannonade lock, charge, burst delay, magazine, ammo
cost and efficiency cap, reload variants, reload lead), `ranged_schedule` (first/last flags, reload records with the
reloaded fraction for `Per::ReloadedFraction`), duty and steady means, segment compression; `schedule::event_bound`
for ranged attacks (`MAX_SCHEDULE_EVENTS`, an infinite rate included) and `Engine::schedule` / `Engine::try_schedule`
(ranged part; ENG-16).

**Acceptance**:

```text
cargo test -p wfd-engine -- schedule::ranged firing # all TV-06-* vectors; spec 00 §3.8 step 2 (FR 15.328, T_mag 4.8930,
                                                    # duty 0.694733); unit tests per trigger class and reload style
```

### T08b Engine melee: tables, timing, combo, plans, schedule (07)

**Depends**: T02a (T03 for tests; T03c tables are read through `Rules.melee`). **Owns**:
`crates/wfd-engine/src/{compile/melee.rs,resolve/melee.rs,schedule/melee.rs}`.

**Spec**: 07 §4.2 (E-7.0b table resolution), §5 (attack speed, wind-up, swing, throw), §6 (combo counter: tiers, gain,
duration, Power Spike, Initial Combo, heavy consumption and efficiency, Tennokai, combo-scaled bonuses, expected path),
§7 (melee instance base E-7.20, E-7.20b, stance physical, forced procs, flags), §8 (plans, records, algorithm E-7.30,
Melee Duplicate and waves, start state E-7.31, steady E-7.37), §9 (heavy, slam, slide, glaive, gunblade, exalted,
Incarnon melee, finishers).

**Provides**: `resolve_combo_tables`, `resolve_combo_refs` (the owned E-7.0b form, ENG-21), `melee_plan`,
`melee_resolved`, `melee_schedule(ctx, ra, plan, tables, horizon)` with the hit, heavy and combo records of 07 §8.2;
`schedule::event_bound` for melee attacks (strikes per loop over T_loop from the plan and the resolved tables,
ENG-16, ENG-R3) and the melee part of `Engine::schedule` / `Engine::try_schedule`; the stage-registry entries of
`melee_timing`, `combo_gain` and `heavy_hits` (engine.md §14, §2.2).

**Acceptance**:

```text
cargo test -p wfd-engine melee                 # TV-07-01..-06, -08, -09, -11, -13..-17, -19..-21 (-21: the table
                                               # used; its heavy hit lists are T18's), -23..-28 (-28: the period and
                                               # keys; its dps_burst with T15a), -31 (TV-07-07, -22, -29, -30 with
                                               # T13's assembly, -18 with T14's DoT, TV-07-10 and -12 in wfd-datagen);
                                               # one test per plan of 07 §8.1; E-7.0b: unique override, stance combo,
                                               # FromWeapon fallback
```

### T09 Spec-vector harness and twins (00-09)

**Depends**: T02a, T03. **Owns**: `crates/wfd-engine/tests/{spec_vectors.rs,spec_conformance.rs,spec_vectors/**}`,
`crates/wfd-engine/src/stage_registry.rs`, `xtask/src/spec_vectors.rs`.

**Provides**: twin files for every vector of 00 (§3.8 as `TV-00-01`), 01, 02, 03, 04, 05, 06, 07, 08 and 09
(engine.md §14 format; 09 twins are executed by T04's harness, TV-07-10/-12 by T18's); the transcription check; the
execution harness (stage and scenario kinds, tolerances, `pending = "Txx"` naming the task that makes it pass, as the
acceptance lines of T07-T17 assign them); the stage registry entries for every stage function that exists when T09
runs (the tasks that add stage functions later add their own entries, §2.2); `cargo xtask spec-vectors [--check]`.

**Acceptance**:

```text
cargo test -p wfd-engine --test spec_conformance       # every TV id of 01-09 plus TV-00-01 has a twin (the ids are read
                                                       # from the Markdown: 323 + 1 on 2026-11-27); every expected
                                                       # number occurs verbatim in its vector's Markdown
cargo test -p wfd-engine --test spec_vectors           # runs; non-pending vectors pass; pending count reported per task
cargo xtask spec-vectors --check
```

### T10 Build codes and inspiration links

**Depends**: T02b (T04 for import; T03 for tests). **Owns**: `crates/wfd-buildcode/**`,
`data/curated/aliases/inspiration.toml`.

**Provides**: `encode`, `decode`, `migrate` (server-api.md §7, AD-18: canonical compact JSON, defaults omitted, `x` map
for local keys, `seed` `"auto"` kept, raw DEFLATE, base64url, `wfd1-` prefix; `encode` takes a document whose `x`
already maps every local key, made by `GameData::to_doc`); URL forms (`?b=`); `import_inspiration` returning
`(CalcInput, CodeSource, ImportReport)` (LZString `n=1` and legacy base64; key map of `I:feat` §15; aliases for names,
slot ids 0-29, Incarnon `{mId, pId}`, riven rows with unit rules, `o.*` toggles, `p.*` custom stats with `p.u` written
to T-11 `toggles.ability_combo` (contract review M-18; converted as the `ScenarioDoc.custom` doc states, 0 = off, round
and clamp to 1..12, N-8); slot mapping exactly as spec 09 §2.4); `ImportReport`; `export_inspiration` (fails with a
message when the scenario uses something the inspiration cannot express).

**Acceptance**:

```text
cargo test -p wfd-buildcode      # proptest round trip encode/decode incl. documents with local keys decoded against a
                                 # bundle with different local numbering; sample codes in tests/codes/v1 decode to stored
                                 # documents; research/test-cases/user-example-furis.json imports with zero unmapped
                                 # entries (fixtures + aliases); export → import identity on supported scenarios
```

### T11 Server skeleton

**Depends**: T02d (T04 for real data). **Owns**: `crates/wfd-server/**` except the routes of T34, plus the
data-status and image handlers in `routes/{data,img}.rs` until T34 starts (T34 owns both files afterwards; request
T02d-2).

**Provides**: CLI (server-api.md §1.1), startup sequence (§1.2: config, data loading, port fallback, single-instance
detection, browser opening through `webbrowser`, which honours `$BROWSER`), `AppState`, thread pools per AD-15, job
registry with ring buffers, SSE plumbing (framing, `Last-Event-ID` replay, keep-alive), `CancelOnDrop`, static
embedding (`build.rs` copies `frontend/dist` or writes the placeholder into `$OUT_DIR/web`, `include_dir!`,
server-api.md §10), feature `refresh` embedding of the refresh inputs `data/curated/`, `data/spec_tables.toml` and
`data/generated/spec/` through `build.rs` into `$OUT_DIR` (an empty placeholder for each of `data/spec_tables.toml`
and `data/generated/spec/` while it is missing, as it is until T18 writes them, so the build never fails for them and
a refresh then fails with `DatagenError::Config` naming the missing input; rulings T02c-R6, NEW-CR-1),
Host/Origin/body-limit middleware, logging, config file. Routes backed by `wfd-data` (meta, catalog, details, schema,
candidates, data status with the user bundles listed by `wfd_data::read_header`, `img/{key}` with fetching off by
default in tests) work; the `Ok` warnings of `GameData::resolve` are appended to `CalcReport.warnings` in document
order wherever a route resolves a document (T02b-3); calculation, optimizer and refresh routes return 501
`api.not_implemented` until T34.

**Acceptance**:

```text
cargo test -p wfd-server         # oneshot tests of every implemented route on the fixture bundle; 501 routes listed;
                                 # SSE replay test with a fake job; 421/403/413 security tests; port fallback;
                                 # second instance detects the first; placeholder page served without frontend/dist
cargo test -p wfd-server --test smoke    # spawns `warframe-dps --no-browser --port 0`, reads the printed URL,
                                         # GET /api/meta → app_id = "warframe-dps"
```

### T12 Frontend foundation

**Depends**: T01b (generated TS types). **Owns**: `frontend/` except `src/features/{loadout,target,results,optimizer,data,about,share}/**`
and their `src/i18n/en/<feature>.json` files; the root `playwright.config.mjs` shim (Playwright resolves its
configuration from the repository root, where `cargo xtask ci` runs it; C-40).

**Provides**: Vite + React + TS project (frontend.md §1-§2) with the exact versions of frontend.md §1 (TypeScript
6.0.3, typescript-eslint 8.74.0, ESLint 10.15.0, eslint-plugin-formatjs 8.1.4), ESLint (type-aware, incl.
`formatjs/no-literal-string-in-jsx`), Tailwind v4 with `design/tokens.css` and themes, design primitives, damage-type
tokens and glyph sprite, glyph tiles for missing images, i18n infrastructure (react-intl provider, per-feature message
files merged at build, generated `MessageId` type, pseudo-locale), API client and query hooks for every route (typed by
`src/api/generated`; the MC hook draws the seed when `eval.seed` is `"auto"`), SSE client with resume, Zustand store
with the action list of frontend.md §5 (actions may be stubs for features), undo/redo, URL sync, baseline, prefs,
TanStack Router routes, app shell and responsive layout, MSW mocks from `data/fixtures/mini`, Playwright config that
starts `warframe-dps --no-browser --port 0` with `images.fetch = false`.

**Acceptance**:

```text
npm --prefix frontend ci && npm --prefix frontend ls typescript typescript-eslint   # 6.0.3 and 8.74.0
npm --prefix frontend run lint && npm --prefix frontend run typecheck
npm --prefix frontend test -- --run          # store, history, URL sync, seed auto, formatters, token contrast,
                                             # schema-driven renderer
npm --prefix frontend run build              # dist builds; JS ≤ 600 kB gzip at this stage
npx --prefix frontend playwright test e2e/shell.spec.ts   # shell renders with mocks, dark and light, axe clean
```

---

## 5. Wave 2

### T13 Engine resolve (ST-1..ST-7) and assembly

**Depends**: T06, T08a, T08b. **Owns**: `crates/wfd-engine/src/{resolve/ (except firing.rs, melee.rs), assemble.rs, spec_constants.rs}`.

**Spec**: 01 §4 (E-1, E-2, E-3, faction F), 02 §4 (E-4..E-10, critical promotion E-2.6), 04 §2-§3 (E-11, G, G_F),
06 §11.1 and 07 E-7.42 (assembly).

**Provides**: `Engine::resolve` (a full `ResolvedAttack`, with `firing` from T08a and `melee` from T08b) and the stage
functions of T02a (`base_vector`, `ratios`, `quantize`, `base_scalar`, `crit_multiplier`, `crit_chance`, `crit_tiers`,
`part_factor`, `status_chance`, `proc_weights`, `multishot`), kitgun/zaw assembly, progenitor V_t, Incarnon flat split
(D-005), exalted Strength (`AssembledWeapon.m_str` per attack, model 2/3 terms in A; N-3), Phoenix Talons (D-007),
compat flags of 01 and 02; `Engine::resolve_point` with `GateAssign` (ENG-8), `compose` (per-strike and per-layer
recomposition, ENG-4), `doughty` (02 E-2.5a, C-37), `crit_multiplier_terms` with the Prelude rows `cd_base_cond` and
`cd_base_cond_thr` (ENG-R7), `ScalarY::at_split` (ENG-6); the stage-registry entries of `faction`,
`zaw_assemble` and `crit_factor` (02 E-2.8, with the field names of T09's twins: `{ cc, p_vig, tier_add, cdm, h }` →
`{ c: { "<k>": c_k }, ec }`; R-T09-5); the 02 `SlashProcs` provider of the melee schedule: L3 resolves every attack of
the weapon and calls `melee_schedule_with` / `melee_steady_with` with the status kernel's π_i per instance, per pellet
and with M_b, `StaticSlash` staying the fallback (T08b-5); the vector parts moved to T13 by R-T09-6 and T08a-R5
(TV-06-16 kitgun assembly, TV-06-32's zoom selection at L3, TV-07-08 and TV-07-02's Blood Rush check).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7): T06
req 1, `ElemOutcome.gated: SmallVec<[(u16, OrderedElem); 1]>` written by T06's lowering, replacing the L2
`UnsupportedMechanic` of `compile/lower.rs` for dynamic element values (E-1.14), and the one `ElemOutcome` literal of
`stage_registry.rs` fixed with `..Default::default()`; T06 req 3, `StateVar::ComboAtLeast(u8)` and `Cond::Attack` on a
resolved stat (CONTRACTS.md edits of T06's `state.rs` and `lower.rs`); T06 req 4, each Spot source's L_σ and ν_σ
(`EffectDef.spot`) as an additive field of `CompiledScenario` (E-2.10); T06 req 9, one
`resolve::firing::modded_magazine(weapon, atk, pct, flat)` used by `TimingBase::eval` and `compile/build.rs::magazine`
with firing.rs semantics (06 E-6.6) and a test on the fixture Incarnon weapon, unless the engine follow-up fix already
landed it; T07-R4, the registry rows `strip_ability_sf` and `shield_strip_aura` (E-5.16, cap 0.80) fed by L3 to
`target_strips` and `layered_pools`; T07-R5, `compile_scenario` calls `try_scale_enemy`, unless the engine follow-up fix
already did; T08b-4, `melee_resolved` reads the `combo_decay` row (07 E-7.14) in place of 0 once T19 adds it; T08b-2,
the fixture's `fr_base` snapped by E-7.1 (Nikana Prime 65/60, Machete 55/60) through a fixture history script, with
T08b's unit tests that assert 1/1.08 on the fixture value; the rest of T08b-2 (W1F-V2; T13 owns these fixture edits
and makes them through a history script under `data/fixtures/tools/history/`, approved as an edit of T03's files):
the PE drains of `ExportUpgrades` on the 7 mods that differ (Point Strike 4, Vital Sense 4, Infected Clip 6, Barrel
Diffusion 6, Split Chamber 10, Rupture 4, Rifle Aptitude 4; EC-09-73, PE wins), with a check of the Braton scenario's
Forma count and the tests that read it; Torid's `Rifle` / `Assault Rifle` categories (a new `Assault Rifle` category
row) and Glory's categories; and the wiki Durations note: the cached `Module:Stances/data` has no Duration for any
fixture stanceless Neutral or heavy combo, so a melee scenario that needs one adds a table that has one through its
`extra/T13` pair; the 83 scenario cases the wave-1 recheck re-pointed to T13 (W1F-V1, CONTRACTS.md "2026-12-02 ·
Wave-1 recheck fixes": cases that need a resolved attack, among them TV-00-01 step 5 and TV-04-09 "armored health",
the 05 per-type hit, routing and strip cases, and the 07 heavy, slam, gunblade and Blood Rush damage cases): T13 writes
each case's scenario file with its fixture pair, or restates the case as a stage case (§2.2), when it removes the
marker; the `combine_elements` cases of TV-01-28 and TV-01-38 still
pending after the follow-up (R-T09-6); the `spec_constants.rs` section rule (§2.2).

**Disposition of what T13 left** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13"): `ElemOutcome.gated` → T13b;
`Cond::Attack` and parameter-typed `target_vuln` groups → the effect-smoke rule (T19 lists users, an engine follow-up
implements); T07-R4's rows, the `co_flat_excluded` row (R-T13-5) and the `combo_decay` reader → T19; the rest of T08b-2
→ T03d; the 299 scenario cases → T17v (R-T13-1); D-002 → known compat gap (T17, T36, T40); D-104's marker → T19 and T17.

**Acceptance**:

```text
cargo test -p wfd-engine -- resolve assemble  # all TV-01-* and TV-02-* vectors, TV-07-07, -08, -22, -29, -30,
                                              # TV-07-02's Blood Rush check, TV-06-16, TV-06-32's zoom selection;
                                              # spec 00 §3.8 steps 2-4
                                              # (CC 0.30, CDM 4.4010749, MS 1.90, q values, Y 92.75, Σ H_w 404.332031)
cargo test -p wfd-engine --test properties quantization
```

### T13b Gated element outcomes (manager-added)

**Depends**: T13. **Owns**: nothing new; it changes T06's
`crates/wfd-engine/src/compile/{lower,build,stats,elements}.rs`, T13's `resolve/` and T09's `stage_registry.rs` and
twins through its CONTRACTS.md entry (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13", ruling 8).

**Spec**: 01 §4.16 and E-1.14 (per-state element outcomes), 01 §8 TV-01-28; engine.md §7.4 (gate splitting) and the
R-T13-2 rule (L3 folds a switch gate at u_e).

**Provides**: T06 request 1: `ElemOutcome.gated` (T13's proposal in its CONTRACTS.md entry: the positioned entries of
the constant part and of each gated element, so L3 can recombine per gate) filled by L2 for an element value gated by
a dynamic condition, replacing the L2 `UnsupportedMechanic` of `compile/lower.rs`; L3 recombines the elements with
`elements::combine` for every gate assignment (`GateAssign::Fixed`) and names the element gates in
`ResolvedAttack.gates` so the EV gate split (T15a) re-resolves them; the `ElemOutcome` literal of `stage_registry.rs`;
TV-01-28's cases restated as `external` cases run by T13b unit tests where those tests check every expected value,
the rest re-pointed to T17v.

**Acceptance**:

```text
cargo test -p wfd-engine -- resolve elements compile  # TV-01-28 (a) and (b) at L3 through Fixed masks, the
                                                      # combine_elements cases of TV-01-28 and TV-01-38, a gated
                                                      # element under Mean (switch at u_e); no new UnsupportedMechanic
cargo test -p wfd-engine --test spec_vectors
```

### T03d Fixture round (manager-added)

**Depends**: T13. **Owns**: nothing new; it changes T03's `data/fixtures/**` through a fixture history script under
`data/fixtures/tools/history/`, and the tests that read the changed values (T04's `crates/wfd-data/tests/**`, T10's
`crates/wfd-buildcode/tests/**`, T11's `crates/wfd-server/tests/routes.rs`) through its CONTRACTS.md entry
(CONTRACTS.md "2026-12-02 · Manager · Rulings on T13", ruling 9).

**Provides**: the rest of T08b-2 (W1F-V2): the PE drains of `ExportUpgrades` on the 7 mods that differ (Point Strike
4, Vital Sense 4, Infected Clip 6, Barrel Diffusion 6, Split Chamber 10, Rupture 4, Rifle Aptitude 4; EC-09-73, PE
wins), with the Braton scenario's capacity and Forma count re-derived and every test that reads them updated with the
derivation in the history script (no assertion weakened); Torid's `Rifle` / `Assault Rifle` categories (a new
`Assault Rifle` category row) and Glory's categories, each cited; the Durations note in `data/fixtures/README.md` (the
cached `Module:Stances/data` has no Duration for any fixture stanceless Neutral or heavy combo; a scenario that needs
one adds a table that has one through its own extension pair); the `data_version` bump and its literals.

**Acceptance**:

```text
cargo test -p wfd-model --test fixtures        # every record cites a source; the 7 drains equal ExportUpgrades
cargo test -p wfd-data -p wfd-buildcode -p wfd-server -p wfd-engine
```

### T13c L2/L3 follow-ups (manager-added)

**Depends**: T13b, T14. **Owns**: nothing new; it changes T06's `crates/wfd-engine/src/compile/**`, T13's `resolve/`
and T14's `status/extra_hit.rs` through its CONTRACTS.md entry (CONTRACTS.md "2026-12-02 · Manager · Rulings on T14
and T13b", ruling 6).

**Spec**: 04 E-4.13a (Xata's detonation: elemental mod bonuses only), 04 §3.1 and TV-04-15 (Primary Compression on a
direct impact attack), 04 §4.3 and 01 E-1.14 (nonlinear use of a partial uptime), the spec round's outcome for
R-T13b-4.

**Provides**: R-T14-7, an additive mod-only elemental sum (e.g. `ComposeInputs.elem_mod`, lowered from `Mod` item
sources) read by `status::extra_hit::elemental_bonus_total`; the Primary Compression radius of a direct impact attack
taken from its radial child (`compile/build.rs`, TV-04-15; the T18 engine note); R-T13b-3, a `dot = "twice"` group
(Mecha, Vauban) with a partial uptime under `simulated` as the mixture of 04 §4.3 through the switch arm T13b added for
combining elements; R-T13b-4 as the spec round decides; the orphan-condition pattern of `lower.rs`'s coeffs loop (T13b's
note). Each with a unit test; TV-04-15's cases run now where an L3 function computes them.

**Acceptance**:

```text
cargo test -p wfd-engine -- compile resolve status::extra_hit   # the tests named in Provides
cargo test -p wfd-engine --test spec_vectors --test spec_conformance
```

### T13d Effect constructs follow-up (manager-added)

**Depends**: T13c, T19c. **Owns**: nothing new; it changes T01a's `wfd-model` (fields and registry rows, with the
`BUNDLE_SCHEMA_VERSION` bump and the generated TypeScript and schema where a bundle type changes), T06's
`crates/wfd-engine/src/compile/**`, T08b's `schedule/melee.rs`, T19's validators for the new fields and the
domain-model.md §16 examples named below with `crates/wfd-model/tests/domain_examples.rs`, through its CONTRACTS.md
entry (CONTRACTS.md "2026-12-02 · Manager · Rulings on the curation batches T20-T25 and T29", ruling 5).

**Spec**: 01 §4.10 and 04 §3.1, EC-04-32 (Primary Compression), 04 E-4.11 (aura strength), 07 §7.5 (slide strikes),
09 E-9.13 (rank scaling), 04 §5.3 and §5.6-§5.7 (the rows of the items named below).

**Provides**: T23-R6, Primary Compression finalized at L2 (`compile/build.rs` `finalize_pending`) from the resolved
radius and the per-attack compression effectiveness, with the radius-scaling lines as far as the spec defines them
(a standard arcane for AoE primaries, never in the pool today); T22-R6, `InstanceFlags::SLIDE` set on slide-strike
instances in `schedule/melee.rs` and matched by `scope.hit.flags = ["slide"]`; T24-R4, an `aura_strength` registry row
(Sum, Inc) by which L1 multiplies the effects lowered from the aura pick by (1 + Σaura_strength)² (04 E-4.11); T23-R7,
`chance_rank` and `count_rank`, and T29-R7, `min_distance_rank` (rank curves applied at L1 with the pick's rank and
checked by the rank-scaling validator); T25-R4, `element = { param = "element" }` in `ExtraHitParams`; T25-R10, an
`mproj_mode` selector in the hit filter (one item puts W on standard melee and A_w on the melee-projectile modes);
T23-R10 (R-T13-6), a parameter-typed `target_vuln`; T25-R1, `ParamHelper.subsumed_rank_values` (the UI reads it later,
T30); T27-R8, the §16.10 Haven Foray example without `form = "normal"` (01 §4.6, 04 §2.14 row 119: the flat reaches
both forms) and T23-R13, the §16.13 Secondary Shiver row without the slot scope, each with its `domain_examples.rs`
assertion. Each construct with a unit test and a fixture item; data/generated regenerated where the bundle changes.
Stay out of `resolve/`, `ev/`, `mc/` and `mechanics/` (T15b and T16b work there).

**Acceptance**:

```text
cargo test -p wfd-model --features curated
cargo test -p wfd-engine -- compile schedule::melee
cargo test -p wfd-datagen
cargo run -p wfd-datagen -- build --offline --out target/gen && diff -r target/gen data/generated
```

### T13e Spec rounds A and B: compile, resolve, schedule, enemy, legality (manager-added)

**Depends**: T42; spec round C (`wip/spec-C`, merged into this task's branch at its start). **Owns**: nothing new; it
changes, through its CONTRACTS.md entry, `crates/wfd-engine/src/{compile/**,assemble.rs,state.rs,stats.rs,
stage_registry.rs}`, `resolve/**`, `schedule/**`, `enemy/**`, `crates/wfd-data/src/legality/**` and its tests,
`xtask/src/effect_smoke.rs`, the twins of `01`, `05` (except TV-05-32's block), `06` and `07.toml` and TV-02-27's block
of `02.toml`, `data/fixtures/mini/extra/T13e.*`, and engine.md §3-§6 and domain-model.md §12 and §16 for what it builds.

**Spec**: the impact analysis `docs/project/inputs/spec-AB-impact.md` §1.2, §2 and §4 "T13e" (b4addae); 07 E-7.2, E-7.13, E-7.20, E-7.30, E-7.46; 01 E-1.1, §4.6-§4.7; 02
E-2.4; 04 §4.1-§4.3, E-4.6, E-4.8; 05 E-5.10, E-5.19; 06 §5.9, §8.4; 09 E-9.7a, E-9.60; spec round C's rows on T-44
`auto` and on decays of user counts; CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B", rulings 7-13.

**Provides**: the melee Incarnon form (07 E-7.46: form_on(W), the derived evolution-I pick of ruling 9, form-only
attacks by the `melee_form` role of ruling 8, evaluable only while the form is on); M_as; g⁺; X⁰ (`stance_exempt`);
m_str = (Str + ΣStr_ex)·R_r; `Bodyshot` and the M_cc product in the crit stage; beam length; the Flensing Spikes term
of the enemy stage and its adapter; the L1 side of V entries without DoT ticks; the frame-mod `ability_source` gate;
`value_cap` for class (c) and (u); `on_fire` and stacking timing buffs with the reload-shell gain and reset before gain
(04 E-4.8, 06 §5.9); the `final_burst` schedule flag; the lowering of `External`, `OnFullBurstHit`, `Undamaged` and
`trigger_cond`; Conclave and T-44 legality and an allocation pool without Conclave-exclusive mods; effect smoke for
these forms (the melee scope rule mirrored, evolution I probed); the stage adapters' new inputs. It removes each T42
guard whose construct both evaluators now read (ruling 11). No case may stay `pending = "T13e"`.

**Acceptance**:

```text
cargo test -p wfd-engine -- compile resolve schedule enemy
cargo test -p wfd-engine --test spec_vectors -- --ignored --exact pending_t13e   # no case left
cargo test -p wfd-data                         # compat.conclave, T-44 legality
cargo xtask effect-smoke                       # evolution-I perks probed
```

TV-07-32's numbers as a compile/resolve test; the §2.3 definition of done; benches `steady` and `window` within 1.25×
of T15c's baseline (ruling 1).

### T14 Status effects and mechanics

**Depends**: T13, T07. **Owns**: `crates/wfd-engine/src/{status/,mechanics/,instance.rs}` (`instance.rs` changed by T15a
and T16 through CONTRACTS.md entries, §2.2; ENG-R5), `crates/wfd-engine/tests/mechanics.rs`.

**Spec**: 03 (rules §4.1, durations and caps CD-06/CD-07, DoT E-13 with "+1" D-025, Heat §10, Blast §11, Gas and
Electricity §12, Magnetic break §13, distinct count §14), 04 §5-§6 (extra hits E-14, mechanic catalogue rows), 02
§4.7 (forced and event procs).

**Provides**: the status functions of T02a and every mechanic kind of domain-model.md §11.2 implementing `MechanicEv`
and `MechanicMc` (engine.md §2.1), incl. `repeat_hit` and `random_multiplier` on crit tiers, `counter_bonus` with
`reset_on` (crit tiers, heavy, other input), hit-outcome gates, `CountWithin` triggers, `mechanic_impl`; the instance
contract of `crates/wfd-engine/src/instance.rs` (`Instance`, `InstanceOutcome`, `DerivedHit`, `ProcApply`; ENG-1, the
emitting mechanic rolls a derived instance's procs, ENG-R4), which T15a and T16 change through CONTRACTS.md entries;
the stage-registry entry of `heat_strip` (03 E-3.8).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7): T06
req 6, the `MechanicMc::mechanic_ids` registration loop in `compile/sources.rs` step 6 (T06's edits of `mc/keys.rs` and
`tests/properties.rs` were approved after the fact; T16, T15c and T17 keep their ownership); the 10 scenario cases the wave-1 recheck re-pointed to T14
(W1F-V1, CONTRACTS.md "2026-12-02 · Wave-1 recheck fixes": DoT ticks, the Heat strip decay tail and the Cold and boss
caps of TV-05-25, -26, -29, -33, -34, -35, -39): T14 writes each case's scenario file with its fixture pair, or
restates the case as a stage case (§2.2), when it removes the marker.

**Acceptance**:

```text
cargo test -p wfd-engine -- status mechanics  # all TV-03-* vectors, TV-07-18; spec 00 §3.8 steps 6-7 (Slash tick
                                              # 78.533656, Xata 162.945809 / 59.055875); TV-04-* extra-hit and
                                              # mechanic vectors;
                                              # 04-catalogue unit tests for the R-2 constructs
cargo test -p wfd-engine --test mechanics     # every mechanic kind in EV and MC on a minimal scenario
```

### T15a EV kernel and steady metrics

**Depends**: T13, T14, T07, T08a, T08b. **Owns**: `crates/wfd-engine/src/ev/{mod,kernel,poisson,joint,gates,distinct,dot,steady,cond_stacks,hit,score}.rs`.

**Spec**: 08 §5.1-§5.3, §5.5-§5.7, §5.9, §5.10 steady part (A-1..A-9, E-8.2, E-8.3, E-8.7, E-8.9, E-8.10, E-8.11,
E-8.13, E-8.14), 04 E-4.9, 08 §10 hit metrics.

**Provides**: `ev::kernel::point` (engine.md §7.1, incl. outcome-gate branch weights and critical promotion), capped
Poisson helpers, joint crit/armor enumeration, gate splitting (§7.4), distinct count with sequential pellets, DoT per
proc with cap survival, Heat steady strip distribution, `Steady` fidelity (`dps_burst`, `dps_sustained`), steady
condition stacks, `hit_infight` and `hit_fresh` with credited DoT, `Score` ordering; `point` takes the
`EvalCtx` (with the attack's `Coeff` terms and the build's condition ids, ENG-1, ENG-2) and the `InstanceOutcome` of
the instance contract (`instance.rs`, T14's); the `Workspace` warning and error channel (`warn`, `fail`, `check`,
`take_warnings`; ENG-16); the one stage-registry entry of `heat_strip_counter`, with its steady adapter (E-8.7;
T15b extends it, P3-5); the vector parts moved to T15a by R-T09-6 and T08a-R5: spec 00 §3.8 step 10 state A,
TV-06-08(b) and the η_snp of TV-06-08 (06 E-6.16a pmf, with T15b), the TV-06-27 Zymos outcomes (0/0 on a body hit,
1/0 on an overguarded target; with T16).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7): the
vector moves above; the schedules T15a reads follow the 06 §5.9 Decisions of T08a-R3 (spec round). From T13
(CONTRACTS.md "2026-12-02 · Manager · Rulings on T13", R-T13-2): L3 folds only switch gates (at u_e); `ev::gates` splits
stack gates (08 E-8.15) and target predicates (08 E-8.9), or linearizes them beyond the split limit with its own mean
(engine.md §7.4); T13b's element gates appear in `ResolvedAttack.gates` like any other gate.

**From T18, T14 and T13b** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T14 and T13b"): the Primary Compression
radius item of T18 moved to T13c. R-T13b-2: `GateSet.elem_mixed` marks a `Mean` resolution whose `compose` is one
state's inputs; every consumer that recomposes (per-strike, per-layer, ENG-4) resolves each element state with
`GateAssign::Fixed`, and `ev::gates` splits element gates with T13b's priority (row gates first, then element-only stack
and target gates, then switches), treating `elem_approx` as a linearized gate with `ev.approx.gate_split_limit`. Build
on T14's instance contract as amended in engine.md §2.1 (R-T14-8).

**Acceptance**:

```text
cargo test -p wfd-engine -- ev::kernel ev::steady ev::hit # TV-08-04, -08, -09, -10, -11, -17, -19, -24, -25, -26,
                                                          # -28, -29, -30, -31, -32, TV-07-28's dps_burst;
                                                          # TV-06-08(b), TV-06-27's outcomes;
                                                          # spec 00 §3.8 steps 5, 8-9 and step 10 state A (394.7458,
                                                          # 750.0170, 11,496.26, 7,986.83, state B 1106.3037)
cargo bench -p wfd-engine --bench steady -- --quick      # engine.md §13 Steady target within 2×
```

### T15b EV window walk

**Depends**: T15a. **Owns**: `crates/wfd-engine/src/ev/{window_exact,heat,group,series}.rs`.

**Spec**: 08 §4.4-§4.6, §5.4 (E-8.5, E-8.6, E-8.8), §5.8 (E-8.4, E-8.12), §5.10 window part (E-8.15), §8.1-§8.7, §9
(E-8.23).

**Provides**: `WindowExact` (two-pointer per-status windows, ticks at landing times), Heat window presence, strip
counter and pool, window condition stacks, groups and T-22 units, series, stacks and uptime curves, crit-tier
distribution, per-shot and per-magazine outputs, pending DoT, `Engine::ev` (errors through `Workspace::fail`,
ENG-16); the window inputs (E-8.6) of the `heat_strip_counter` adapter: T15b extends T15a's entry through a
CONTRACTS.md entry and adds no second one (registry names are unique, P3-5); with T15a, TV-06-08(b) and the η_snp of
TV-06-08 where the window walk reads them (R-T09-6, T08a-R5).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
R-T09-2, the acceptance quotes 00 §3.8 step 10 state B (2,152.50, 34,371.60, 23,879.07); state A is T15a's (R-T09-6).

**From T19** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T19 and SF18"): T19-R9, the call sites of
`ScaledEnemy::target_strips` and `layered_pools(_with_aura)` for the exact windows, so the strip rows L3 fills in
`TargetTerms` (`strips`, `shields_first`, `shield_aura`) reach the enemy side; T15a wires the steady side unless it
already did.

**From T15a and T16** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15a and T16", ruling 3): R-T15a-3 (E-8.6 stays
in `ev/steady.rs`; call or re-export it), R-T15a-5 (the `Engine::ev` body in T17's `lib.rs` through your CONTRACTS.md
entry), R-T15a-8 (forced Ragdoll from `MeleeHit.cc` in the E-8.27 entry probability), R-T15a-9 (sustained
`s_flat_points` from the real schedule), R-T15a-10 (additive `CritResolved.cc_set` in T13's resolve), R-T15a-12 (b)
(delayed children in a unit's steady evaluation, as events at the parent's rate with their own stationary arrival state)
and (g) (L3 exposes the listed SC0; both evaluators divide only it for Kohm), R-T16-2 (in T14's `mechanics::call_order`
a hit `proc_on_event` ranks before Internal Bleeding and Encumber, 02 §4.8 steps 8-9; un-ignore TV-02-26's MC test), the
M_tick carrier on `ResolvedAttack` and its EV side (ruling 2, engine.md §4), an EV test that splits a class (u) switch
under `all_max` and `none`, and the outcome of the spec round on the 04 E-4.9 trigger rates and the 01 E-1.14 class (b)
gate split. Your WindowExact bench line is informational (engine.md §13 as amended): record its baseline.

**From the spec round on the T15a and T16 requests** (2026-12-02; the docs land on your branch; the fixers' code notes
are in `docs/project/open-items.md` §17): the EV side of 04 E-4.9 and 08 E-8.15/E-8.15b as revised: per-unit forms of
every trigger in `ev/steady.rs` `trigger_per_period` (`on_status(s)` once per hit unit through the π' pass of E-8.15
in `ev/kernel.rs`; `on_status(any)` from d_ι = 1 − P_ι(no delivered proc), the procs of 02 E-2.15/E-2.16 included;
`on_miss` per shot, E[(1 − f_a)^n_p]; `count_within` and `hits_within` as the exact Poisson-binomial over the period's
units, a firing not consuming its hits; `next_shot_after`; `on_throw`; shot and input units weighted by P(some
instance hits); extra hits and child instances as units of their own except under `hit_unit = input`, an extra hit
with its parent's crit tier for `on_crit` and `on_tier1_crit`, k = 0 for Xata's Whisper, never for `on_big_crit`);
`ev/cond_stacks.rs` (`consume_single` as the per-use product for refresh or no-duration single stacks, the E-8.15
chain otherwise; `reset_cycle_mean` with one joint step per shot, TV-08-34); T14's `mechanics/conditions.rs`
(`count_within` keeps its window after firing); `ev/distinct.rs` (02 E-2.17: the event's Encumber proc tries extra
hits and Melee Duplicate copies, existence factor 1 − w·a_enc); the binary form of 01 E-1.14 for a class (b) member
with m_e > 1 (on with probability E[k_e]/m_e, gap G-25) if `ev/gates.rs` does not already do it; comment fixes for
06 E-6.24 (the stun gate is on the children, not on the Zymos explosion: `ev/kernel.rs` child_instances, `mc/sim.rs`
child_gate, the `AttackRoles::STUN_GATED` doc comment in `wfd-model`); twins for the new vectors (TV-02-12's new rows,
TV-04-52 to TV-04-56, TV-08-34, TV-08-35), their MC parts pending to T16b where the MC code is T16b's.

**Acceptance**:

```text
cargo test -p wfd-engine -- ev::window ev::heat ev::group # TV-08-03 (EV part), -05, -06, -07, -12, -18 (EV part), -20,
                                                          # -21, -27; spec 00 §3.8 step 10, state B
                                                          # (DoT 2,152.50, 34,371.60, 23,879.07)
cargo bench -p wfd-engine --bench window -- --quick
```

### T15c EV bound, fast window, TTK, optimizer kernel

**Depends**: T15b. **Owns**: `crates/wfd-engine/src/ev/{bound,window_fast,ttk,opt_kernel}.rs`,
`crates/wfd-engine/tests/{properties.rs,monotone_readers.rs}`, `crates/wfd-engine/benches/{steady,window,bound}.rs`.

**Spec**: 08 §7.2 (E-8.21), §10 (E-8.26), engine.md §7.2 and §7.9.

**Provides**: `WindowFast`, `Bound`, EV TTK (band, T_EV, κ, shots and ammo to kill, extrapolation,
`shield_regen_possible`), `Engine::kernel` and `Kernel::{score, bound}` returning `Score` keys for every metric
(E-8.26 band 2: the removed-pool fraction, C-33; `ObjectiveSpec.units`, ENG-24; the per-attack `BuildPoint`, ENG-7;
the kernel holds the engine, `Kernel::new(engine, cs, objective, statics)`, ENG-R2; errors through `Workspace`,
ENG-16), the property tests of testing.md §2.3 and the reader fixtures.

**From T15a and T16** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15a and T16", ruling 1): the `Steady` target of
engine.md §13 (≤ 1 µs) binds `Kernel::score`: precompute per scenario the period from `steady_cycle`, the enemy per-type
factors and the fresh `EvState` (engine.md §7.9) instead of re-walking them per call; T15a's measured baseline is 51.5
µs per `steady_ranged`. R-T15a-12 (b): delayed children in `Kernel::score` of units, as T15b does in `Engine::ev`.

**From T15b** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15b"): `Kernel::score` of units reads T15b's
`ev::steady::steady_build_unit` (R-T15b-2); `WindowFast` is the answer to the window walk's measured cost (R-T15b-3:
`window_exact` about 17.5 µs per event against engine.md §13's 0.2 µs, `Engine::ev` with two views 8.2 ms); T15b created
`benches/window.rs` and you extend it (R-T15b-4); the T-26 Heat inherit outside T-43 in the kernel's Heat value v (a T15a
item T15b found missing); a test of the Kohm per-magazine η path with a Kohm-family fixture pair (through the fixture
owner's CONTRACTS.md entry; T15b had none).

**Acceptance**:

```text
cargo test -p wfd-engine -- ev::ttk ev::bound      # TV-08-13 EV part, TV-08-22; E-8.26 ordering across bands
cargo test -p wfd-engine --test properties -- monotone bound fast_error
cargo test -p wfd-engine --test monotone_readers   # every reader fixture of testing.md §2.3
cargo bench -p wfd-engine --bench bound -- --quick # engine.md §13 targets within 2×
```

### T16 Monte Carlo simulator

**Depends**: T13, T14, T07, T08a, T08b. **Owns**: `crates/wfd-engine/src/mc/**`, `crates/wfd-engine/benches/mc.rs`.

**Spec**: 08 §6 (E-8.16 to E-8.19, passes V, L, L0), §7.1 (E-8.20), §8.8-§8.9 (E-8.22, timeline), E-8.25 comparison
function.

**Provides**: Philox4x32-10 and keying exactly per E-8.16/E-8.17 (`mc/rng.rs`, `mc/keys.rs`: string mechanic ids
hashed with FNV-1a, ordinals per (run, anchor, mechanic), range errors), event loop with the phases of E-8.18, run
state, pass V (four views), pass L, pass L0 (parity and A0 > 0 only), summaries (E-8.19 incl. median CI99), TTK
distribution, parity outputs, timeline with reload records and Heat episode boundaries, `oracle_compare`,
`Engine::mc`, `Engine::timeline` with `TimelineReq { seed, run, limit }` (the seed replays the MC run of that seed,
API-1, C-32); `McSink` with derived `hits`, `ProcApply` procs and `g_mult` (ENG-1); the stage-registry entries of
`parity_buckets` and `mc_stats` (08 E-8.19 quantities outside `Summary`, with the field names of T09's twins: `{ x, p }`
→ `{ se, qnt }`, `{ x }` → `{ p_kill, mean_killed }`, `{ r }` → `{ median_ci99_rank }`, TV-08-15; R-T09-5); with
T15a, the TV-06-27 Zymos outcomes in MC (T08a-R5).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
R-T09-5 (`mc_stats`) and the TV-06-27 outcomes above.

**From T14 and T13b** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T14 and T13b"): R-T14-5, T14 implemented
`philox4x32_10`, `McRng::set_anchor`, `McRng::next_u` and three `McState`/`CondState` fields in your files (approved;
you keep ownership): replace `next_u`'s linear `OrdinalTable` search, quadratic over a run, by a hashed or per-anchor
table; R-T14-1, a carrier for a spawned lingering attack's ticks (e.g. `McEventKind::Spawned { effect, tick }`) so they
land at their own times; R-T14-2, the pick's rank on `MechInst` (additive, filled at L1) so `counter_bonus` reads
`max_rank` and `reset_after_rank` at it (Secondary Enervate below max rank; edits of T06's L1 and T14's
`counter_bonus.rs` through your CONTRACTS.md entry); R-T14-4, the crowd-control procs on the schedule records (additive
`MeleeHit.cc` from the strike's and heavy's `cc`, the weapon's forced crowd control on the attack) read by
`stack_present_statuses::forced_ragdoll`, and P4b calling `status::apply::crowd_control`; MC recombines
`ElemOutcome.gated` from the live condition states, not through `GateAssign::Fixed` (first 4 gates only); the on/off
period of a user uptime follows the spec round on R-T13b-1 (08 E-8.18).

**Acceptance**:

```text
cargo test -p wfd-engine mc                    # TV-08-01 (Philox known answers), TV-08-02 (keyed draws, FNV-1a ids),
                                               # TV-08-14, -15 (mc_stats), -16, -23; TV-08-03, -13 and -18 MC parts;
                                               # TV-06-27's outcomes in MC; thread
                                               # determinism (1 vs 8); L0 TTK on an armored fixture; parity outputs on
                                               # fixtures
cargo bench -p wfd-engine --bench mc -- --quick     # ≥ 5 M events/s/core within 2×
```

### T16b Monte Carlo follow-ups (manager-added)

**Depends**: T15b, T42. **Owns**: nothing new; it changes T16's `crates/wfd-engine/src/mc/**` and T14's `mechanics/`
through its CONTRACTS.md entry (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15a and T16", ruling 4).

**Spec**: 03 §9.4 (M_tick), 08 E-8.18 (on/off processes), 02 E-2.16 and §4.8 (proc events), TV-02-22, TV-08-33.

**Provides**: the MC side of M_tick (the Mecha Empowered and Vauban passive second dip on every DoT tick group, Heat
pulse, Blast host hit and detonation, never the Magnetic-break proc; the predicate from the pin, else the T-02 point
mass, else the E-8.18 process at τ), reading the `ResolvedAttack` carrier T15b adds; a `proc_on_event` parameter such
as `unless_status = "SLA"` with TV-02-22's two Seeking Talons cases (R-T16-3); TV-08-33's MC cases and tests that the
E-8.18 process exists only for the uptimes E-8.18 allows and starts in the right state at t = 0; the Kohm status-chance
division on the listed SC0 only (ruling 3 (g)). From the spec round on the T15a and T16 requests (`docs/project/
open-items.md` §17), the MC side of 04 E-4.9 and 08 E-8.15: `on_fire` and `on_miss` triggers; `any_delivered` counts
the procs of 02 E-2.15/E-2.16 (`on_status(any)`, `on_plain_hit`); `instance_triggers` groups instances by hit unit
with one chance draw per unit, extra hits and child instances as units of their own except under `hit_unit = input`,
`on_status(s)` once per unit from the delivered procs of every source, an extra hit with its parent's crit tier (k = 0
for Xata's Whisper; never `on_big_crit`); in T14's `mechanics/proc_on_event.rs` the event's Secondary Encumber proc
tries extra hits and Melee Duplicate copies (02 E-2.17, draw keys with the 08 E-8.16 derived prefix); the MC parts of
TV-02-12, TV-04-52 to TV-04-56, TV-08-34 and TV-08-35 that T15b leaves pending; and the outcome of the next spec round
on the open items of `docs/project/open-items.md` §17 (Secondary Enervate per-unit rules, Encumber on extra hits).
From T15b (CONTRACTS.md "Rulings on T15b", R-T15b-1): the EV side of the event's Encumber proc on extra hits and Melee
Duplicate copies too (the kernel's `encumber_pass` and `encumber_presence_pass`, T14's mechanic), so the 8 cases now
pending on T16b (TV-02-12's extra-hit and copy rows, TV-08-35's EV cases among them) run. T16b starts after spec round
B (open-items §20), which settles these rules. From T13d (CONTRACTS.md "Rulings on T19d, T13d and T18c", R-T13d-1):
the `slide` instance flag in the EV kernel and in `mc/live.rs`, with an EV/MC parity test on a slide-combo plan, and
the removal of T13d's L2 guard (`compile::lower::unread_gate`, `SLIDE_GATE_UNREAD`) in the same change.
From the spec rounds A and B (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B", ruling 7): T16b starts from the dev branch after T42 merges (the spec docs and model
types of rounds A and B). Added, the rows of the impact analysis `docs/project/inputs/spec-AB-impact.md` §1.4 that need only T42's types: Secondary Enervate in MC (04 E-4.21:
b at most once per grid time, zero-delay children share τ; extra-hit and expiring-Blast units without CC and without b),
reset before gain on one event (04 E-4.8; Enervate keeps gain first), Prototype Shock Coils' chance scaled like status
chance (02 E-2.20; T42's `ProcOnEventParams` field, in EV `ev_mass` and in the MC draw), the event's Encumber proc on an
extra hit (03 §9.8: seed XH, X_p of its own type, no "+1"), the `dup/xh/` draw keys (08 E-8.16). Moved out: the EV side
of the Encumber proc on extra hits and copies (R-T15b-1) and its EV cases go to T16c; the MC rows that need T13e's
lowering go to T16d. Kept: the slide gate of R-T13d-1 in both evaluators (its slide lines of `ev/kernel.rs` are edited
before T16c starts). Twins: `02.toml` except TV-02-27's block, TV-03-42, the MC checks of TV-04-56.

**Acceptance**:

```text
cargo test -p wfd-engine mc                    # M_tick on TV-04-41 and TV-08-33 (f); TV-02-22; TV-08-33 (e)
cargo test -p wfd-engine --test spec_vectors -- --ignored --exact pending_t16   # passes: no case left
```

### T16c Spec rounds A and B: EV (manager-added)

**Depends**: T42, T13e. **Owns**: nothing new; it changes, through its CONTRACTS.md entry, `crates/wfd-engine/src/ev/**`
(T15c's files included), its own section of `spec_constants.rs`, the twins of `03.toml` (except TV-03-42) and
`04.toml`, the EV cases of `08.toml`, `benches/{steady,window,bound}.rs`, and engine.md §7.

**Spec**: the impact analysis `docs/project/inputs/spec-AB-impact.md` §1.3, §2 and §4 "T16c"; 02 E-2.17, E-2.18; 04 E-4.21; 08 E-8.2, E-8.8, E-8.9 (step 4d), E-8.11, E-8.15,
E-8.15b, E-8.21 as amended; spec round C's Heat-pulse unit probability; CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B".

**Provides**: Secondary Enervate's per-position chain and mixtures (window and steady); `target_undamaged` (step 4d in
the window walk, steady, TTK and the kernel); `trigger_cond` probabilities; DoT-tick and Heat-pulse trigger units;
`on_full_burst_hit` units; `uses_own_trigger`; `value_cap` over the stack distribution; Flensing Spikes in the ARM
group; the Debilitate π°/o_k split; the event's Encumber proc on extra hits and Melee Duplicate copies with
P_enc = Σ w_ι·e_i and factorised w_i', wired into the kernel (R-T15b-1, moved from T16b with its EV cases); the same
constructs in `window_fast`, `bound`, `opt_kernel` and `ttk`; R-T15c-2 rechecked under the amended Enervate rule (find
a counterexample and un-ignore its test, or delete the test). It removes the EV half of T42's guards; a guard goes when
both evaluators read the construct (coordinate with T16d through CONTRACTS.md).

**Acceptance**:

```text
cargo test -p wfd-engine -- ev
cargo test -p wfd-engine --test properties
cargo test -p wfd-engine --test monotone_readers
cargo test -p wfd-engine --test spec_vectors -- --ignored --exact pending_t16c   # no case left
```

TV-04-56 (e) and (f), TV-08-36, TV-08-37 and TV-02-12's EV rows pass, TV-04-21 unchanged; benches within 1.25× of
T15c's baseline or the reason recorded; the §2.3 definition of done.

### T16d Spec rounds A and B: Monte Carlo constructs (manager-added)

**Depends**: T42, T13e, T16b. **Owns**: nothing new; it changes, through its CONTRACTS.md entry,
`crates/wfd-engine/src/{mc,mechanics,status}/**`, the MC cases of `08.toml`, and engine.md §8.

**Spec**: the rows of the impact analysis `docs/project/inputs/spec-AB-impact.md` §1.4 that need T13e's lowering; 04 E-4.8; 05 E-5.10, E-5.19; 08 §6.2, E-8.15, E-8.18; CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B".

**Provides**: the U flag of `target_undamaged` (cleared after the step in which an instance first damages shields or
health; never cleared on the overguard view); the gain order of `uses_own_trigger` (drawn and applied at the unit's
first hitting instance, before its damage); gains after a DoT tick group or Heat pulse; burst units at the last shot
and `ShotPos::FinalBurst` in `filter_holds`; `value_cap` as min(v·k, cap); live n_PUN on every instance and tick; V
entries without DoT ticks skipped on E-13 ticks and Magnetic-break ticks, kept on Blast host hits; EV/MC parity tests
for `target_undamaged`, `uses_own_trigger` and tick units. It removes the MC half of T42's guards (ruling 11).

**Acceptance**:

```text
cargo test -p wfd-engine mc
cargo test -p wfd-engine --test spec_vectors -- --ignored --exact pending_t16d   # no case left
```

The parity tests; the §2.3 definition of done.

### T17 Outputs, compatibility profile, traces, probes, EV vs MC

**Depends**: T15c, T16. **Owns**:
`crates/wfd-engine/src/{outputs.rs,compat.rs,trace.rs,probe.rs,lib.rs,error.rs,cancel.rs}`,
`crates/wfd-engine/Cargo.toml` (changed by the other engine tasks through CONTRACTS.md entries, §2.2; C-31),
`crates/wfd-engine/tests/{compat.rs,effects_coverage.rs,ev_vs_mc.rs,golden_oracle.rs (comparison side)}`.

**Spec**: 00 §4.5, 08 §8, §11.1, §11.4, §12 (E-8.24).

**Provides**: `Engine::calculate`, `probe`, `explain`; `Engine::units` (the evaluation units in `CalcReport.groups`
order, which `TimelineRequest { group: n }` names; API-1, C-32); `CalcReport` assembly with every field of engine.md
§9; weapon and enemy panels; condition views; touched register rows; warnings incl. the deviation flag with gap
classes, the EV warnings drained from `Workspace::take_warnings`, and `rule.unverified { row = "02 E-2.5" }` for a
build with more than one active CDM0+ entry (counted in `CompiledBuild.sources`; ENG-R1); compat flag wiring for every
remaining `Compat` row; the probe registry of engine.md §11.2 with the state selectors `@t(<s>)` and `@shot(<n>)`
(`StateSel::At(f64)` seconds and `StateSel::Shot(u32)`, on attack and view probes; R-T09-4; T09's
`twin::REQUESTED_SELECTORS` allowance is removed when they land); coverage suite; EV-vs-MC suite, incl. TV-08-20's two
Monte Carlo cases (R-T09-6).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
R-T09-4 (the selectors above); T07-R2, D-501, D-502 and D-510 stay in `CompatFlags::INSPIRATION` and are inert
(per-enemy data only the inspiration has): the compat suite keeps T07's `enemy_compat_inert_rows_pending_t07_r2` as
their test, the exception to one targeted fixture per flag (testing.md §2.2); T07-R5, `compile_scenario` calls
`try_scale_enemy`, unless the engine follow-up fix or T13 already did; the 05 §22 party-factor D-row once the spec round
adds it (implement or list it); T08b-12, a report note on exalted talons if 07 E-7.4 decides Valkyr Talons' ΣWU is not
modelled; the 159 scenario cases the wave-1 recheck re-pointed to T17 from the finished tasks T06, T07 and T08b
(W1F-V1, CONTRACTS.md "2026-12-02 · Wave-1 recheck fixes": cases that need only the probe or a scenario file; the 05
enemy-side and the 04 compile-value cases, the 07 combo, timing and plan cases): T17 writes each case's scenario file
with its fixture pair, or restates the case as a stage case (§2.2), when it removes the marker.

**From T13** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13"): R-T13-3, D-002 is a known gap of the compatibility
profile for an attack with CO or with one of the multipliers the inspiration names; the compat suite states it and no
flag test pretends otherwise; R-T13-4, the D-104 branch reads T19's `strengthType == "cyte"` marker (until it exists the
branch applies to every `MultInA` weapon). The 299 cases re-pointed from T13 are T17v's, not T17's.

**From the spec round on the T15a and T16 requests** (2026-12-02): the deviation flag's list of active gap classes
covers G-20 to G-25 of 08 §12 under the conditions 08 §12 gives for each (engine.md §7.6).

**From the curation rulings and T15b** (CONTRACTS.md "Rulings on the curation batches T20-T25 and T29", ruling 4;
"Rulings on T15b", R-T15b-5): the calculator and objective attack lists skip `feeder` and `unsupported` attacks (T18c
adds the `unsupported` role); 08 E-8.23's per-attack outputs (`ev::window_exact::WindowOut::per_attack`, the members'
shares of a combined unit's landed damage) reach `CalcReport` through a field added under §2.1 (the frozen `ViewEv`
stays as it is, or gains an optional field through your CONTRACTS.md entry).

**From the spec rounds A and B and T15c** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B", rulings 4 and 7): the deviation flag lists G-1 … G-28 (G-26 and G-27 of
round B, G-28 of round C); touched-row detection for D-709 … D-711, D-425 … D-429, D-515, D-613 and D-913 (the impact
analysis §1.7); T-44 in the report's toggle echo and descriptors.

**Acceptance**:

```text
cargo test -p wfd-engine                       # whole crate: spec vectors 00-08 with no pending entry left for
                                               # T06-T17; compat flags one by one; coverage matrix rows; insta snapshot
                                               # of CalcReport for the §3.8 scenario
cargo test -p wfd-engine --test ev_vs_mc       # E-8.24 on TV-08-03, -05, -06, TV-08-20's MC cases and the fixture
                                               # corpus; gap classes asserted
cargo xtask lint-engine
```

### T17v Spec-vector scenarios (manager-added)

**Depends**: T17, T13b. **Owns**: the scenario files it writes under `data/fixtures/scenarios/` and the extension
pairs `data/fixtures/mini/extra/T17v-<part>.{json,SOURCES.md}`; it changes the `pending` markers and case kinds of T09's
twins (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13", ruling 1). Runs as parts split by twin (01, 02, 04,
05 and 07), each with its own extension pair.

**Spec**: the vectors of 01, 02, 04, 05 and 07 marked `pending = "T17v"`; testing.md §2; §2.2 (scenario files and
extension pairs, R-T09-7).

**Provides**: for each case marked `pending = "T17v"` (the 299 cases re-pointed from T13 by R-T13-1, and the TV-01-28
cases T13b leaves): its scenario file with the records it needs in the part's extension pair (every record cited
from an open source: wiki module rows, Public Export, WFCD), or a restatement as a stage or `external` case (§2.2);
the marker removed when the case passes. A case that fails on a finished task's code is reported as a defect of that
task with the computed and expected values, never re-pointed.

**From T03d** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T03d"): T03d-1, the fixture categories that still differ
from 09 §3.1 (Telos Boltace, Furis, Catchmoon), through a fixture history script.

**From the spec rounds A and B** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B", ruling 7): the scenario cases of the impact analysis §3 (TV-01-40's m_str
scenario, the new rows of TV-02-10, TV-02-12 and TV-02-26, TV-04-57, TV-05-32's probes, TV-07-04, TV-07-32), after
T13e, T16b, T16d and T29b.

**Acceptance**:

```text
cargo test -p wfd-engine --test spec_vectors -- --ignored --exact pending_t17v   # passes: no case left
cargo test -p wfd-model --test fixtures                                         # every extension record cites a source
cargo xtask spec-vectors --check
```
### T18 Data pipeline: join, derive, spec tables, emit, bundle

**Depends**: T04, T05, T03b, T03c. **Owns**: `crates/wfd-datagen/src/{join,derive,spec_tables,emit,report}/**`,
`crates/wfd-datagen/src/main.rs`, `crates/wfd-datagen/tests/spec_vectors_07.rs`, the shared files of T02c
(`crates/wfd-datagen/{Cargo.toml, src/{lib,config,error,progress,cli}.rs, tests/cli.rs,
tests/fixtures/{input_tree,curated_binary,curated_bad_toml}/**}`, changed by T05 and T19 through CONTRACTS.md entries,
§2.2; request T02c-R2), `data/spec_tables.toml`, `data/validation/base.toml`, `data/generated/**` (generated),
`data/NOTICE.md`, `data/curated/rules/attack_roles.toml`, `data/curated/overrides/{attacks,co_names}/**`.

**Spec**: pipeline.md §5 and §8; 07 E-7.0 (stance normalisation), E-7.0b data links, §9.1 (synthesized heavy, E-7.40,
E-7.41); 09 §2.2 (frames).

**Provides**: join with the precedence table (frames and image paths included), derive (attack keys and roles incl.
`stun_gated` on Zymos "Headshot Explosion" (M-9), parents and groups, triggers, body parts, compatibility, modular
parts, stance normalisation and combo tables (`normalise_stances` with the stance-name map, API-22), heavy synthesis
(`heavy_def` reports κ_w mismatches, API-22), melee triggers and specials, frames with `Frame.passives` from
`rules/frames.toml` (DC-14), stable keys with `Bundle.retired_keys` (API-5)), the override files read through their
authoring types of `wfd_model::curated` (`WeaponOverrideFile`, `AttackOverrideFile`, `EnemyOverrideFile`,
`ProgenitorFile`, `EnemyAliasFile`; M-6, DC-18), the exalted Strength models and the zoom gate from those files
(`WeaponOverrideFile.exalted` → `Weapon.exalted` and `AttackFireOverride.exalted_s` → `Attack.exalted_s`, 01 E-1.1,
Table 4.3-A; `AttackRecord.zoom_level` → `Weapon.zoom[n].enables` plus the role `zoom_only`, 06 §9.1, T-38; manager
ruling N-1 path (a), pipeline.md §5.3), Primary Compression's per-attack table (`Attack.compression_eff`,
`compression_mode`, `W:Primary_Compression`; DC-8), spec-table ingestion (CO catalogue, CO defaults of 04 §2.5,
status summary, faction modifiers, scaling coefficients; DC-19) with `spec-tables --check`, `rules/game_constants.toml`
into `Rules.game_constants` (DC-19), canonical JSON emit, `REPORT.md`/`report.json`, licences, `build`, `check`,
`diff`, `report` commands; the first committed `data/generated/` (effects empty except tier 2, items `unmodelled`).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
T04-R1, each weapon's attacks are emitted with the `_TooltipAttackDisplay` attack first, then wiki order, then
synthesized (no model change; 09 E-9.57); T05-R1, bundles are named and labelled with `PePin::label()` (DE's label when
pinned, else `index-<Last-Modified basic>`); T05-R4, the join keeps `Mods/data.Sets` and `Mods/data.DefaultUpgrades`
(every entry carries `_IgnoreEntry`) with `ignore_entry = true`; T04-5 and T10-3, the synthetic shard uniqueName
`wfd:shard/<colour>/<bonus>` for all 18 bonuses (domain-model.md §2) and the `[[shard]]` rows of
`data/curated/aliases/inspiration.toml` through a CONTRACTS.md edit of T10's file; T10-2, the enemy slug function of
domain-model.md §2 (T29 adds the `[enemies]` aliases); T08a-R2 (a), (b), (c), (e), additive model fields with serde
defaults and a one-line reader each in `resolve/firing.rs` through CONTRACTS.md: `FireSpec.reload_delay` (or
`reload_delay_zero`), `rs_scales_delay`, attack-level battery fields, the Vadarya exception flag (they unblock
TV-06-21(b) beyond RS = 0); T08b-1, no fields for τ_class, f_sl or τ_heavy (the engine computes them at E-7.0b, 07
§5.2); T08b-8, with T03c, the combo-specials marks of 07 §4.4 and 9.8 (spec round 2026-12-01): the slam-gain override
(Desert Wind family: slam gain 0, E-7.13) and the heavy Slam entries that are instances (Hysteria heavy 1, the opening
heavy as a slam); T18 adds the `MeleeData` field and its pipeline reader, T03c the `combo_specials.toml` rows (the
engine reader is approved in T08b's files); 09 E-9.41 (CONTRACTS.md "2026-12-02 · Wave-1 recheck fixes"): the companion
and beast-claw nodes of `W:Mod/Compatibility` L203-253 (Companion, Beast, Kubrow, Kavat, Predasite, Vulpaphyla,
Helminth Charger, Claws, Kubrow Claws, Kavat Claws, Predasite Claws, Vulpaphyla Claws, Helminth Claws, Robotic,
Sentinel, MOA, Hound) are `Rules.categories` rows, and a companion set mod's `compat.categories` carry
`norm_type(Type)` whatever its PE type (Mecha Overdrive `Kubrow Claws`, PE MELEE), which
`wfd-data::legality` `companion_type_ok` reads; T08b-13, `StanceCoRow.stance_id: Option<StanceId>`
(serde default) filled by the pipeline and by T03c for the fixture, read by `compile/melee.rs` `stance_co_row` before
the name fallback, with the one literal of `crates/wfd-model/tests/documents.rs` fixed; T06 req 8,
`Frame.compat_category` only if T32 adopts it.

**Acceptance** (independent of curation progress):

```text
cargo run -p wfd-datagen -- fetch --from-lock
cargo run -p wfd-datagen -- build --offline --out target/gen1 && cargo run -p wfd-datagen -- build --offline --out target/gen2
diff -r target/gen1 target/gen2 && diff -r target/gen1 data/generated      # reproducible, and the committed output is current
cargo run -p wfd-datagen -- spec-tables --check
cargo test -p wfd-datagen                       # spec-table snapshots, anchors, stable-key property test, diff snapshot,
                                                # TV-07-10 and TV-07-12 (tests/spec_vectors_07.rs)
cargo test -p wfd-datagen -- --ignored full_cache   # join thresholds, modular assembly vs 1,200 combos, every melee weapon
                                                    # resolves a Neutral combo table
WFD_DATA_DIR=data/generated cargo test -p wfd-data   # the real bundle loads; size and load time reported
```

### T19 Effects machinery, validators, curation tools, effect smoke

**Depends**: T18. **Owns**: `crates/wfd-datagen/src/{effects,curated,validate,render}/**`,
`data/curated/rules/stat_lines.toml`, `data/curated/priority.toml`, `xtask/src/effect_smoke.rs`.

**Provides**: tier 1 stat-line importer (04 §5.1 table as patterns), curated loader (per-item files, Incarnon family
files), binding and number checks, per-rank checks against WFCD `levelStats`, canonical English renderer,
fingerprints, stale detection and auto-patching (pipeline.md §7), class and order derivation checks, the `draft` cap
for R-2 constructs, all validators of pipeline.md §7 (incl. the squad-aura rule, M-19, `duration ≥ 0`, DC-21, and
the "Exalted and zoom gates" row: the overrides against the cited rows of 01 Table 4.3-A and 06 §9.1 where it can, and
`Class = "Exalted Weapon"` records without an `exalted` entry counted as a warning against T29's coverage minimum,
N-1, P3-2)
with passing and failing fixtures, coverage files with ratcheting minimums,
`curate todo|scaffold|rebind|render`, and `cargo xtask effect-smoke` (testing.md §3).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
T08b-3, a curation rule and validator (07 E-7.17 as decided by the spec round 2026-12-01): every Tennokai mod (an
effect gated on the `tennokai` flag, or a mod whose text says "Enables Tennokai.") carries a window entry T_tk = 2 s
(Opportunity's Reach 4 s; the larger value wins), so a mod with no stat of its own (Mentor's Legacy) still enables it;
a `tennokai_chance` entry of 0 does not enable Tennokai (the enable test is a chance sum above 0, or a T_tk or n_tk
entry), so it is no substitute for the T_tk entry; T08b-4, the registry row `combo_decay` (Max, δ_PS 20/15/10/5, 07
E-7.14; T13 reads it); T08a-R2 (f) and (h), the registry rows `multishot_ammo` (Munitions Grit; unblocks TV-06-38's form
cost) and `fire_mult` (ΠM_fr, replacing `fire_mult: 1.0` in `resolve/firing.rs`); T08a-R1, a validator that makes a
"Fire/Charge Rate" line (Archgun Ace) author one row only (06 E-6.4, spec round); T04-R2, the effect message area
`message/effect.rs` (CONTRACTS.md edit of T01b's area) and a `wfd-model` render function from an effect to `Message[]`
beside the English renderer (T35 fills the catalogue fields); T06 req 3, `Cond::Any` once effect-smoke reports a curated
item that uses it.

**From T13** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13"): the registry rows `co_flat_excluded` (04 E-4.3 row
36, OQ-442; R-T13-5), `strip_ability_sf` and `shield_strip_aura` (E-5.16, cap 0.80; T07-R4) in the same `N_STATS` change
as the rows above, with the generated TypeScript and schema, and the engine reads that go with them as edits of T13's
and T06's files through the CONTRACTS.md entry (the `fire_mult` precedent): L3 copies `co_flat_excluded` into
`CoResolved.c_x`, L3 feeds the strip rows to `target_strips` and `layered_pools`, `melee_resolved` reads `combo_decay`
(T08b-4); the D-104 marker (R-T13-4): the weapons the inspiration treats as `strengthType == "cyte"` (Neutralizer; cited
to `min.pretty.js@7bb6`), as a curated rules entry or a weapon field, whichever is the smaller contract change;
effect-smoke lists every curated item that needs `Cond::Attack` (T06 req 3) or a parameter-typed `target_vuln` group
(R-T13-6).

**From T18** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T18"): R16, an `AttackFireOverride` field for a returning
projectile's return time T_ret (06 §6.4; model change with the generated TypeScript and schema) that the pipeline reads,
so T20 can author the Cedo glaive's 5 s and `derive::weapons::CEDO_GLAIVE_RETURN` can go (an edit of T18's file through
the CONTRACTS.md entry); the flaky timing test `fetch::tests::hosts_are_spaced_across_threads_and_clients` (T05's)
failed once on the loaded 4-core machine: make it robust to load without weakening what it checks (an edit of T05's
file).

**Acceptance** (independent of curation progress: coverage minimums are 0 until a batch raises its own):

```text
cargo test -p wfd-datagen -- effects curated validate render # each validator has a failing and a passing fixture
cargo run -p wfd-datagen -- check                             # exit 0 on the committed data
cargo run -p wfd-datagen -- build --offline --out target/gen && diff -r target/gen data/generated
                                                              # tier 1 maps ≥ 65 % of weapon mods with zero unmapped-
                                                              # line errors on them (REPORT.md coverage table)
cargo xtask effect-smoke                                      # runs over every curated item present (possibly none) and
                                                              # over tier-1 items; mechanic ids of the real bundle
                                                              # distinct; for every weapon, the items legal in some
                                                              # position of its search (weapon slots, Incarnon tiers,
                                                              # modular parts, plus its frame's mods, aura, arcanes and
                                                              # shards; exalted weapons with their frame) fit N_MECH
                                                              # mech.<n> signatures (engine.md §3, ENG-R8, P3-1)
```

### T18b Bundle placement of curated buffs, custom stats, sets and Incarnon families (manager-added)

**Depends**: T19. **Owns**: nothing new; it changes T18's `crates/wfd-datagen/src/{join,derive,emit,report}/**` and
T19's loader where needed, through its CONTRACTS.md entry (CONTRACTS.md "2026-12-02 · Manager · Rulings on T19 and
SF18", ruling 2).

**Spec**: pipeline.md §5-§8 (join, derive, emit), domain-model.md (items, `SetDef`, Incarnon families, buffs and custom
stats), 04 (buff and custom-stat effects), 09 (sets, Incarnon evolutions).

**Provides**: T19-R8: non-catalogue curated files placed in the bundle: `wfd:` buffs and custom stats, `set/` bonuses
(with `SetDef.noncounting`), `incarnon/` families, as `JoinedItemSource` variants with derive support, so that a
curated file in those directories reaches `data/generated/` and effect-smoke; one fixture-backed test per kind; the
`report::diff` snapshot test removes a named item instead of the last one.

**Acceptance**:

```text
cargo test -p wfd-datagen                                    # one test per placed kind
cargo run -p wfd-datagen -- build --offline --out target/gen && diff -r target/gen data/generated
cargo xtask effect-smoke                                     # a placed test item of each kind is evaluated
```

### T18c Derive and import follow-up (manager-added)

**Depends**: T19c. **Owns**: nothing new; it changes T18's `crates/wfd-datagen/src/{derive,report}/**` and the
attack-role rules, T01a's `wfd-model` (one field), T10's `crates/wfd-buildcode` and T04's `crates/wfd-data/src/
validate.rs` through its CONTRACTS.md entry (CONTRACTS.md "2026-12-02 · Manager · Rulings on the curation batches T20-T25 and T29", ruling 4).

**Spec**: 06 §5 (bursts), 06 §8 (held and beam attacks), pipeline.md §5 and §9 (derive, report), domain-model.md §12
(scenario buffs), the inspiration import of T10 (`min.pretty.js@7bb6` L9940-9945, L15237-15250).

**Provides**: T21-R2, `AttackFireOverride.burst_delay` (s) copied into `FireSpec.burst` by `derive::weapons` (the
Athodai files use it in T29b); T21-R5, attacks with the reload-triggered role (or a non-HELD override trigger) get no
BEAM role and no held spec, with a test that Catabolyst's reload grenade keeps its Synth Charge ×3 (pending on T17v if
it needs the probe path); T21-R7, `REPORT.md` lists the attacks with cost0 ≥ Mag0 > 1, and an `unsupported` role marks
attacks the engine does not schedule (Azima's turret expiry, the Quanta cube), so T17's attack lists can skip feeder
and unsupported attacks; T25-R11, `wfd-buildcode` imports the inspiration's `p.l` (absolute status chance, percent
points) divided by 100 and exports it multiplied by 100, with a round-trip test (today an imported +50 % becomes
+5,000 %); T24-R10, a scenario warning when a squadmate augment buff with `caster = self` sits next to the same augment
in the build's frame (a double count). Each with a test; data/generated regenerated.

**Acceptance**:

```text
cargo test -p wfd-datagen -p wfd-buildcode -p wfd-data
cargo run -p wfd-datagen -- build --offline --out target/gen && diff -r target/gen data/generated
```

### T18d Spec rounds A and B: pipeline and data tools (manager-added)

**Depends**: T42; runs beside T13e and T16b (no shared file). **Owns**: nothing new; it changes, through its
CONTRACTS.md entry, `crates/wfd-datagen/src/{fetch,wiki,join,derive,validate,spec_tables}/**` and their tests,
`data/curated/rules/{attack_roles,stat_lines}.toml`, `research/tools/wiki-pins.tsv`, `data/sources.lock.toml`, TV-05-32's
block of `05.toml`, `data/generated/**` (rebuilt after T42's), and pipeline.md for what it builds.

**Spec**: the impact analysis `docs/project/inputs/spec-AB-impact.md` §1.5 and §4 "T18d"; 09 E-9.7a and §1.5 rule 4; 05 §4.3; 04 §3.4 rules M1-M4; CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B".

**Provides**: `pvp_only` from {{PvPItem}} on the mod records with `Conclave = true` (fetch, pins, lock; an unreadable
page gives false and a report line); 05 §4.3 rule M (Body appended, `Body` general, the `body` fallback order, the
empty table row); `mproj_mode` rules M2, M3 and M3a, and a report of the melee projectiles left at M4; the `melee_form`
role on form-only melee attacks (ruling 8); the beam-length stat lines; `FrameMod.ability_source` from
`IsAbilityAugment`; validator rows for the new fields (`stance_exempt` only on `incarnon_flat`, `form` other than any
only on Incarnon perks or melee-scoped effects, `value_cap` never Strength-scaled, frame-mod 05 §5.7 buckets); TV-05-32's
derive cases as `derive::enemies` tests named by `external` twins.

**Acceptance**: `cargo test -p wfd-datagen` (the rule M cases of TV-05-32; `pvp_only` set on a Conclave-exclusive mod
and not on a mod that is also in PvE; M3a on the spectral projectiles); `cargo run -p wfd-datagen -- build --offline
--out target/gen` identical to `data/generated`; the §2.3 definition of done.

### T19b Curation tools follow-up (manager-added)

**Depends**: T18b, T20, T22. **Owns**: nothing new; it changes T19's `crates/wfd-datagen/src/{effects,curated,validate,
render}/**` and `xtask/src/effect_smoke.rs`, T18's `derive/` and `report/`, and T01a's `wfd-model` (one field) through
its CONTRACTS.md entry (CONTRACTS.md "2026-12-02 · Manager · Rulings on T18b, T20 and T22").

**Spec**: pipeline.md §6-§8, testing.md §3 (effect-smoke), domain-model.md §15.3 (draft and stale marks), 09 E-9.13
(rank scaling), 09 E-9.60 (Incarnon evolutions).

**Provides**: effect-smoke compares dynamic coefficients by (slot, variables) and probes `counter_bonus` on
`params.stat`, so T22's 34 false problems disappear (T22-R4); effect-smoke can equip a frame-slot augment on its
exalted weapon (T22-R13); `wfd-datagen report --coverage <file>` exits non-zero when a batch's minimums fail (T20-R3,
T22-R5); a validator rejects two curated files with one id (T22-R2); the rank-scaling check compares durations
(T20-R17); Incarnon perks get `check_item`'s per-effect validators, and Incarnon, buff and custom-stat text gets stale
detection where an upstream reader exists (T18b-R1); `SetDef.status` (wfd-model, with the `BUNDLE_SCHEMA_VERSION`
bump and the generated TypeScript and schema) so the engine and UI can show draft and stale set bonuses (T18b-R3);
T19's fixture `tests/fixtures/curated/incarnon/pass.toml` made consistent with 09 E-9.60; `derive::weapons::
CEDO_GLAIVE_RETURN` removed now that T20 authors the Cedo glaive's T_ret (T20-R4); a role or override field for the Kohm
family's feeder attack (T20-R14); curated item parameters reach the bundle (`derive/items.rs` writes `params:
Vec::new()`, so Chromatic Blade's conversion parameter is missing at L1; T22-R3); the Glaive detonations' `heavy` role
(07 §9.4) in T18's attack-role rules (T22-R9); `scaffold_path` strips the braces of a wiki `Type` (T22-R10). Each with a
test; data/generated regenerated and committed.

**Acceptance**:

```text
cargo test -p wfd-datagen
cargo xtask effect-smoke                                      # 0 problems on the committed data (T20, T22 included)
cargo run -p wfd-datagen -- report --coverage data/validation/coverage/T20.toml   # and T22.toml: exit 0
cargo run -p wfd-datagen -- build --offline --out target/gen && diff -r target/gen data/generated
```

### T19c Effect-smoke coverage (manager-added)

**Depends**: T19b. **Owns**: nothing new; it changes T19's `xtask/src/effect_smoke.rs` and the curated sources of
T18's `data/curated/overrides/attacks/cedo{,_prime}.toml` through its CONTRACTS.md entry (CONTRACTS.md
"2026-12-02 · Manager · Rulings on T19b", rulings 4 and 5).

**Spec**: testing.md §3 (effect smoke), pipeline.md §7, 04 (item kinds and scopes), 05 (target classes), 06 §4.3 (hand
tables).

**Provides**: effect-smoke equips every curated item kind on a build that can hold it (frame mods, auras, shards,
weapon and frame arcanes, buffs, custom stats, set bonuses), with the same in-scope/out-of-scope and direction checks
as weapon mods (T24-R13); items whose effects are gated on a target class run against a matching target scenario
(Eximus, Corpus, …; T21-R10a); `--dir` on an override directory checks that each override changes the schedule or
attack field it names (T21-R10b/c); the Cedo override sources cite T20's files; tests with a mis-scoped item of each
new kind still fail.

**Acceptance**:

```text
cargo test --workspace                         # includes the effect-smoke unit tests (a mis-scoped item of each kind)
cargo xtask effect-smoke                       # 0 problems on the committed data; every item kind is evaluated
cargo xtask effect-smoke --dir shard --dir aura --dir frame_mod --dir overrides/weapons/secondary   # items evaluated
```

### T19d Curation tools follow-up 2 (manager-added)

**Depends**: T19c, T27, T28. **Owns**: nothing new; it changes T19's `xtask/src/effect_smoke.rs` and
`crates/wfd-datagen/src/{validate,curated,join}/**` through its CONTRACTS.md entry (CONTRACTS.md "2026-12-02 · Manager · Rulings on the curation batches T20-T25 and T29", ruling 3).

**Spec**: testing.md §3 (effect smoke), pipeline.md §6-§7, 02 §4.8 and EC-02-91 (rolls do not depend on the layer),
09 E-9.30 (arcane slots), domain-model.md §10 (`N_MECH`).

**Provides**: effect-smoke: T23-R15, a set member is probed with its set's bonus counted at the member's count (or the
set count held fixed between the two builds), so set members stop showing as out of scope; T29-R13, an augment is
probed on its own weapons, distance-gated scopes run in a T-27 distance scenario, and the scope check intersects the
`when` role filter; T23-R2, T27-R7, T28-R10, the per-weapon `N_MECH` superset computed from
`wfd_engine::compile::sources::allocation_pool` (09 legality) plus every buff and custom stat, unless the merge of T27
and T28 already did it; T19c-R1, every item kind with effect-bearing items on the committed data shows a non-zero
evaluated count. Validators: T20-R1, a warning for a tier-1 item whose pinned wiki Description has a line, number or
condition prefix ("When Aiming:", "cannot be modified") that WFCD `levelStats` lacks; the pipeline.md §7 row "Layer
scope on draw inputs" as an error (open-items §17); T29-R12, WFCD lines split on both a newline and the literal
two-character `\n`. Curated CLI: T24-R14, `scaffold` classifies an item from the Public Export type when the wiki
`Type` is missing (a `/Lotus/Powersuits/` augment); T24-R20, of duplicate Module:Mods/data records of one InternalName
the one whose Description matches the Public Export `levelStats` wins. Each with a test.

**Acceptance**:

```text
cargo test -p wfd-datagen -p xtask
cargo xtask effect-smoke                    # 0 problems on the committed data; every kind with items evaluated
cargo run -p wfd-datagen -- check           # exit 0
```

### T20-T29 Curation batches

**Depends**: T19 (authoring may start after T01a against `data/curated/schema.json`). Each batch **owns** its
directories and its coverage file `data/validation/coverage/<task>.toml`, follows pipeline.md §6.3, and for every item
either sets `verified` with sources (or `draft` for R-2 constructs) or justifies `unmodelled`/`no_damage_effect` in
`notes`. In `overrides/weapons/<slot>/`, `<slot>` is the name of the bundle weapon file the weapon lands in (pipeline.md
§8.1: `primary`, `secondary`, `melee`, `archgun`, `archmelee`, `exalted`, `companion`, `modular`; contract review N-9).

| Task | Owns (under `data/curated/`) | Scope |
|---|---|---|
| T20 | `weapon_mod/{rifle,shotgun,sniper,bow,primary,launcher}/`, `overrides/weapons/primary/` | primary weapon mods incl. conditional and Galvanized ones (Primed Chamber, Plated Round); primary hand tables of 06 §4.3 |
| T21 | `weapon_mod/{pistol,secondary}/`, `overrides/weapons/{secondary,modular}/` | secondary mods (Secondary Enervate); secondary hand tables and those of the modular weapons (kitgun chambers: the reload-triggered attacks of the Catabolyst family, 06 §4.3; N-9) |
| T22 | `weapon_mod/{melee,exalted}/`, `stance/`, `overrides/weapons/melee/` | melee mods (Melee Duplicate, Melee Animosity, Power Throw), stance corrections, exalted-weapon mods (Chromatic Blade, Reactive Storm) |
| T23 | `weapon_arcane/`, `frame_arcane/`, `set/` | weapon and warframe arcanes, set bonuses (Laetum's Devouring and Overwhelming Attrition are Incarnon perks: T27) |
| T24 | `shard/`, `aura/`, `frame_mod/` | archon shards, auras, warframe mods |
| T25 | `buff/`, `custom/` | ability, focus, companion, squad, debuff and environment buffs (T-13..T-19 among them, Strength-scaled flags, subsumable flags; squadmates' Corrosive Projection and Shield Disruption are T-23 options, never buffs, M-19), the 27 custom stats of spec 00 §6.3 (26 plus the companion input) |
| T26 | `incarnon/primary/` | Incarnon families of primary weapons (`F:mods` §9; wikitext only, `DS:wiki`) |
| T27 | `incarnon/secondary/` | Incarnon families of secondary weapons |
| T28 | `incarnon/melee/` | Incarnon families of melee weapons (incl. Phenmor-style `count_within` perks as `draft`) |
| T29 | `overrides/enemies/`, `overrides/progenitor.toml`, `aliases/enemies.toml`, `weapon_mod/{archgun,companion,augment}/`, `overrides/weapons/{archgun,archmelee,companion,exalted}/` | enemy overrides (05 §4.5), progenitor elements, arch-gun, companion and augment mods; the hand tables of arch-guns, arch-melee, companion weapons and exalted weapons, the latter with their `exalted` Strength model of 01 Table 4.3-A (N-1, N-9) |

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7): T29,
the `[enemies]` aliases of `data/curated/aliases/inspiration.toml` for the site names that differ from the wiki slug
(T10-2; through a CONTRACTS.md edit of T10's file, or T18 adds them).

**From T18** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T18"): T20, the Cedo and Cedo Prime glaive's T_ret = 5 s
once T19's field exists, and the conditional Primary Compression values the import leaves out (Mausolon, Quanta's
player-shot cube, Simulor, Sporothrix; Trumna's alt-fire) as known gaps in its notes; T22, Quassus Prime's heavy daggers
(the 9-C row names a Public Export path the wiki record does not carry: an alias or the corrected path, through a
CONTRACTS.md edit of T03c's file); T25, the Helminth host abilities (`wfd:buff/*`; nine warnings in `REPORT.md`).

**From T19** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T19 and SF18"): T23 (sets), T25 (buffs, custom stats) and
T26-T28 (Incarnon families) need T18b merged before their effect-smoke acceptance can pass; their authoring may start
earlier. T20-T24 compare tier-1 values with WFCD and the wiki item by item when they review tier-1 effects. T29 owns
`data/curated/overrides/weapons/exalted/neutralizer.toml` (the D-104 marker `cyte_strength = true`).

**Acceptance (each)**:

```text
cargo run -p wfd-datagen -- check                         # exit 0
cargo run -p wfd-datagen -- build --offline --out target/gen && diff -r target/gen data/generated   # regenerated and committed
cargo run -p wfd-datagen -- report --coverage data/validation/coverage/<task>.toml   # exit 0: the batch's raised minimums hold
cargo xtask effect-smoke --dir <each owned directory>     # every item of the batch reaches its declared stats in scope
```

### T29b Curation fixes (manager-added)

**Depends**: T13d, T18c, T19d, and the spec round after T15b. **Owns**: nothing new; it changes the curated files of
T20-T29 it names, through its CONTRACTS.md entry (CONTRACTS.md "2026-12-02 · Manager · Rulings on the curation batches T20-T25 and T29", ruling 6).

**Spec**: the 04, 05, 06 and 09 rows the spec round settles; 04 §5.3, §5.6-§5.7, §5.11.

**Provides**: Aero Periphery → `no_damage_effect` (T20-R12, T24-R15, T23-R12); Lasting Purity (`mult =
"lasting_purity"` 0.60 while aiming), Hata-Satya and Deadly Maneuvers encoded (T29-R9, T29-R11); Furious Javelin and
Piercing Navigator as class (u) buffs (T24-R19); the Gorgon Frenzy note (T20-R16); Chromatic Blade and Reactive Storm
raised to verified (T22-R3, T22-R13); Thermal Transfer's both-fields case as a third parameter choice (T24-R11); Athodai
with `burst_delay` (T21-R2); Cascadia Flare `hit_unit = "shot"`, the Conjunction Voltage note and the wiki pins of
open-items §17; Secondary Cryogenic restored as draft with T13d's per-rank count (T23-R2, T23-R7); the encodings T13d
enables (Maiming Strike, Coaction Drift, Primary Compression, Theorem Demulcent and Contagion, Resupply's element,
Shooting Gallery); T23's arcanes raised from draft where T19c/T19d's smoke now proves them (T23-R1); every curated
change the spec round decides (Phantasma's ramp start, Battacor's passive, Conclave-exclusive mods, the 04 §5.3 rows,
05 §4.3 part rules); and the T26-T28 requests the manager rules after their merge. From T19d, T13d and T18c
(CONTRACTS.md "Rulings on T19d, T13d and T18c"): Wild Frenzy and Higasa Serration (T19d-R1; un-ignore
`smoke_full_run_has_no_problems` when they are fixed), the "For T29b" list of T13d's CONTRACTS.md section (Primary
Compression, Secondary Cryogenic, Arcane Pistoleer, Spring-Loaded Broadhead, Resupply, Shooting Gallery, Coaction
Drift, Theorem Contagion and Demulcent, the Helminth values), the notes T19d names, Athodai's `burst_delay`. Each item with its status and
sources; coverage minimums never lowered without a reason. From the spec rounds A and B (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B", ruling 7): Depends adds
T13e, T18d and T16b; the rows of the impact analysis `docs/project/inputs/spec-AB-impact.md` §1.6 (the 04 §5.12 melee form rows and the other new and changed Incarnon rows, 04
§5.3, §5.5-§5.9, §5.11 and §9, 05 §4.3 hand rows, Phantasma and Phantasma Prime `ramp_start`, Aksomati Prime spool);
Flashing Bleed without `chance_if`; Wild Frenzy as not modelled (06 EC-06-90), then `smoke_full_run_has_no_problems`
un-ignored; `data/generated` rebuilt after T18d's.

**Acceptance**: the Acceptance (each) of T20-T29 for every directory it changes.

### T30 Frontend loadout

**Depends**: T12 (T34 for the live API; MSW before). **Owns**: `frontend/src/features/{loadout,share}/**`,
`frontend/src/i18n/en/{loadout,share}.json`, `frontend/e2e/parity/PAR-{01,03,05..16,30..32}-*.spec.ts`.

**Provides**: every loadout component of frontend.md §4 (weapon picker, variant controls, mod grid with React Aria
DnD and keyboard, mod picker with candidates, stance, combo and melee plan, arcanes, Incarnon track, polarity editor and
capacity bar, riven editor, frame panel with frame picker, shards, Helminth), share and import dialogs (bare code copy,
import report).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
T11-9 and T11-10 are fixed (wave-1 follow-up): `npm run dev` proxies `/api` to the real server with the target's Host
and Origin (`frontend/vite.config.ts`), and the Playwright server target keeps its data directory in
`target/e2e-server-data`; live-API work uses them.

**Acceptance**:

```text
npm --prefix frontend run lint && npm --prefix frontend run typecheck && npm --prefix frontend test -- --run
npx --prefix frontend playwright test e2e/parity/PAR-01 e2e/parity/PAR-03 e2e/parity/PAR-05 … e2e/parity/PAR-16 \
    e2e/parity/PAR-30 e2e/parity/PAR-31 e2e/parity/PAR-32 e2e/keyboard.spec.ts     # against MSW; axe clean
```

### T31 Frontend target and results

**Depends**: T12 (as T30). **Owns**: `frontend/src/features/{target,results}/**`, `frontend/src/i18n/en/{target,results}.json`,
`frontend/e2e/parity/PAR-{02,04,17..29}-*.spec.ts`.

**Provides**: enemy picker and panel, schema-driven options (zoom level, melee plan parameters), buffs with caster
Strength, custom stats, conditions control with per-effect overrides, combine-attacks dialog, simulation panel (seed
auto or fixed); results pane (headline cards with MC strip, layer tabs, attack cards and table with parity columns incl.
L0-based TTK, charts with table views, weapon stats panel, hit timeline dialog with Heat episodes, Explain drawer,
assumptions, warnings and violations, baseline bar).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7): as
T30, the dev proxy (T11-9) and the e2e data directory (T11-10) are fixed.

**Acceptance**: as T30 with its parity specs (`PAR-02`, `PAR-04`, `PAR-17` … `PAR-29`), plus `e2e/a11y.spec.ts` for
its pages.

---

## 6. Wave 3

### T32 Optimizer core

**Depends**: T15c, T04. **Owns**: `crates/wfd-opt/src/{problem,pool,dominance,composition,bnb,capacity,keys,batch}.rs`,
`crates/wfd-opt/benches/**`, `crates/wfd-opt/Cargo.toml` (changed by T33 through a CONTRACTS.md entry; request T02d-6).

**Provides**: optimizer.md §2-§5 and §8: problem compilation, pools via `wfd-data::legality`, status and rule filters
on effects, relevance, dominance, coupled-candidate branching on readers, composition-set enumeration with
`ElementSolver`, the main-slot branch-and-bound on `Score` keys (active-slot compaction, suffix top-r tables,
threshold and keep-set rule, `certify`, capacity and polarity pruning that calls the `wfd-data::legality` capacity
functions (`slot_cost`, `SlotCost::min_charge`, `CapacityModel`; no capacity DP of its own, AD-24, API-13)),
deterministic batches with barrier thresholds and per-item budgets, f64 memo cache, canonical keys, `solve_main`.

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7): T06
req 8, the pool stays a superset (T04's legality rejects a wrong-frame augment through `frame_mod_compat`); T32 decides
whether `Frame.compat_category` is worth adding, if pool size measurably matters (then T18 fills it and T04 switches
from English-name matching to the bit, 09 E-9.8); `CapacityModel::report` cost per call (T04's note, measured by T37).

**From T15c** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B", rulings 1 and 6): the measured costs of record are `Kernel::score` at `Steady` ≈ 46 µs,
`Kernel::bound` ≈ 145 µs, `WindowFast` ≈ 1.15 ms and `WindowExact` ≈ 2.9 ms; design branch-and-bound for them (prune
with `Steady` and `Bound`, walk the window only for survivors). `Kernel::new` panics unless `objective.window ==
cs.window`; a TTK objective takes one unit and one timeline (else `InvalidBuild[opt.failed.ttk_group_sum]`).

**Acceptance**:

```text
cargo test -p wfd-opt -- bnb composition dominance capacity batch # brute-force exactness on 100 random small problems
                                                                  # (certify: same argmax, no ε assumption); keep-set rule
                                                                  # with perturbed WindowFast; reader-coupled branching on
                                                                  # the monotone_readers fixtures; TTK keys across bands;
                                                                  # node_budget results identical for 1, 2 and 8 threads
cargo bench -p wfd-opt -- --quick                                # rifle fixture proven optimal; nodes/s reported
```

### T33 Optimizer driver

**Depends**: T32, T16. **Owns**: `crates/wfd-opt/src/{lib,context,local,portfolio,riven,finalists,events,presets}.rs`,
`crates/wfd-opt/tests/**`.

**Provides**: `optimize` and `validate` (optimizer.md §1, §6-§11): context groups (stance × combo × plan, Incarnon,
frame slots, shards, parts, progenitor element), block-coordinate ascent with context beam, cross-group local search,
per-mix pass, riven search (`legality::riven_class`, `riven_traits_for`), buff portfolio, finalists with
`WindowExact`, MC confirmation with CRN and E-8.24 flags (re-ranking by the MC mean for `dps_window` when a flag fires,
08 §10), diagnostics (leave-one-out, next-best, condition sensitivity, buff table), `OptEvent` stream, cancellation
(`OptError::Cancelled` before the first scored build), time and node budgets, presets; the request's key lists
resolved through `input.x`; every `RankedBuild.input` carries the scenario it was scored in and its `code` is
encoded by `wfd-buildcode` (optimizer.md §1; contract review M-10, API-7, API-9, API-10, API-17, API-19); the request
fixture `crates/wfd-opt/tests/fixtures/opt_rifle.json` (an `OptRequest` whose input uses `x`-mapped local keys like
`data/fixtures/scenarios/real/`, so it resolves on the mini and on the real bundle).

**Acceptance**:

```text
cargo test -p wfd-opt              # constraints proptests; cancellation ≤ 100 ms with a valid result; identical results
                                   # for 1, 2 and 8 threads with node_budget, repeated 5 times; inspiration-compatible
                                   # preset applied; the opt_rifle.json request with a node budget (tests/api.rs);
                                   # every RankedBuild.input reproduces its score under the engine (08 §10), except
                                   # a build whose score an effect filter changed (08 §10's one exception; NEW-CR-5)
```

### T34 Server integration

**Depends**: T11, T17, T33, T10, T18. **Owns**: `crates/wfd-server/src/routes/{calc,timeline,explain,build,optimize,data,img}.rs`
(the rest of the crate stays with T11's files, edited only with a CONTRACTS.md note).

**Provides**: every route of server-api.md §3 wired to the engine (MC passes per `want`, seed `"auto"` handling;
`/api/timeline` resolves its seed as `TimelineRequest.seed`, else the scenario's `eval.seed`, 422 when that is `"auto"`,
into `TimelineReq { seed, run, limit }`, and a `{ group: n }` target through `Engine::units`; API-1, C-32), the
optimizer (422 through `wfd_opt::validate`; the request passed to `wfd_opt` unchanged in the route and the CLI, so every
`RankedBuild.code` stays the one `optimize` encoded from its `input`; NEW-CR-4), build codes (every encode through
`GameData::to_doc`, the decode route as decode → resolve → to_doc; API-21) and the data pipeline (refresh jobs with
embedded inputs, local keys, activation, rollback, check through `fetch::check_updates`; a validation failure ends with
`failed` and its report, API-23); image proxy by key with disk cache; CLI `calc`, `optimize`, `import`, `data *`.

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
EC-09-56 (a never-polarized weapon may need one Forma to unlock Swap Polarity) has no `CapacityReport` field yet (T34
with T35); T10-1, optional: an import whose `w` or `e` has no mapping could fall back to the scenario's default enemy
with a warning instead of `import.unmapped`.

**From T30 and T31** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T30 and T31"): the optional DTO fields
`FactionSummary.weakness`, `EnemySummary.damage_faction` (T30-R2), `RivenTraitSchema.negated` (T30-R7),
`WeaponSummary.riven_family` (T30-R8), `WeaponDetail.stance_polarity` (T30-R9) and part damage reduction in
`BodyPartView` (T31-R9), filled from the engine and the bundle, with `gen-ts` and `gen-schema`; a value the bundle lacks
is requested from T19 or the owning curation batch.

**Acceptance**:

```text
cargo test -p wfd-server           # every route on the fixture bundle (insta snapshots); SSE optimizer run and cancel;
                                   # superseded calc cancels MC; data refresh from a local mock source set with the
                                   # embedded curated and spec inputs swaps the bundle without restart while a job keeps
                                   # its snapshot, and a code made on the refreshed bundle decodes on a fresh AppState
cargo run -p wfd-server -- calc --input data/fixtures/scenarios/real/braton_prime_lancer_l100_sp.json --json
cargo run -p wfd-server -- optimize --request crates/wfd-opt/tests/fixtures/opt_rifle.json --node-budget 2000000 --json
```

### T35 Frontend optimizer and data pages

**Depends**: T12, T34 (mocks before). **Owns**: `frontend/src/features/{optimizer,data,about}/**`,
`frontend/src/i18n/en/{optimizer,data,about}.json`, `frontend/e2e/parity/PAR-{34..39}-*.spec.ts`, `frontend/e2e/data.spec.ts`.

**Provides**: optimizer page (objective with 08 §10 metrics, constraints with locks on the mirrored grid, groups incl.
melee plan search, buff portfolio, prohibited list with persistence (local keys with uniqueNames, sent through the
request's `input.x`, API-17) and defaults, run
panel with SSE progress and resume, proof display incl. the ε assumption, log, results with Apply, Compare and
BuildDiff); data page (status, check, refresh with progress and report, activate, rollback); about page.

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
T04-R2, fill `effects_text` (weapon detail: Incarnon perks and zoom levels), `SetView.bonus_text` and
`EffectView.scope_text` in `crates/wfd-data/src/catalog.rs` (CONTRACTS.md edit of T04's file) with T19's renderer; until
then server-api.md §5 marks them known-incomplete; EC-09-56 with T34.

**From T03d** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T03d"): T03d-3, compose your MSW extras on T30's and
T31's (T31-R11) and replace the mock's 1.5 × capacity heuristic by the greedy E-9.14/E-9.19 savings, so the reference
Braton build is legal with 6 Forma in mock mode as on the server.

**Acceptance**: lint, typecheck, unit tests; `npx --prefix frontend playwright test e2e/parity/PAR-34 … e2e/parity/PAR-39
e2e/data.spec.ts` against the real binary with a node budget; axe clean.

### T36 Oracle harness and golden recordings

**Depends**: T17, T10. **Owns**: `tools/oracle/**`, `xtask/src/oracle.rs`, `crates/wfd-engine/tests/golden/oracle/**`.
Runs in the main checkout, where the gitignored inspiration copy `research/external/inspiration/` exists.

**Provides**: testing.md §5: Node + Playwright harness (local inspiration, intercepts, mulberry32 `Math.random` per
08 §11.2, DOM readers, `WFOpt.runFull` recording), scenario corpus generation, `cargo xtask oracle-record`, ≥ 30
recorded oracle-safe scenarios with R ≥ 200 runs and WFOpt results for the oracle weapon set, in the format read by
T17's `golden_oracle.rs` (E-8.25 through `oracle_compare`).

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
T07-R2 option (a), an oracle-only table of the per-enemy data behind D-501, D-502 and D-510, generated by the harness
and never bundled (CLAUDE.md: the inspiration is not a data source); until then the three rows are inert (engine.md
§10), and the harness excludes the D-501, D-502 and D-510 enemies from oracle comparison explicitly, by a list it builds
from the oracle's own enemy data (`enemies-min.json`) and never bundles: `touched_rows` cannot see them (`scale_enemy`
does not detect D-501 or D-510), so the automatic filter alone would accept them (testing.md §5.2; W1F-V4). From T13
(CONTRACTS.md "2026-12-02 · Manager · Rulings on T13"): an oracle difference on an attack with CO or with one of the
multipliers D-002 names is classified as the known D-002 gap, not a failure (R-T13-3); until T19's D-104 marker exists,
D-104 comparisons are limited to Neutralizer (R-T13-4).

**Acceptance**:

```text
npm --prefix tools/oracle ci && npm --prefix tools/oracle test   # harness unit tests on a committed stub page
cargo test -p wfd-engine --test golden_oracle        # C1-C3 of E-8.25 on the committed recordings (≥ 30 scenarios)
```

### T37 Performance

**Depends**: T15c, T16, T32. **Owns**: `benches/baseline.json` files, `xtask/src/bench.rs`,
`docs/architecture/performance.md`.

**Provides**: `cargo xtask bench-check`; profiling pass on kernel, window walk, MC (interactive 2-thread target) and
branch-and-bound; measured numbers of engine.md §13 and optimizer.md §5.3 recorded.

**From T15a and T16** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15a and T16", ruling 1): baselines Steady 51.5
µs (3.9 µs per kernel event), MC 1.33 M events/s on one view (0.95-1.1 M on V + L); edit T07's `enemy/layers.rs` (skip
zero-weight types, hoist the innate-DR `powi` out of the type loop, cache the per-type factors per view between state
changes) through your CONTRACTS.md entry; profile MC's `Pass::instance` and the uptime integrals.

**From T15c** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B", ruling 1): the gap of R-T15c-1 (a kernel event ≈ 3 µs against the prototype's 140 ns; L3
≈ 5 µs per attack against ≤ 300 ns with L2; heap allocation after warm-up in `score` and `bound`; the per-scenario
enemy per-type factors and the fresh `EvState` of ruling 1 on T15a and T16 not done); `bench-check` baselines start from
T15c's numbers.

**Acceptance**: `cargo xtask bench-check` exits 0; `cargo xtask doc-check` (performance.md lists every target of
engine.md §13 with a measurement and the machine).

### T38 End-to-end completion

**Depends**: T30, T31, T35, T34. **Owns**: `frontend/e2e/{a11y,visual,pseudo-locale,share,import}.spec.ts`,
`frontend/e2e/__screenshots__/**`.

**Provides**: every must-have row of frontend.md §6 has a passing `PAR-nn` spec against the real binary; keyboard-only
flows; axe on every page and dialog; visual baselines (dark and light, 375/900/1440 px, glyph tiles); pseudo-locale
run; Furis inspiration-link import; share-code round trip through the Import dialog.

**Acceptance**: `cargo xtask ci` exits 0 end to end.

### T39 Packaging

**Depends**: T34, T38. **Owns**: `xtask/src/{dist,dist_smoke}.rs`, release notes template.

**Provides**: `cargo xtask dist` (`npm ci && npm run build`, then `cargo build --release -p wfd-server`; refuses to
package a binary whose embedded bundle is a fixture, manifest `data_version` `fixture-*`, ruling T02c-R5), binaries
for Linux, macOS and Windows, NOTICE and licences next to the binary and on the About page; nothing is published
(AD-11).

**Acceptance**:

```text
cargo xtask dist && cargo xtask dist-smoke
# dist-smoke: runs the release binary with an empty temporary --data-dir, --port 0, images.fetch = false,
# BROWSER=<script that records its argument>, and every proxy variable pointing at a closed port (no network);
# asserts: the recorded URL equals the printed one; GET / returns the built index.html (not the placeholder);
# GET /api/meta reports the embedded bundle; `warframe-dps calc --input
# data/fixtures/scenarios/real/braton_prime_lancer_l100_sp.json --json` prints the spec 00 §3.8 numbers within the
# vector tolerance
```

---

## 7. Wave 4

### T40 Accuracy audit

**Depends**: T36, T33, T20-T29. **Owns**: `research/findings/accuracy-audit.md`, `xtask/src/oracle_audit.rs`.

**Provides**: oracle comparisons over the full corpus in both profiles; in-game cases; every disagreement classified
(our bug, inspiration difference already in the register, new register row proposed to the manager, open question);
"beats WFOpt" on the oracle weapon set with the inspiration-compatible preset; `cargo xtask oracle-audit [--check]`.

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7):
T08a-R2 (g), the known gap of 06 EC-06-84 (UNVERIFIED); T08b-12, revisit Valkyr Talons' ΣWU (07 E-7.4).

**From T15c** (CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B", rulings 4 and 5): measure G-28 against MC pass L; look for R-T15c-6's counterexample (a
Puncture-only weapon with a crit-tier reader that is not upward-closed, or Prelude of Might); if one exists, the reader
table downgrades those slots (T32, T37).

**Acceptance**:

```text
cargo test -p wfd-engine --test golden_oracle
cargo xtask oracle-audit --check     # fails when a failing comparison or a WFOpt result better than ours has no row in
                                     # the audit's disagreement table; proposed register rows listed for the manager
```

### T41 Documentation pass

**Depends**: all. **Owns**: `docs/architecture/*.md`, `docs/data/*.md` (edits only), `CONTRACTS.md` summary.

**Provides**: these documents updated to match what was built (CONTRACTS.md entries folded in), statuses moved to
`cross-checked` after review, research proposals marked `superseded`.

**Carried from wave 1** (CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"; `docs/project/open-items.md` §7): the
documentation items of the review not needed before wave 2: R-T09-3 (testing.md §2.1 vector count), T05-R2 and T05-R3
(work-breakdown.md T05 counts; `DS:wiki` in research/findings), T05-R6, T05-R8, T05-R9 (pipeline.md §3.2, §3.3, §4.1),
T11-1 … T11-8 (server-api.md §1.2, §8.2, §10, §11, §12.1, §12.3; T11-7's `AppState::new` in §11).

**Acceptance**: `cargo xtask doc-check` exits 0 (every path, type, command and task id named in the documents exists).


### T42 Spec rounds A and B landing (manager-added)

**Depends**: T15c (merged), spec round B (`wip/spec-B`). **Owns**: nothing new; it changes, through its CONTRACTS.md
entry, `crates/wfd-model/**` (src and tests), `data/curated/rules/{toggles,mult_groups}.toml`, `data/curated/schema.json`,
`frontend/src/api/generated/**`, `frontend/src/i18n/en/{schema,server}.json`, `data/fixtures/mini/manifest.json`,
`data/generated/**` (one rebuild), `crates/wfd-engine/tests/{spec_vectors.rs,spec_conformance.rs,spec_vectors/*.toml}`
(new twins and markers), the guard lines of `crates/wfd-engine/src/compile/{lower,conditions}.rs`, and the
architecture-doc sections below.

**Spec**: the diff of `docs/mechanics` from a7e66fa to `wip/spec-B` (rounds A and B; results
`docs/project/inputs/spec-{A,B,B-tail}-result.json`); the impact analysis `docs/project/inputs/spec-AB-impact.md` §1.1, §2, §3, §4 "T42" and §5; CONTRACTS.md "2026-12-02 · Manager · Rulings on T15c and on the landing of spec rounds A and B".

**Provides**: the branch `wip/T42` is the dev branch with `wip/spec-B` merged (the manager prepares it). Every model type
of the impact analysis §2, with serde defaults and variants appended: trigger ids `External(label)` and
`OnFullBurstHit`, `TargetPred::Undamaged`, `ShotPos::FinalBurst`, `StackModel.{value_cap, uses_own_trigger,
gain_from}`, `duration = "none"`, `EffectDef.stance_exempt`, `BodyPartSel::Bodyshot`, the chance scaling of
`ProcOnEventParams`, `FrameMod.ability_source`, `CompatRule.pvp_only`, the attack role `melee_form` (ruling 8), the
registry rows of §1.2 and §2.9 (`beam_length_flat`, `beam_length_pct`, `str_exalted_add`, `melee_as_mult`,
`combo_gain_perk` and the per-input slide row, `incarnon_flat_exempt`, `strip_pun`), `MultStage::CcMul` and its groups,
the group `battacor_charges`. Toggle T-44 (`Toggles.incarnon_form`, `TOGGLE_MAP`, `toggles.toml`, i18n) and T-34
`ground`; the legality key `compat.conclave` and its string; `BUNDLE_SCHEMA_VERSION` 4, `gen-schema`, `gen-ts`, the mini
manifest, one `data/generated` rebuild. L1 guards that report each new construct whose evaluators are not in place as
unsupported (ruling 11). The twins of every new and changed vector of the impact analysis §3, each case `pending` on
the task ruling 12 names, and the runners `pending_t13e`, `pending_t16c`, `pending_t16d` and `pending_t18d`.
Architecture docs: domain-model.md §6, §9.3, §10, §11 and §14 for the types it adds; testing.md §1-§2 (vector counts,
runners, guards, R-T15c-2); engine.md §7.2, §7.9 and §13 (rulings 1 and 3). Its merge lands the spec docs of rounds A
and B on the dev branch.

**Acceptance**:

```text
cargo test -p wfd-model --test rules_tables      # T-01 ... T-44
cargo xtask spec-sync --check                    # T-44 present
cargo xtask spec-vectors --check
cargo run -p wfd-datagen -- build --offline --out target/gen && diff -r target/gen data/generated
```

The round trip of every new readable form (`domain_examples`); the §2.3 definition of done, frontend lint, typecheck
and test included.
---

## 8. Ownership map

| Path | Owner |
|---|---|
| `Cargo.toml`, `rust-toolchain.toml`, `.gitignore`, `CONTRACTS.md` (structure) | T01a |
| `crates/wfd-model/**` except the rows below (T01d edited it for the contract sync) | T01a (changes via CONTRACTS.md) |
| `crates/wfd-model/src/{api,message}/**` | T01b |
| `crates/wfd-model/src/compat_generated.rs` (generated) | T01c |
| `xtask/src/{gen_ts,gen_schema}.rs` | T01b |
| `xtask/src/{main,spec_sync,lint_engine,ci,doc_check}.rs`, `xtask/Cargo.toml` | T01c |
| `.cargo/config.toml` (the `xtask` alias) | T01c |
| `xtask/src/spec_vectors.rs` / `effect_smoke.rs` / `oracle.rs` / `bench.rs` / `{dist,dist_smoke}.rs` / `oracle_audit.rs` | T09 / T19 / T36 / T37 / T39 / T40 |
| skeleton of `wfd-engine` / `wfd-data`, `wfd-buildcode` / `wfd-datagen` / `wfd-opt`, `wfd-server` | T02a / T02b / T02c / T02d, then the owners below |
| `crates/wfd-data/**` | T04 |
| `crates/wfd-datagen/src/{fetch,lua,wiki,pe,wfcd}/**`, `tests/fixtures/upstream/**` | T05 |
| `crates/wfd-datagen/src/{join,derive,spec_tables,emit,report}/**`, `main.rs`, `tests/spec_vectors_07.rs` | T18 |
| `crates/wfd-datagen/{Cargo.toml, src/{lib,config,error,progress,cli}.rs, tests/cli.rs, tests/fixtures/{input_tree,curated_binary,curated_bad_toml}/**}` | T18 (changed by T05 and T19 through CONTRACTS.md, §2.2; T02c-R2) |
| `crates/wfd-datagen/src/{effects,curated,validate,render}/**` | T19 |
| `crates/wfd-engine/src/{compile/ (except melee.rs),stats.rs,state.rs,elements.rs}` | T06 |
| `crates/wfd-engine/src/enemy/**` | T07 |
| `crates/wfd-engine/src/schedule/{mod,ranged,segment}.rs`, `resolve/firing.rs` | T08a |
| `crates/wfd-engine/src/{compile/melee.rs,resolve/melee.rs,schedule/melee.rs}` | T08b |
| `crates/wfd-engine/src/stage_registry.rs`, `tests/{spec_vectors.rs,spec_conformance.rs,spec_vectors/**}` | T09 (later stage functions' tasks add their registry entries through CONTRACTS.md, §2.2; ENG-17) |
| `crates/wfd-engine/src/{resolve/ (rest),assemble.rs,spec_constants.rs}` | T13 (`spec_constants.rs` is shared: each engine task appends its own section through CONTRACTS.md, §2.2) |
| `crates/wfd-engine/src/{status/,mechanics/,instance.rs}`, `tests/mechanics.rs` | T14 (`instance.rs` changed by T15a and T16 through CONTRACTS.md, §2.2; ENG-R5) |
| `crates/wfd-engine/src/ev/{mod,kernel,poisson,joint,gates,distinct,dot,steady,cond_stacks,hit,score}.rs` | T15a (and their `#[path]` test files `kernel_tests.rs`, `steady_tests.rs`; T15a creates `benches/steady.rs`, T15c extends it; R-T15a-11; T15b creates `benches/window.rs`, T15c extends it; R-T15b-4) |
| `crates/wfd-engine/src/ev/{window_exact,heat,group,series}.rs` | T15b |
| `crates/wfd-engine/src/ev/{bound,window_fast,ttk,opt_kernel}.rs`, `tests/{properties,monotone_readers}.rs`, `benches/{steady,window,bound}.rs` | T15c |
| `crates/wfd-engine/src/mc/**`, `benches/mc.rs` | T16 |
| `crates/wfd-engine/src/{lib,outputs,compat,trace,probe,error,cancel}.rs`, `Cargo.toml`, `tests/{compat,effects_coverage,ev_vs_mc,golden_oracle}.rs` | T17 (`Cargo.toml`, `error.rs`, `cancel.rs` changed by the other engine tasks through CONTRACTS.md, §2.2; C-31) |
| `crates/wfd-opt/src/{problem,pool,dominance,composition,bnb,capacity,keys,batch}.rs`, `benches/`, `Cargo.toml` | T32 (`Cargo.toml` changed by T33 through CONTRACTS.md; T02d-6) |
| `crates/wfd-opt/src/{lib,context,local,portfolio,riven,finalists,events,presets}.rs`, `tests/` | T33 |
| `crates/wfd-buildcode/**`, `data/curated/aliases/inspiration.toml` | T10 |
| `crates/wfd-server/**` except `src/routes/{calc,timeline,explain,build,optimize,data,img}.rs` | T11 |
| `crates/wfd-server/src/routes/{calc,timeline,explain,build,optimize,data,img}.rs` | T34 (T11 writes the data-status and image handlers in `routes/{data,img}.rs` before T34 starts; T02d-2) |
| `data/fixtures/**` (later tasks add the pair `data/fixtures/mini/extra/<task>.json` and `<task>.SOURCES.md`, and their scenario files, §2.2), `crates/wfd-model/tests/fixtures.rs` | T03 |
| `data/curated/rules/{mult_groups,slot_layout,riven_traits,riven_formula,body_parts,special_dr,toggles,factions,categories,helminth,frames,game_constants}.toml`, `crates/wfd-model/tests/rules_tables.rs` | T03b |
| `data/curated/rules/melee/**`, `crates/wfd-model/tests/melee_tables.rs` | T03c |
| `data/curated/rules/attack_roles.toml`, `data/curated/overrides/{attacks,co_names}/**` | T18 |
| `data/curated/rules/stat_lines.toml`, `data/curated/priority.toml` | T19 |
| `data/curated/**` item directories | T20-T29 per the table of section 5 |
| `data/spec_tables.toml`, `data/validation/base.toml`, `data/NOTICE.md`, `data/generated/**` | T18 (regenerated by every data task through the build command) |
| `data/validation/coverage/<task>.toml` | the curation task named |
| `data/sources.lock.toml` | T05 (a data task that must run `fetch --update-lock` commits the new lock with its data) |
| `frontend/` (foundation, shell, design, state, api, i18n infrastructure), `playwright.config.mjs` (root shim; C-40) | T12 |
| `frontend/src/features/{loadout,share}/**` | T30 |
| `frontend/src/features/{target,results}/**` | T31 |
| `frontend/src/features/{optimizer,data,about}/**` | T35 |
| `frontend/e2e/parity/PAR-nn-*.spec.ts` | the feature task of the row (T30, T31, T35) |
| `frontend/e2e/{a11y,visual,pseudo-locale,share,import}.spec.ts`, screenshots | T38 |
| `tools/oracle/**`, `crates/wfd-engine/tests/golden/oracle/**` | T36 |
| `docs/architecture/performance.md`, `crates/wfd-engine/benches/resolve.rs` | T37 |
| `research/findings/accuracy-audit.md`, `crates/wfd-engine/tests/measured.rs`, `research/test-cases/ingame/*.toml` | T40 |
| `docs/architecture/*.md`, `docs/data/*.md` (after wave 3) | T41 |
