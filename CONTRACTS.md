# Contract changes

Change log of the frozen interfaces of work-breakdown.md §2.1: `wfd-model` types, crate public APIs, engine internal
types, stage and mechanic signatures, MC state and event types, API DTOs, message keys, the curated TOML schema, the
bundle JSON layout, the xtask command list, and the workspace dependencies.

Protocol (work-breakdown.md §2.1): a task that needs a change to a frozen interface adds an entry below (date, task,
change, reason, affected tasks), makes the smallest backward-compatible change (new optional field, new enum variant
with a `#[serde(other)]` fallback, new function) and regenerates the TypeScript types. A breaking change needs the
manager's approval before it is merged. A new workspace dependency is an entry here.

Entries are newest last. Each entry names the documents it deviates from, so a reader of `docs/architecture/` knows
where the code differs.

---

## 2026-11-24 · T01a · Workspace and model types (initial contract)

T01a creates the contract; the items below are where it differs from or adds to `docs/architecture/domain-model.md`
and `overview.md` §3.1. Unless marked otherwise, each addition is required by a spec section (docs/mechanics wins over
the architecture, work-breakdown.md §2.4) and is listed again under "Requests to the manager" at the end.

### Workspace and dependencies

- Members as overview.md §3; edition 2024, resolver 3, `rust-version = "1.97"`. Release profile `lto = "fat"`,
  `codegen-units = 1`, `panic = "unwind"`. `[workspace.lints]`: `unsafe_code = "forbid"`; `wfd-engine` and `wfd-opt`
  repeat the lints in their own `[lints]` table and add `clippy::float_cmp = "warn"` (Cargo cannot combine
  `workspace = true` with crate-level lints).
- Every version of overview.md §3.1 exists on crates.io and was used as the newest release of its line
  (`cargo search`, 2026-11-24), all checked to resolve and build together with Rust 1.97 (a probe crate depending on
  all of them passed `cargo check`, mlua's vendored Lua included): serde 1.0.229, serde_json 1.0.154, bitflags 2.13.2,
  smallvec 1.16.6 (1.x, not the 2.0 beta), arrayvec 0.7.8, ts-rs 12.0.1, schemars 1.2.3, toml 1.2.2, postcard 1.2.0,
  ruzstd 0.9.1, arc-swap 1.9.5, blake3 1.8.7, zstd 0.14.4, libm 0.2.16, rayon 1.12.0, rustc-hash 2.1.3,
  xxhash-rust 0.8.21, parking_lot 0.13.0, miniz_oxide 0.9.1, base64 0.23.1, lz-str 0.2.1, mlua 0.12.3, ureq 3.5.2,
  lzma-rs 0.3.0, regex 1.13.2, sha2 0.11.1, clap 4.6.9, include_dir 0.7.4, axum 0.8.9, tokio 1.54.1, tower-http 0.7.1,
  mime_guess 2.0.5, webbrowser 1.2.7, directories 6.0.0, tracing 0.1.44, tracing-subscriber 0.3.23,
  tracing-appender 0.2.5, proptest 1.12.0, insta 1.49.0, criterion 0.8.2. No substitutions were needed.
- Declared in addition to overview.md §3.1: `anyhow` 1.0.105 (named by T02d's `serve` signature), `thiserror` 2.0.21
  (error types), `tower` 0.5.3 with `util` and `http-body-util` 0.1.5 (testing.md §1: server tests use
  `tower::ServiceExt::oneshot`).
- Features chosen: smallvec `serde`, `union`, `const_generics`; arrayvec `serde`; ts-rs `arrayvec-impl`,
  `serde-json-impl`, `no-serde-warnings` (the dual-encoding types below use `#[serde(remote = "Self")]`, which ts-rs
  cannot parse and would print a note for on every build); schemars `smallvec1`, `arrayvec07`; postcard `use-std`;
  mlua `lua51`, `vendored`, `send`; clap `derive`; tokio `rt-multi-thread`, `macros`, `net`, `signal`, `sync`, `time`;
  tower-http `trace`, `limit`, `catch-panic`; tracing-subscriber `env-filter`; xxhash-rust `xxh3`; insta `json`.
- `wfd-engine` and `wfd-datagen` are declared with `default-features = false` in `[workspace.dependencies]`, so that a
  dependent crate opts in to `parallel` (rayon) and `refresh` explicitly (overview.md §3.1).
- `.cargo/config.toml` with `[alias] xtask = "run --package xtask --"` was first left out (no owner in
  work-breakdown.md §8); it is created by the review fixes below (C-16).

### Encodings (affects every task that adds a bundle type)

- Every model type has a readable form (JSON, TOML) and a compact form (postcard, the embedded bundle). postcard is
  positional and not self-describing, so **bundle types must not use untagged, internally tagged or flattened enums,
  `skip_serializing_if`, or `serde_json::Value` directly**. Types whose readable form needs such shapes derive the plain
  form with `#[serde(remote = "Self")]` and get their impls from `serde_util::dual_serde!` (readable form = a `…Repr`
  type; TypeScript `#[ts(as = "…Repr")]`). `serde_json::Value` fields use `rules::json_value_codec` (JSON text in the
  compact form). Flag sets (`bitflags`) serialize as name lists in the readable form and as bits in the compact form
  (`serde_util::flags_serde!`); `CategorySet` (data-defined bits) as a list of bit indices.
- Dual-encoded types: `EffectDef`, `ElemSel`, `FactionSel`, `ValueExpr`, `ResolvedCurve`, `Cond`, `TypeSel`,
  `DisplayValue`, `ParamSpec`, `ParamValue`, `Riven`. Their readable forms are the TOML forms of domain-model.md §16.
- Document types (`CalcInput` and everything below it) are JSON only and omit empty optional fields.
- The test `crates/wfd-model/tests/documents.rs` round-trips a fully populated `Bundle` through JSON and postcard; a
  task that adds a bundle type should add it there.

### Identifiers, enums (domain-model.md §2-§3)

- Rust field `gen` is the raw identifier `r#gen` (`Build.r#gen`, `FrameLoadout.r#gen`): edition 2024 reserves `gen`.
  The JSON name stays `gen`.
- `Polarity` has no `Aura` variant: the wiki slot string `Aura` is the "Any" symbol (09 §6.1), so `"aura"` deserializes
  to `Polarity::Any`. "No polarity" is `Option::None` at the use site.
- `WeaponClass` + `Crossbow`, `DualShotguns`, `Tome` (09 §3.1 classes). `WeaponTraits` + `PSEUDO_EXALTED`
  (`POWER_WEAPON_LITE`, 09 E-9.1), `NECRAMECH` (09 E-9.30). `ArcaneClass` + `Akimbo` (09 E-9.30). `AttackRoles` +
  `WALL`, `EXPLOSION` (07 §9.4), `GAUGE_GATED` (06 E-6.14a), `RETURNING` (06 §6.4), `ZOOM_ONLY`, `HEADSHOT_ONLY`
  (06 §9.1-9.2).
- `MeleeClass` is concrete: the 28 classes of 07 table 9-A (Bayonet included), `ExaltedWeapon` and `ArchMelee`, with
  `wiki_name`/`from_wiki`. New enums: `RivenColumn` (04 §8.3), `InputKind` (07 §7.5), `N_COMBO_TYPES`.
- `DamageType`/`StatusType`/`Layer` serialize as their spec IDs (`"HEA"`, `"OG"`), as the §16 examples do.

### Stat registry (domain-model.md §10)

- `StatKey` has one variant per registry row; multi-slot rows carry a typed sub-index (`StatKey::Forced(StatusType)`,
  `StatKey::VulnAdd(LayerType)`, `StatKey::Mult(MultSlot)`, …), so every value is exactly one slot. Names:
  `"forced.SLA"`, `"vuln_add.HP.HEA"`, `"xh.3"`, `"mech.7"`, `"mult.12"`, `"display.zoom"`.
- `StatMeta` has the five fields of work-breakdown.md T01a plus `slots`, `offset` and `enters`.
- Rows added because the spec defines the bucket: `status_dur_type` ×18 (03 §4.1), `projectile_speed` and `radius`
  (06 E-6.20, E-6.22: they change falloff, so projectile speed is not a `display` stat), `sniper_combo_dur`
  (06 E-6.16), `combo_dur_flat` (07 E-7.12), `combo_acc`, `combo_rc`, `combo_curse`, `combo_gain_ext` (07 E-7.13,
  §2), `tennokai_chance` (07 E-7.17). `N_STATS` = 296. The 12 `display` slots are `range`, `punch_through`, `zoom`,
  `recoil`, `accuracy`, `spread`, `ammo_max`, `noise`, `holster_speed`, `follow_through`, `block_angle`,
  `ammo_pickup`.

### Effect DSL (domain-model.md §11-§12)

- `EffectDef` + `tauforged_values` (named by §16.13). An empty `id` means "assigned at lowering" (`e<index>`); a
  missing readable `value` means `{ param = "value" }` (riven templates, buffs, custom stats). `TableBy` is written
  `{ scalar = …, values = […] }`; `ResolvedCurve::Step` is written `{ step = 0.10 }` as in §16.13.
- `Cond::Trigger` + `hit_unit` (04 §4.1-4.2) and `bind_chance` (authoring). `TriggerId` + `OnBigCrit`, `OnFire`,
  `OnMiss`, `OnDodge`, `HealthLevel` (all listed by 04 §4.1). `StackModel` + `consume_on`, `reset_on` and the decay
  `Idle { t_idle, rate }` (04 §4.2), `bind_max`, `bind_duration`; `duration` defaults to 0 (no timer, user-driven
  stacks). `WeaponFilter` + `melee_classes`, `traits` (04 §4.2 `weapon_class_scope`). `ResolvedStat` is a concrete
  list (`cc`, `cd`, `sc`, `sc_of.<status>`, `multishot`, `fire_rate`, `magazine`, `magazine_normal_form`, `reload_time`,
  `attack_speed`, `combo_dur`, `initial_combo`, `base_total`).
- `ClassSet` is a flag set `a`, `b`, `c`, `u` (04 §4.1 class (u)), `combo`, `schedule`, `formula`, `gate`, `static`;
  `EffectDef::derived_class()` implements the table of §12.1 once for T06 and T19.
- Mechanic kinds (§11.2): the magnitude is always the effect `value`, so the `chance` parameter of `repeat_hit` and
  the `amount` parameter of `flat_damage_on_proc` are the value, not separate params. `[effect.params]` is parsed into
  the union `MechanicParamsRepr` and checked per kind (fields of another kind are errors). Parameter types:
  `ExtraHitParams`, `ProcOnEventParams` (`proc` = status, `{ random = [...] }` or `"component_of_combined"`),
  `ConvertDamageParams` (`from` = `"all"` or types, `to` = `ElemSel`), `RepeatHitParams`, `FlatDamageOnProcParams`,
  `ProcAfterTicksParams`, `CounterBonusParams` (+ `hit_unit`), `RandomMultiplierParams`, `SpawnAttackParams`
  (`template: SpawnTemplate`, `on` = `hit` | `detonation` | `bounce`).

### Weapons, enemies, items, rules (domain-model.md §4-§8)

- `Weapon` + `riven_class`, `riven_family` (09 E-9.50, E-9.51). `Attack` + `reload_override` (06 §6.4 attack-level
  `Reload`), `range` (06 §8.4). `FireSpec` + `charge_fixed` (06 E-6.4), `burst_reload_delay` (06 §5.8), `gauge`
  (06 E-6.14a). `AttackGroup` + `volley` (06 E-6.14b). Concrete shapes: `Spool`, `Held`, `KohmSpec`, `PeacemakerSpec`,
  `PartialCharge` (display only, 06 §6.4), `GaugeSpec`, `SniperComboSpec { min: Option, reset }`, `WeaponDisplay`,
  `DisplayValue`, `Provenance`, `SourceRef`.
- `CoSpec` + `mproj: MprojMode` (04 §3.4); `CoRef` + `Uncharged`, `Fixed` (04 §2.6; serde `"self"` for `SelfAttack`);
  `CoFlags` = the catalogue flags of 04 §2.14 (`untested` = `co_tested = false`). `CoSpec::default()` is rule D6.
- `MeleeData` + `fixed_stance` (09 E-9.2, 07 E-7.0b). `Strike` and `HeavyStrike` + `cc: [CrowdControl]` (crowd-control
  names stay on the hit record, 07 §4.1). `ComboTable` + `weapon_type` (07 E-7.0b). `ComboSpecials` fields are
  `Option` overrides (`None` = the 07 E-7.10 default). Concrete rows: `HeavyClassRow`, `MeleeTriggerRow` (+
  `MeleeTriggerSource`, `TriggerCount`, `TriggerScaling`), `StanceCoRow` (cells per combo, one value or one per input),
  `FinisherRow`. Modular parts: `KitgunChamber` (+ `ChamberGrip`), `ModularPart` (+ `ModularPartKind`, `ZawHand`),
  `ZawStrike` (+ `ZawMulti`).
- `Enemy` + `damage_faction`, `spawn_level`, `sp_shield_bonus`, `archimedea_health_bonus`, `dr_class`, `dr_class_og`,
  `party_scaling`, `defaults`, `overguard_context` (05 §4.1, §7, §14); `EximusData` + `armor`, `overguard`, `og`;
  `BodyPart` + `column`, `crit_disabled`, `wp_bonus_ok`, `part_dr`, `is_default` (05 §4.3); `EnemyFlags` concrete
  (05 §4.1 enumerated fields as flags).
- `Item` + `effect_tier`, `auto_patched` (pipeline.md §6.2, §7). `ItemKind::FrameMod { exilus }` (09 E-9.3: warframe
  exilus mods); `ItemKind::Buff` + `inspiration_key` (§16.7 header field). `CompatRule` concrete (09 §3: slot type,
  categories, named weapons, tags, forbidden tags, X-EXALT lift and requirement tags, trigger, base-magazine
  requirement and exemptions). `ParamSpec.label` is `Option` (`None` = derived from the key). `SetDef` +
  `unique_name`, `noncounting` (09 E-9.40). `IncarnonDef` + `native` (09 E-9.60). `RivenTraitDef` + `coeff` per
  `RivenColumn`, `sign`, `spliced`, `recipes`, `inspiration_key` (04 §8.3, 09 §12); `label` is `Option`.
- `Riven` + optional `rank`, `polarity`, `drain`, `family` (09 §12.2, E-9.59); omitted from JSON when absent.
- `Rules` + `game_constants` (named game values, `"<equation id>.<name>"`). Concrete shapes: `StatusRule`
  (+ `StatusStacking`), `ScalingClass` (+ `ScalingCurve`), `SlotLayout` (+ `EquipmentClass`, `SlotDef`, `SlotKind`,
  `ArcaneFamily`), `CoDefaults` (D2-D6 of 04 §2.5), `BodyPartRules` (+ `FactionHeadRule`), `SpecialDrDef`
  (+ `Attenuation`, `Adaptation`), `RivenFormula` (+ `RivenLayoutRow`), `ToggleDescriptor` (+ `field`, the document
  path of server-api.md §5.6), `ToggleGroup` (string), `ControlKind` (struct: `kind`, range, options),
  `VisibilityRule`, `HelminthRules` (+ `HelminthHost`), `CategoryDef`, `TagDef`. `MultStage` names: `"G"`, `"GF"`,
  `"dot_only"`, `"overguard_only"`, `"spot"`, `"target_vuln"`.
- `Bundle` as §8; `BUNDLE_SCHEMA_VERSION = 1`; `LicenceNotice.modules` revision ids are `u32`; `Coverage` and
  `NameTable` are newtypes over their maps.

### Documents (domain-model.md §9)

- `BuildDoc` + `companion_kind` (09 E-9.41). `WeaponItemDoc.genesis_installed` is `Option<bool>`: `None` = the 09 §2.1
  default (true when the weapon has an Incarnon line); domain-model.md had `bool` with default false.
- `Build` + `stance_rank` (09 E-9.15 needs the stance mod's rank), `companion_kind`; `Variant` holds part indices
  `(grip, loader)` / `(grip, link)` and the `ProgenitorPick`. `Resolved { build, scenario, violations }` is a model type.
- `EnemySetup` and `EnemyInstance` + `mission: Option<MissionModifier>` and `context_overguard` (05 §7.5, §4.1).
- `MeleePlanSel::HeavyLoop` + `heavy_cancel: Option<f64>` (t_dmg), new `CycleLoop` and `DataAttackLoop { t_cyc }`
  (07 §8.1).
- `TOGGLE_MAP` lists T-01 … T-32 (T-30 … T-32 `Proposed`); the zoom level has no T-id and is not listed. Places are
  `TogglePlace::{Scenario, Build, Buffs, OptRequest}(path)`.
- Constants `DOC_VERSION = 1`, `MAX_SEED = 2^53 − 1`.

### Handover

- **T01b** owns `crates/wfd-model/src/{api,message}/**`. Both modules are empty. (Superseded by the review fixes
  below: `MessageKey` and `MsgArg` live in the T01a module `crate::i18n`, not in `message/mod.rs`.)
- **T01c** owns `crates/wfd-model/src/compat_generated.rs`: generate only the `bitflags!` invocation of
  `CompatFlags: u128` with the derives `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default`, one `const`
  per `Compat` row and `INSPIRATION`; serde (flag names), TypeScript (`Array<string>`) and schema impls live in
  `compat.rs` (T01a) and work for any flag list.

### Requests to the manager (spec conflicts, work-breakdown.md §2.4)

Provisional choice for each: the spec's, as implemented above. Affected: T01b (DTOs mirror these types), T02a-T02d,
T03, T03b, T03c, T04, T06, T07, T08a, T08b, T18, T19, T20-T29.

| # | Conflict | Spec | Provisional choice |
|---|---|---|---|
| C-1 | `genesis_installed` default | 09 §2.1: true for weapons with an Incarnon line; domain-model.md §9.1: false | `Option<bool>`, `None` = spec default |
| C-2 | `Polarity::Aura` | 09 §6.1: the `Aura` slot string means Any | no `Aura` variant; alias to `Any` |
| C-3 | Trigger ids | 04 §4.1 lists `on_big_crit`, `on_fire`, `on_miss`, `on_dodge`, `health_level`; domain-model.md §11.1 says "exactly the ids of 04 §4.1" but omits them | added |
| C-4 | Stack fields | 04 §4.2 `consume_on`, `reset_on`, `decay = idle(…)`, `hit_unit`; `max_stacks = none` (unbounded until reset) | added, except unbounded stacks: `StackModel.max` stays `u16`; Secondary Enervate is `counter_bonus` (domain-model.md §16.13). Request: confirm that every `max_stacks = none` effect of 04 is a `counter_bonus` |
| C-5 | Enemy record | 05 §4.1 has fields domain-model.md §5 cannot express (damage faction, spawn level, SP shield and Archimedea bonuses, class DR, party scaling, defaults, context overguard, Eximus armor/overguard/og, part fields) | added |
| C-6 | Melee plans | 07 §8.1 `cycle_loop`, `data_attack_loop`, `heavy_cancel` | added to `MeleePlanSel` |
| C-7 | Riven instance | 09 §12.2 `{class, family, rank, polarity, drain, traits}`; domain-model.md §6 `{class, traits}` | optional fields added |
| C-8 | Companion kind | 09 E-9.41 `companion_kind` scenario input | `BuildDoc.companion_kind` (next to `companion_set_mods`) |
| C-9 | Buckets | 03 §4.1 per-type status duration; 06 E-6.20 projectile speed and radius change damage; 07 combo-gain buckets | registry rows added; projectile speed moved out of `display` |
| C-10 | Mission modifiers | 05 §7.5 (proposed in OQ-523), 05 §4.1 `context_overguard` | optional `EnemySetup` fields |
| C-11 | Class (u) | 04 §4.1 class (u), proposed to overview 6.2 in OQ-431 | `ClassSet::U` exists; `derived_class` leaves it to the caller (item kind) |
| C-12 | CO per parent variant | 04 §2.14 rows 27-28 (Mutalist Cernos "Toxin Cloud": multiplying ×1 from the uncharged shot, adding ×41 from the charged shot) need two `CoSpec`s for one data attack | not representable on one `Attack`; provisional: T18 emits one child attack per parent variant |
| C-13 | Stance rank | 09 E-9.15 needs the stance mod's rank; domain-model.md §9.2 `Build.stance` has none | `Build.stance_rank` |

---

## 2026-11-24 · T01a · Review fixes (before acceptance)

Changes made after the independent review of T01a. Where an item changes a shape described above, this entry wins.

### Effect DSL (domain-model.md §11-§12, §16.13, §17)

- New `Target::VulnAdd` (appended variant): the additive vulnerability group on every slot `vuln_add.<ℓ>.<t>` with ℓ in
  `vuln.layers` and t in `vuln.types` (54 slots), as domain-model.md §16.13 and §17 write it for Magus Accelerant and
  Theorem Contagion (parameter type). Readable form `stat = "vuln_add"` with a required `vuln` mask; the readable
  `stat` key is the new `StatName` (slot name or the row name `vuln_add`). A sub-indexed `stat = "vuln_add.HP.HEA"` is
  one slot and is rejected together with `vuln` (it could contradict the mask); `vuln` is rejected on every target but
  `vuln_add` and `mult` (whether the `mult` group is TargetVuln is a validator check, T19). The §16.13 rows are now
  encoded in `tests/domain_examples.rs` exactly as written. Affects T06 (lowering spreads the value over the mask; a
  `{ param = … }` type is resolved at L2), T19, T20-T29.
- `EffectDef::derived_class()` adds class (a) for targets the kernel multiplies by a target-state count
  (`StatKey::is_target_state_count`: `co_per_status`, `co_per_cold_stack`, also as the `stat` of a `counter_bonus`):
  Condition Overload and Secondary Shiver are (a), Galvanized Aptitude's CO is (a) + (c) (spec 00 §6.2; domain-model.md
  §12.1, §16.2-16.3). Affects T06 (T-02 compile: `none` switches them off), T19 (declared-class check).
- `VulnMask` defaults follow the spec: `layers` defaults to `{HP}` (05 §13 "An entry without an explicit mask applies to
  health only (Decision)"; 04 §4.2 `layer_mask` default `{HP}`; 04 §5.7), `types` defaults to every type (04 §4.2
  `type_mask` default `all`). domain-model.md §11.1 says "layers default all" (request C-14). `Scope.layers` keeps the
  all-layer default. The same default applies to `MultGroupDef.vuln`: T03b writes `layers = ["OG", "SH", "HP"]` for
  every-layer groups (custom p.x `custom_vuln`, 05 §13; the U37 list of 04 §5.7). Affects T03b, T06, T07.
- Rank curves for numeric fields other than the value (09 E-9.13 covers durations, stack caps, thresholds; X-RANK lists
  Primary Plated Round's duration table, Secondary Enervate's `r + 1` big crits, Double Tap's cap table), all optional
  `RankCurve`s, `None` = the same at every rank: `StackModel.max_rank`, `StackModel.duration_rank`,
  `Cond::Trigger.chance_rank` (readable `when = { …, chance_rank = "linear" }`), `CounterBonusParams.max_rank` and
  `.reset_after_rank` (requires `reset_after`). The fields keep their maximum-rank values. Affects T06 (L2 rank
  resolution), T19 (per-rank checks against `levelStats`), T20-T29.
- `CounterBonusParams.applies_to` is `Option<Box<Scope>>` (was `Option<Scope>`): the larger parameter struct made
  `Target` trip `clippy::large_enum_variant`. Serde, TypeScript and schema forms are unchanged.

### Encodings

- New field codec `serde_util::ext_f64` (and `ext_f64::option`): the readable form writes ±∞ as the strings
  `"Infinity"` / `"-Infinity"` (the spelling of pipeline.md §4.1) and reads numbers, those strings and TOML `inf`; NaN is
  rejected; the compact form is the plain `f64`. Used by `FireSpec.rate` (Lanka `math.huge`, 06 §4.1) and
  `MagazineSpec.ammo_max` (robotic `AmmoMax = ∞`, 06 §11.4). TypeScript `number | "Infinity" | "-Infinity"`; JSON
  schema `ExtF64`. Without it `data/generated/*.json` could not carry Lanka (serde_json writes `null` and fails to read
  it back). Affects T04 (`wfd-data/build.rs` reads it), T18 (emit), T12 (frontend types).
- Slot-number sub-indices `XhSlot`, `MechSlot`, `MultSlot` have a private field: `new(i) -> Option<Self>`, `get()`,
  `N`; deserialization checks the range (`try_from = "u8"`). Every `StatKey` value is therefore a registry slot
  (`index() < N_STATS`). Breaking only for code that built `MultSlot(3)` directly (none exists). Affects T06.

### Documents and TypeScript (domain-model.md §9, server-api.md §2, §4)

- Every non-`Option` document field that serde omits is optional in TypeScript (`ts(optional = nullable)`, which ts-rs
  12 renders as `?: T` for a non-`Option` type): `BuildDoc.weapon_item`, `.warframe`, `.companion_set_mods`,
  `.companion_kind`; `WeaponItemDoc.catalyst`, `.polarities`; `WarframeDoc.reactor`, `.polarities`, `.frame_complete`;
  `CalcInput.x`; `ScenarioDoc.profile`; `EnemySetup.context_overguard`; `BuffPick.params`, `.caster`. Maps keyed by
  `SlotId` are partial (`{ [key in SlotId]?: V }`, server-api `Partial<Record<SlotId, Polarity>>`). `Toggles` fields
  are `T | null` and required (serde writes `null` for an off toggle), except the proposed `capacity?`, `melee_plan?`
  and `zoom_level?: number | null`, as server-api.md §4 has them. `tests/ts_schema.rs` compares the generated
  `CalcInput`, `BuildDoc`, `ScenarioDoc`, `Toggles` and their inline parts with server-api.md §4 (optionality and
  nullability per field) and checks that the generated types accept the JSON serde writes. Affects T01b (gen-ts), T12,
  T30, T31.
- T-08 `Stealth.rank` is `Option<u8>`: `None` = the weapon's maximum rank (spec 00 §6.1 "default the maximum", 30 or
  40); domain-model.md §9.3 has a required `0..30` and server-api.md §4 `{ rank: number }` (request C-15). T-09
  `Heavy.start_combo` defaults to 12 (spec 00 §6.1); `Heavy::DEFAULT_START_COMBO`. A toggle switched on without its
  value (`{ "stealth": {} }`, `{ "heavy": {} }`) is accepted. Affects T06/T08b (resolve `None` against the weapon),
  T31 (UI).

### Message keys (ownership, work-breakdown.md §8)

- `MessageKey` and `MsgArg` moved from `message/mod.rs` (owned by T01b) to the T01a module `crate::i18n`, with the same
  JSON forms; both are re-exported at the crate root. `message/mod.rs` is an empty, documented module. T01b builds
  `Message`, `Severity` and the per-area key enums in `message/` on top of them and re-exports them there
  (`pub use crate::i18n::{MessageKey, MsgArg};`); a change to either type is an entry here. `MessageKey::new` and
  `as_str` added.

### Curated loader (pipeline.md §2, §6)

- New `load_curated_files(impl IntoIterator<Item = (PathBuf, String)>)`: loads a tree given as relative paths and
  contents (the in-app refresh's `InputTree::Embedded`, AD-13); `load_curated_dir(&Path)` walks the directory and calls
  it, so the file-to-type dispatch exists once. New: `UNLOADED_TOP_FILES` (`priority.toml`, T19, pipeline.md §6.3;
  `schema.json`, T01b, pipeline.md §6.1) are skipped like `overrides/` and `aliases/`; hidden files and directories
  (`.gitkeep`) are skipped; any other non-`.toml` file in a data directory (`x.toml.bak`, `README.md`) is an error;
  every file must have `schema = 1` (`CuratedFile` trait, `parse_curated`); a rule table given twice is an error.
  Affects T18 (embedded refresh), T19, T03b, T03c.

### Workspace and tests

- `.cargo/config.toml` with `[alias] xtask = "run --package xtask --"` (T01a, as owner of the workspace
  configuration; request C-16). `cargo xtask spec-sync --check` now reaches the xtask binary; the command itself is
  T01c's.
- `wfd-model` has a dev-dependency on itself with the features `curated`, `ts` and `schema`, so the plain
  `cargo test --workspace` of the definition of done runs `tests/domain_examples.rs` and `tests/ts_schema.rs`.
  overview.md §3.1 also says `wfd-datagen` and `xtask` depend on `model (curated)`; their manifests are skeletons of
  T02c and T01c (work-breakdown.md §8) and do not enable it yet: T02c and T01c add `features = ["curated"]`.
- Documentation: every public method, function and constant of `wfd-model` is documented, and the fields whose units
  or meaning are not obvious from the name (weapon, enemy, scaling, effect, mechanic, item, document fields). Still
  undocumented: about 450 enum variants that are spec ids or self-describing names (`HEA`, `OnKill`, `Body`), the
  mirror fields of the readable `…Repr` forms (documented on their model type) and rows of curated rule tables. The
  crate does not enable `missing_docs`, which under `-D warnings` would force boilerplate on those.

### Requests to the manager (continued)

| # | Conflict | Spec | Provisional choice |
|---|---|---|---|
| C-14 | `VulnMask.layers` default | 05 §13, 04 §4.2, §5.7: health only; domain-model.md §11.1: "default all" | `{HP}`; `types` default every type (04 §4.2) |
| C-15 | T-08 stealth rank | spec 00 §6.1: 0..maximum rank (30 or 40), default the maximum; domain-model.md §9.3 `0..30` required, server-api.md §4 `{ rank: number }` | `Option<u8>`, `None` = weapon maximum |
| C-16 | Ownership of `.cargo/config.toml` | not in work-breakdown.md §8; the DoD runs `cargo xtask …` | created by T01a as workspace configuration; please add it to §8 |


## 2026-11-24 · Manager · Rulings on T01a requests C-1 to C-16

The spec wins over the architecture documents where they disagree (CLAUDE.md, work-breakdown.md §2.4).

| Id | Ruling |
|---|---|
| C-1, C-2, C-3, C-5 … C-11, C-13 | Accepted as implemented (each follows the spec). |
| C-4 | Open. Settled by T01d (below): either every `max_stacks = none` effect of 04 is a `counter_bonus`, or `StackModel.max` gains an unbounded form (04 §5.5 Magus Accelerant "no limit"). |
| C-12 | Accepted provisionally (T18 emits one child attack per parent variant); T01d confirms against the final 04 §2.14. |
| C-14 | Accepted: `VulnMask.layers` defaults to `{HP}`, `types` to every type (04 §4.2 table row `layer_mask, type_mask`: "default `{HP}` and `all`"). domain-model.md §11.1 is updated by T01d. |
| C-15 | Accepted: `Stealth.rank: Option<u8>`, `None` = the weapon's maximum rank (00 §6.1 T-08). domain-model.md §9.3 and server-api.md §4 are updated by T01d. |
| C-16 | `.cargo/config.toml` is owned by T01c (work-breakdown.md §8 updated). |

**T01d contract sync (manager-added task, after the spec follow-up round).** The spec consistency pass renumbered and
added toggles in 00 §6.1 (T-30 melee plan, T-31 exalted ability rank, T-32 weak spots, T-33 Strength sources,
T-34 finisher mode, T-35 capacity mode, T-36 lower mod ranks, T-37 caster of T-13 … T-16, T-38 aiming and zoom,
T-39 Incarnon switch time, T-40 timed reload, T-41 pellet hit fraction, T-42 gauge uses per minute, T-43 external
statuses) and added flags (e.g. 02 `radial_parent_part`, 05 part flags). `Toggles`, `TOGGLE_MAP` and the rule
descriptors in wfd-model still use the earlier proposal numbering (T-30 capacity, T-32 melee plan). T01d brings
wfd-model, the generated files and the architecture documents in line with the final spec in one change.

## 2026-11-24 · T01c · xtask foundation (initial contract)

### xtask command list and wiring (work-breakdown.md §2.1, §2.2)

- `xtask/src/main.rs` registers every subcommand of overview.md §3 in `COMMANDS` (name, owner, module file, one-line
  description, `run: Option<RunFn>`), in this order: `gen-ts` (T01b), `gen-schema` (T01b), `spec-sync` (T01c),
  `spec-vectors` (T09), `lint-engine` (T01c), `ci` (T01c), `effect-smoke` (T19), `oracle-record` (T36, module
  `oracle.rs`), `oracle-audit` (T40), `bench-check` (T37, module `bench.rs`), `dist` (T39), `dist-smoke` (T39),
  `doc-check` (T01c). A row with `run: None` is a stub: it prints its owner and module and exits with status 2, so a
  stub never passes a check; `cargo xtask ci` skips stubs and names the owner.
- **Wiring a command** (the only edit of `main.rs` other tasks make): add `mod <module>;` and set the row's `run` to
  `Some(<module>::run)` (work-breakdown.md §2.2 lets only a file's owner edit it: request C-21). Entry point:
  `pub fn run(args: &[String]) -> anyhow::Result<()>`; `args` are the arguments
  after the command name; `Err` = failure (exit 1, error chain on stderr). Parse arguments with
  `crate::parse_args::<YourClapArgs>("<name>", args)` (clap derive; `--help` exits 0, a usage error exits 2).
  `crate::workspace_root()` is the workspace root. `cargo xtask ci` calls `run` in-process with the arguments of
  testing.md §10.
- `xtask/Cargo.toml`: `wfd-model` with `features = ["curated"]` (T01a handover; overview.md §3.1), plus the workspace
  dependencies `anyhow`, `clap`, `regex`, `serde_json` (already declared in `[workspace.dependencies]`; no new
  workspace dependency). T01b adds the `ts` and `schema` features for `gen-ts`/`gen-schema`. `Cargo.lock` gains the
  packages this pulls in.
- `.cargo/config.toml` (owner T01c, ruling C-16): unchanged alias `xtask = "run --package xtask --"`; header comment
  names the owner.

### `CompatFlags` (crates/wfd-model/src/compat_generated.rs, domain-model.md §9.5)

- Generated by `cargo xtask spec-sync` from the committed registers: **73 flags today** (bits 0-72; work-breakdown.md
  T01c and domain-model.md §9.5 say 71, the count when the plan was written). Bit order = register order (00 §5.2
  first, then the rows only 01 … 09 list), each id once; `INSPIRATION = u128::MAX >> (128 − N)` (every flag),
  declared last so `CompatFlags::names()` of a full set lists the individual flags. `cargo xtask spec-sync --list`
  prints the table.
- **Flag names** (what `Profile::Compat` carries in documents and what engine code names): the id without its hyphen,
  then up to four words of the row's topic (from the first register listing it; parenthesised parts, apostrophes,
  quotes, code marks and the words a, an, and, at, by, for, from, in, of, on, or, the, to, vs, with, without
  dropped), upper case, joined by `_`: `D001_QUANTIZATION_GRID`, `D007_PHOENIX_TALONS`, `D706_DREAMERS_WRATH_GATING`.
  domain-model.md §9.5 and the doc comments of `compat.rs`/`scenario.rs` (T01a) show the illustrative
  `D001_QUANT_1_16`, `D002_QUANT_SCOPE`, which are not generated names (T01d may update the examples). A flag is
  renamed when its topic's first four words change in the spec; code that names it then fails to compile, which is
  intended.
- Toggle-column rule (spec 00 §5.1 rule 3): the switch kinds are the first words of the `+`-separated parts of the
  cell before any parenthesis, `:`, `;` or `,` (`User`, `Compat`, `—`; anything else is a parse error). So
  `User (T-19) + Compat`, `Compat: …`, `Compat (proposed, OQ-739)` are flags; `— (Compat path of D-065, OQ-739)`
  (07 D-708) and `User (T-26); a compat flag is proposed (OQ-335)` are not. This differs from the literal wording
  "Toggle column contains `Compat`" of domain-model.md §9.5, AD-20, testing.md §2.5 and work-breakdown.md T01c, which
  would also flag D-708 (request C-20). When registers disagree, any register marking the row `Compat` makes a flag
  and spec-sync prints a warning (today: D-028, below). `xtask` tests pin the rows and Compat rows per register
  (306 rows, 197 ids, 73 flags); a spec change that moves them updates the test with the regenerated file.

### Checks (testing.md §2.5, §10)

- `spec-sync [--check] [--list]`: `--check` fails on a stale or missing generated file, naming every Compat row
  without a flag and every flag without a row; both modes fail when `TOGGLE_MAP` disagrees with spec 00 §6.1 (every
  T-nn of the spec exactly once; `Spec` entries must be spec rows; a `Proposed` entry must not use an id the spec
  lists). **Fails today** on the toggle drift that T01d fixes (14 problems: T-30, T-31, T-32 are `Proposed` entries
  for capacity mode, lower ranks and melee plan while the spec now lists melee plan, exalted ability rank and weak
  spots under those ids; T-33 … T-43 have no entry).
- `lint-engine`: scans `crates/{wfd-engine,wfd-opt}/src/**/*.rs` minus test code: items under an outer attribute
  that holds only in test builds (`#[test]`, `#[tokio::test(…)]`, `cfg(p)` with `p` false whenever `test` is false:
  `cfg(test)`, `cfg(all(test, …))`, but not `cfg(any(test, feature = "…"))`, which ships), files starting with
  `#![cfg(test)]`, and the files of test-only `mod x;` declarations (honouring `#[path]`). I-1 exempts
  `crates/wfd-engine/src/spec_constants.rs` only (a `wfd-opt` constant file would need an overview.md I-1 change).
  I-2: `/Lotus/` anywhere (code, strings, comments); a fixture item name as a run of words, case and separators
  ignored, inside one string literal or across an identifier path (`braton_prime`, `Braton::Prime`). Not item names
  (request C-22): names in comments; a whole identifier that is model vocabulary (a generated `CompatFlags` name,
  a stat-registry row or variant, a resolved-stat name: `CompatFlags::D007_PHOENIX_TALONS`, `StatKey::PhoenixTalons`,
  `mod multishot`); custom-stat records of the fixture (their names are the labels of spec 00 §6.3). Item names come
  from `data/fixtures/mini/**/*.json`: every object with a string `unique_name` (or `uniqueName`) and `name`, the
  name resolved through the string maps of `names/*.json`, `kind` `custom_stat` (`{"custom_stat": …}`) marking
  custom stats. T03 should keep that shape (domain-model.md §8, pipeline.md §8.1).
- `ci [--dry-run] [--keep-going]`: the 18 gates of testing.md §10 in order (a unit test keeps the list equal to the
  §10 code block); a gate runs when it exists (xtask stub → skip; `wfd-datagen --help` must list the subcommand, and
  a failing `--help` fails the gate; `frontend/package.json` and its scripts; `frontend/playwright.config.*`). The
  `wfd-datagen check` gate first runs `wfd-datagen fetch --from-lock` (the §10 note; a unit test ties the two),
  once `--help` lists `fetch`; it needs the network hosts of pipeline.md §3.1.
- `doc-check [--strict]`: status lines of docs/{architecture,data,mechanics} and research/findings; task ids,
  commands, packages, paths and types named in docs/architecture and docs/data. A type exists when a workspace
  source defines it (Rust items, enum variants, macro-defined types such as `sub_enum!(Ips …)`; comments and string
  literals do not count; TypeScript declarations once the frontend exists). "Planned": a path work-breakdown.md
  names (spans, `--test`/`--bench` targets of its commands; a relative span resolves in its package only), or a path
  under a directory it assigns that a module layout tree of the documents lists (engine.md §2, frontend.md §2,
  pipeline.md §6.1, overview.md §3), a pattern, or a conventional Cargo entry; any other path under an assigned
  directory is a **warning** (printed, not a failure; 6 today, each a file no task names). Types: named by the plan,
  defined by a design code block or a prose `Name { … }`/`Name(…)` shape; subcommands: a CLI synopsis line
  (`wfd-datagen …`, `warframe-dps …`). `--strict` (T41) accepts only what exists. External names (std, crates, web
  platform, upstream data keys; `Origin`, `ExportModSet`, `Hitscan` added) are listed in `doc_check.rs::EXTERNAL`;
  a document that quotes a new external name needs a row there (a T01c-file change through this log).

### Requests to the manager (work-breakdown.md §2.4)

| # | Finding | Provisional choice |
|---|---|---|
| C-17 | Spec register disagreement D-028 (Heat inherit): 00 §5.2 Toggle `User (T-26) + Compat (…)`, 03 §17 `User (T-26); a compat flag is proposed (OQ-335)` | flag `D028_HEAT_INHERIT` generated (00 marks it); spec-sync warns until the registers agree |
| C-18 | `doc-check` finds four names that exist nowhere and no task plans: `crates/wfd-engine/benches/resolve.rs` (engine.md §13 l.636, testing.md §9; T15c/T16 own the other benches), `crates/wfd-engine/tests/measured.rs` and `research/test-cases/ingame/*.toml` (testing.md §1 l.30, §5, §11; no owner in work-breakdown.md §8, T40 "in-game cases" names no path), type `DocIssue` (pipeline.md §9 l.468, l.474: `DocIssue::ItemUnknown`, `ItemRetired`; not in domain-model.md or any task) | none: `cargo xtask doc-check` fails until work-breakdown.md assigns owners (or the documents drop the names) |
| C-19 | TOGGLE_MAP drift (T01d, known): `cargo xtask spec-sync --check` fails with the 14 toggle problems above, so T01c's acceptance line, the DoD line of work-breakdown.md §2.3 ("once T01c is accepted") and gate 3 of `cargo xtask ci` fail for every task until T01d changes `TOGGLE_MAP` (wfd-model, not a T01c file) | the check stays failing honestly; please either waive the spec-sync DoD line for waves 0-1 or sequence T01d before T01c's acceptance |
| C-20 | The flag rule: domain-model.md §9.5, AD-20, testing.md §2.5 and work-breakdown.md T01c say "one flag per row whose Toggle column contains `Compat`" and "71 rows today". 07 D-708's cell `— (Compat path of D-065, OQ-739)` contains the word but its switch kind is `—` (00 §5.1 rule 3; engine.md §10 treats `—` rows as no switch), and the registers now hold 73 Compat rows | flag rows whose switch kind is `Compat` (73 flags, D-708 none); please reword the rule as "switch kind `Compat` per spec 00 §5.1 rule 3" and update 71 → 73 in those four places |
| C-21 | Ownership of the xtask wiring: work-breakdown.md §2.2 says only a file's owner edits it, but each command owner (T01b, T09, T19, T36, T37, T39, T40) must add `mod x;` and `run: Some(x::run)` to `xtask/src/main.rs` (T01c). `xtask/Cargo.toml` has no owner in §8 (T01a created it, T01c added dependencies, T01b adds the `ts`/`schema` features) | please allow that two-line wiring edit in §2.2 and assign `xtask/Cargo.toml` to T01c in §8 (other tasks change it through a CONTRACTS.md entry). A build script that discovers the modules was rejected: `cargo fmt` does not follow modules declared through `include!`, so their formatting would go unchecked |
| C-22 | I-2 scope: overview.md §6.1 says lint-engine "greps for `/Lotus/` and for every item name in the mini fixture", testing.md §2.5 "no item name of the mini fixture in their sources". A literal grep fails code the architecture requires: domain-model.md §9.5 `if ctx.compat.contains(CompatFlags::D007_PHOENIX_TALONS)` (also D-016, D-060, D-401, D-404, D-706 name items), the registry stats `phoenix_talons`, `heat_inherit` (domain-model.md §10), engine.md §2 `resolve/multishot.rs` and the frozen `fn multishot`/`fn status_chance` of T02a once the §17 custom-stat items carry their 00 §6.3 labels ("Multishot", "Status Chance"), and every spec citation in a comment | `/Lotus/` is searched everywhere, comments included; item names are not searched in comments, a whole identifier that is model vocabulary does not count, and custom-stat records are not items; please confirm and amend I-2 and testing.md §2.5 |

---

## 2026-11-24 · T01b · API DTOs, message keys, TypeScript and JSON-schema generation (initial contract)

T01b creates `crates/wfd-model/src/{api,message}/**`, `xtask/src/{gen_ts,gen_schema}.rs`, the generated
`frontend/src/api/generated/**` and `data/curated/schema.json`. The items below are where the code differs from or
adds to `docs/architecture/server-api.md`, `engine.md` §7.7-§9 and `optimizer.md` §1, §9. A test
(`api::tests::shapes`) compares the generated TypeScript with every type of server-api.md §5-§9, `Message` and the
route-table shapes (optionality and nullability per field, inline objects recursively, union arms by tag); its
`KNOWN_DIFFERENCES` list holds exactly the spec-driven differences below (C-26, C-27; renumbered from T01b's C-17,
C-18 by the manager's rulings of 2026-11-27).

### Modules and conventions

- `wfd_model::api::{catalog, schema, calc, buildcode, opt, data, error}` as work-breakdown.md T01b, plus `common`
  (shared shapes), `int53` (u64 codec), `codegen` (generators, features `ts` / `schema`+`curated`); everything is
  re-exported at `wfd_model::api::*`. `API_VERSION = 1`.
- API types are JSON only: optional fields are omitted when absent (`field?: T`), `T | null` fields are always
  written; requests and responses reject unknown fields. Every `u64` uses `#[serde(with = "api::int53")]` (values
  above 2^53 − 1 are rejected when read and when written) and `#[ts(type = "number")]`.
- `PerDamageType` (one `f64` field per damage type, `IMP` … `FIN`) is server-api's total `Record<DamageType, number>`
  (`AttackDetail.base`, `EnemyDetail.faction_mods`); partial records are `BTreeMap<DamageType, f64>`. `LayerValues`
  is `{ OG, SH, HP }`.
- Values that can be infinite use `serde_util::ext_f64` (`"Infinity"`): `FireView.rate`, `StatBlock.fire_rate` (Lanka),
  `MagazineView.ammo_max` (robotic weapons), and all three float fields of `Score` (bounds and thresholds carry ±∞ in
  the tie fields, engine.md §7.9). (Extended by the review fixes below: every score-valued field and `BaseModded`.)

### Shapes that server-api.md leaves open or that differ from it

- `ErrorResponse { error: Message, issues?: Message[] }`: 422 `api.invalid` puts the document issues in `issues`;
  500 `api.internal` carries `error_id` and 409 conflicts carry `job` in `error.args`.
- Catalogue and item detail `kind` is `ItemKindName` (the kind slug of `ItemKind::slug`): the bundle's `ItemKind`
  carries dense ids (`StanceId`, `FamilyId`), which never leave the server (server-api.md §2).
- `Candidate` is `{ key, legal, reason? }` instead of server-api's union discriminated by a boolean (`legal: true |
  false`), which serde and ts-rs cannot express; the JSON is the same. (Superseded by the review fixes below: the
  TypeScript type is server-api's union.)
- `PartSummary` (named without fields in §5.3) is `{ key, name, image, display? }`.
- `CalcReport.capacity.mode` is `CapacityMode` (server-api: `string`); `ConditionView.override` is `CondOverride`
  (server-api: `unknown`); `Meta.app_id` is the one-value enum `AppId` (`"warframe-dps"`).
- `ScenarioSchema.slot_layouts` is a map (TypeScript `{ [key in WeaponSlot]?: … }`; the server fills every slot).
- `ParityOut.ttk` is `Option<Option<f64>>`: absent = not computed, `null` = not killed (server-api `ttk?: number |
  null`).
- `TimelineRequest.attack` is the untagged `TimelineTarget = AttackKey | GroupRef { group }`.
- `OptEvent` and `DataEvent` are internally tagged by `event` (`{ "event": "progress", … }`, the NDJSON form and
  `JobStatus.last_progress`); on SSE the `event:` field carries the tag and `data:` the other fields:
  `OptEvent::to_sse` / `from_sse`, `DataEvent::to_sse` / `from_sse`, `name()`, `is_terminal()`.
- optimizer.md names without fields, defined here: `Plan { positions: PlanPosition { group: OptGroup, pool }[],
  composition_sets, excluded }`, `ExcludedItem { key, reason: Message }`, `SearchStats { evaluated, bounded, pruned,
  leaves, phases: PhaseTime[], threads, reproducible, elapsed_ms }`, `BuffTable { rows: BuffScenarioRow { buffs,
  best, buff_value, rebuild_gain }[] }`, `ProofScope::MainGivenContext`. `leave_one_out` and `next_best` are both
  `SlotValue { slot, content: SlotContent, score }` (optimizer.md's `SlotAlternative` is the same shape).
  `RuleFlags` is a bitflags set (JSON: list of names). `BuffPolicy.allowed` is `BuffPick[]` (optimizer.md; adds the
  optional `caster` to server-api's shape). `OptResult.condition_sensitivity` and `buff_table` are `T | null` as in
  the §8.2 example. `SearchParams::default()` holds the defaults of optimizer.md §11. (The meaning of an absent and a
  `null` `time_limit_s` / `mc_confirm` is fixed by the review fixes below.)
- `JobStatus<R>.last_progress` is untyped JSON (`unknown`), as in server-api.md.
- `EvOut { views: (View, ViewEv)[] }` and `McOut { views: (View, ViewMc)[], runs, seed }` (engine.md §7.7, §8.4;
  re-exported by `wfd-engine`, T02a): `ViewEv` and `ViewMc` have the server-api shape, which has no `view` field, so
  the view travels in the pair.
- engine.md §7.7-§8.4 field types become the server-api JSON shapes in the DTOs: `per_type` is a map of the nonzero
  types, `per_source` / `breakdown` are `SourceDps { source, dps }` lists (source ids documented on `SourceDps`),
  `ttk.seconds` and TTK medians are `null` instead of +∞. `Explanation.formula` is a `Message` (server-api.md §6.3;
  engine.md §11.3 says `formula_key: MessageKey`).
- `ImportReport` is the shape of `DecodeResponse.report`; `DecodeReport` is an alias (T02b's `decode` signature).
- Toggle numbers in comments follow spec 00 §6.1 (capacity mode T-35, lower ranks T-36, melee plan T-30) and name
  server-api's proposed numbers; no field depends on the numbering (T01d renumbers `Toggles` and `TOGGLE_MAP`).

### Message keys (frontend.md §8, overview.md I-8)

- `Message { key: MessageKey, args, severity?: Severity }` in `message/mod.rs`; `MessageKey` and `MsgArg` are
  re-exported from `crate::i18n` (T01a) with `From` impls for numbers and strings. Constructors `Message::new(key)`,
  `.arg(name, value)`, `.with_severity(s)`.
- Per-area key enums `ApiKey`, `DocKey`, `EngineKey`, `OptKey`, `DataKey`, `ImportKey`, `LegalityKey`
  (`message/{api,doc,engine,opt,data,import,legality}.rs`), each with `ALL`, `AREA`, `as_str()`, `args()` (declared
  argument names), `parse()`, `message()`, `Into<MessageKey>`; `KnownKey` is their union and `message::all_keys()`
  the exported list. `LegalityKey` holds the 34 rule keys of spec 09 (§1.5 and the E-9 rules). Keys are unique across
  areas. Keys of curated data (toggle, parameter and riven-trait labels) are not listed; they come with the schema
  route. Later tasks add keys to their area file with an entry here.

### Generated files and xtask

- `cargo xtask gen-ts [--check]` writes one file per type reachable from the route types (ts-rs 12, default config,
  so an unannotated `u64` would appear as `bigint` and fail the tests), plus `messageKeys.ts` (`MESSAGE_KEYS`: key →
  area and argument names; `type KnownMessageKey`) and `index.ts` (re-exports every file). The directory holds
  generated output only: `gen-ts` removes files the model no longer produces and `--check` reports missing, stale and
  extra files. `codegen::typescript_files()` fails when two Rust types would export to one file.
- `cargo xtask gen-schema [--check]` writes `data/curated/schema.json`: root `CuratedItemFile` (domain-model.md §15.1
  header and the `EffectDef`s, pipeline.md §6.1), every other curated file type (`IncarnonFamilyFile`, the rule and
  melee tables) under `$defs` (`codegen::CURATED_FILE_SCHEMAS` maps file patterns to definitions; the root's
  `$comment` repeats it).
- Entry points `gen_ts::run` and `gen_schema::run` have T01c's signature `pub fn run(args: &[String]) ->
  anyhow::Result<()>`. T01b's branch carries an interim `xtask/src/main.rs` (T01c's file) that dispatches only these
  two commands; on merge T01c's `main.rs` wins and wiring is `mod gen_schema; mod gen_ts;` plus `run:
  Some(gen_ts::run)` and `run: Some(gen_schema::run)` in its command table. `xtask/Cargo.toml`: `wfd-model` with
  features `ts`, `schema`, `curated`, and `anyhow` (both already workspace dependencies; T01c's manifest adds
  `curated`, `anyhow`, `clap`, `regex`, `serde_json`, so the merge is the union).

### Requests to the manager (spec conflicts, work-breakdown.md §2.4)

Provisional choice for each: the spec's, as implemented. Affected: T02a, T12, T15a-T17, T32-T35.

| # | Conflict | Spec | Provisional choice |
|---|---|---|---|
| C-26 | `ViewEv.per_shot`, `.per_magazine` | 08 §8.5: none for N_mag = ∞, not available for gauge-gated attacks; server-api §6.1: required numbers; engine.md §7.7: `per_magazine: Option` | both optional |
| C-27 | `Summary.sd`, `.ci95` | 08 E-8.19: R = 1 gives no sd (and no SE, so no CI); server-api §6.1: required | `number \| null`; `ci99?` added (E-8.19, used by E-8.24; engine.md §8.4 lists it) |
| C-28 | Optimizer metric `ttk_noarmor` | 08 §10 defines it; server-api §8.1 and optimizer.md §1 omit it | `Metric::TtkNoarmor` |
| C-29 | MC crit histogram | 08 §8.4: "normalised" histogram; engine.md §8.4: `[u64; N_TIER_BINS]` counts | `[f64; 8]` fractions |
| C-30 | Outputs the spec lists and the DTOs lacked | 08 §8.2/§8.6 TTK breakdown, §8.10 EFR and caps in the panels, §8.9 Debilitate's added procs, §10 EV rank and gap classes of re-ranked finalists | optional additions: `TtkEv.breakdown`, `TtkDist.breakdown`, `StatBlock.efr`, `EnemyPanel.caps`, `TimelineHit.statuses_added`, `RankedBuild.gap_classes`, `.ev_rank`; `OptResult.capacity` (optimizer.md §7 step 4, 09 E-9.16) |

## 2026-11-24 · T01b · Review fixes (before acceptance)

Changes made after the independent review of T01b. Where an item changes a shape described in the T01b entry above,
this entry wins. TypeScript regenerated (`cargo xtask gen-ts`); `data/curated/schema.json` is unchanged.

### Encodings: values that can be infinite

Serde_json writes ±∞ and NaN as `null`, which then fails to read back, so every `f64` that can be non-finite under the
architecture's own definitions now has an explicit encoding (`serde_util::ext_f64`, `"Infinity"` / `"-Infinity"`,
TypeScript `number | "Infinity" | "-Infinity"`; NaN is a serialization error, never a silent `null`):

- Scores. The TTK metrics' unit is T_EV seconds, +∞ for a build that never kills (08 E-8.21, E-8.26 band 2;
  engine.md §7.7): `RankedBuild.score`, `SlotValue.score`, `OptResult.condition_sensitivity` (`T | null` as before,
  now `number | "Infinity" | "-Infinity" | null`), `Proof::Gap.relative` and `OptEvent::Progress.gap` (a bound in a
  better band than a never-killing incumbent).
- `BuffScenarioRow.buff_value` and `.rebuild_gain` are differences of scores: `Option<f64>` (`ext_f64::option`,
  always written), ±∞ when one side never kills, `null` when both do (∞ − ∞). `rebuild_gain` is defined as the
  scenario's best score minus the no-buff best build's score with the buffs on.
- `BaseModded.base` and `.modded`: the weapon panel's `extra["ammo_max"]` row is ∞ on robotic weapons (06 §11.4),
  as `MagazineView.ammo_max` already was. Affects `WeaponPanel.magazine`, `.reload` and `.extra` (TypeScript only
  widens).
- `TtkEv.kappa` is `Option<f64>`, present exactly in band `killed`: κ is defined at T_EV on the expected path within
  the horizon (E-8.21) and E-8.26 uses it only in band 0; the extrapolated and never bands have no κ (request C-24).

Affects T02a (re-exports), T15a/T15b (EV TTK, weapon panel), T16/T17 (report), T32-T35 (scores, buff table, gap),
T12, T31, T35 (frontend types).

### Report shapes (spec 08 §8, 09 E-9.19)

- `ViewEv` gains the EV window curves of 08 §8.3 (`uptime[s][k]`, `stacks_mean[s][k]`, listed as outputs in 08 §3):
  `uptime: StatusSeries[]` (optional, omitted when empty), bins as `series`, the counterpart of `ViewMc.uptime`.
  `StatusSeries` documents both evaluators. (C-30 addition.)
- 08 §8.4 defines two EV crit-tier distributions. `ViewEv.crit_tiers` is the EV **window** distribution (the
  counterpart of `ViewMc.crit_hist`, which already said "bins as `ViewEv.crit_tiers`"); the steady distribution is the
  new optional `crit_tiers_steady` (absent for gauge-gated attacks, which have no steady state). engine.md §7.7 does
  not say which one `crit_tiers` is. (C-30 addition.)
- `ViewEv.dps_burst`, `.dps_sustained` and `.hit_infight` are optional: 08 E-8.14 reports them, like `dmg_per_shot`
  and `dmg_per_mag` (C-26), as "not available" for gauge-gated attacks (request C-23; found while checking §8 for
  this fix, not raised by the review).
- `CapacityReport` (09 E-9.14-E-9.19): `forma` and `umbra_forma` are `number | null`, `null` when no layout reaches
  U ≤ C_cap (E-9.19 "No layout ⇒ cap.exceeded"); `used` is the U of the minimum-Forma layout (ties by the smaller U),
  or the smallest U any layout reaches when none fits, so `used − capacity` is the excess. New optional
  `forma_applied_min` (rank > 30: the lower bound ceil((rank − 30)/2) on Forma applied, E-9.16 and E-9.19 "Report")
  and `warframe: ItemCapacity { used, capacity, forma, umbra_forma }` (E-9.17 warframe form; present when the build has
  a warframe with `frame_complete`, the only case E-9.18 checks it). `CalcReport.capacity` is filled in every
  capacity mode, `ignore` included (E-9.19 is a report in every mode, a constraint only in `any_forma` and `budget`);
  absent only without a weapon. `OptResult.capacity` stays absent under `ignore` (optimizer.md §7 step 4 says so)
  (request C-25). Affects T09 (`min_forma` → this report), T15c/T16 (calc report), T32/T33, T30/T31 (capacity bar).

### `SearchParams`: absent versus `null`

`time_limit_s` and `mc_confirm` now separate "use the default" from "off": an absent field takes the optimizer.md §11
default (120 s; `McConfirm::DEFAULT` = 12 finalists, 1,000 runs, seed 0), `null` means no wall-clock limit / no MC
confirmation (`None`), and both are always written, so a round trip keeps the meaning. TypeScript `time_limit_s?:
number | null`, `mc_confirm?: McConfirm | null` (server-api: no `null`). `SearchParams::default()` equals the parse of
a request that omits both. New `SearchParams::DEFAULT_TIME_LIMIT_S`. Affects T33 (JobControl deadline, MC step), T35.

### `Candidate` (server-api.md §5.7)

The fields are private; `Candidate::legal(key)` and `Candidate::blocked(key, reason)` build one, `key()`,
`is_legal()`, `reason()` read it, and deserialization rejects `{ legal: false }` without a reason and `{ legal: true,
reason }` (`try_from` a raw struct). The TypeScript type is server-api's union `{ key, legal: true } | { key, legal:
false, reason }` (ts-rs `as` a TypeScript-only enum). The JSON is unchanged. Affects T07/T09 (candidates route), T30.

### Message keys

- `EngineKey::SteadyNoConvergence` = `ev.steady.no_convergence` `[attack, view]` (08 E-8.13: the steady fixed point
  stopped at n = 200).
- `DataKey::LockInputGone` = `data.lock_input_gone` `[source, file, locked]` (pipeline.md §3.3, work-breakdown.md
  T05: `fetch --from-lock` cannot get a locked input; `locked` is its revid, content hash or tag).

### Documentation and tests

- Every public item of `api` and `message` is documented, enforced by `#![warn(missing_docs)]` in both modules
  (an error under the definition of done's `clippy -D warnings`). Variants cite their source (00 §6.2 condition
  classes, 06 E-6.13 shot flags, 07 §8.1 plans, pipeline.md §2 steps, optimizer.md §9 phases); `SearchMode`'s
  `balanced` and `quick` are named but not defined by the architecture, so their docs only name them.
- `api::tests::shapes` compares types as well as optionality: scalar members after resolving names on both sides
  (base types, literal unions, template literals such as `SlotId`, arrays, tuples, maps, indexed access, total
  records against `PerDamageType`). The generated type may narrow a document `string` to the model's enum of slugs;
  every other difference is listed in `TYPE_DIFFERENCES` with its reason (`ItemKindName`, `api_version: number`,
  `ttk_noarmor`, riven `traits: number`, the ext_f64 fields, the 8-bin tuples, `CapacityMode`, `CondOverride`), and an
  entry that is no longer needed fails the test. `KNOWN_DIFFERENCES` gains the optionality changes above.
- `PerDamageType` maps fields to `DamageType` by name (`get` is an exhaustive match; `from_vec` / `to_vec` index by
  `DamageType::index`), so a reorder of either list cannot mis-map; the test checks every type's value and JSON key.

### xtask (merge with T01c)

`xtask/src/main.rs` and `xtask/Cargo.toml` are T01c's files (work-breakdown.md §8). T01b's branch still carries the
interim dispatcher, because `cargo xtask gen-ts --check` (this task's acceptance) cannot run on T01a's `fn main() {}`
and T01c is not merged into the base branch, so T01b cannot rebase onto it without carrying T01c's unaccepted commit.
Resolution when both are merged (whichever lands second): `xtask/src/main.rs` = T01c's file plus `mod gen_schema;
mod gen_ts;` and `run: Some(gen_ts::run)` / `run: Some(gen_schema::run)` in the `gen-ts` and `gen-schema` rows (the
edit T01c's header allows other tasks); `xtask/Cargo.toml` = T01c's manifest with `wfd-model` features `["curated",
"ts", "schema"]`; `Cargo.lock` regenerated by `cargo build`; `CONTRACTS.md` keeps both tasks' entries. Until then the
CI gate `cargo xtask gen-ts --check` exits 2 on a tree that has T01c's `main.rs` without the wiring.

### Requests to the manager (spec conflicts, work-breakdown.md §2.4)

Numbering: T01b's initial entry and T01c's entry (parallel branches) both used C-17 to C-21 for different requests,
and T01c also C-22; the manager renumbered T01b's initial requests to C-26 … C-30 (rulings of 2026-11-27, applied by
T01d). "C-30 (addition)" below is T01b's former C-21; the new requests start at C-23 to avoid a further collision.
Provisional choice for each: the spec's, as implemented. Affected: T02a, T09, T12, T15a-T17, T30-T35.

| # | Conflict | Spec | Provisional choice |
|---|---|---|---|
| C-30 (addition) | EV window curves and the two EV crit-tier distributions | 08 §3 output ids `uptime[s][k]`, `stacks_mean[s][k]`; 08 §8.3, §8.4 | `ViewEv.uptime?`; `crit_tiers` = window, `crit_tiers_steady?` |
| C-23 | `ViewEv.dps_burst`, `.dps_sustained`, `.hit_infight` | 08 E-8.14: "not available" for gauge-gated attacks; server-api §6.1 and engine.md §7.7: required numbers | optional |
| C-24 | `TtkEv.kappa` | 08 E-8.21: κ at T_EV; E-8.26 uses it in band 0 only; server-api §6.1 `kappa: number`, engine.md §7.7 `kappa: f64` | optional, present exactly in band `killed` |
| C-25 | Capacity report | 09 E-9.19: no layout possible, overlevel Forma bound, report in every mode; E-9.17/E-9.18 warframe capacity; server-api §6.1 `forma: number`, no warframe; optimizer.md §7 step 4 omits it under `ignore` | `forma: number \| null`, `forma_applied_min?`, `warframe?`; calc report in every mode, optimizer report as optimizer.md |

## 2026-11-24 · T03 · Mini fixture bundle (no interface change)

- No model type changed. T03 adds the test file `crates/wfd-model/tests/fixtures.rs`, which the T03 acceptance
  command (`cargo test -p wfd-model --test fixtures`) names; it lives in the T01a-owned crate directory but touches no
  existing file (auto-discovered test target, no manifest change). Affects nobody.
- The per-file shapes of the bundle JSON layout (pipeline.md §8.1 names the files, not their types) are written down
  in `data/fixtures/README.md` as the fixture uses them: each file is the readable serde form of its `wfd-model` type
  (`Vec<Weapon>`, `Vec<Item>`, `Rules`, …), `names/en.json` is the `"en"` map of `NameTable`, `stable_keys.json` is
  `[[key, uniqueName], …]`, enemies are split by wiki sub-module, dense ids follow the concatenation order of the
  files, and `extra/<task>.json` is an object of optional record lists appended after the base files. T04
  (`wfd-data/build.rs` reads `WFD_DATA_DIR`) and T18 (emit) should read and write this shape, or record a different
  one here and update the fixture loader in `tests/fixtures.rs` with it.
- Provisional data choices made in the fixture, for the owners of the real tables: `Secondary Fortifier` is
  `mult = "fortifier"` with value 7.0 (factor 1 + Σ = ×8; ranks between 0 and 5 interpolated, UNVERIFIED);
  custom stat `vuln_status_damage` targets `dot_vuln` (04 §10 puts it in the V_sd group of 03 §9.4, which has no
  registry slot; UNVERIFIED); custom stat `abilityCombo` has no effect (it sets T-11, status `unmodelled`); the
  inspiration keys of custom stats are the 04 §10 key names. Affects T19, T20-T29.

## 2026-11-27 · Manager · Rulings on the T01b and T01c requests

Renumbering: T01b's initial requests C-17 … C-21 become **C-26 … C-30** (C-17 → C-26, C-18 → C-27, C-19 → C-28,
C-20 → C-29, C-21 → C-30; "C-21 (T01b, addition)" becomes "C-30 (addition)"). T01c keeps C-17 … C-22; T01b's
review-fix requests keep C-23 … C-25. T01d applies the renumbering to the T01b sections above and to every reference
in code and documents. The next free number is C-31.

| Id | Ruling |
|---|---|
| C-17 (T01c, D-028) | Settled by the spec rounds: 00 §5.2 and 03 §17 both read "User (T-26) + Compat" now. The flag stays. |
| C-18 (T01c, doc-check names) | Owners assigned in work-breakdown.md §8: `crates/wfd-engine/benches/resolve.rs` → T37; `crates/wfd-engine/tests/measured.rs` and `research/test-cases/ingame/*.toml` → T40. `DocIssue` (pipeline.md §9) belongs to build-document decoding: T10 owns it in `wfd-buildcode`; if a DTO must carry it, T01d puts the type in `wfd-model` and documents it in domain-model.md. |
| C-19 (T01c, spec-sync DoD waiver) | Waived until T01d is merged; it lapses with T01d. From then on `cargo xtask spec-sync --check` is part of every task's Definition of done. |
| C-20 (T01c, flag rule) | Accepted: one flag per register row whose **switch kind** is `Compat` (00 §5.1 rule 3); D-708 has none. T01d rewrites the rule in overview.md AD-20, domain-model.md §9.5, testing.md §2.5 and work-breakdown.md T01c and replaces the pinned count ("71 rows today") with the count the registers hold when T01d lands. |
| C-21 (T01c, xtask wiring) | Accepted: each command's owning task may add its `mod x;` line and its `run: Some(x::run)` entry to `xtask/src/main.rs`; nothing else in that file. `xtask/Cargo.toml` is owned by T01c; other tasks change it through a CONTRACTS.md entry. work-breakdown.md §2.2 and §8 updated. |
| C-22 (T01c, I-2 scope) | Accepted as implemented: `/Lotus/` is searched everywhere including comments; item names are not searched in comments; a whole identifier that is model vocabulary does not count; custom-stat records are not items. T01d amends overview.md I-2 and testing.md §2.5 to say so. |
| C-26 … C-30, C-23 … C-25 (T01b) | Accepted as implemented: each follows spec 08 (§8.2-§8.10, E-8.14, E-8.19, E-8.21, §10) or 09 E-9.16-E-9.19. T01d updates server-api.md §6, §8.1, engine.md §7.7 / §8.4 references where they name the old required shapes only if T01d owns them (server-api.md); engine.md differences are recorded for T02a, which owns the engine contracts. |
| T03 fixture test file | `crates/wfd-model/tests/fixtures.rs` is owned by T03 (work-breakdown.md §8 updated; T03 review issue 15). |

## 2026-11-27 · T01d · Contract sync

T01d brings `wfd-model`, the generated files, `domain-model.md` and `server-api.md` in line with the converged spec
(00 §6.1 toggles T-01 … T-43, the T-23 options adopted from 05 OQ-523, the hand-authored attack data of 02 §4.10 and
03 §9.7, the 04 §4.2 effect fields, the 05 §4.1 / §4.3 record fields, 06 DUPLEX, the 07 wave attack ids), applies the
manager's rulings of 2026-11-27 and rules provisionally on C-4 and C-12 (below, for the manager to confirm). Items
marked **breaking** change a Rust type (no code outside `wfd-model` uses it yet; the JSON stays readable) and need the
manager's confirmation (work-breakdown.md §2.1). Every other item is a new optional field, a new enum variant or a
new type. Generated files regenerated with their commands: `compat_generated.rs` (`cargo xtask spec-sync`),
`frontend/src/api/generated/**` (`gen-ts`), `data/curated/schema.json` (`gen-schema`).

### Toggles (scenario.rs; domain-model.md §9.3; server-api.md §4)

- `TOGGLE_MAP` lists T-01 … T-43, every entry `Spec`: T-30 `toggles.melee_plan|toggles.melee_plans`, T-31
  `toggles.exalted_rank`, T-32 `buffs.params.spot_location|buffs.params.spot_nodes` (params of the Sonar and Detect
  Vulnerability buff items, 02 E-2.10; no type change), T-33 `toggles.strength_mode|toggles.ability_duration|
  buffs.caster`, T-34 `toggles.finisher`, T-35 `toggles.capacity|toggles.forma_types` (warframe part:
  `BuildDoc.warframe.frame_complete`), T-36 `OptRequest constraints.capacity.ranks` (unchanged field), T-37
  `buffs.caster` (of the T-13 buff), T-38 `toggles.aiming|toggles.zoom_level`, T-39 `toggles.incarnon_switch`, T-40
  `toggles.timed_reload`, T-41 `toggles.pellet_hit`, T-42 `toggles.gauge_uses_per_min`, T-43
  `toggles.external_statuses`. A path through a list names the list (`TogglePlace` doc). New test
  `documents.rs::toggle_map_paths_exist`: every scenario path exists in the JSON a scenario writes, and the ids are
  T-01 … T-43 in order.
- New `Toggles` fields (`#[serde(default)]`, always written, optional in TypeScript like the T01a proposed ones):
  `forma_types: FormaTypes` (flags `forma umbra omni stance aura`, default all; 09 §6.1), `melee_plans:
  Vec<AttackPlan { attack: AttackKey, plan: MeleePlanSel }>` (00 §6.1 "plan per selected melee attack"), `aiming: bool`
  (true), `exalted_rank: u8` (3, `Toggles::DEFAULT_EXALTED_RANK`), `strength_mode: StrengthMode` (`manual` | `derive`),
  `ability_duration: f64` (1.0, self-cast Dur_e, 04 E-4.10), `finisher: Option<FinisherMode>` (`stealth` | `back` |
  `front` | `universal`, None = off), `incarnon_switch: bool`, `timed_reload: bool`, `pellet_hit:
  Vec<AttackFraction { attack, fraction }>` (absent attack = 1), `gauge_uses_per_min: f64` (0), `external_statuses:
  BTreeMap<StatusType, u8>` (JSON `{ "VIR": 10 }`). `Toggles::external_stacks(s)` folds T-06 in.
- T-03 `part(<name>)`: `HitLocation::Part(NameKey)` (JSON `{ "part": "<BodyPart.name>" }`); `HitLocation` is no longer
  `Copy`. `BodyPartView.key` gives the UI the value.
- **breaking** T-22: `combine_groups: Option<SmallVec<[u8; 2]>>`, `None` (JSON `null`, the new default) = the profile
  default (every family one unit in the game profile, none in the compat profile); `Some(list)` = exactly those
  families. Reason: 00 §6.1 T-22 now reads "default on in the game profile, off in the compat profile" (CD-12, 08 §2),
  which an empty list could not express. An explicit `[]` keeps its old meaning (no family combined). Fixture edit
  forced by it: `scenarios/braton_prime_lancer_l100_sp.json` and its `real/` twin write `null` instead of `[]`
  (their test asserts `Toggles::default()`).
- **breaking** T-37: `BuffPick.caster: Option<Caster>`, `None` = the buff's new `ItemKind::Buff.default_caster:
  CasterKind` (`self` default, `ally` for the T-13 Roar buff, 00 §6.1 T-37, 04 §4.4). Reason: the T-37 default differs
  per buff, so a fixed serde default on `Caster` cannot express it. JSON shape and TypeScript unchanged (`caster?`),
  but the meaning of an omitted `caster` changed (review fixes below, item 9). `Caster::Ally` gains `duration: f64`
  (ally Ability Duration Dur_e, default 1, always written since the review fixes; T-33, 04 E-4.10);
  `Caster::ally()`, `CasterKind::caster()`. `ItemKind::Buff` also gains `duration_scaled: bool` (04 §4.2 `dur_scaled`).
  Fixture edit forced by T-37: the Roar item of `mini/items/buff.json` has `default_caster = "ally"`.
- Provisional architecture choices (recorded in domain-model.md §9.3; the manager may change them): a
  `melee_plans` entry wins for its attack, else `melee_plan` applies to the attacks its plan kind names (07 §8.1), else
  `Auto`; a T-43 `VIR` entry wins over T-06; `SquadAuras` count squadmates' auras only (the build's own aura slots
  count through the build).
- Comments and docs say T-35 / T-36 / T-30 where they said "proposed T-30 / T-31 / T-32" (`scenario.rs`,
  `api/opt.rs`, `api/schema.rs`, `rules.rs`, `curated.rs`).

### T-23 enemy options (`EnemySetup`, `EnemyInstance`; 05 OQ-523 as adopted by 00 §6.1)

New optional fields, omitted at their default: `eximus_kind: EximusKind` (`generic` | `entropic` | `guardian`),
`armor_hydroid` (E-5.12), `squad_cp: SquadAuras { count, coaction_drift }` (E-5.10), `squad_shield_disruption:
SquadAuras` (E-5.16), `shield_strips: Vec<f64>` (final s_j·Str_j, E-5.16), `flat_strip_rate: f64` (r_flat, E-5.11),
`aura_guardian` and `aura_prosecutor: Vec<DamageType>` (E-5.27), `shield_removed_externally` (default true) and
`pt_shield_type: Option<DamageType>` (E-5.26). `EnemyInstance` carries the same fields; `EnemySetup::new(enemy, level)`
builds the defaults. server-api.md §4 now names the type `EnemySetup` (party 1 … 6, mission, context_overguard).

### Records (05 §4.1, §4.3; 02 §4.10; 03 §9.7; 06 §4.2; 07 E-7.43)

- `BodyPart.non_body` (05 §4.3), `EnemyFlags::CC_IMMUNE` (05 §4.1 `cc_immune`), `EximusData.kinds: Vec<EximusKind>`
  (`eximus_kinds`; `EximusView.kinds` for the UI). New fields carry `#[serde(default)]`, so the fixture JSON is
  unchanged.
- `AttackRoles` + `SPEARGUN_THROW`, `RADIAL_PARENT_PART`, `TORSO_ONLY` (02 §4.10), `DOT_DETONATE` (03 E-3.14).
- `Attack.forced_cond: Vec<ForcedProcRule { condition: ForcedCondition, procs: [ForcedCount { type, count }],
  replaces_data, rule: Option<ForcedRule> }>` (02 §4.10 `[[attack.forced]]`: `always`, `distance_max(m)`,
  `direct_hit`, `full_charge`, `last_shot`, `zoom`; rules `cedo`, `evensong`, `microwave`) and `Attack.hs_unique:
  Option<f64>` (M_hsu, Cernos Prime 1.5).
- `Synthesized::LightWavesFrom { normal }`, `HeavyWavesFrom { heavy }` and the attack ids `LIGHT_WAVES = "Light
  Waves"`, `HEAVY_WAVES = "Heavy Waves"` (07 E-7.43; the 04 §2.14 join key of rows 188-189).
- `Trigger::Duplex` documented as its own class DUPLEX (06 §4.2, E-6.12, D-608), no longer "schedules as SEMI".

### Effect DSL (04 §4.2)

- `HitUnit::Input` (`hit_unit = input`: one per melee input, Melee Animosity).
- `StackModel.unbounded` and `CounterBonusParams.unbounded` (ruling C-4 below); `CounterReset::Reload` (Hata-Satya
  `reset_on = (on_reload, 1)`; holstering is not modelled). Readable counter form: `unbounded = true` instead of `max`
  (rejected together with `max` or `max_rank`, and without `reset_on`); the compact form stores `max = 0`.
- The 04 §5.3 exclusion rule for uncatalogued conditional lines: curated header `excluded_lines = [{ line, reason }]`
  (`ExcludedLine`) and the report key `data.check.conditional_line_excluded [item, line]`
  (`DataKey::CheckConditionalLineExcluded`). Curated headers also gain `duration_scaled` and `default_caster` (buffs).

### Messages and `DocIssue` (ruling C-18)

`DocKey::AttackUnknown` (`doc.attack_unknown [field, attack]`, an attack key of `melee_plans` / `pellet_hit` that names
no attack). `DocIssue` lives in `wfd-model`: `pub type DocIssue = DocKey` (`message::doc`, re-exported by `message`),
because the decode report, `CalcReport.warnings` and 422 `issues` carry document issues as `Message`s keyed by
`DocKey` (`DocIssue::ItemUnknown` = `DocKey::ItemUnknown`, `doc.item_unknown`). T10 may wrap it in richer decode types
in `wfd-buildcode`. `cargo xtask doc-check` passes. Documented in domain-model.md §9.2 by the review fixes (item 6).

### API DTOs and server-api.md

- `EximusView.kinds?`, `BodyPartView.key` (required), `BuffSchema.duration_scaled` and `.default_caster` (required);
  server-api.md §5.5 and §5.6 list them.
- server-api.md §6.1 and §8.1 now state the accepted shapes of C-23 … C-30 (`ViewEv` steady metrics, `per_shot`,
  `per_magazine` and `hit_infight` optional; `TtkEv.kappa?`; `Summary.sd` / `.ci95` nullable and `ci99?`;
  `CapacityReport` with nullable Forma counts, `forma_applied_min?`, `warframe?`; `crit_tiers_steady?`, `uptime?`,
  `StatBlock.efr?`, `EnemyPanel.caps?`, `TimelineHit.statuses_added?`, TTK `breakdown?`; metric `ttk_noarmor`), and §4
  the T-08 `rank?` of C-15. `api::tests::shapes` keeps only T01b's own `SearchParams` entries in
  `KNOWN_DIFFERENCES` and drops the `ttk_noarmor` type difference; `tests/ts_schema.rs` has no known difference left.
  engine.md §7.7 / §8.4 still name the old shapes (`kappa: f64`, required metrics): T02a, which owns engine.md, per the
  ruling.

### xtask (T01c files: test-only changes forced by the spec rounds and the §8 ownership row)

- `spec_sync.rs` tests re-pinned to the registers as T01d found them (checked row by row): 03 has 28 rows / 16 Compat
  (D-095 "Sonar on DoT" added with switch `—`; D-028's 03 row now `User (T-26) + Compat`, settling C-17), 06 has 8
  Compat (D-608 "Duplex cadence" became Compat: new flag `D608_DUPLEX_CADENCE`); 307 rows, 197 ids, **74 flags**;
  register warnings: none. Module comment cites ruling C-20.
- `main.rs::stub_modules_are_the_owned_files_of_section_8`: `xtask/Cargo.toml` (put in the T01c row of §8 by ruling
  C-21) is checked as T01c's and skipped as a command module (it failed on the branch head).

### Rulings requested of T01d (provisional; evidence for the manager)

| Id | Provisional ruling | Evidence |
|---|---|---|
| C-4 | Not every `max_stacks = none` effect is a `counter_bonus`. Event-driven counters without a cap until their reset are `counter_bonus` with `unbounded = true`: Secondary Enervate (`reset_on = { crit_tier_at_least = 2 }`, `reset_after = 6`) and Hata-Satya (`reset_on = "reload"`). User counts without a limit are `stacks = { max = <default count>, unbounded = true }`: Magus Accelerant / Destruct (class (c) count of applications; `CondOverride::Stacks` may exceed `max`). Smallest backward-compatible change: two `#[serde(default)] unbounded: bool` fields and one `CounterReset` variant. | 04 §4.2 row `gain g, max_stacks m` ("`none`: unbounded until reset"), E-4.8 "m = none: no cap", §4.3 "Effects without a maximum" (Secondary Enervate); the three rows found with `max_stacks = none` / "no limit" in 04: §5.3 Hata-Satya (`max_stacks = none`, `reset_on = (on_reload, 1)`), §5.4 Secondary Enervate (`max_stacks = none`, `reset_on = (on_big_crit, 6)`), §5.5 Magus Accelerant ("permanent, no limit", "(c) count of applications"). Tests: `domain_examples.rs::unbounded_counters_and_user_counts`; §16.13 Magus row now `{ max = 1, unbounded = true }` |
| C-12 | Confirmed, no model change: T18 emits one child attack per parent variant, each with its own `parent` and the `CoSpec` of the row whose `parent_variant` names that parent (Mutalist Cernos "Toxin Cloud": row 27 multiplying ×1 under the uncharged shot, row 28 adding ×41 under the charged shot). | 04 §2.14 (final text, l.523-526): "`parent_variant X` (rows 27, 28): the row applies to child instances spawned by the parent attack X only; the Mutalist Cernos data has one 'Toxin Cloud' attack, which is `multiplying` at ratio 1 when spawned by the uncharged shot and `adding` at ratio 41 when spawned by the charged shot"; 06 E-6.23 gives a child exactly one `parent(a)`, so a cloud spawned by two parents has to exist once per parent anyway (`Attack.parent: Option<AttackIdx>`) |

### Renumbering (ruling of 2026-11-27)

Applied: the T01b sections above use C-26 … C-30 (table rows, "C-30 addition", the `dmg_per_mag` reference, the
numbering note), `api/tests/shapes.rs` no longer cites "C-19" (the entry was removed), server-api.md cites C-23 …
C-30. T01c's C-17 … C-22 and their references in `xtask/` and work-breakdown.md §2.2 keep their numbers. No other
code or document under `crates/`, `xtask/`, `docs/architecture/`, `docs/data/` named T01b's old numbers
(`docs/project/` is the manager's).

### Documents changed (passages)

domain-model.md §3 (`Trigger`, `AttackRoles`), §4 (`Attack`, `ForcedProcRule`, `Synthesized`), §5 (`EximusData`,
`EnemyFlags`, `BodyPart`), §6 (`ItemKind::Buff`), §7 (toggle descriptor comment), §9.1 (`EnemySetup`, `BuffPick`,
`Caster`, `CasterKind`, the compat example), §9.2, §9.3 (table T-01 … T-43, `TOGGLE_MAP`, `Toggles`, `MeleePlanSel`,
plan mapping), §9.5 (switch-kind rule, real flag names, count 74 when T01d landed), §11.1 (`VulnMask` defaults of
C-14, `Cond::Trigger.hit_unit`, `StackModel.unbounded`), §11.2 (`counter_bonus`), §15.1 (`excluded_lines`, buff
fields), §16.13 (Spiteful Defilement `cd_abs` per D-067 as amended; Magus Accelerant unbounded), §17 (T-30, T-01 …
T-43). server-api.md §4, §5.5, §5.6, §6.1, §8.1. overview.md AD-20 and I-2 (C-20, C-22); testing.md §2.5 (C-20,
C-22); work-breakdown.md §2.4 (R-1 settled) and the T01c section (C-20 wording, count). Fixture edits forced by the
renamed/new toggles: the two Braton Prime scenarios (T-22), the Roar buff (T-37), the §17 row name in
`mini/COVERAGE.md`, the toggle note in `data/fixtures/README.md`.

### Left for other owners (stale toggle numbers or shapes in files T01d does not own)

- overview.md §1 l.40 ("T-01..T-29 (and the proposed T-30..T-32)"), AD-25 ("proposed T-32"), §6.2 R-1 (settled by
  00 §6.1): manager / T41.
- optimizer.md l.60, l.64, l.249, l.271, l.437 (proposed T-30 / T-31 / T-32 → T-35 / T-36 / T-30); frontend.md l.122
  ("proposed T-32" → T-30): T41.
- work-breakdown.md T03b section ("toggle descriptors for T-01..T-29 and proposed T-30..T-32"): manager.
- engine.md §7.7, §8.4 (C-23 … C-30 shapes) and §5 (`MeleePlan` from `melee_plans`, the T-41 / T-42 / T-43 inputs):
  T02a.
- domain-model.md §16.13 Melee Doughty still has the old `cd_rel` × floor(SC_PUN / 0.10) form; 02 E-2.5a defines a
  different bucket and formula (T03 review issue 5). Whether the DSL can express E-2.5a is a T19 / T20-T29 question;
  T01d did not change the row. The other T03 review issues are untouched (open-items.md §3).

### Review fixes (T01d, second pass)

An independent review of the T01d commit found eleven issues; each was checked against the code, this task's section
of work-breakdown.md and docs/mechanics. All eleven hold; fixes, in the reviewer's order:

1. **`on_plain_hit`** (04 §4.1, E-4.9; added in the spec's second tail round, after T01a): `TriggerId::OnPlainHit`,
   class (b), readable `"on_plain_hit"`. Laetum Overwhelming Attrition is now encoded as 04 §5.12 states it (an on-hit
   buff, +4.00 × 3 stacks, 10 s, `shared_lose_one`, used by every later instance whatever its rolls; D-410, TV-04-47):
   domain-model.md §16.13 row rewritten (it still had the pre-tail-round hit-outcome gate), §10 reader table names
   `OnPlainHit`, §11.1 and `effect.rs` no longer cite Laetum for `OutcomeFilter` (kept as an R-2 construct without a
   catalogue user), and the §17 "Hit-outcome gate" row says so (row names unchanged: T03's `COVERAGE.md` test pins
   them, and every §17 row needs a `COVERAGE.md` row). Tests: `effect::tests::trigger_ids_added_by_t01d`, the Laetum row of
   `tests/domain_examples.rs`.
2. **`ElemOrder::WarframeArcane`** (04 §4.2 `position = warframe_arcane`; 01 §4.10.1 position 10, E-1.8 sub-index =
   HCET index; TV-01-38). Position 9 (weapon arcane sub 0, Incarnon perk sub = tier) stays `ElemOrder::Slot` through the
   slot layout: `SlotDef.element_order = 9` for `arcane<n>` and `inc<t>`, sub-index from the slot kind (0) or the `inc<t>`
   evolution t; a slot without `element_order` cannot hold a combining `Slot` element (validator). domain-model.md §13
   table rewritten (with the 04 §4.2 value mapping), `SlotDef.element_order` doc in `rules.rs`. Appended as the last
   variant (compact indices unchanged). Test: `effect::tests::warframe_arcane_element_order`.
3. **Missing 04 §4.1 ids**: `WhileFiring` (b; Flux Overdrive), `WhileAirborne`, `WhileCrouching`, `WhileMoving`,
   `OnPull` (c; Soaring Strike, Lie In Wait, Exposing Harpoon), appended after `HealthLevel` so the compact variant
   indices of the T01a ids are unchanged. 04's `hits_within(k, Δt)` is `CountWithin { of: OnHit, n: k, window: Δt }`
   with the hits counted in the condition's `hit_unit` (`TriggerId` doc, domain-model.md §11.1, §16.13 Final Tap row).
   domain-model.md §11.1 now lists every id of the code (it also lacked T01a's `OnBigCrit`, `OnFire`, `OnMiss`,
   `OnDodge`, `HealthLevel`). Test: `effect::tests::trigger_ids_added_by_t01d` (TOML parse, class, compact round trip).
4. **T-32 binding** (02 E-2.10, 00 §6.1 T-32): new `EffectDef.spot: Option<SpotSource { location: ParamKey, nodes:
   Option<ParamKey> }>` (readable `spot = { location = "spot_location", nodes = "spot_nodes" }`, omitted when absent;
   rejected on non-`mult` targets at parse time; the validator, T19, checks that it is present exactly on members of
   `Spot`-stage groups). Semantics in domain-model.md §14: a `Spot` member is one source σ, its value is the factor s_σ
   of one node (not 1 + value; Sonar `value` 2 / 3 / 4 / 5 with `per = ["strength"]` gives 5 × Str as 02 §4.10 and 04
   E-4.10 require), `M_son = Π_σ s_σ^(ν_σ·spot_σ)` with L_σ and ν_σ read from the named params, and spot_σ = 1 on a
   direct hit makes the instance a weak-point hit. The same row now follows D-095 (`Part_dot = Part`, Sonar inherited
   by DoT; it said "not inherited by DoT"). **Bundle layout**: `EffectDef` gains a field (postcard is positional);
   `BUNDLE_SCHEMA_VERSION` stays 1 because no bundle has been built or published yet (no `data/generated/`), as for
   the other T01d bundle-type additions. Fixture edit forced by the binding: the Sonar item of
   `mini/items/buff.json` gains the `spot` field and the params `spot_location` (choice `hit_part` | `torso`, default
   `hit_part`) and `spot_nodes` (1 … 20, default 1; the upper bound is a UI bound, UNVERIFIED, `W:Sonar` L37), and its
   `value` param becomes the per-node factor (number 2 … 5, default 5.0; it was percent 4.0 read as 1 + value, which
   gives 1 + 4·Str instead of 5·Str); `mini/SOURCES.md` row 3612 updated. Tests: `effect::tests::spot_sources`, the
   Sonar row of `tests/domain_examples.rs`.
5. **`Caster::Ally.duration`**: no `skip_serializing_if` (it broke the postcard form of `Caster`, `BuffInstance`,
   `Scenario`, `Resolved` whenever the ally Duration was 1.0); `#[serde(default)]` keeps it optional on input, the
   readable form always writes it, TypeScript keeps `duration?`. Test: `scenario::tests::caster_compact_round_trip`.
   Note for the manager (not changed, T01a design): the resolved `Scenario` is still not postcard-safe in general,
   because `Toggles` holds `CoStatusCount.n` and `Stealth.rank` with `skip_serializing_if` (documents only); no code
   postcard-encodes a resolved scenario today.
6. **`DocIssue`**: kept in `wfd-model` and documented in domain-model.md §9.2 (the DTOs carry document issues as
   `Message`s keyed by `DocKey`, so the alias is the type they carry), as ruling C-18 requires for a type placed there.
7. **`CapacityRule` vs T-35 toggles** (non-breaking): precedence stated in server-api.md §8.1, domain-model.md §9.3 and
   the type's doc: the optimizer uses `constraints.capacity.mode` (not `input.scenario.toggles.capacity`) and
   `umbra_forma` replaces the `umbra` flag of `input.scenario.toggles.forma_types`; the other Forma types come from the
   scenario. New `CapacityRule::effective(&Toggles) -> (CapacityMode, FormaTypes)`; test
   `api::opt::capacity_tests`. Alternative for the manager (breaking, not done): drop `mode` and `umbra_forma` from
   `CapacityRule` and read T-35 from the scenario only.
8. **Files outside T01d's "Owns" line** — request for the manager's retroactive confirmation (no ruling grants them):
   `xtask/src/spec_sync.rs` (test pins re-counted to the registers, the D-028 / D-608 assertions, one module-comment
   line citing ruling C-20) and `xtask/src/main.rs` (`stub_modules_are_the_owned_files_of_section_8`: asserts
   `xtask/Cargo.toml` is T01c's per ruling C-21 and skips non-`.rs` paths when matching command modules; without it
   the test failed on the branch head after ruling C-21 put `xtask/Cargo.toml` in the §8 row), both T01c's files; and
   the T01a test files `crates/wfd-model/tests/{documents,domain_examples,ts_schema}.rs` (tests of the T01d changes;
   this pass changes `domain_examples.rs` again: the §16.13 Laetum row follows the document, Sonar and Final Tap rows
   added). If the manager prefers, T01c re-applies the xtask edits; the new tests of this pass live in `src/`.
9. **Semantic changes, stated** (both breaking items above stay pending the manager's approval): a document that omits
   `caster` on a T-13 Roar pick meant self-cast before T01d and means ally now (Roar's `default_caster`), which changes
   the 09 E-9.32 Helminth rule for it; a document that omits `combine_groups` meant "no family combined" and now means
   the profile default (every family in the game profile). Every document the code wrote before T01d wrote
   `combine_groups` (always written) and omitted `caster` only when self-cast, so the `caster` change is the one that
   reaches written documents. `DOC_VERSION` stays 1: acceptable while no share codes exist. The `Toggles` doc comment no
   longer claims that every older document keeps its meaning. Tests: `scenario::tests::combine_groups_forms` (`[]`
   stays `Some([])`, `null` and absent are `None`), `scenario::tests::buff_pick_caster_absent_is_default`.
10. **Duplicate attack entries** in `toggles.melee_plans` and `toggles.pellet_hit`: a second entry for one attack is
    the new document issue `DocKey::AttackDuplicate` (`doc.attack_duplicate [field, attack]`; the document is rejected,
    like `doc.slot_duplicate`), so no entry order decides a value (AD-19). domain-model.md §9.3, server-api.md §4,
    field docs. Enforcement belongs to resolve (T04).
11. Doc comments on the new variants `EximusKind::{Generic, Entropic, Guardian}` (05 §4.1, §4.5), `FinisherMode::*`
    (04 §7.2, 07 §9.11 Table 9-E) and `ForcedCondition::Always` (02 §4.10).

Regenerated: `frontend/src/api/generated/**` (`gen-ts`: `Caster`, `BuffPick`, `CapacityRule`, `FinisherMode`,
`Toggles`, `messageKeys`), `data/curated/schema.json` (`gen-schema`: `spot`, `SpotSource`, the new trigger ids and
`warframe_arcane`).

Left for other owners (added by this pass):

- T03 (fixture): the Laetum Overwhelming Attrition perk of `mini/items/incarnon.json` still has the gate form (+12.00
  with `scope.hit.outcome`); 04 §5.12 now gives `on_plain_hit` stacks (domain-model.md §16.13). The `sonar` group of
  `mini/rules.json` has `dot = "none"` citing the pre-rework DoT page; D-095 makes it `inherit`. The `arcane0` and
  `inc<t>` slots of the fixture layouts have no `element_order` (position 9 needs 9). No fixture item exercises
  `ElemOrder::WarframeArcane` (Theorem Demulcent, TV-01-38).
- T03b (rule tables): the same `element_order = 9` for the weapon arcane and Incarnon perk slots of the real layouts.
- T19 / T13: E-4.9 gives no rate for `while_firing` (Flux Overdrive's 04 row gives a per-mode value instead); the
  compile rule of domain-model.md §12.2 for it is open. The validator checks of items 2 and 4 (`Slot` elements only in
  slots with `element_order`; `spot` exactly on `Spot`-stage members, params present with the right kinds).
- T41: optimizer.md l.59 (`CapacityRule` comment: add the precedence of server-api.md §8.1); optimizer.md and
  testing.md describe Overwhelming Attrition as a reader of "instances with no crit and no status" (now the trigger
  rate of `OnPlainHit`; it stays a non-monotone reader).

## 2026-11-27 · Manager · Rulings on T01d

| Item | Ruling |
|---|---|
| C-4 (unbounded stacks) | Confirmed as T01d ruled: `counter_bonus` with `unbounded = true` (requires a reset event) for Secondary Enervate and Hata-Satya (`CounterReset::Reload`); user counts without a limit (Magus Accelerant, Destruct) are `stacks = { max = <default count>, unbounded = true }`. |
| C-12 (two CO specs for one data attack) | Confirmed: T18 emits one child attack per parent variant (04 §2.14 rows 27-28; 06 E-6.23 gives a child one parent). No model change. |
| Breaking T-22 `Toggles.combine_groups: Option<…>` | Approved. No crate outside `wfd-model` uses the type yet; the JSON form keeps `[]` meaning "no groups" and `null`/absent means the profile default. |
| Breaking T-37 `BuffPick.caster: Option<Caster>` | Approved, same reason; `None` = the buff's `default_caster` (Roar: ally). |
| Edits outside T01d's Owns line (`xtask/src/{main,spec_sync}.rs` pinned register tests and §8 ownership test; `crates/wfd-model/tests/*.rs`) | Confirmed retroactively: each re-pinned a test to the converged spec or followed a renamed type, which the contract sync requires. |
| `CapacityRule` vs T-35 | Keep the stated precedence (non-breaking, `CapacityRule::effective`); no clean-up of `mode` / `umbra_forma`. |
| Provisional choices (melee plan precedence: a `melee_plans` entry beats `melee_plan`; T-43 VIR overrides T-06; `SquadAuras` counts squadmates only) | Accepted provisionally; the whole-contract review before wave 1 rechecks them against 07 §8, 00 §6.1 and 05 OQ-523. |
| `BUNDLE_SCHEMA_VERSION` stays 1 | Accepted: no bundle has been built. The first bundle-emitting task (T18) owns the version from then on. |
| Resolved `Scenario` not postcard-safe (`skip_serializing_if` on `CoStatusCount.n`, `Stealth.rank`) | Noted for T02a (engine contracts) and T32/T33: whoever first postcard-encodes a resolved scenario (cache keys) makes it safe or uses another encoding; record it here. |
| Stale toggle numbers in overview.md, optimizer.md, frontend.md and the T03b section of work-breakdown.md | Fixed by the manager (T-30 melee plan, T-35 capacity mode, T-36 lower ranks). engine.md §5, §7.7, §8.4 shapes are T02a's (manager note in its run). |
| New Compat flag from the 2026-11-27 spec update | D-056 is now `User (T-05) + Compat` (the inspiration's DoT seeds count the status types of the hit's timeline entry, 04 §2.13). `compat_generated.rs` regenerated with `D056_CO_STATUS_COUNT` (75 flags; bits of D-058 and later shift by one: flags travel by name, so nothing persisted changes). |

## 2026-11-27 · T02a · Engine skeleton and internal contracts

T02a creates every file of `crates/wfd-engine/src/**` with the public signatures of work-breakdown.md T02a and the
internal types of engine.md §2.1-§8. Bodies that implement a spec rule are `todo!("Txx")` naming the owner of
work-breakdown.md §8; their tests are `#[ignore = "Txx"]` (known answers already written: TV-02-01 crit quantization,
the E-2.5 f32 summation order, 02 E-2.7 tier distributions, E-3, E-5, E-7, E-8, E-10, 01 §4.11 HEA + COL, TV-08-01
Philox, TV-08-02 keyed draws and FNV-1a ids, an FNV-1a collision pair, the E-8.16 block-index overflow, TV-08-04
capped Poisson, TV-08-16 and the TTK quantum of E-8.25, the 03 E-3.5 "+1" of extra-hit procs, the `max` aggregate of
`cc_floor`, the engine.md §11.2 probe examples). Implemented because they carry no spec rule: `Engine::new`/`bundle`,
`StageCtx`, `CancelToken`, `EngineError`/`Cancelled` messages, `NoTrace`, the `Score` order and its DTO conversions,
`StatMask`, `StatVec::ZERO`, `mechanic_impl` (exhaustive dispatch), `Kernel` accessors, `Workspace`, `MechIdTable::get`,
`OrdinalTable`, `McRng::check`, `SubKey`, the (empty) stage and probe registries.

engine.md: T02a edited only the sections the manager's note gave it (§5, §7.7, §8.4, which now describe the code).
Every other place where the code differs from engine.md is listed below; the text T02a proposes for those sections is
request C-34 and is not applied. Nothing outside `wfd-engine` uses these types yet, so every item is an addition, not
a breaking change.

### Dependencies

`wfd-engine` declares `libm`, `smallvec`, `arrayvec`, `rayon` (optional, feature `parallel`, default on; overview.md
§3.1) and `serde_json` (needed by the frozen `stage_registry` signature, `fn(&serde_json::Value) -> …`; not listed
for the engine in overview.md §3.1; declared once, in `[dependencies]`). All are existing `[workspace.dependencies]`;
no new workspace dependency. `Cargo.lock` gains `rayon`, `rayon-core`, `either`, `crossbeam-*` and `libm` (no package
used them before).

### Engine API (engine.md §1)

- **L4 calls take the compiled build** (C-32). engine.md §1 gave `ev`, `mc` and `timeline` an `EvalUnit` (attack
  indices) but no build. `EvRequest<'r> { build: &'r CompiledBuild, fidelity, views: &'r [View], series_bin_s,
  breakdown }`, `McRequest<'r> { build, runs, seed, views, series_bin_s, parity, breakdown }` and
  `timeline(&self, cs, cb: &CompiledBuild, unit, view, run, limit)`; the evaluators resolve (L3) and schedule the
  unit's attacks themselves. Affects T15a-T15c, T16, T17, T34.
- **`mc` and `timeline` return `EngineError`** (C-35): `Engine::mc(..) -> Result<McOut, EngineError>` and
  `Engine::timeline(..) -> Result<Timeline, EngineError>` (engine.md §1: `Result<McOut, Cancelled>` and `Timeline`).
  A run can fail with `EngineError::RngIndexRange` (08 E-8.16, engine.md §8.2: "never a panic"), which neither
  former type can carry; a cancelled run set is `EngineError::Cancelled` (`From<Cancelled>` exists). Affects T16, T17,
  T33, T34.
- `Want.mc: Option<McWant { runs, seed, series_bin_s }>` (the resolved T-29 values; the DTO `api::McWant` has optional
  fields). `StageCtx::new(rules, compat)` (no-op trace) and `StageCtx::traced`.
- `EngineError::Cancelled` (engine.md §15 had no variant for a cancelled `calculate`; key `engine.cancelled`),
  `EngineError::message()` / `messages()` (the `{ key, args }` form of §15), `From<Cancelled> for EngineError`.
- The report DTOs are re-exported: `CalcReport`, `EvOut`, `Explanation`, `McOut`, `ParityOut`, `ProbeValue`,
  `Summary`, `Timeline`, `TtkDist`, `TtkEv`, `ViewEv`, `ViewMc`.
- `Metric` is `wfd_model::api::Metric` re-exported (it has `TtkNoarmor`, ruling C-28, and spells `HitInfight`;
  engine.md §7.9 has its own enum without `TtkNoarmor`).
- `Score` is the engine's own type (the DTO `api::Score` cannot get `Ord` outside `wfd-model`): `a > b` means a is
  better (band ascending, then primary, tie, tie2 descending); `PartialEq`/`Eq` agree with that order, so `Score` is
  not `#[derive(PartialEq)]` as engine.md §7.9 wrote. Floats compare by `total_cmp` after `Score::key`: −0.0 reads as
  +0.0 (two one-shot kills with T_EV = 0, EC-08-33, are ordered by κ, not by the sign of zero) and NaN as −∞ (a NaN
  never becomes the incumbent); `Score::new` stores −0.0 as +0.0 and debug-asserts that no field is NaN (a NaN bound
  would prune). **Band 2 follows 08 E-8.26** (C-33): primary = fraction of OG + SH + HP removed by t_ttk_max on the
  expected path of E-8.21, tie = `dps_sustained[auto]`; band 0 tie2 = −ammo_to_kill (08 §10). `From` conversions both
  ways; `Score::WORST`. `Kernel::new(cs, objective, statics)` and accessors (the fields stay private).

### Compile levels (engine.md §3, §5; domain-model.md §10, §18)

- `CompiledScenario.hit_fraction: SmallVec<[f64; 8]>` (T-41 f_a per attack, 1 without an entry) and
  `.external: [u8; N_ST]` (T-43 N_ext,s with T-06 folded in by `Toggles::external_stacks`, 0 on immune types).
- `CompiledItem` lives in `compile/pick.rs` (engine.md §2 layout; domain-model.md §18 names `compile/item.rs`) and
  adds `readers: SmallVec<[Reader; 1]>`: `monotone_classes(cs, pool)` must see each candidate's readers, which §18's
  fields do not carry. `Reader { reads: ReadQuantity, monotone, source: EffectRef }`, `ReadQuantity::{CritTier {
  crit_damage }, ProcOutcome, ScheduleMark, Resolved(ResolvedStat)}` (domain-model.md §10 reader table).
- `SparseContrib` parts: `ElemEntry { order: ElemOrder, line, ty: DamageType, value: i64 }`, `MechanicInst {
  mechanic, slot, source }`, `StaticTerm { slot, per: Per, value, source }`, `EffectRef { item, effect }`,
  `SourceIndex`; `StatVec::add/sub/to_f64`, `StatVecF::get`, `StatMask` bit set; `FIXED_SCALE = 10^9`.
- **Rows with the `max` aggregate** (`cc_floor`, `external.*`, domain-model.md §10) cannot be a fixed-point sum (two
  sources 2.0 and 1.5 must give 2.0, not 3.5). They travel in the new `SparseContrib.max_entries: SmallVec<[(u16,
  i64); 1]>` (never in `entries`); `StatVec::add`/`sub` never touch them (so `sub` stays the exact inverse of `add`);
  the new `StatVec::raise_max(&mut self, &SparseContrib)` keeps the maximum in the slot (L2 applies every
  contribution, scenario-fixed sources included); `to_f64` reads them as stored. A maximum has no inverse: the
  optimizer's incremental search (T32) recomputes a `max` slot from the remaining contributions when it removes one
  with `max_entries`. Affects T06, T32, T33.
- `OrderedElem` is the alias `(OrderKey, DamageType, f64)`, so engine.md §3's `elements::combine(&[(OrderKey,
  DamageType, f64)])` and work-breakdown.md's `combine_elements(&[OrderedElem])` are one function:
  `resolve::combine_elements` is `pub use crate::elements::combine as combine_elements` (T06 implements it once).
  `ElementSolver::outcomes(fixed: &[OrderedElem], set: &[ElemCandidate], slots: &[OrderKey])`.
- **T-30 melee plans** (manager note; domain-model.md §9.3): new `plan_selection(toggles, key: &AttackKey, atk) ->
  MeleePlanSel` applies the precedence (`melee_plans` entry, else `melee_plan` when its kind names the attack, else
  `Auto`; an unknown attack key was already dropped with `doc.attack_unknown` and a duplicate rejected the document);
  the frozen `melee_plan(sel, …)` maps the selection and applies T-09 (E-7.31). `MeleePlan` gains
  `heavy_cancel: Option<f64>` and `t_cyc: Option<f64>` (the parameters of `MeleePlanSel::HeavyLoop` and
  `DataAttackLoop` that engine.md §5 left out). `MeleeTablesOwned { combos: [Option<ComboRef { table, index }>;
  N_COMBO_TYPES] }` with `tables(&Bundle, &MeleeData) -> MeleeTables`.
- `AssembledWeapon { id, weapon: Weapon, progenitor: Option<ProgenitorBonus>, m_str }`, `assemble(b, build, toggles)`.

### Resolve, schedule, enemy, status (engine.md §4-§6)

- `ResolvedAttack.hit_fraction` (T-41); `FiringResolved.gauge_gated` and `.gauge_uses_per_min` (T-42, set at L3);
  `StatusResolved.n_ext` (T-43); the parts `CoResolved`, `HitPart`, `PartResolved`, `CritResolved` (with the Prelude
  pair `q`, `q_cond`, `theta_p`), `StatusResolved`, `ExtraHitResolved`, `MechResolved` (16 slots), `GateSet` (4 gates)
  are concrete; `N_XH = 8`, `N_MECH = 16`, `MAX_SPLIT_GATES = 4`. A unit test keeps `ResolvedAttack`, `PointState`,
  `ShotRec`, `ReloadRec`, `MeleePlan` and `ScheduleInputs` `Copy`.
- **Schedule inputs.** `ranged_schedule(ctx, ra, horizon)` reads no bundle, so `FiringResolved` gains
  `fire_rate_trig` (FR_trig, 06 E-6.3) and `sched: ScheduleInputs` (fixed size, `Copy`) with every per-attack input of
  06 E-6.11 and of the variants it names: `TimingBase` (FR0, ΠM_fr, FR_cap, lock, CT0, `charge_fixed`, BD0, Mag0,
  `mag_fixed`, cost0) with the static `TimingSums` (ΣFR, charge, ΣMag, Mag+, RS, ΣAE) for the re-evaluation at the
  points of 06 §5.9; `timing_buffs: [TimingBuff { trigger: TimingTrigger::{Reload, ReloadFromEmpty, FirstShot,
  LastShot}, duration, add: TimingSums }; MAX_TIMING_BUFFS = 8]` with `n_timing_buffs`; `cost_factor` (infinite-ammo
  state, 06 §5.6, §5.9); `ReloadInputs { style: ReloadStyleInputs::{Magazine { r0 }, ByRound { t_se, t_sh },
  Regenerate { delay, delay_empty, rate, rs_scales_delay }, None}, no_lead, burst_reload_delay, timed_reload }` (06
  E-6.9, E-6.10, T-40); `form: Option<FormInputs { mag, t_sw, switch_counted }>` (E-6.14, T-39); `t_ret` (06 §6.4);
  `volley: Option<VolleyInputs { lead, members, cost_per_pull }>` (E-6.14b); `on_reload: ReloadTriggered {
  from_empty, partial }` (06 §9.5); `ramp_start`; `spool: Option<SpoolInputs { start, step }>`; `kohm_max_pellets`;
  `peacemaker: Option<PeacemakerInputs>`; `sniper: Option<SniperInputs { min, reset, fixed, aiming }>` (E-6.16, T-12,
  T-38); `flight_time`, `out_of_range` (E-6.22, §8.4, T-27); `children: [ChildLink { attack, parent, per_projectile,
  split, needs_head, needs_stun, delay, lingering: Option<LingerInputs { duration, rate }> }; MAX_CHILD_LINKS = 8]`
  with `n_children` (E-6.23-E-6.25). `firing_stats` (T08a) fills the data-derived fields; L3 (`Engine::resolve`,
  T13) sets the toggle-derived ones (as for T-42) and `timing_buffs` from the compiled build (a build with more than
  8 timing buffs on one attack is rejected at L2). The roles mark the variants (`WHOLE_MAGAZINE`, `RETURNING`,
  `RELOAD_TRIGGERED`, `GAUGE_GATED`, `INCARNON_FORM`). Affects T06, T08a, T13, T15a, T16. engine.md §5 shows it.
- `CritMult { x: f32, code, q, cdm }`, `TierDist { base, p: [f64; 3], mean }` (02 E-2.7: at most three adjacent
  tiers), `ScalarY` affine in C (`at(c)`), `WeaponMult { faction, g, g_f, m_og, dot_only }` and `weapon_mult(ctx, sv,
  slots)` (ST-5 had no frozen function).
- **Crit multiplier summation order** (02 E-2.5): new `crit_multiplier_terms(cdm0, cdm0_plus: &[f64], cdm0c, cd_rel,
  cd_abs, m_cdf) -> CritMult` sums x32 in f32 left to right, f32(CDM0), each CDM0+ entry in catalogue order, then
  f32(cond·CDM0c); the frozen `crit_multiplier(cdm0, cd_base_add, ..)` is `crit_multiplier_terms(cdm0,
  &[cd_base_add], 0.0, ..)`. The Prelude term is never folded into `cd_base_add` (a pre-sum in f64 can change x32 by
  an ulp and so the code). Several CDM0+ entries: request C-36.
- `CAP_UNBOUNDED = u8::MAX` (`status::rules`) is the stored cap of a status without a cap (03 §4.1 base cap ∞ of SLA,
  HEA, ELE, TOX) in `StatusResolved.caps`, `ScaledEnemy.caps` and `capped_poisson_mean` (result μ).
- `part_factor(p_part, k_wp, wp, hs, m_son)` computes `(P_p + k_wp·ΣWP)·(1 + ΣHS)·M_son`; the caller passes 0 for the
  terms that do not apply and applies M_hsu, `non_body` and ΣBP (E-7).
- The schedule functions are `ranged_schedule` / `melee_schedule` (engine.md §5 said `schedule::ranged::generate`,
  `schedule::melee::generate`). `Schedule` adds `children: Vec<ChildHits>` and `sniper_decay: Vec<f64>` (06 §6.1
  records); `ShotRec` carries every 06 §6.1 field plus the melee `strike_mult`, `combo`, `weight`; `ShotFlags` is a
  `u16` newtype (no `bitflags` dependency in the engine). `MeleeTrack { heavies: Vec<HeavyRec>, combo: Vec<ComboRec> }`.
- `instance_on_layer` leaves the weapon-side M_OG to the caller (a scalar on the OG layer); `TargetStateView { stacks,
  armor_eff, vuln: [DamageVec; 3], status_instance, part_dr }`; `LayeredHit { og, sh, hp_bypass, hp, hp_by_type,
  weak_point, tick }` (`hp_by_type` = D^HP_t per type, from which routing forms h_t for the adaptation state, 05
  E-5.23, E-5.25); `Pools { og, sh, hp, gate_until: Option<i64> (µs grid, 08 E-8.0a), adaptation: AdaptationState {
  adapted, n, gates_crossed, dmg_by_type }, health_below: u32 }` (08 §6.2 "pools: OG, SH, HP, gate_until, adaptation
  state, health-threshold flags"; route_layered converts its `t` to the grid once); `RouteOut`;
  `ScaledEnemy`/`ScaledPart` field sets of 05.
- `dot_tick(ctx, snap, s)` is the single-proc weapon-side tick `(seed_p + a)·X_p` before M_tick and the enemy side,
  with a = `dot_acc` when the new `ProcSnapshot.plus_one` is set and 0 for the forced proc of an extra hit (00 E-14:
  S_p = XH, no "+1") and Primary Debilitate's proc (03 §9.8, E-3.5); `extra_hit(ctx, parent: &HitWeaponSide, xh) ->
  ExtraHitOut` is the new file `status/extra_hit.rs`.

### Evaluators (engine.md §2.1, §7, §8)

- The state types of the mechanic traits live with their evaluators and are re-exported by `mechanics`: `PointState`,
  `EvAcc`, `ProcMass` in `ev/kernel.rs` (T15a), `McState`, `McEvent`, `McEventKind`, `Phase`, `SubKey`, `Anchor`,
  `McSink` in `mc/events.rs` / `mc/state.rs`, `McRng` in `mc/rng.rs`, `MechanicId` in `mc/keys.rs` (T16).
  `MechInst { mechanic, magnitude, source, key: EffectKey, ids: SmallVec<[MechanicId; 2]> }` (`ids`: the hashes of
  `mechanic_ids`, so `mc_instance` draws without hashing). Each mechanic kind is a unit type in `mechanics/<kind>.rs`.
- **`MechanicMc::mechanic_ids` returns the id strings** (`SmallVec<[Box<str>; 2]>`; engine.md §2.1:
  `SmallVec<[MechanicId; 2]>`): L0 registers each with `MechIdTable::insert(&str)`, which needs the strings to detect
  and report a collision (`MechanicIdCollision { a, b }`, engine.md §8.2, 08 E-8.17); two colliding strings would give
  equal hashes and could not be told apart.
- **MC event order (08 §4.3, §6.2).** `McEvent { t, t_us, phase, sub_key: SubKey, seq, kind, anchor }` with the heap
  key `(t_us, phase, sub_key, seq)`. `t_us` is the grid time τ̂ of 08 E-8.0a. `Phase` has the four heap phases of
  08 §4.3 (`Transitions` = 1, `Damage` = 2, `HeatEnd` = 3, `Shot` = 4): the steps a-d of a shot (instances, procs,
  zero-delay ticks, DoT detonation) run inside that shot's P4 step, in the shot order of 08 §4.2, so a stack applied
  in P4b of S affects every later shot at τ (03 §7.1, §7.2); they are not heap phases. `SubKey::shot(firing, shot,
  child)` packs the 08 §4.2 order key (firing attack, shot index, child attack; a parent shot before its delayed
  children), `SubKey::tick_group(oldest_proc_seq)` the P2 key, `SubKey::NONE` P1 and P3. `McEventKind::Child {
  attack, entry, tick }` is a delayed child or lingering tick of `Schedule.children` (08 §4.2: a child at a later time
  forms its own event). `Anchor { a: u16, i: u32, j: u16 }` with the sentinels of E-8.16.
- **MC run state (08 §6.2).** `McState { t_us, og_view, stacks: [Vec<StackEntry>; N_ST], external, dots:
  Vec<Option<DotInst>>, heat: HeatState, blast_fuses: Vec<BlastFuse>, frozen_until, ragdoll_until, single:
  [Option<SingleState>; 4] (VOI, KND, LIF, MIC), armor_strip_flat, pools, cursor, combo: ComboState, sniper_combo,
  conditions: Vec<CondState>, switches: Vec<SwitchState>, counters }`. `StackEntry { t_apply_us, t_expire_us, source,
  seq, dot }` keeps both times and the source attack, ordered by application, so 03 §6.2 replaces the stack with the
  smallest application time (not the first to expire). The per-status stores are `Vec`s: SLA, ELE and TOX have cap
  ∞ and COR 10 + β_COR (03 §4.1), so no fixed size and no panic. `DotInst { status, seq, snap, next_tick, cancelled,
  magnetic_break }`, `HeatState { live, t_ign, t_exp, next_pulse, pool: Vec<HeatProc>, strip, strip_steps }`. The
  accumulators and the event heap of 08 §6.2 are the simulator's own (`mc/sim.rs`). engine.md §8.1's
  `ArrayVec<f64, 16>` stack lists are replaced (C-34).
- **RNG range errors.** `McRng::new(seed, run, &mut OrdinalTable)`, `set_anchor` (returns the range error), and
  `next_u(mechanic) -> f64`, which records the first range error (block b ≥ 65536 after 131,072 draws of one mechanic
  at one anchor) instead of wrapping or panicking, returns 0.0 and draws nothing; `McRng::error()` and
  `McRng::check() -> Result<(), EngineError>`, which the simulator calls after each event (08 E-8.16, engine.md
  §8.2). `FIXED_MECHANIC_IDS` = the 22 ids of TV-08-02 in E-8.17 draw order.
- **OC2 quantum.** New `oracle_compare_q(x, y, q)` (08 E-8.25: q = 1 for the DPS and per-bullet values, 0.001 s for
  the TTK median, with the +∞ rules); the frozen `oracle_compare(x, y)` is the q = 1 case. Constants
  `OC2_QUANTUM_DPS`, `OC2_QUANTUM_TTK`.
- `ev::kernel::point(ra, st, view) -> PointOut` (engine.md §7.1 had a `ws` argument the point does not need).
- engine.md §7.7 and §8.4 now state the accepted DTO shapes of C-23 … C-30 (optional steady and per-shot metrics,
  κ only in band killed, `Summary.sd` / `ci95` nullable and `ci99`, MC crit histogram as fractions, `null` = not
  killed), as the manager's ruling on T01d asked of T02a.
- `TraceEntry` (engine side) adds `value: f64` (the DTO has it); `trait TraceSink: Sync { enabled, record,
  touch_row }`. `ProbePath { scope, name, state }` is parsed (`ProbePath::parse`, T17); `probe::registry()` and
  `stage_registry()` are empty until T17 and T09 fill them. `stage_registry` returns `&'static [(&'static str,
  StageFn)]` where `StageFn` is exactly `fn(&serde_json::Value) -> Result<serde_json::Value, StageError>`.
- `spec_constants.rs` starts with the constants named by the equations the skeleton cites (E-3 grid 32, E-4 clamp and
  4095 codes, the 10^6 time grid, `ARITH_EPS` = 1e-9, the E-8.24 test constants, the E-8.25 quanta), each with its
  equation. `ARITH_EPS` guards the CD-06 tick count and the ammo and magazine arithmetic of 06 only; it is never a time
  tolerance: every time test compares grid values (CD-14, 08 E-8.0a, 06 E-6.11).

### Manager ruling on postcard and resolved scenarios

No T02a contract postcard-encodes a resolved `Scenario` (the engine computes no cache keys); the ruling of
2026-11-27 passes unchanged to T32 / T33 (`wfd-opt` `keys.rs`).

### Left for other owners

- domain-model.md §18 (T01a's document, T41 after wave 3): `CompiledItem` path `compile/pick.rs` and its `readers`
  field; `SparseContrib.max_entries` and `StatVec::raise_max` (the `max` rows).
- optimizer.md l.45 (`Metric` list: `HitInFight` → `HitInfight`, add `TtkNoarmor`) (T41).

### Requests to the manager (work-breakdown.md §2.4)

Numbered from C-31, the next free number at the manager's 2026-11-27 rulings; parallel tasks (T03, T12) numbered
their own requests from the same point, so renumber at merge.

| # | Finding | Provisional choice |
|---|---|---|
| C-31 | `crates/wfd-engine/src/{error,cancel}.rs` have no owner in work-breakdown.md §8 after T02a (the T17 row lists `lib, outputs, compat, trace, probe`) | T02a wrote them completely; please assign them (T17 suggested) for later changes |
| C-32 | engine.md §1 gave the L4 calls no compiled build | `EvRequest.build`, `McRequest.build`, `timeline(.., cb, ..)` in the code (additions); engine.md §1 not edited (C-34) |
| C-33 | engine.md §7.9 ranks TTK band 2 by "primary = dps_sustained on the layered view's last layer"; 08 E-8.26 ranks band 2 by the larger fraction of the total pool (OG + SH + HP) removed by t_ttk_max on the expected path of E-8.21, then by the higher `dps_sustained[auto]`. The spec wins (work-breakdown.md §2.4). | `Score` band 2: primary = removed fraction, tie = `dps_sustained[auto]` (doc of `ev::score::Score`). Proposed §7.9 text: "band 2 never: primary = fraction of OG + SH + HP removed by t_ttk_max on the expected path of E-8.21, tie = dps_sustained[auto]"; and in "Why the TTK bound is valid": "band 2 only when every completion is band 2, and then the envelope path removes at least the fraction of every completion (pools deplete no later on it)". Affects T15a, T15c, T32. |
| C-34 | engine.md sections outside §5, §7.7, §8.4 differ from the code; T02a may not edit them (manager's note) | Not applied; please apply or rule. Proposed edits: §1 the L4 signatures of C-32 and C-35, `McWant`, `EvRequest`, `McRequest`, `StageCtx`, the re-exported report types; §2 the module layout (`stage_registry.rs`, `status/extra_hit.rs`, `mechanics/mod.rs` with `MechInst` and `mechanic_impl`, the state types per evaluator file); §2.1 `MechanicImpl`, `mechanic_impl`, `MechInst` with `ids`, `mechanic_ids -> SmallVec<[Box<str>; 2]>`, `McEvent { t, t_us, phase, sub_key, seq, kind, anchor }` with the heap key `(t_us, phase, sub_key, seq)` and `Phase` = P1 … P4 (steps a-d inside the shot's P4 step, 08 §4.3); §3 `CompiledScenario.hit_fraction` / `.external`, `CompiledItem.readers`, `OrderedElem`, `ElementSolver::outcomes(fixed, set, slots)`, `SparseContrib.max_entries`; §4 `ResolvedAttack.hit_fraction`, `FiringResolved.fire_rate_trig` / `.sched`; §6 `LayeredHit.hp_by_type`, `Pools` with the grid `gate_until`, `adaptation`, `health_below`; §7.1 `point(ra, st, view)`; §7.9 `Metric` re-exported, `Score` order (C-33, `Score::key`, `Score::new`), `Kernel::new`; §8.1 the `McState` of 08 §6.2 above (no `ArrayVec<f64, 16>`), and "Order: a binary heap keyed `(time, phase, seq)`" becomes `(τ̂, phase, sub_key, seq)` with the four phases of 08 §4.3 (the reviewed text contradicts 08 §4.3; the code follows the spec); §8.2 `OrdinalTable`, `set_anchor`, `next_u` with `McRng::check`, the anchor sentinels; §11.1 `TraceEntry.value`, `TraceSink`; §15 `EngineError::Cancelled`, `message()` / `messages()` |
| C-35 | engine.md §1 `Engine::mc -> Result<McOut, Cancelled>` and `timeline -> Timeline` cannot report `EngineError::RngIndexRange`, which 08 E-8.16 and engine.md §8.2 require instead of a wrap or a panic | `Result<McOut, EngineError>` and `Result<Timeline, EngineError>` in the code (cancellation is `EngineError::Cancelled`) |
| C-36 | 02 E-2.5 sums several CDM0+ entries in f32 in catalogue order, but a `StatVec` keeps only their fixed-point sum in `cd_base_add`; with one entry (every weapon of the research, 02 E-2.5 note) the sum is the entry | `crit_multiplier_terms` takes the ordered entries. The calculator path passes them in catalogue order from `CompiledBuild.sources`; a path with only the `StatVec` (the optimizer's `BuildPoint`) passes the sum as one entry and may differ from E-2.5 by one f32 ulp in x32 when several CDM0+ entries exist (custom stats only). Please confirm, or ask for a per-entry store. |

## 2026-11-27 · T02b · `wfd-data` and `wfd-buildcode` skeletons (initial contract)

T02b fixes the public API of both crates as work-breakdown.md T02b writes it. Bodies are `todo!("T04 …")` (wfd-data)
and `todo!("T10 …")` (wfd-buildcode); tests that need them are `#[ignore = "T04 …"]` / `#[ignore = "T10 …"]`
(`crates/wfd-data/tests/load.rs`, `crates/wfd-buildcode/tests/codes.rs`). `tests/api.rs` of each crate pins every
signature of the "Provides" block as a function pointer, so a change fails to compile there. Implemented and tested
now: the `Entity` accessors (`entity_accessors_read_the_record`) and `CodeError::messages`
(`errors_become_import_messages`). Written but untested until T04, because a `GameData` can only be built by T04's
constructors: `GameData::bundle`, `GameData::image_path` (= `by_key(k)?.image()`; covered by the ignored
`every_stable_key_is_indexed`) and `min_forma` (delegates to `min_forma_with`, below). Items marked **request** are
listed at the end; every other item fills a shape the plan leaves open.

### `wfd-model` (T01a's crate; one new type)

- New `wfd_model::Pick` (`src/pick.rs`, re-exported at the root), shape exactly engine.md §1 (`Mod`, `Riven`,
  `Arcane`, `Perk`, `Shard`, `Stance`, `FrameMod`, `Aura`, `KitgunParts`, `ZawParts`, `Progenitor`), serde
  `snake_case`, no TS/schema derives (never sent over HTTP). A new type is the backward-compatible kind of change of
  work-breakdown.md §2.1; no existing model type changes. Reason: `legality::check_slot(…, pick: &Pick)`
  (work-breakdown.md T02b) names `Pick`, which engine.md §1 and work-breakdown.md T02a place in `wfd-engine`; but
  `wfd-data` and `wfd-engine` both depend on `wfd-model` and not on each other (overview.md §3.1), and the
  optimizer's pools hand one candidate to both `Engine::compile_pick` and `check_slot` (optimizer.md §2 steps 2 and
  5), so the model is the only crate both can name it from. **Request** T02b-2, **merge-blocking**: T02a, running in
  parallel, defines its own `pub enum Pick` with the same variants in `crates/wfd-engine/src/lib.rs` (its worktree,
  uncommitted at the time of this entry; no serde derives). Merged as they are, the two branches give two types and
  the optimizer's path does not type-check. Before either branch merges the manager rules on T02b-2; if accepted, the
  merge replaces T02a's enum with `pub use wfd_model::Pick;` and engine.md §1 says so (its owner's edit). Affects
  T02a, T32, T33. Test `pick::tests::pick_round_trips` (JSON and postcard, every variant).
- `Pick` gaps inherited from engine.md §1 (documented on `Pick` and `check_slot`, no variant added while T02b-2 is
  open): `Arcane` serves both the weapon slots `arcane0/1` and the warframe slots `farcane0/1` (the slot argument
  tells which, the family rule E-9.30 checks the fit), which covers the optimizer's "frame arcanes" position
  (optimizer.md §2 step 2). `SlotId::Subsumed` has no `Pick`, so the Helminth rules (09 §10, E-9.32) run in
  `legality::check` only; `KitgunParts`, `ZawParts` and `Progenitor` fill `Build.variant`, which no `SlotId` names,
  so their rules (T-25 parts, valence E-9.70) also run in `check`. `check_slot` reports a pairing outside its table
  as `slot.kind` (E-9.3). If `/api/candidates` for the `subsumed` slot (T04) or an optimizer position needs
  `check_slot` there, the fix is a new variant `Pick::Subsumed { ability: ItemId }` (a new enum variant of §2.1;
  `Engine::compile_pick` gains an arm) with the matching engine.md §1 edit. Affects T04, T32, T33.

`Resolved` is unchanged (domain-model.md §9.2: `{ build, scenario, violations }`); the resolve warnings travel in
`wfd-data`'s return type instead (request T02b-3).

### `wfd-data` (work-breakdown.md T02b; pipeline.md §8.3)

- `GameData` keeps its fields private (the bundle and T04's indexes, which must stay consistent with it) and exposes
  `bundle()`; pipeline.md §8.3 writes `pub bundle: Bundle`. Manual `Debug` (data version and record counts).
- `GameData::resolve(&CalcInput) -> Result<(Resolved, Vec<Message>), Vec<Message>>`: `Ok` carries the document issues
  resolution dropped with a warning instead of rejecting the document, in document order. work-breakdown.md T02b and
  domain-model.md §9.2 write `Result<Resolved, Vec<Message>>`, which has no channel for them, while
  domain-model.md §9.2 says document issues "travel as warnings (decode reports, `CalcReport.warnings`)",
  server-api.md §6.1 answers 422 only for a retired item that *cannot* be dropped, and `message/doc.rs` marks
  `doc.item_retired`, `doc.effect_unknown`, `doc.attack_unknown` as "dropped with this warning". **Request** T02b-3.
  Affects T04 (fills it), T11/T34 (append to `CalcReport.warnings`), T32/T33 (resolve the optimizer's input).
- `Entity<'a>` = `Weapon(&Weapon) | Item(&Item) | Enemy(&Enemy) | Frame(&Frame) | Part(u16, &ModularPart)` with
  `kind`, `key`, `unique_name`, `name`, `image`; `EntityKind` (five kinds). `Part` is added to the "Weapon | Item |
  Enemy | Frame" of work-breakdown.md (pipeline.md §8.3: "Weapon | Item | Enemy"): kitgun grips and loaders and zaw
  grips and links have StableKeys of their own (`VariantDoc.kitgun`, `.zaw`; `PartSummary.image` of server-api.md
  §5.3 is served by `/api/img/{key}`); the `u16` is the index in the `ModularTables` list of the part's kind, as
  `Variant.kitgun` / `.zaw` hold it. Kitgun chambers and zaw strikes share key and uniqueName with their weapon
  record (`data/fixtures/README.md`) and are found as `Entity::Weapon`. `Entity::image` is `None` for enemies
  (enemy.rs: no DE export; server-api.md §10 serves weapons, items and frames), although the T03 fixture enemies
  carry wiki image names.
- `SearchQuery { text, locale, kinds: Vec<EntityKind>, item_kinds: Vec<ItemKindName>, faction, stat, limit }`
  (`Default` = no filter) and `SearchHit { key, kind, score: u32 }`: an integer score, ties ordered by key (AD-19).
- `DataError` (`thiserror`, `#[non_exhaustive]`): `Io { path, source }`, `Json { path, message }`, `BadMagic`,
  `SchemaVersion { found, expected }`, `HashMismatch`, `Corrupt(Box<str>)`, `Invalid(Vec<Box<str>>)` (the reference
  validator of pipeline.md §8.2).
- "`weapon_detail` … and item_detail, enemy_detail" spelled out: `item_detail(k) -> Option<ItemDetail>`,
  `enemy_detail(k) -> Option<EnemyDetail>`.
- `legality::check_slot` documents which `SlotId`s each `Pick` goes into (09 §2.1) and the gaps of the `Pick` item
  above.
- `legality::FormaReport` = `wfd_model::api::CapacityReport` (the E-9.19 report the T01b review fixes tie to
  `min_forma`, request C-25), so the server copies it into `CalcReport.capacity` unchanged.
- `legality::TraitRange { trait_id, role: Option<TraitRole>, range: Option<ValueRange> }` with `TraitRole { Positive,
  Negative }` (09 E-9.54 sgn_i, E-9.56 [v_lo, v_hi]), one entry per trait in the riven's order. The fields follow the
  steps of E-9.53a, each of which uses only the traits that passed the earlier ones, so `range` present implies
  `role` present and not the reverse: both `None` for a trait that failed T1 or T2 (step 1) or has v_i = 0
  (sgn = 0, in neither n_pos nor n_neg); `role` only for an illegal layout (E-9.54; 04 E-4.18 has no layout factor L
  for it) or a trait that failed T3-T6 (step 3); both for the rest (step 4). Spec gap for T04: 09 does not say which
  rule a zero-valued trait breaks (E-9.56 cannot place it without L); T04 asks the manager.
- New `legality::min_forma_with(gd, b, mode, forma: FormaTypes) -> FormaReport`; `min_forma(gd, b, mode)` is
  `min_forma_with(…, FormaTypes::all())` (the T-35 default). Reason: T-35 includes the allowed Forma types (00 §6.1
  T-35; 09 §6.1 table; `Toggles.forma_types`, `CapacityRule::effective`), which change N_forma* of E-9.19, and the
  T02b signature has no place for them. **Request** T02b-1. `check` reads mode and Forma types from the scenario.
- Dependencies: `smallvec`, `thiserror`; dev `serde`, `serde_json` (all in `[workspace.dependencies]`, no new
  workspace dependency). T04 adds the codec dependencies of overview.md §3.1. Note for T04: `encode_bundle` also runs
  outside `build.rs` (`wfd-datagen`, the in-app refresh), where overview.md §3.1 lists `ruzstd` but not `zstd`
  (a build-dependency only), while pipeline.md §8.2 asks for zstd level 19.

### `wfd-buildcode` (work-breakdown.md T02b, T10; server-api.md §7)

- `CodeError` (`thiserror`, `Clone`, `PartialEq`, `#[non_exhaustive]` like `DataError`, so T10 can add a kind
  without breaking matchers in `wfd-server`): `Unrecognized`, `Corrupt { stage: DecodeStage, detail }`,
  `VersionUnsupported { v, max }`, `Invalid(Vec<Message>)` (document issues, e.g. an export of a document that does
  not resolve), `ExportUnsupported { feature }`. `CodeError::messages()` gives `import.unrecognized`,
  `import.corrupt [stage]`, `import.version_unsupported [v, max]`, the `doc.*` issues unchanged,
  `import.export_unsupported [feature]`. `DecodeStage { Base64, Deflate, Lz, Json }` (`#[non_exhaustive]`) displays
  as the `stage` values of `import.corrupt`; a new stage also adds its value to that key's documentation. Problems
  that do not stop a decode go into the report, never into `CodeError` (09 §2.4).
- `CODE_PREFIX = "wfd1-"` (AD-18); `CodeSource`, `DecodeReport` and `ImportReport` re-exported from `wfd_model::api`.
- `import_inspiration(url_or_param, data) -> Result<(CalcInput, CodeSource, ImportReport), CodeError>`: the
  `CodeSource` (`InspirationLz` or `InspirationBase64`) is `DecodeResponse.source` (server-api.md §7;
  `api/buildcode.rs`), which work-breakdown.md T02b's `(CalcInput, ImportReport)` leaves out. Only the importer knows
  it for a bare `p` parameter, which carries no `n=1`; the tuple order is `DecodeResponse`'s. **Request** T02b-4.
  Affects T10, T34.
- `decode` reads our code and our URL forms (bare code, `/?b=…`, a full localhost URL); an inspiration link is
  `Unrecognized` there (it has no game data to map names; the server tries `import_inspiration` next).
- Dependencies: `serde_json` (the `migrate` signature), `thiserror`. T10 adds miniz_oxide, base64, lz-str.

### Requests to the manager (work-breakdown.md §2.4)

Unnumbered, because T02a-T02d run in parallel and would each take C-31; the manager assigns the numbers.

| # | Conflict | Sources | Provisional choice |
|---|---|---|---|
| T02b-1 | `min_forma` cannot honour the T-35 allowed Forma types | 00 §6.1 T-35; 09 §6.1, E-9.19; work-breakdown.md T02b `min_forma(gd, b, mode)` | additional `min_forma_with(…, forma: FormaTypes)`; `min_forma` = every type. Alternative (breaking): the parameter on `min_forma` itself |
| T02b-2 (merge-blocking) | Where `Pick` lives | engine.md §1 and work-breakdown.md T02a (engine type); work-breakdown.md T02b `check_slot(…, &Pick)`; overview.md §3.1 (`wfd-data` and `wfd-engine` are siblings over `wfd-model`); optimizer.md §2 steps 2, 5 | `wfd_model::Pick`; T02a's `wfd_engine::Pick` is replaced at merge by `pub use wfd_model::Pick;` and engine.md §1 updated. Rule before either branch merges. Alternative: `check_slot` takes a `wfd-data` type and the optimizer converts each candidate |
| T02b-3 | No channel for resolve warnings | domain-model.md §9.2; server-api.md §6.1; `message/doc.rs` (keys "dropped with this warning") vs `resolve -> Result<Resolved, Vec<Message>>` | `resolve -> Result<(Resolved, Vec<Message>), Vec<Message>>`, model untouched. Alternative (breaks struct literals of a frozen T01a type): a field `Resolved.warnings` |
| T02b-4 | Import does not say which link encoding it read | server-api.md §7 `DecodeResponse.source`; `api/buildcode.rs` `CodeSource`; work-breakdown.md T02b `import_inspiration -> (CalcInput, ImportReport)` | `import_inspiration -> (CalcInput, CodeSource, ImportReport)`. Alternative: the plan's signature, and the server reads `n=1` itself (cannot classify a bare `p` parameter) |

## 2026-11-27 · T02c · `wfd-datagen` skeleton (initial contract)

T02c creates `crates/wfd-datagen/**`: the library API of pipeline.md §2, the CLI of pipeline.md §2 with every
subcommand, and the module signatures of work-breakdown.md T02c. Bodies are `todo!("Txx: …")` naming the implementing
task; tests that need them are `#[ignore = "Txx"]` (four Lua sandbox tests in `lua/mod.rs`, an executable spec for
T05). The items below are where the code differs from or adds to `docs/data/pipeline.md` and work-breakdown.md.
Requests to the manager carry task-scoped labels (`T02c-R1` …) until the manager numbers them: parallel wave-0 tasks
use the next free `C-` numbers too.

### Library API (pipeline.md §2)

- **Frozen files** (no later owner in work-breakdown.md §8, request T02c-R2): `src/lib.rs` (module list, re-exports,
  the entry points), `src/config.rs` (`PipelineConfig`, `InputTree`, `InputFile`, `SpecSource`, `StableKeySource`,
  `LockMode`, `SourceKind`, path constants), `src/error.rs` (`DatagenError`), `src/progress.rs` (`Progress`,
  `PipelineStep`), `src/cli.rs` (`CommonArgs`). The entry points check cancellation and the configuration, then
  delegate, so implementing tasks never edit them: `fetch()` → `fetch::fetch_from_lock` for `LockMode::FromLock`, else
  `fetch::fetch_sources` (T05); `build()` → `emit::run_build` (T18); `diff()` → `report::diff_bundles` (T18).
- **Network**: only `fetch()` touches the network (pipeline.md §2 "the only stage that touches the network").
  `build()` reads the source cache only (`LockMode::Pinned`/`FromLock`: the lock file's inputs; `Latest`: the newest the
  cache holds) and fails with `DatagenError::Offline` when an input is missing. A caller that wants fresh inputs calls
  `fetch()` first with the same configuration: the CLI's `build` without `--offline` (with `LockMode::Pinned`), the
  in-app refresh ("runs `fetch` + `build`", §9.2). So nothing is fetched twice.
- `PipelineConfig` has the five fields of pipeline.md §2 plus six additions. Three are fetch-only and ignored by
  `build()`: `lock_file: Option<PathBuf>` (`data/sources.lock.toml`; `None` in the in-app refresh, which has no lock),
  `update_lock: bool` (`fetch --update-lock`), `only: Option<SourceKind>` (`fetch --only`); `offline` is fetch-only too.
  Three are inputs `build()` needs that §2 does not list (pipeline.md §5.2, §5.3, §7, §9.2):
  - `spec_tables: InputFile`: `data/spec_tables.toml`, the table list `ingest_spec_tables(spec, cfg)` needs in both
    `SpecSource` modes (`SpecTablesConfig::read(&InputFile)`). `InputFile` is `Path(PathBuf)` or
    `Embedded { name: &'static str, text: &'static str }` (`include_str!`); methods `name()`, `read()`.
  - `validation: Option<InputTree>`: `data/validation/` (`base.toml`, `coverage/<task>.toml`). `None` = the checks of
    §7 run without allow-lists and coverage minimums (the in-app refresh unless the server embeds the tree,
    T02c-R6).
  - `stable_keys: StableKeySource`: `File(PathBuf)` (developer: `data/generated/stable_keys.json`, append-only global
    keys, the extended table emitted as `stable_keys.json`; T18 defines the format and whether a missing file is an
    error) or `Embedded(Vec<(StableKey, UniqueName)>)` (in-app: the embedded bundle's `Bundle.stable_keys`, never
    extended; new uniqueNames get session-local keys ≥ `LOCAL_KEY_BASE` in uniqueName order).

  No repository root is stored: every input is its own field, so `--curated DIR` and the in-app refresh need none.
  The struct is `#[non_exhaustive]` with public fields, built by `PipelineConfig::developer(root)` (CLI: every path
  under `root` from the constants `CACHE_DIR`, `CURATED_DIR`, `LOCK_FILE`, `SPEC_TABLES_FILE`, `VALIDATION_DIR`,
  `STABLE_KEYS_FILE`; `GENERATED_DIR` for `build --out`) or `PipelineConfig::in_app(cache_dir, curated, ingested_spec,
  spec_tables, stable_keys)` (server; `validation` `None`), then adjusted, so a field added later is not a breaking
  change for the server.
- **Contradictory settings** are `DatagenError::Config { detail }` before anything runs: `check_fetch()` (called by
  `fetch()`) rejects `update_lock` without `LockMode::Latest`, with `offline` or without a lock file, and
  `FromLock` with `offline`; `check_build()` (called by `build()`, and by `check_fetch()`) rejects `Pinned`/`FromLock`
  without a lock file. The CLI rejects `fetch --offline --update-lock` (and `--from-lock` with either) as a usage
  error.
- `LockMode`: `Pinned` = the lock's inputs (`build`); `Latest` = the newest (`fetch`, `fetch --update-lock`, in-app
  refresh); `FromLock` = `fetch --from-lock` (a build in this mode reads the same inputs as `Pinned`). Plain `fetch`
  (pipeline.md §2 "refresh the cache") is provisionally `Latest` without writing the lock (`fetch::cli::FetchArgs::
  config`, T05's file).
- `SourceKind { Wiki, Pe, Wfcd }` (readable `wiki`, `pe`, `wfcd`; also the clap value of `--only`).
- `SpecSource::Docs(PathBuf)` holds the repository root: the `file` entries of `data/spec_tables.toml` are relative to
  it.
- `InputTree` methods, with the same results for both variants (tests on `tests/fixtures/{input_tree,curated_binary,
  curated_bad_toml}/`): `files()` (raw listing: every file as relative path and UTF-8 text, sorted, hidden files
  included; a non-UTF-8 file is `Parse`, the first in path order); `read(rel)` (`None` for a missing file or a
  directory; a path that leaves the tree, absolute or with `..`, is `Io` with kind `InvalidInput`; on disk a lookup
  error other than not-found is `Io`); `load_curated()` (`load_curated_dir` for a directory; for an embedded tree the
  same walk: hidden directories and the top-level `UNLOADED_DIRS` not entered, non-UTF-8 files passed by name only, so
  binary files where the loader never reads load in both variants; a non-UTF-8 file the loader parses fails both, with
  "cannot read" on disk and a schema error embedded). An `Embedded` tree may be an `include_dir!` root or a
  sub-directory of one (`DATA.get_dir("curated")`): paths are relative to the given directory.
- `PipelineStep` is a type alias of `wfd_model::api::DataStep` (the steps of pipeline.md §2), so progress maps to
  `DataEvent::Step` unchanged. `Progress` exactly as pipeline.md; added `NoProgress` and `check_cancel(&AtomicBool)`.
- `DatagenError` (thiserror, `#[non_exhaustive]`): `Cancelled`, `Config { detail }`, `Offline { what }`,
  `HostNotAllowed { host }`, `Fetch { host, url, status }`, `LockInputGone { kind, file, locked }`, `Lock { path, detail
  }`, `Lua { title, detail }`, `Parse { file, detail }`, `Curated(CuratedErrors)`, `SpecTable { id, detail }`,
  `Stale { what, detail }` (`--check` modes), `Validation { report: Box<Report> }` (validation errors fail a build; the
  report travels with them), `Bundle { detail }`, `Io { path, source }`. `step()` names its pipeline step;
  `to_message()` gives the UI message (`data.host_not_allowed`, `data.fetch_failed`, `data.lock_input_gone` with their
  declared arguments, otherwise `data.refresh_failed [step, detail]`), severity error. No new message key.
- `BuildOutput { bundle, json, report }` as pipeline.md. `GeneratedJson { files: BTreeMap<PathBuf, String> }` (path
  under the output directory → canonical text).
- `DataDiff { added: Vec<DiffRecord>, removed: Vec<DiffRecord>, changed: Vec<FieldChange> }` (`#[non_exhaustive]`),
  `DiffSection` (the bundle vectors; `#[non_exhaustive]`), `FieldChange { section, id, name, path, old, new }` whose
  `Display` is the line of pipeline.md §2 (`Furis/normal_attack cc 0.05 → 0.07`), `DataDiff::summary(max_samples) ->
  DataDiffSummary` (the server-api.md §9 DTO of `DataReport.diff`).
- `Report` (`#[non_exhaustive]`; shared by T05, T18, T19; serializable as `report.json`): `errors`, `warnings`
  (validation, pipeline.md §7), `conflicts` (§5.1), `corrections` (stance normalisation lines, §5.3), `unmatched:
  Vec<Unmatched { source, id, reason: UnmatchedReason }>` (reason classes of §5.1 plus `unexplained`;
  `#[non_exhaustive]`), `unknown_fields` (wire type → field → count, §4.1), `coverage`, `tiers` (kind → `TierCounts {
  stat_line, spec_table, curated, none }`, §6.2 "the coverage report counts each tier"), `targets: Vec<TargetProgress {
  target, modelled, total, missing }>` (§7 coverage targets, reported as progress), `new_items`, `stale`,
  `auto_patched` (uniqueNames; the server maps them to `StableKey`s for `DataReport`). Helpers `error`, `warning` (set
  the severity), `has_errors`, `count_tier`, `count_unknown_field`. `tiers` and `targets` are filled by T19 (fields in
  T18's file, added now so T19 does not edit it); they default when absent from an older `report.json`.
- `FetchReport { inputs: Vec<SourceStamp>, downloaded, unchanged, bytes, build_label, wfcd_tag, lock_written }`
  (`#[non_exhaustive]`; `inputs` become `Manifest.sources`).
- Addition for the server: `fetch::check_updates(cfg, active: &Manifest, cancel) -> Result<DataCheck, DatagenError>`
  ("Check for updates", `POST /api/data/check`, pipeline.md §9.2). No task's Provides names it (request T02c-R3).

### Module signatures (work-breakdown.md T02c)

- Exactly the eight signatures of the task, re-exported at the crate root: `fetch_from_lock` (`fetch/mod.rs`),
  `eval_wiki_modules` (`lua/mod.rs`), `join` (`join/mod.rs`), `normalise_stances` (`derive/stances.rs`), `heavy_def`
  (`derive/heavy.rs`), `ingest_spec_tables` (`spec_tables/mod.rs`), `attach_effects` (`effects/mod.rs`), `validate`
  (`validate/mod.rs`). `ComboTable`, `HeavyDef` and `MeleeRules` are the `wfd-model` types.
- Types with fields from the documents: `WikiSource { title, revid: u32, text }` (`revid` as in
  `LicenceNotice.modules`), `LuaLimits { hook_every, max_instructions, max_memory }` (default the §4.1 limits: 10^6,
  10^9, 256 MiB), `SpecTablesConfig { tables: Vec<SpecTableDef { id, file, heading, columns: Option<…> }> }` (the §5.2
  TOML; `parse`, `read(&InputFile)`, `load`; unique ids).
- **Created empty** (`pub struct X {}` with `Debug, Clone, Default, PartialEq`): `WikiRecords`, `PeRecords`,
  `WfcdRecords` (T05), `Joined`, `JoinedWeapon`, `SpecTables` (T18), `EffectInputs` (T19), `ValidationConfig` (T18 and
  T19). Their names and module paths are the contract; their fields are the owning task's to define (its own files)
  and need no entry here. Renaming or moving them does.
- Constants from the documents, each tied to them by a test that reads `docs/data/pipeline.md`: `fetch::USER_AGENT`
  (the §3.1 "User-Agent" row, `<version>` = crate version), `fetch::ALLOWED_HOSTS` with `is_allowed_host` (the §3.1
  "Hosts allowed" row before "nothing else"; the hosts named after it are refused), `LuaLimits::default()` (the §4.1
  limits bullet), `wiki::WIKI_MODULES` (the 29 modules of §11), `pe::{PE_BASE_URL, PE_INDEX, PE_MANIFESTS}`,
  `wfcd::{WFCD_RAW_BASE, WFCD_REGISTRY_URL, WFCD_FILES}` (§3.2, §11). They live in T05's files; T05 may change them
  with the documents.
- The ignored Lua tests (T05's executable spec): `math.huge`/`-math.huge` become the JSON strings `"Infinity"`/
  `"-Infinity"` in the `serde_json::Value` (it cannot hold ±∞; the wire structs read them through
  `serde_util::ext_f64`); the sandbox has no `io`, `os`, `package`, `debug`, `load`, `loadstring`, `loadfile`, `dofile`
  (checked with `type()`; `loadstring` and `loadfile` come with mlua's Lua 5.1 base library, request T02c-R7);
  `require`/`mw.loadData` of an unknown title fail with the module's title; the instruction limit and the memory
  limit each trip on their own (`while true do end`; `('x'):rep(2^22)` under 1 MiB) with the module's title and the
  limit named in the detail.

### CLI (pipeline.md §2)

- Every subcommand: `fetch`, `build`, `check`, `diff`, `report`, `spec-tables`, `curate {todo, scaffold, rebind,
  render}`; a unit test parses every synopsis line of pipeline.md §2 (all options given; `--offline` and
  `--update-lock` of the `fetch` line one at a time) and checks that the CLI has no other subcommand; `tests/cli.rs`
  runs the binary (`--help` lists them the way `cargo xtask ci` detects them; usage errors exit 2).
- **Where the handlers live** (work-breakdown.md gives `main.rs` to T18 but the `fetch` CLI to T05 and the curator
  tools to T19): `fetch::cli::{FetchArgs, run}` (T05), `curated::cli::{CurateCommand, TodoKind, run}` (T19); `main.rs`
  (T18) defines `build`, `check`, `diff`, `report`, `spec-tables` and dispatches. Handler form: `fn run(common:
  &CommonArgs, args: &X) -> Result<(), DatagenError>`; `main` prints the error chain and exits 1; clap usage errors
  exit 2.
- Global options (accepted before or after the subcommand; not in pipeline.md §2): `--root ROOT` (default `.`; every
  default path is relative to it), `--cache-dir DIR` (named in pipeline.md §3.3), `--curated DIR` (named in §9.2).
  `build --out` defaults to `ROOT/data/generated`; `build` without `--offline` runs `fetch()` of the locked inputs
  first. `fetch --from-lock` conflicts with `--update-lock` and `--offline`; `fetch --update-lock` conflicts with
  `--offline`.
- `curate todo --kind` takes a `TodoKind`: the directory names of pipeline.md §6.1 (`weapon_mod`, `weapon_arcane`,
  `frame_mod`, `aura`, `frame_arcane`, `shard`, `stance`, `set`, `incarnon`, `buff`, `custom`), with the item-kind
  names of `ItemKindName` accepted as aliases (`incarnon_perk` → `incarnon`, `custom_stat` → `custom`; the others are
  equal). So set bonuses and Incarnon files can be listed. `TodoKind::{curated_kind, dir, of_item_kind}` map between
  the names. `--limit` defaults to 50.

### Dependencies

`crates/wfd-datagen/Cargo.toml` declares now every crate overview.md §3.1 lists for `wfd-datagen` (mlua, ureq,
lzma-rs, toml, serde_json, regex, sha2, clap, include_dir), plus `serde`, `thiserror` (the error type), `wfd-model`
with feature `curated` (T01a handover above), `wfd-data` (overview.md §3.1 "writes bundles via wfd-data"; see
T02c-R5); dev-dependencies `insta` and `proptest` (testing.md §4 snapshots and the stable-key property test). All are
existing workspace dependencies: no new workspace dependency. `wfd-datagen` has no features (the server's feature
`refresh` enables the whole crate). `Cargo.lock` gains the packages these pull in (mlua's vendored Lua, ureq with
rustls and ring, insta, proptest, …).

### Requests to the manager (work-breakdown.md §2.4; task-scoped labels until the manager numbers them)

| # | Finding | Provisional choice |
|---|---|---|
| T02c-R1 | pipeline.md §5.2's `data/spec_tables.toml` example pins 11 columns for `co_catalogue`; the 04 §2.14 table has 12 (`Data attack` after `Attack`). The spec wins (§2.4) | no code depends on it (the T02c test checks only that the example pins a header and that every heading exists); T18 pins the 12 columns of the spec; pipeline.md §5.2 needs the column |
| T02c-R2 | Ownership after the skeleton: `crates/wfd-datagen/{Cargo.toml, src/lib.rs, src/config.rs, src/error.rs, src/progress.rs, src/cli.rs, tests/cli.rs, tests/fixtures/{input_tree,curated_binary,curated_bad_toml}/**}` have no owner in §8 | the five `src/` files and the three fixture trees are T02c's frozen API and its tests, changed through this log; `Cargo.toml` and `tests/cli.rs` to T18 |
| T02c-R3 | `fetch::check_updates` (`POST /api/data/check`) is in no task's Provides | T05 implements it (it is a fetch over `PoliteClient`); T34 calls it |
| T02c-R4 | `cargo xtask ci` gates 7 (`cargo run -p wfd-datagen -- spec-tables --check`) and 8 (`… -- check`, pre-step `… -- fetch --from-lock`): `wfd-datagen --help` now lists `spec-tables`, `fetch` and `check`, so these gates run and fail (a `todo!` panic, exit 101) until T05 (fetch), T18 (spec-tables, check) and T19 (validators) implement them; before T02c they were skipped. `cargo xtask ci` therefore fails for every task from now until then. Not part of the definition of done (§2.3) | needs a ruling. (a) T01c's `ci` skips a datagen gate whose owner task is not yet accepted (a table gate → owner in `ci.rs`); or (b) the unimplemented handlers return a distinguishable "not implemented (Txx)" error with its own exit status, which `ci` reports as a skip (changes T05's, T18's and T19's stub bodies and `ci.rs`). T02c leaves the `todo!` bodies the task asks for and changes nothing in `xtask/` (T01c's) |
| T02c-R5 | AD-11 fallback bootstrap: if the user declines Q-U1, `data/generated/` is gitignored and `wfd-data/build.rs` fails when it is missing (overview.md AD-11, pipeline.md §8.2). `wfd-datagen` depends on `wfd-data` (overview.md §3.1, for the bundle codec), so `cargo run -p wfd-datagen -- fetch --from-lock && … build --offline`, the command that creates the directory, cannot compile | for T04 and T18, only under the fallback: provisionally the bootstrap runs with `WFD_DATA_DIR=data/fixtures/mini` (pipeline.md §8.2: `build.rs` reads `WFD_DATA_DIR`), documented by T04 next to the AD-11 hint; cleaner alternatives: a `wfd-data` feature `embedded` (default on, off in `wfd-datagen`) that `build.rs` checks through `CARGO_FEATURE_EMBEDDED`, or the codec in a module without the embedding `build.rs` |
| T02c-R6 | The in-app refresh needs `data/spec_tables.toml` (`ingest_spec_tables(spec, cfg)` takes the table list in `SpecSource::Ingested` mode too) and ideally `data/validation/` (§7: every build runs the checks with its allow-lists and minimums); AD-13 and pipeline.md §9.2 list only `data/curated/` and `data/generated/spec/` as embedded inputs | `PipelineConfig::in_app` takes `spec_tables: InputFile` (the server embeds the file with `include_str!`) and leaves `validation` `None` (checks without allow-lists and coverage minimums), which the server (T34) sets to the embedded tree if the ruling adds `data/validation/` to AD-13; AD-13 and §9.2 then name both |
| T02c-R7 | pipeline.md §4.1 lists `io`, `os`, `package`, `debug`, `load`, `dofile`, `require` as absent; the Lua 5.1 base library that mlua always opens also has `loadstring` and `loadfile` (`loadfile` reads a file from disk, and its parse error returns part of the file's text). Checked with mlua 0.12.3: `type()` of `load`, `loadstring`, `loadfile`, `dofile` is `function` in `Lua::new_with(MATH \| STRING \| TABLE)` | the ignored T05 test requires all eight absent; §4.1's list should add `loadstring` and `loadfile` |

## 2026-11-27 · T02d · `wfd-opt` and `wfd-server` skeletons (initial contract)

T02d creates the initial `crates/wfd-opt/**` and `crates/wfd-server/**` (work-breakdown.md T02d). The items below are
where the code adds to or differs from `docs/architecture/optimizer.md` §1, §5, §8, §9 and `server-api.md` §1, §3,
§11, §12.

### `wfd-opt` (optimizer.md §1, §5.2, §8, §9)

- Frozen signatures exactly as work-breakdown.md T02d: `optimize(engine: &Engine, data: &GameData, req: &OptRequest,
  ctl: &JobControl, sink: &dyn EventSink) -> Result<OptResult, OptError>` (lib.rs, T33), `solve_main(kernel: &Kernel,
  problem: &MainProblem, batch: &BatchCtx, ctl: &JobControl) -> MainSolution` (bnb.rs, T32, re-exported at the root),
  `BatchCtx { pub theta: Score, pub budget: Option<u64> }` (batch.rs, T32). `JobControl { cancel: AtomicBool, deadline:
  Option<Instant>, node_budget: Option<u64> }` (lib.rs) and `trait EventSink: Send + Sync { fn emit(&self, e: OptEvent) }`
  (events.rs, re-exported) as optimizer.md §1. `Score` is `wfd_engine::Score`, re-exported as `wfd_opt::Score`.
  `tests/api.rs::frozen_signatures` coerces both functions to function pointers of the documented types.
- Defined here because the documents name them without fields: `OptError` (`#[non_exhaustive]`; `Invalid(Vec<Message>)`
  = document issues, 422 `api.invalid`; `Objective(Message)` = `opt.failed.objective` / `mixed_metric` /
  `ttk_group_sum`; `Infeasible(Message)` = `opt.failed.infeasible`; `Engine(Message)` = engine.md §15 as `{ key, args }`;
  `message()` gives the `OptEvent::Failed` message, `issues()` the 422 issues). Cancellation is not an error: `optimize`
  returns `Ok` with the anytime result and the caller emits `cancelled` when `ctl.is_cancelled()` (§9).
  `MainProblem` (problem.rs) and `MainSolution { keep: Vec<KeptLeaf { score, picks }>, best: Option<Score>, gap:
  Option<Score>, stats: NodeStats }` (bnb.rs): their names are frozen by `solve_main`, their fields are T32's (the
  skeleton's fields follow §5.2: `free_slots`, fixed part `ActiveVec = [i64; 32]`, `GroupMask = u128`
  incompatibility masks, monotone pool, `DrainLimit`; T32 adds the engine-side base point and active-slot map).
- Helpers with no design content beyond the documents: `JobControl::{new, request_cancel, is_cancelled,
  past_deadline, should_stop}`; `CANCEL_CHECK_NODES = 1024`, `CANCEL_CHECK_EVALS = 64` (§9);
  `events::{PROGRESS_MIN_INTERVAL = 250 ms, NullSink, CollectSink}` and `EventSink` for every `Fn(OptEvent) + Send +
  Sync`; `batch::{BATCH_SIZE = 64, LEAST_SCORE, BatchCtx::without_threshold}` (§8); `keys::CanonKey = u128` (§8);
  `bnb::NodeStats::add`. Every other body is `todo!("T32")` / `todo!("T33")`; ignored placeholder tests name the
  acceptance items of T32 (`bnb`, `composition`, `dominance`, `capacity`, `batch` unit tests) and T33 (`tests/api.rs`).
- Cache keys and the postcard ruling (manager, "Rulings on T01d"): the skeleton defines no encoding, only
  `CanonKey`; optimizer.md §8 scopes the memo cache to one `CompiledScenario`, so no key contains the scenario.
  `keys.rs` repeats the ruling for T32 in case a key ever does.
- Manifest: feature `parallel` (default) = optional `rayon` (overview.md §3.1: wfd-opt builds without default
  features); dependencies `rustc-hash`, `xxhash-rust`, `parking_lot` declared for T32/T33 (all existing workspace
  dependencies; no new workspace dependency). After T02a is merged, `parallel` should also enable
  `wfd-engine/parallel` (the feature does not exist on T02d's base).
- `#![warn(missing_docs)]` on both crates.

### `wfd-server` (server-api.md)

- `router(state: Arc<AppState>) -> axum::Router` and `serve(cfg: Config) -> anyhow::Result<()>` as work-breakdown.md
  T02d. `routes::ROUTES: &[RouteSpec { method, path, module, owner, wired_by }]` lists every row of §3 in order;
  `tests/routes.rs` parses the §3 table of server-api.md and fails when they differ. One module per route group
  (work-breakdown.md §2.2): `routes/{meta,catalog}.rs` (T11), `routes/{calc,timeline,explain,build,optimize,data,img}.rs`
  (T34), `web.rs` (the `GET /*` fallback, T11). Every route answers 501 `api.not_implemented` with `args.route =
  "METHOD path-template"`; unknown `/api` paths and non-GET non-`/api` requests answer 404 `api.not_found` with
  `what = "route"`; other GET paths answer 501 for `GET /*` until T11 embeds the frontend. JSON bodies carry
  `application/json; charset=utf-8` (§2).
- `serve` (skeleton of §1.2): binds `cfg.listen` or `127.0.0.1` on `cfg.port` (0 = OS-assigned), prints the §1.2 step 5
  line (`banner()`: `(no data loaded)` until T11 loads data) and serves until Ctrl-C. Port fallback, IPv6 loopback,
  single-instance detection, data loading, browser opening, logging, middleware are T11's.
- `AppState { config }` only: `GameData` cannot be constructed before T04, and the route tests need a state. T11 adds
  the fields of §11 (`data: ArcSwap<GameData>`, pools, `jobs`, `http`).
- `Config` holds the keys of §12.1 with their defaults plus the CLI-only `listen` and `bundle`; `cli` parses the whole
  §1.1 synopsis (clap derive; serve options with or without the word `serve`); `calc`, `optimize`, `import` and `data`
  exit 1 naming T34. `--threads N` sets `optimizer_threads` (§1.1 does not say which pool; T11 may change it).
- `tests/smoke.rs` (the file of T11's acceptance command) spawns `warframe-dps --no-browser --port 0`, reads the
  printed URL and expects 501 from `/api/meta`; T11 changes it to 200 with `app_id`.
- Dependencies: axum, tokio, serde, serde_json, clap, anyhow; dev tower, http-body-util (existing workspace
  dependencies).

### Message key (T01b's file, backward-compatible)

- `ApiKey::NotImplemented` = `api.not_implemented [route]`, appended to `message/api.rs`: work-breakdown.md T11 and the
  skeleton's routes answer 501 with it, and T01b's keys did not have it. `frontend/src/api/generated/messageKeys.ts`
  regenerated (`cargo xtask gen-ts`).

### Interim files in T02a's and T02b's crates (merge instruction)

T02a and T02b write the `wfd-engine` and `wfd-data` skeletons in parallel with T02d, and `wfd-opt`'s frozen signatures
name their types, so T02d's branch carries interim versions of `crates/wfd-engine/src/lib.rs` (declares only `Engine<'b>`,
`Kernel<'a>` and `Score` with its four public fields and `Ord`) and `crates/wfd-data/src/lib.rs` (declares only
`GameData`), each marked INTERIM in its first line (the precedent is T01b's interim `xtask/src/main.rs`). **On merge the
owner's file wins entirely**; nothing else of T02d's touches those crates. `wfd-opt` and `wfd-server` use only
`wfd_engine::{Engine, Kernel, Score}` and `wfd_data::GameData` at the crate roots, `Score`'s public fields and its
`Clone`, `Copy`, `PartialEq`, `Ord` (engine.md §7.9); T02a's in-progress `lib.rs` re-exports all three at the root
(checked in its worktree before this commit: same names, lifetimes, fields and order) and T02b's re-exports `GameData`.
Request: the manager's confirmation of these two edits outside T02d's Owns line.

### Requests to the manager (work-breakdown.md §2.4)

Numbered T02d-n because T02a-T02c run in parallel and the next free C-number (C-31) may be taken twice; the manager
assigns the numbers. Provisional choice for each: as implemented.

| # | Conflict | Provisional choice |
|---|---|---|
| T02d-1 | `Score` order direction: engine.md §7.9 comments `Ord` as "band asc, primary desc, tie desc, tie2 desc", which reads like a best-first sort order; optimizer.md §5.2 prunes `bound < θ`, keeps leaves with `s ≥ θ`, takes `max(s_best, s)`, and §7 sorts finalists by `(Score desc, …)`, and engine.md §7.9 states `bound(upper) ≥ score(y)` | the greater key is the better build (lower band, then higher primary, tie, tie2), which is also how T02a's in-progress `ev/score.rs` implements it; `tests/api.rs::score_order_used_by_the_search` and `batch_without_threshold_prunes_nothing` pin it against T02a's `Score`. Request: reword the engine.md §7.9 comment to "greater is better". Affects T02a, T15c, T32, T33 |
| T02d-2 | Ownership overlap: work-breakdown.md T11 wires `GET /api/data/status` and `GET /api/img/{key}`, but §8 gives `routes/data.rs` and `routes/img.rs` to T34 | T11 writes those two handlers in T34's files before T34 starts (T34 depends on T11, so the files are never edited concurrently); T34 owns the files afterwards and adds the image disk cache. `RouteSpec.wired_by` records it |
| T02d-3 | Status 501 `api.not_implemented` is used by work-breakdown.md T11 but missing from server-api.md §2 "Status codes" | add "501 route not wired yet (`api.not_implemented`, skeleton phase only)" to §2 (T41 or the manager) |

## 2026-11-27 · T02d · Review fixes (before acceptance)

Changes made after the independent review of T02d. Where an item changes a shape or a merge step described in the
T02d entry above, this entry wins.

### `wfd-opt`

- `JobControl.cancel` is the engine's `CancelToken` (`wfd_engine::CancelToken`, re-exported as `wfd_opt::CancelToken`),
  not an `AtomicBool`. engine.md §1 `Engine::mc(.., cancel: &CancelToken)` takes `CancelToken(Arc<AtomicBool>)`, which
  cannot be built around an existing flag, so with a bare `AtomicBool` the finalists' Monte Carlo (optimizer.md §7
  step 3) could not see the job's cancel, against §9 (≤ 100 ms, "cancel never loses the best build") and T33's
  acceptance test, unless T33 added a watcher thread or cut MC into chunks. `request_cancel` calls `cancel.cancel()`;
  `is_cancelled` and `should_stop` are unchanged; the ordering is the token's `Relaxed` (a stop flag publishes no data).
  The server may keep a clone of `ctl.cancel` instead of the `Arc<JobControl>`. Request T02d-4. Test
  `job_cancel_is_the_engine_cancel_token`.
- Job id of `started`: `optimize` has no job id (its frozen signature, `JobControl` and `OptRequest` carry none), so it
  emits `OptEvent::Started { job: JOB_UNSET, plan }` with `events::JOB_UNSET = ""`, and the job's sink fills the id in
  with the new `events::stamp_job(event, job) -> OptEvent` (only `Started` changes) before storing or sending the event
  (server: its job id, server-api.md §8.2). The `optimize` doc comment says so. Request T02d-5. Affects T33 (emits
  `Started` with `JOB_UNSET`), T34 (its sink stamps). Test `sinks_stamp_the_job_id_on_started`.
- `batch::LEAST_SCORE` (band 255) is removed: `BatchCtx::without_threshold` uses `Score::WORST` (T02a: band 2, every
  float −∞, the initial incumbent), so the merged code has one "worst" sentinel. It is at most every key the kernel
  returns (bands 0-2, no NaN), so as θ it prunes nothing (§5.2 prunes `bound < θ`, keeps `s ≥ θ`).
- `Debug` is derived on `BatchCtx`, `MainSolution` and `KeptLeaf` (test `search_types_are_debug_and_comparable`).
- `crates/wfd-opt/Cargo.toml`: the `parallel` forwarding is a merge step (below); its owner is request T02d-6.

### `wfd-server`

- Method mismatches: `router` adds `method_not_allowed_fallback(web::method_not_allowed)`, so a path of §3 requested
  with a method its row does not list (`GET /api/calc`, `PUT /api/meta`) answers 404 `api.not_found` with
  `what = "route"` as JSON (server-api.md §2: every non-2xx response has `{ "error": Message }`) instead of axum's
  empty 405; axum still sets the `Allow` header. 404 and not 405 because §2's status list has no 405 and
  `api.not_found` with `what = "route"` already means "no such route". The `id` of every route 404 is now
  `"METHOD path"` (was the bare path), the form of `api.not_implemented`'s `route`. `method_not_allowed_fallback` covers
  only the routes registered before it, so T11 and T34 add routes inside `routes::api()`. Tests
  `method_mismatches_are_not_found_as_json` (5 rows), `unknown_api_paths_are_not_found`.
- `serve` prints the warning of §1.2 step 4 to stderr when `--listen` names a non-loopback address (`listen_warning`;
  `127.0.0.1` and `::1` print none).
- `--threads` accepts 1 and up (clap range parser); `--threads 0` is a usage error instead of being raised to 1.

### Message key `api.not_implemented`: English catalogue entry (T12's file)

overview.md I-8 and T12's `frontend/src/i18n/messages.test.ts` ("has an English message for every server key, with
the declared arguments") need an English message for every key of `frontend/src/api/generated/messageKeys.ts`. T12
owns `frontend/src/i18n/en/server.json` (`en.json` and `messages.ts` are generated from it by `npm run gen`), and T12's
branch has no entry for the key T02d adds. Request T02d-7: T12, or the manager in the merge commit, adds after
`"api.bad_origin"`:

```json
  "api.not_implemented": "Not available yet: {route}.",
```

with exactly the argument `route`. The key (T02d's `message/api.rs` and `messageKeys.ts`) and this line must land in the
same merge, or the frontend tests fail for whichever of T02d and T12 is merged second.

### Interim files and merge steps (replace the list of the T02d entry)

The interim `crates/wfd-engine/src/lib.rs` now also declares `CancelToken` (`new`, `cancel`, `is_cancelled`; `Debug`,
`Clone`, `Default`), `Score::WORST` and `Debug` on `Score`, with the shapes of T02a's commit e9344cf (`cancel.rs`,
`ev/score.rs`, both re-exported at its root). Merge steps for the manager:

1. `crates/wfd-engine/src/lib.rs` and `crates/wfd-data/src/lib.rs`: take T02a's and T02b's files entirely.
2. `crates/wfd-opt/Cargo.toml`, in the merge that brings T02a and T02d together: `parallel = ["dep:rayon"]` becomes
   `parallel = ["dep:rayon", "wfd-engine/parallel"]`. The workspace declares `wfd-engine` with
   `default-features = false`, so without the line `wfd-opt` with default features builds the engine without rayon;
   `wfd-server` gets the engine's `parallel` through `wfd-opt`'s default features (T11 may declare it directly).
3. `frontend/src/i18n/en/server.json`: the line of T02d-7, unless T12 already has it.

Checked on a scratch tree (this commit's `wfd-opt` and `wfd-server` + T02a e9344cf + T02b 21775d2, steps 1-2):
`cargo test -p wfd-opt -p wfd-server` and `cargo clippy -p wfd-opt -p wfd-server --all-targets -- -D warnings` pass,
and `cargo tree -e features -i rayon` shows `wfd-engine` pulled in by `wfd-opt`'s `parallel`. The manager's
confirmation of the edits outside T02d's Owns line (the two interim files, `message/api.rs`, `messageKeys.ts`) is still
requested.

### Requests to the manager (work-breakdown.md §2.4), continued

Provisional choice for each: as implemented.

| # | Conflict | Provisional choice |
|---|---|---|
| T02d-4 | optimizer.md §1 `JobControl { pub cancel: AtomicBool, … }` vs engine.md §1 `Engine::mc(.., cancel: &CancelToken)` with `CancelToken(Arc<AtomicBool>)`, optimizer.md §7 step 3 (finalists' MC) and §9 (≤ 100 ms cancel, cancel never loses the best build) | `pub cancel: CancelToken`; reword optimizer.md §1 to `pub cancel: CancelToken /* engine.md §1, shared with Engine::mc */`. Affects T33, T34 |
| T02d-5 | optimizer.md §9 `Started { job: JobId, plan }`, but no input of `optimize` (§1) carries the job id, and no document says who fills it | `optimize` emits `job = ""` (`events::JOB_UNSET`) and the job's sink stamps the id (`events::stamp_job`); add that sentence to optimizer.md §9. Affects T33, T34 |
| T02d-6 | work-breakdown.md §8 gives `crates/wfd-opt/Cargo.toml` to no task after T02d, but T32's `benches/` need `[[bench]]` entries and T33's proptests a dev-dependency | T32 owns `crates/wfd-opt/Cargo.toml` (add it to its §8 row); T33 changes it through a CONTRACTS.md entry (T33 depends on T32). The `wfd-engine/parallel` line is merge step 2 above, done by the manager |
| T02d-7 | `api.not_implemented` (T02d) has no English entry in T12's `frontend/src/i18n/en/server.json` (I-8) | T12 or the manager adds `"api.not_implemented": "Not available yet: {route}."` in the same merge as the key (above). Affects T12 |

## 2026-11-27 · T03b · Rule tables (real data)

T03b adds the eleven rule tables of pipeline.md §6.1 it owns (`data/curated/rules/{mult_groups,slot_layout,
riven_traits,riven_formula,body_parts,special_dr,toggles,factions,categories,helminth,frames}.toml`) and their
acceptance test `crates/wfd-model/tests/rules_tables.rs` (auto-discovered; the crate's dev-dependency enables
`curated`, so no manifest change). Every file has file-level `sources`; every row cites its source (row `sources`,
`source`, or a comment where the type has no field).

### Interface change (backward compatible)

- `rules::ToggleDescriptor.default` gains `#[serde(default)]`: absent in a readable form = JSON `null`. Reason: TOML
  has no null, and 17 of the 43 toggles are off (null) by default. The compact (postcard) form is unchanged; TypeScript
  is unchanged (`gen-ts --check` passes); `data/curated/schema.json` regenerated with `cargo xtask gen-schema`
  (`default` no longer required). Doc comments of `default` and `field` state the conventions below. Affects T12, T30,
  T31 (readers of `ScenarioSchema.toggles`), T18 (emits `Rules.toggles`).

### Data conventions (for the consumers; no type change)

- Toggles (`toggles.toml`): `field` is the toggle's `TOGGLE_MAP` place: the ScenarioDoc path(s) as written there,
  `"buffs"` for T-13 … T-19, BuildDoc paths prefixed `build.`, optimizer-request paths prefixed `opt.`. `default` is the
  JSON the default document holds at that path (`ScenarioDoc::against(..)`, `Toggles::default()`), an object keyed by
  path for multi-path toggles (a missing key = null); exceptions T-23 (null: the enemy is the user's pick) and T-37
  (`"ally"`, the meaning of an absent caster on Roar). The test checks every default against the model. i18n keys
  follow frontend.md §8: `toggle.<id>.label`, `toggle.<id>.help`, `toggle.<id>.opt.<value>` (the mini fixture used
  `toggle.t01.label` and `opt.<value>`; T03 may align it). The `en.json` entries are T12's / T30's / T31's.
- Special DR (`special_dr.toml`): an enemy listed in several `[[enemy]]` rows gets the union of their `flags` and
  `immune`; any other field is set by at most one row (tested), so row order never matters. Rows of enemies without a
  module record (Kuva Liches, Sisters of Parvos, Sister Hounds, Technocyte Coda, Kuva Lich Thralls, Skittergirl) have
  `enemies = []` (data gap, 05 §4.1, OQ-526): T18 attaches them once base records exist. 05 §4.4 "ALL" is written as
  the full `StatusSet`. `[[dr]] orphix`: `dps_dr` points (X_dps, DR); between consecutive points X·(1 − DR) is linear
  in X and the last segment continues beyond the last point, which is exactly E-5.22 (tested at every band). T07
  interprets `dps_dr` this way. `[[dr]] attenuation_unknown` has `p_att` absent (flag only, 05 §15.1). Adaptation
  `params` keys: `g1` … `g4`, `extra_res`, `hit_cap_band{1,2,3}`, `band{1,2,3}_floor` (E-5.23).
- Not rows (rules or other owners): the `boss` caps COL 4 / BLA 4 and the `og_present` caps (state rules; T07/T18),
  Entropic and Guardian Eximus DR (Eximus kinds of T-23, not records; T07), part records of the 05 §4.3 hand rows,
  the Juggernaut per-part status immunity and the Scaldra `part_dr` (`overrides/enemies/`, T18), `eximus_capable` and
  `eximus_kinds` from `W:Eximus/Compatibilities` (T18).
- Multiplier groups (`mult_groups.toml`): `target_vuln` groups have `dot = "none"` (V is applied to every tick at tick
  time and "never enters ... the DoT seed", 05 §13); the overguard-only `fortifier` is `none` (M_OG,p travels with the
  proc, 03 §9.4); Sonar and Detect Vulnerability are `spot` with `dot = "inherit"` (D-095). The mini fixture's
  `molecular_prime` and `custom_vuln` groups say `inherit` (T03). Engine-computed factors (combo, sniper combo, beam
  ramp, Peacemaker ramp, falloff) are not groups.
- Slot layouts (`slot_layout.toml`): one layout per `EquipmentClass`; `element_order` 0-7 / 8 / 9 per CONTRACTS.md
  T01d review fix 2 (every `arcane<n>` and `inc<t>` slot is 9); `exalted_ranged.arcane0` has no `arcane_family` (the
  family is the weapon's slot class, 09 E-9.30); the warframe layout has `aura1`, usable only with `aura_slots = 2`
  (`frames.toml`: Jade).
- Rivens (`riven_traits.toml`): "Damage / Melee Damage" and "Fire Rate / Attack Speed" are two traits each (sign rule
  and bucket differ; same inspiration key `base` / `speed`). Ammo Efficiency and Chance to Gain Combo Count have b < 0;
  the typed value's conversion to the bucket value (04 §8.2) belongs to the riven input converter (T04/T13), noted on
  their templates. `pe_tag` values are the Public Export tags (`WeaponWeakpointCriticalChance`; domain-model.md §16.6
  shows `WeaponWeakPointCritChanceMod`, a stale example for T41).
- Helminth (`helminth.toml`): host buffs are `wfd:buff/<slug>` (`vex_armor`, `resupply`, `eclipse`, `amp`,
  `silken_stride`, `roar`, `rippers_wail`, `demonium`, `xatas_whisper`); the buff curation task uses these slugs or
  updates the table. Frames (`frames.toml`): Jade `aura_slots = 2`; 53 Prime/Umbra `variant_of` rows from WFCD.

### Requests to the manager (spec conflicts, work-breakdown.md §2.4; provisional choice applied)

| Id | Conflict | Provisional choice |
|---|---|---|
| T03b-R1 | 04 §5.7 row "Custom `dmgVulnerability` (T-26)" gives layer mask `HP`; 05 §13 (stage owner) says the custom stat is "multiplicative on every layer and type". | 05 §13 (and CONTRACTS.md C-14): `custom_vuln` on OG, SH, HP. 04 §5.7 should be aligned. |
| T03b-R2 | Kitguns, zaws and archguns have two weapon arcane slots; 01 E-1.8 gives every arcane slot position 9, sub-index 0, so two arcanes with combining elements would tie. | Both slots `element_order = 9`; no known second-slot arcane carries a combining element (UNVERIFIED). |
| T03b-R3 | 05 §4.5 last row lists "Protea" and "Coda Duets" among the U40 attenuation-unknown enemies; no module record resolves "Protea" unambiguously (Commandeered Protea Prime, Protea Specter) and "Coda Duets" has none. | Left out of the `attenuation_unknown` row (named in its comment). |
| T03b-R4 | 05 §4.4 Viral list names "Demolisher Leaping Thrasher"; the module record is `infestation:Demolisher Thrasher`. | Mapped to `infestation:Demolisher Thrasher` (same unit; W:Damage/Viral_Damage names "Demolisher Boiler/Thrasher"). |

### T03b review fixes (2026-11-27)

Interface changes, all backward compatible (new optional field, new enum variant, new flag bit, new function, doc
comments); `gen-ts` and `gen-schema` regenerated (`ControlType.ts`, `EnemyDetail.ts`, `ToggleSchema.ts`,
`data/curated/schema.json`). No existing readable or compact value changes meaning.

| Change | Reason | Affects |
|---|---|---|
| `rules::SpecialDrDef::dps_multiplier(x) -> Option<f64>` (new function) and the `dps_dr` doc: the points are read **only** through it; the effective DPS X·(1 − DR) is linear between points, the last segment continues, M = g(X)/X. | A reader that interpolates DR linearly gets M wrong inside every E-5.22 band and negative at high X (review). One reader in the model removes the ambiguity; the test checks E-5.22 through it. | T07 (calls it), T18 (emits `dps_dr`) |
| `rules::DotInheritance` / `MultGroupDef.dot` docs: `dot` is DoT-**seed** inheritance only; `TargetVuln` groups are `none` and still multiply every tick at tick time (05 §13, CD-05). | `None` had no doc and could be read as "V does not reach ticks". | T07, T13, T14 |
| `rules::ControlType::Custom` (new variant) + docs of every kind and of `ToggleDescriptor.field` / `api::schema::ToggleSchema.field`: generic kinds write a value of their shape at one path; `custom` toggles have a structured value (object, list, several paths, buff caster) and a component of their own (frontend.md §4), `min`/`max`/`step`/`options` describing the main scalar input. A `select` with a `null` default is optional (`null` = off, T-34). | Several toggles' controls did not match the value at `field` (T-05 `{mode, n?}`, T-08 `{rank?}`, T-09 `{start_combo}`, T-24 `{element, v10}`, T-26 `{}`, T-41 `[]`, T-43 `{}`, multi-path T-29/T-30/T-32/T-33/T-35/T-38, option-less selects T-22/T-23/T-25, T-37 caster), so a schema-driven panel could not write them generically. `custom` = T-05, T-08, T-09, T-22 … T-26, T-29, T-30, T-32, T-33, T-35, T-37, T-38, T-41, T-43 (tested). | T12, T30, T31 (OptionsPanel switch on `kind`), T34 (schema route) |
| `rules::Attenuation.mdps_frac: Option<f64>` (new optional field, `#[serde(default)]`). | 05 §15.2: "Documented fractions (Hemocyte 0.20, Eidolons 1.00) are stored as data for a later model"; no stage reads it. | T07 (ignores it), T18 |
| `EnemyFlags::ABILITY_DURATION_QUARTER` (bit 22, readable `ability_duration_quarter`). | 05 §13.1: the Hounds' 1/4 ability duration "is a flag only"; set on the Sister Hounds data-gap row. No stage reads it. | T07, T18, frontend flag labels |
| `curated::CategoriesFile.stance_tag_rename` (new optional map). | `[stance_tag]` mixed two relations (class → tag and the EC-09-21 tag renames), told apart only by key case. The renames moved to `[stance_tag_rename]`. | T04 (legality), T18 |

Data changes (T03b-owned files): T-20 control `percent` (frontend.md §6 row 20 detail); the toggles header states the
T-19 exception (a bool, default `false`) next to the null-default buff values, and the test checks buff defaults;
Technocyte Coda row `special_dr = "attenuation_unknown"` (05 §4.1 adversary, §4.5 last row "Adversaries"); Hemocyte
and Eidolon `mdps_frac`; Hounds flag. Tests added: per-class slot sets and arcane families (E-9.2 table, E-9.30),
weakness and scaling per faction (01 Table 4.10-A, 05 §6.1), the full 04 §8.3 coefficient table (spliced traits
included), generic-control shapes, stance-tag tables, adversary attenuation.

Requests:

| Id | Request | Provisional state |
|---|---|---|
| T03b-R5 | server-api.md §5.6 (`ScenarioSchema.toggles`) still says `field: string /* path in ScenarioDoc */` and lists five control kinds. Update it to the `ToggleDescriptor.field` conventions (CONTRACTS.md T03b) and the `custom` kind (manager; the docs are not T03b's). The widened `field` meaning was recorded by T03b as a data convention without manager approval; the reviewer asks for that approval. | Code, data and generated TS follow this entry; `api/tests/shapes.rs` lists `ControlSchema.kind` in `TYPE_DIFFERENCES` until server-api.md has `custom` (the entry then fails as no longer needed and is removed). |
| T03b-R6 (to T03) | The mini fixture gives `molecular_prime` and `custom_vuln` `dot = "inherit"`; the real table and 05 §13 give `none` for every `target_vuln` group (seed inheritance only; ticks get V at tick time either way). Align the fixture so T07/T13 tests see the real value; also its toggles: T-20 `percent` (fixture: `number`), T-09 and T-24 `custom` (fixture: `optional_number`, `number`), T-25 `custom` with the multi-path field (fixture: `select`, `build.variant.kitgun`). | Fixture unchanged (T03 owns it). |

## 2026-11-27 · T03c · Melee hand tables (one additive model field)

T03c adds `data/curated/rules/melee/{heavy_class,heavy_kappa,attack_triggers,stance_co,finishers,combo_specials}.toml`
(07 §4.4 tables 9-A to 9-E and the combo specials) and the acceptance test `crates/wfd-model/tests/melee_tables.rs`
(auto-discovered test target, no manifest change).

### Model change (additive)

- `FinisherRow.weapons: Vec<UniqueName>` (`#[serde(default)]`, empty = every weapon of `class`). Reason: table 9-E
  (`W:Finisher` §All Finishers Multiplier Comparison, 07 §9.11) lists two exalted weapons by name, Exalted Blade and
  Valkyr Talons ("Valkyr Talons ground 54× (10× × 5 + 4×)" is one of 07 §9.11's examples). Both have the class
  `ExaltedWeapon`, so `class` alone cannot tell their rows apart. Same shape as `MeleeTriggerRow.weapons`. TOML and
  JSON without the field read as before; the postcard layout of `MeleeRules` gains the field (no bundle has been
  built, `BUNDLE_SCHEMA_VERSION` stays 1, as ruled for T01d). `data/curated/schema.json` regenerated (`gen-schema`);
  `gen-ts` output unchanged (`FinisherRow` is not exported to TypeScript). The struct literal in the T01a test
  `crates/wfd-model/tests/documents.rs` gains `weapons: vec![]` (forced by the field). Affects T08b (finisher mode
  T-34 picks the weapon's row before the class row), T18 (copies the field into the bundle).

### Data choices the readers of these tables need (spec conflicts and gaps, work-breakdown.md §2.4)

- **9-A Bayonet has no row.** 07 table 9-A lists Bayonet with "–" for both heavies and the wind-up, and
  `HeavyClassRow.total: [Option<f64>; 2]` cannot hold `None` in TOML (no null; the field has no default). The row is
  omitted, which E-7.40 rule 2 treats identically (σ_h = 1 for a class without a row; TV-07-21 "no 9-A row"). If a
  later task needs the explicit row, `total` needs `#[serde(default)]` (request for the manager, not done).
- **9-A breakdowns** exist only where `W:Melee` gives a hit split in parentheses; "5× Bleed" without a split has no
  breakdown (its Bleed is in the row source). The Dagger heavy 1 Knockback is a `cc` name, not a proc. Note for T03:
  `data/fixtures/mini/rules.json` encodes that Knockback as an `IMP` proc; E-7.40 rule 2 keeps only Bleed procs.
- **9-D exalted rows.** The six exalted stances have class `exalted_weapon` and `first_of_class = false`; E-7.21 reads
  each one's shared columns (Slide, Aerial, …) from its own row ("exalted stances: their own row"), so T08b must not
  look up a class-first row for `ExaltedWeapon`. Blank cells have no entry (E-7.21: 1.0); the mini fixture writes 1.0.
- **9-C beyond the rows of the 07 §9.7 table**, both from 07 E-7.43: the Exalted Blade slide waves (`trigger =
  "slide"`, one `Light Waves` per slide strike, Decision of E-7.43) and the Exalted Blade heavy waves (`Heavy Waves`,
  `fixed = 2`, `heavy_combo = false` because the waves take no M_h, `heavy_bonus = true` for the `heavy` flag). Counts
  `hits` mean one attack per strike of the triggering entry (E-7.0 step 6, E-7.45); `combo_ranged` rows carry no
  `input` (every Ranged entry of the combo). Not mapped, as 07 §9.7 says: Incarnon/conditional attacks, the four
  unmapped Ranged entries (OQ-727) and the Ranged entries of the stanceless Gunblade Finisher (finishers use 9-E).
- **Combo specials: no D0_cb override.** Xoris has no `ComboDur`, which `MeleeData.combo_dur = None` already encodes as
  no expiry; `ComboSpecials.combo_dur` is a plain `f64`, so an infinite override would not survive the JSON form
  (serde_json writes ∞ as `null`, which reads back as "no override"). If an infinite override is ever needed it needs
  `serde_util::ext_f64::option` on that field.
- **9-E page inconsistencies kept as written** (flagged UNVERIFIED in the row sources): Sparring back finisher split
  1.6× + 5.4× under an 8× total; Assault Saw universal 1×. The page has no Dual Nikanas row (no row here). Exalted
  Blade's row conflicts with its ability page (ground 400 %, prompted 3200 %, 07 OQ-721).
- uniqueNames come from the Public Export; the wiki module's `InternalName` of Quassus Prime
  (`…/TnBrokenFramePrimeWarfanWeapon`) differs from PE and WFCD (`…/PrimeQuassus/PrimeQuassusWeapon`), which T05/T18
  should report as a data warning.

## 2026-11-27 · T03c · Review fixes

- **9-C Forward Block.** D:Stances has `Ranged` entries in the Forward Block combo of every gunblade table (Gunblade
  L5346, L5348; High Noon L5817, L5823; Bullet Dance L1310, L1319), of Exalted Blade (L3914-3932) and of Serene Storm
  (L8557-8569); 07 §9.7 ("Ranged entries"), E-7.43 and E-7.45 cover them. `attack_triggers.toml` now has
  `combo_ranged = { combo = "forward_block" }` rows for the five gunblades, Exalted Blade (and Prime, Umbra) and Desert
  Wind (and Prime); the Forward rows' source ranges no longer include the Forward Block lines. Affects T08b, T18: a
  forward-block loop (T-30) of these weapons now has shots or waves.
- **Completeness tests.** `melee_tables.rs` checks that 9-C is exactly the trigger map written out from 07 table 9-C,
  E-7.43, E-7.45 and the D:Stances `Ranged` listing (both directions). Where the gitignored cache exists
  (`research/external`, or the directory named by the new test-only variable `WFD_EXTERNAL_DIR`), it also derives the
  map from the cached `Stances_data.lua` (every `Ranged` entry is a 9-C row or a listed exclusion: the four OQ-727
  entries, the Gunblade Finisher, the Glaive Heavy) and compares 9-D and 9-E cell by cell with the cached
  `W:Condition_Overload_(Mechanic)` and `W:Finisher` pages. Without the cache those three tests print a note and pass.
- **`wave` scaling on a heavy trigger.** The `Heavy Waves` row and the file notes now state that `scaling = "wave"` on a
  `heavy` trigger means the E-7.20b base B'_t = H_j·(Bw_t + V_t) + X_t with H_j of the Sword heavy h (E-7.40 rule 2),
  and on a `combo_ranged` or `slide` trigger the E-7.20 base with S_j (E-7.43). Request to T01a (owner of
  `weapon.rs`): the doc comment of `TriggerScaling::Wave` ("Normal Attack × S_j") describes only the light waves; it
  could say "light waves: Normal Attack × S_j (E-7.20); heavy waves (heavy trigger): E-7.20b with H_j". No shape change
  is needed: T08b tells the two apart by the trigger.
- **Notes.** `attack_triggers.toml` names the Glaive Heavy "Falling Star" Ranged entries (Stances_data.lua L5000-5002)
  as covered by 07 §9.4, with no 9-C row. `stance_co.toml` no longer says the first row "alone" fills the shared
  columns: Four Riders (L588) and Blind Justice (L644) repeat Slide 100 %, the value of their class's first row, and
  E-7.21 ignores those cells; the test now allows exactly those two.

Requests to the manager (not done by T03c):

| # | Item | Request |
|---|---|---|
| T03c-1 | 07 §7.6 L873-874 says the shared columns "are filled only on the first row of each class" | Reword: the first row's shared cells are authoritative; Four Riders and Blind Justice repeat Slide 100 % (same value, no effect on E-7.21). Spec text only. |
| T03c-2 | 9-A Bayonet row (07 table 9-A: "–" for both heavies and the wind-up) | Either amend 07 table 9-A / §4.4 to say a class without a row has σ = 1 (current data, E-7.40 rule 2), or approve `#[serde(default)]` on `HeavyClassRow.total` (additive, T01a) so T03c can author a Bayonet row with no totals. |
| T03c-3 | `FinisherRow.weapons` changes the postcard layout of `MeleeRules` with `BUNDLE_SCHEMA_VERSION` still 1 | Confirm that the T01d ruling (no bundle built yet, version stays 1) covers this change, and record it in manager-log.md. |

## 2026-11-27 · T03 · Review fixes (fix run; no model type changed)

The fix run of T03 for the 15 review issues of `docs/project/open-items.md` §3 and the T03 items of "T01d → Review
fixes (second pass) → Left for other owners". Files: `data/fixtures/**` and `crates/wfd-model/tests/fixtures.rs` (T03's
per the 2026-11-27 ruling) and this entry. No `wfd-model` type changed.

### Format contract: extension files `data/fixtures/mini/extra/<task>.json` (issue 9; affects T04, T18 and every task that adds fixture data)

- Top-level keys: `weapons`, `items`, `enemies`, `sets`, `frames`, `combo_tables`, `stances` (record lists, appended
  after the base files and after earlier extension files, in file-name order; dense ids continue the sequence),
  `names` (added; an existing key is an error), `stable_keys` (appended; duplicates are errors), and the new
  **`rules`** and **`modular`**: partial readable JSON of `Rules` and `ModularTables`, deep-merged into the base.
- Deep merge: objects merge key by key, arrays are concatenated (base first), a key absent or `null` in the base takes
  the extension's value, every other collision (a scalar, an existing map key such as a `game_constants` entry) is an
  error. An extension adds rows and keys and never overrides one; list tables and the list fields of `melee`,
  `body_parts`, `helminth` and `modular` append, `game_constants` gains keys, scalars and the fixed-size `status`
  table cannot change. Appended rows that carry dense ids (`Faction.id`, `TagDef.id`, `CategoryDef.bit`) continue the
  base sequence. The merged result must deserialize into the model types.
- Reference implementation: `apply_extra` / `deep_merge` in `crates/wfd-model/tests/fixtures.rs` (test
  `extension_files_merge_by_the_documented_rule`); prose in `data/fixtures/README.md` "Extension files". T04's
  `wfd-data` loader (`WFD_DATA_DIR`) and T18's emitter implement the same rule, or record a different one here and
  update the test loader with it.

### Other layout rules the fixture now states (affect T04, T18)

- Every record list is sorted by uniqueName, including the five lists of `modular.json` (`ChamberGrip.grip` indexes
  the sorted `grips`); `stable_keys.json` is sorted by key (pipeline.md §8.1; test `record_files_are_sorted`).
- `IncarnonDef.tiers[t − 1]` lists every perk of evolution t in the page's order, so `tiers[t − 1][i]` is the item
  with `ItemKind::IncarnonPerk { tier: t, index: i }` and `SlotContent::Perk.index` indexes that list (the Furis
  fixture listed only its own perks, which made `inc3`/`inc4` index 1 point past the end; issue 2). The id test checks
  the invariant and the scenario test checks every slot against its layout and every perk index against its tier.
- A toggle descriptor's `field` is the `TOGGLE_MAP` path list, `build.`-prefixed for build fields (T-25:
  `build.variant.kitgun|build.variant.zaw|build.slots.content.item.params`). For T03b.

### Requests to the manager (work-breakdown.md §2.4: the spec wins; provisional choice in the fixture)

| # | Conflict | Spec | Provisional choice |
|---|---|---|---|
| C-37 | DSL gap: Melee Doughty cannot be written as 02 E-2.5a. The DSL has no resolved stat for the unquantized modded Puncture share times the weapon-side SC (`ResolvedStat::ScOf(PUN)` is SC·w_PUN of E-9, final SC incl. target-side terms), no `round1` and no cap 50 in `ResolvedCurve`, and no scope "the Puncture-bearing part of an attack" (U38.6). domain-model.md §16.13 still shows the old `cd_rel` × floor(SC_PUN / 0.10) form (stale, for T41). | 02 E-2.5a, 02 §4.3 ΣCD_abs (OQ-209); 04 §5.4 row (b_r = 0.5 + 0.1·rank); TV-02-14, TV-04-22 | fixture item `draft`: `stat = "cd_abs"`, value `{ max = 10, rank = { table = [5, 6, 7, 8, 9, 10] } }` (10·b_r), `per = [{ resolved = { stat = "sc_of.PUN", curve = { pow = { scale = 1, exp = 1 } } } }]`, note naming the gaps. A fix needs a model addition (a resolved stat or a dedicated mechanic, e.g. `MechanicKind` "doughty"); owner T01a / T19, affects T06, T13, T20-T29. |
| C-38 | Theorem Demulcent has "no default type, so an entry without one adds nothing" (04 §5.5), but a choice `ParamSpec` needs a default value; and one entry holds one Residual element while the arcane keeps separate stacks per element. | 04 §5.5 row; 01 §4.10.1 position 10; TV-01-38 | fixture item `draft`, param `element` (HEA/COL/ELE/TOX) default `TOX` (TV-01-38's case), `order = "warframe_arcane"`; several zones need several entries. A "no default" choice (or a per-element stack set) is a model question for T01a / T19. |
| C-39 | domain-model.md §17 lists two encodings with no sourced catalogue member: `DotOnly` (V_sd is the `dot_vuln` slot, Mecha/Vauban second dips are `dot = "twice"` G groups) and `scope.hit.outcome` (no user since D-410); its "Hit-outcome gate" fixture text ("the fixture item still has the gate form") is stale now that Laetum has the `on_plain_hit` form. | 03 §9.4; 04 §5.12, D-410 | the coverage test (`every_coverage_encoding_is_exercised`) names these two (and `assemble`, an engine function) as the only non-data tokens; `mini/COVERAGE.md` explains them. §17 wording: T41. |

### Data choices for the owners of the real tables

- T03b: `sonar` group `dot = "inherit"` (D-095); new group `slam` (stage G, `dot = "inherit"`; 04 §3.2 Slam Damage,
  07 §7.4 M_slam) for Nira's set (+1.50 per piece, 04 §9); `element_order = 9` on `arcane0` and `inc<t>` (done in
  the fixture layouts); fixture descriptors for T-06, T-07, T-30, T-38 (one control each, simplified).
- T03c: table 9-A Machete row (6× / 5×, breakdown 150 % Bleed + 3 × 150 %), used by the fixture's Machete heavy
  (σ_1 = 1.2, TV-07-10).
- T20-T29: Sacrificial Steel and Pressure carry only their melee part (the Sentient part is UNVERIFIED, 04 §5.13,
  OQ-415) and are `draft`; Stormburst and Headcracker are `draft` (stack timer UNVERIFIED); Executioner's Fortune is
  `unmodelled` (instant reload). Magus Accelerant is `stacks = { max = 1, unbounded = true }` (ruling C-4).

## 2026-11-27 · T03 · Second review fixes (fix run 2; no model type changed)

Files: `data/fixtures/**`, `crates/wfd-model/tests/fixtures.rs` and this entry. Where an item changes a rule of the
entry above, this entry wins.

### Format contract: extension files (amends "Deep merge" above; affects T04, T18 and every task that adds fixture data)

- Only keyed list tables and citation lists (`…sources`) append. Every other list (the fixed-size `status` table, the
  `co_default` `flags` / `off_with` lists) is an error. After the merge no two rows of a keyed list share a key, so a
  second row for an existing key is an error, not an override. Keys: `factions` `id` and `slug`; `scaling` `name`;
  `mult_groups`, `special_dr`, `riven_traits`, `toggles` `id`; `slot_layouts` `class`; `body_parts.faction_heads`
  each faction; `riven_formula.layouts` (`positives`, `negatives`); `melee.heavy_class`, `melee.finishers` `class`;
  `melee.stance_co` (`stance`, `class`); `melee.attack_triggers` (`weapons`, `trigger`, `attack`, `attack_idx`);
  `melee.heavy_kappa`, `melee.combo_specials`, `helminth.restricted` the uniqueName; `helminth.hosts` `frame`;
  `categories` `bit` and `name`; `tags` `id` and `name`; the five `modular` lists `unique_name` and `key`.
  Reference: `LIST_KEYS`, `check_list_keys`, `deep_merge` in `tests/fixtures.rs`; table in `data/fixtures/README.md`
  "Extension files" rule 3. The test now appends new keys and asserts that a duplicate of each keyed list is
  rejected. For T03b/T03c: the real tables should satisfy the same keys (the `attack_triggers` key is the fixture's
  choice; T03c records a different one here if 07 §9.7 needs it).
- New rule 5: `manifest.coverage` is derived (count per `ItemKind::slug()` per `EffectStatus`); a loader adds an
  extension's items to it. Test `manifest_coverage_counts_the_items`.

### Data

- `manifest.json`: `coverage` recomputed from the item files (126 items; it still held the counts of e3a0049),
  `spec_rev` and the spec source stamp `49c7dd3` (the 2026-11-27 spec update the records follow: D-067 amended,
  ruling C-4), `data_version` `fixture-mini.2`, `created_at` 2026-11-27. The new test checks coverage against the
  items and the spec stamp against `spec_rev`.
- Haven Foray (`wfd:perk/furis/haven_foray`) gains its second line, `incarnon_flat` +30 under
  `when = { trigger = "while_overshields" }` (class (c), 04 §5.13 "Conditional Incarnon flat perks";
  W:Furis_Incarnon_Genesis L50-55, L129), scope `form = normal`, adding to X. The Furis scenario (`all_max`) now
  includes it. For T41: the domain-model.md §16.10 example shows only the unconditional +X line.
- `rules.json`: descriptors for T-33 (`toggles.strength_mode|toggles.ability_duration|buffs.caster`, select
  `manual`/`derive`) and T-37 (`buffs.caster`, select `self`/`ally`, default `ally`), 00 §6.1. The Gorgon scenario's
  ally Roar (`wfd:buff/ally_roar`, not the T-13 buff) at Strength 2.0 is T-33; the toggle test now checks buff
  casters too. For T03b: fixture simplifications as for T-30 / T-38.

### Tools (`data/fixtures/tools/`)

The scripts that write and audit the fixture are committed: `fixture_io.py` (load/save, recomputes coverage),
`coverage.py`, `lua_table.py` + `stance_e70.py` (07 E-7.0 with `addSharedCombos`; an unquoted Lua name is nil, as
07 §4.1 requires for Blind Justice Forward Block input 3), `check_combo_tables.py` (recomputes all seven combo
tables and their names from the cached Module:Stances/data and reports differences; all seven match), and
`history/` (the data edits of both fix runs; the first reproduces d0b7dd0's JSON from e3a0049 apart from the stale
coverage). T18's emitter may reuse the E-7.0 converter as a cross-check.

## 2026-11-27 · T12 · Frontend foundation (initial contract)

T12 creates `frontend/` (everything except the feature folders of T30, T31, T35) and the root file
`playwright.config.mjs`. No Rust type, generated file or document changed. Items below are the interfaces later
frontend tasks (T30, T31, T35, T38) and the server (T11, T34) build on, and where the code differs from frontend.md.

### Dependencies (work-breakdown.md §2.1)

- `frontend/package.json` pins the frontend.md §1 versions exactly (TypeScript 6.0.3, typescript-eslint 8.74.0,
  ESLint 10.15.0, eslint-plugin-formatjs 8.1.4, vite 8.3.8, react-intl 12.2.1, @formatjs/cli 6.23.0); for the rows
  that name a line (`react 19.3`, `zustand 5.1` …) the pin is the newest patch of that line published by 2026-11-23
  (react/react-dom 19.3.1, react-aria-components 1.22.1, tailwindcss/@tailwindcss/vite 4.3.5, zustand 5.1.0, immer
  11.2.10, @tanstack/react-query 5.108.4, @tanstack/react-router 1.170.46, recharts 3.11.1, @tanstack/react-virtual
  3.14.28, fuse.js 7.5.0, @vitejs/plugin-react 6.3.0, vitest 5.1.1, @testing-library/react 16.3.3, msw 3.0.7,
  @playwright/test 1.65.1, @axe-core/playwright 4.14.0, @fontsource-variable/{inter,jetbrains-mono} 5.3.0).
- Additions the table does not list, needed by the listed tools: `@eslint/js` 10.0.1 and `globals` 17.14.0 (ESLint flat
  config), `eslint-plugin-react-hooks` 7.1.1 (the Lint row names it without a version), `@testing-library/dom` 10.4.2
  (peer of Testing Library), `@testing-library/user-event` 14.6.13, `jsdom` 31.0.1 (Vitest environment),
  `@types/react` / `@types/react-dom` 19.3.0, `@types/node` 22.20.5.
- `package-lock.json` was written by npm 11.6.2 (`npx npm@11.6.2 install`): the container's npm 10.9.9 crashes in
  arborist (`Cannot read properties of null (reading 'edgesOut')`) while resolving vitest's optional peers. `npm ci`
  with npm 10.9.9 installs from the lockfile without error. Regenerate the lockfile with npm ≥ 11.

### Root file `playwright.config.mjs` (created by T12; owner pending request C-40)

`npx --prefix frontend playwright test …` (T12 acceptance, `cargo xtask ci`) runs in the repository root, where
Playwright looks for its configuration; the root file re-exports `frontend/playwright.config.ts` (an ES module, so the
TypeScript config loads as ESM). Every path in the real config is resolved from `frontend/`. The file lies outside
T12's `frontend/` ownership: request C-40 (below) asks the manager to assign it.

### Playwright targets (for T11, T34, T38)

- `WFD_E2E_TARGET=server`: the webServer runs `${WFD_BIN:-target/release/warframe-dps} --no-browser --port 0
  --data-dir frontend/test-results/server-data [--bundle $WFD_E2E_BUNDLE]` with environment `WFD_IMAGES_FETCH=false`
  (`images.fetch = false`, through the `WFD_*` layer of server-api.md §12.1) and `WFD_OPEN_BROWSER=false`, and waits
  for the startup line of server-api.md §1.2 step 5, capturing the port from `http://127.0.0.1:<port>/` into
  `WFD_PORT` (tests read it through `frontend/e2e/fixtures.ts`). **T11**: make these two variable names and the
  `--data-dir` flag work, or record the names you chose here (T12 or T38 then updates `frontend/playwright.config.ts`).
- Default (`mock`), used until the server exists: `vite --mode mock` with MSW in the browser, on 127.0.0.1 at
  `WFD_MOCK_PORT` or else a port in 5200-5999 derived from the checkout's path (parallel worktrees do not collide).
  An already running server is reused only with `WFD_E2E_REUSE=1`; otherwise a taken port fails the run
  (`--strictPort`) instead of testing another checkout's code.
- Browser: @playwright/test 1.65.1 expects Chromium revision 1255; when it is not installed the config launches
  `WFD_CHROMIUM` or `/opt/pw-browsers/chromium` (revision 1243 in this container). Runs pass `--trace off`.
- `frontend/e2e/fixtures.ts` exports `test`, `expect` and `expectAxeClean(page, context)` (WCAG 2.2 A/AA tags, fails on
  serious or critical violations); later specs import from it.

### Feature registry (`frontend/src/features/registry.ts`)

The shell finds feature modules by file name, so feature tasks never edit shell files. Each module exports a
component with the file's name: `loadout/LoadoutPane.tsx` (`LoadoutPane`), `results/ResultsPane.tsx`
(`ResultsPane`), `target/TargetPane.tsx` (`TargetPane`) (eager); `optimizer/OptimizerPage.tsx`,
`data/DataPage.tsx`, `about/AboutPage.tsx` (lazy routes, no props); `share/ShareDialog.tsx`,
`share/ImportDialog.tsx` (lazy, props `DialogSlotProps { isOpen, onOpenChange }`, opened by the top bar). A missing
module shows a placeholder or a disabled button.

### State, API and i18n interfaces

- Store (`state/store.ts`, `useAppStore`, `createAppStore` for tests): `doc: CalcInput`, `ready`, `ui: UiState`,
  `baseline`, `canUndo`/`canRedo`, `bootDecode`, and the actions `replaceDoc`, `edit(label, recipe, coalesceKey?)`,
  `setWeapon(key, keep?) → { dropped }` (always clears `inc2`-`inc5` and `arcane1`, variant picks, weapon-item
  settings, `melee_plans`, `pellet_hit`; every other slot, the stance included, stays when `keep(entry)` is true
  (default: keep all); the stance combo stays only with a kept stance; the caller passes the legality predicate from
  `/api/candidates` and shows the undoable toast, T30; frontend.md §5), `setBootDecode`, `placeItem`, `moveItem` (swaps), `removeItem`, `setItemRank`, `setItemParam`, `setRiven`,
  `setVariant`, `setWeaponItem`, `setStanceCombo`, `setWarframe`, `setToggle(path, value)`, `setEnemy`, `setBuff`,
  `setBuffCaster`, `setCustom`, `resetCustom`, `setConditionsMode`, `setOverride`, `setEval`, `undo`, `redo`,
  `clearHistory`, `pinBaseline(report)`, `setBaselineReport`, `clearBaseline`, `setUi`, `setChartMode`,
  `togglePanel`, `reroll`. History: 200 steps, same-key edits within 800 ms coalesce.
- Boot decode (frontend.md §9): `useBoot` (shell) decodes the `?b=` code or the stored last build and records the
  result in the store as `bootDecode: BootDecode | null` (`{ code, report?, error?, issues? }`; `error` set when the
  decode failed and a new build was started). The shell's `BootNotice` shows a failure (role `alert`) or a report
  with entries (`reportHasEntries`; role `status`) above the panes with a Dismiss button; dismissing calls
  `setBootDecode(null)`. **T30**: the share/import feature may read `bootDecode` to show the full report in its own
  UI and dismiss it the same way.
- Prefs (`state/prefs.ts`): `loadPrefs` type-checks every field (theme, density, locale, `lastBuild` must be a
  string starting with `wfd1-`, prohibited entries, collapsed) and falls back to the default per field.
- Schema paths (`state/paths.ts`): a `ToggleSchema.field` starting with `build.` is relative to the `CalcInput`, any
  other path to its `scenario` (the mini fixture uses `eval.window_s`, `conditions.mode`, `toggles.*`,
  `build.variant.progenitor`). The generic control (`schema/SchemaControl.tsx`) binds bool, number, percent, select
  and optional-number toggles; `toggles.heavy` and `toggles.stealth` hold `{ start_combo }` / `{ rank }` objects
  (`NUMBER_MEMBER`). Schema-driven object toggles use the server default: switching one on writes `{}` (T-09 start
  combo 12, T-08 the weapon's maximum rank; spec 00 §6.1, C-15), an object without its member reads as on with an
  empty number field showing "Default", and clearing the number writes `{}` again; `buffs` and `build.variant.*` fields are left to the target and loadout features.
- API (`api/client.ts` `api.*`, one function per route of server-api.md §3; errors are `ApiError { status, msg:
  Message, issues }`); hooks in `api/queries.ts` (`useMeta`, `useCatalog`, `useSchema`, `useWeaponDetail`,
  `useItemDetail`, `useEnemyDetail`, `useCandidates`, `useCalcEv`, `useCalcMc`, `useTimeline`, `useExplain`, the
  build-code, optimizer and data mutations). `useCandidates(doc, slot, query?, { stat?, debounceMs? })` has the
  frontend.md §5 signature and builds the `CandidatesRequest`; `useCandidatesRequest(req)` takes a prebuilt one; `api/seed.ts` (`drawSeed`, `buildMcRequest`: a fresh 53-bit seed in
  `want.mc.seed` per MC request when `eval.seed = "auto"`, nothing for a fixed seed); `api/sse.ts`
  (`openOptimizerEvents`, `openDataEvents`: fetch-based, `Last-Event-ID` sent on every reconnect and on a resumed
  open; a connection counts as successful only once it delivers an event; it gives up after `maxAttempts` (20)
  consecutive failures or `maxEmptyEnds` (3) consecutive clean ends without an event: the server closes a stream
  only after a terminal event, so an empty clean end means the job finished at or before the resume id). `features/shell/useCalcSession.ts` runs the EV and MC queries of the store document; the results feature
  calls the same hook (same query keys).
- i18n: feature messages live in `src/i18n/en/<feature>.json` (flat `id → ICU message`, ids prefixed by the feature
  name, `loadout.modGrid.empty`); `scripts/gen-i18n.mjs` merges them into `src/i18n/en.json` and the `MessageId`
  union `src/i18n/messages.ts`, both **generated and gitignored** (the `pre*` npm scripts run it), so parallel feature
  tasks never conflict on them; a duplicate id fails the merge. `en/server.json` (T12) holds an English message for
  every `MESSAGE_KEYS` key with exactly its declared arguments (Vitest `i18n/messages.test.ts`); the Rust I-8 test
  should read `src/i18n/en/*.json`. `en/schema.json` holds the curated label keys the mini fixture uses
  (`toggle.tNN.label|help` for T-01 … T-43, `opt.*`, `view.*`, `condclass.*`); data-driven ids render through
  `formatDynamic`, which falls back to the id. **T41**: `doc-check --strict` should treat `frontend/src/i18n/en.json`
  and `messages.ts` (named in frontend.md §2) as generated paths.
- Mocks: `src/mocks/handlers.ts` answers every route from a digest of `data/fixtures/mini` generated by
  `scripts/gen-mocks.mjs` (gitignored `src/mocks/fixture.generated.json`); calculation numbers are synthetic
  placeholders, not engine values. Feature tasks add handlers in `src/mocks/extra/<task>.ts` (export `handlers`),
  which take precedence. Mock share codes are `wfd1-mock-<base64url JSON>`.

### Differences from frontend.md (spec alignment, work-breakdown.md §2.4; for the manager / T41)

| # | Item | frontend.md | Implemented |
|---|---|---|---|
| F-1 | `--text-3` | §10 table: #7a8699 dark, #5f6b7d light, "all ≥ 4.5:1 on their surface" | the table's values give 4.23 and 3.71 (dark, on `--surface-2` / `-3`) and 4.39 (light, on `--surface-3`); #8a95a8 dark and #5a6678 light pass on all four surfaces (`design/tokens.test.ts`). Additions: `--accent-fill` / `--on-accent` (light #8f5a00 / white: the table's light accent with any text colour stays below 4.5:1), `--border`, `--border-strong`, the 21 `--dt-*` colours. Proposed: update the §10 table. |
| F-2 | Where UI text lives | §8: "All UI text lives in `src/i18n/en.json`" | per-feature source files `src/i18n/en/*.json` (work-breakdown.md §2.2) merged into the generated `en.json` |
| F-3 | Default seed of a new document | domain-model.md §9.3 `eval.seed` default `Fixed(0)` (serde default) | new documents of the UI use `"auto"` (frontend.md §5, parity row 25); the serde default for a document without `seed` is unchanged |
| F-4 | `useCandidates` | §5 `useCandidates(doc, slot, query)` | that signature plus an options object (`stat`, `debounceMs`); the prebuilt-request form is `useCandidatesRequest` |

### Requests to the manager (work-breakdown.md §2.4)

Numbered C-31 on the branch; renumbered C-40 at the merge (T02a took C-31 … C-36, T03 C-37 … C-39).

| # | Conflict | Source | Provisional choice |
|---|---|---|---|
| C-40 | Owner of the root file `playwright.config.mjs` | work-breakdown.md §8 assigns T12 only `frontend/`; the T12 acceptance and `cargo xtask ci` (T01c, `xtask/src/ci.rs`) run `npx --prefix frontend playwright test …` from the repository root, where Playwright looks for its configuration | the one-line re-export, created by T12; either add it to §8 under T12, or change the acceptance command and `ci.rs` to pass `--config frontend/playwright.config.ts` (T01c) and delete the root file |

## 2026-11-27 · Manager · Rulings on the whole-contract review (pass 1)

Input: `docs/project/inputs/contract-review-pass1.json`, five independent xhigh reviews of every frozen interface after
wave 0: model `M-1` … `M-19`, engine contracts `ENG-1` … `ENG-24`, crate APIs `API-1` … `API-23`, data contracts
`DC-1` … `DC-29`, and a verified recommendation for every open request (C-31 … C-40, T02b-n, T02c-Rn, T02d-n,
T03b-Rn, T03c-n, LINT-GLAIVE). 133 items: 5 critical, 68 major, 60 minor.

1. Every item is accepted with the reviewer's proposed fix. The fixer of each area verifies the item against the code
   and the spec first; an item that does not hold, or a better fix of the same scope, is recorded with the reason in
   the area's CONTRACTS.md section.
2. Breaking changes approved now, because nothing implements these interfaces yet and wave 1 has not started:
   ENG-1, ENG-4, ENG-6, ENG-7, ENG-14, API-1, C-32, M-8, M-14, DC-3, API-22.
3. Specific choices where the reviewer offered options:
   - T03b-R6: target-vulnerability groups get `dot = "none"` in the fixture; T-20 is `percent`; **T-08 and T-09 become
     `optional_number`** with the one-member-object convention documented on `ControlType` (T12's tested binding
     stays); T-24 and T-25 are `custom` in the fixture.
   - T02c-R4: both code options rejected. `cargo xtask ci` is not a merge gate before T38; merges run the §2.3
     Definition of done plus each task's acceptance; `ci --keep-going` is informational.
   - T02c-R5: adopt T04's Provides: without `WFD_DATA_DIR` and without `data/generated/`, `wfd-data/build.rs` embeds
     `data/fixtures/mini/` and emits a cargo warning; AD-11 is reworded; `xtask dist` (T39) refuses a fixture bundle.
   - T02c-R6: accepted as implemented; `data/spec_tables.toml` added to AD-13, pipeline.md §9.2 and T11; T11 embeds
     the refresh inputs through its build.rs with an empty placeholder while `data/generated/spec/` is missing.
   - C-31: `crates/wfd-engine/{Cargo.toml, src/error.rs, src/cancel.rs}` are owned by T17; any engine task adds its
     dev-dependencies, `[[bench]]` entries and `EngineError` variants through a CONTRACTS.md entry (the C-21 rule).
     `EngineError` becomes `#[non_exhaustive]`.
   - C-32 and API-1: `Engine::timeline` takes the seed (or a small request struct); `Engine::units` is added.
   - C-34: engine.md is brought in line with the frozen code in this pass (§1-§6 and §14 at least) by the engine fixer.
   - C-37: one stat-registry row `doughty_rank` (no new mechanic kind); T13 computes 02 E-2.5a per instance.
   - C-40: the root `playwright.config.mjs` shim joins T12's §8 row.
   - T02c-R2, T02d-6: unowned crate files get owners (T18 for the datagen shared files, T32 for
     `crates/wfd-opt/Cargo.toml`), changed by others through CONTRACTS.md entries.
   - T02c-R3, T02d-2, API-13, API-18: task sections of work-breakdown.md amended as the reviewer proposes.
   - DC-18: the override-file authoring types are defined now in `curated.rs` (T01a role, this pass) and added to
     gen-schema.
   - LINT-GLAIVE: the wider fix (MeleeClass names, a `MeleePlanKind::ALL`, spec symbol and mechanic ids read from the
     spec at lint time), with tests; overview.md I-2 and testing.md §2.5 amended.
4. Spec-text items (T03b-R1 … R4, T03c-1, C-36, the 04 §5.4 wording of C-37, DC-12, DC-13, DC-16, M-17 and every other
   item whose fix names a spec document) go to a spec round; code changes do not wait for it and stay additive.
5. For this pass only, each area fixer (model-core, model-records, engine, crates, data) may edit outside its usual Owns
   line where an accepted fix requires it, and records every such edit in its section "Contract review fixes (<area>)".

---

## 2026-11-27 · Contract review fixes (model-core)

Area: `crates/wfd-model/src/` effect DSL, mechanic kinds, stat registry, curated authoring types, rule-table and item
types (`effect.rs`, `mechanic.rs`, `stats.rs`, `curated.rs`, `rules.rs`, `item.rs`, plus `frame.rs` and the new
`sets.rs`), `data/curated/schema.json` (regenerated), domain-model.md §10-§17. Input: the items of
`docs/project/inputs/contract-review-pass1.json` assigned to model-core, applied under the manager's rulings above.
Every change is additive for documents and curated files except the approved DC-3. The postcard layout of the bundle
types changes (new fields and variants); no bundle has been built, so `BUNDLE_SCHEMA_VERSION` stays 1 (T01d ruling).
`N_STATS` is 308 (was 296).

### Applied

| Item | Change |
|---|---|
| M-2, DC-13 (b) | Registry row `heat_inherit_faction` (`HeatInheritFaction`; F_inh, 03 §3 `heat_inh_faction`, §10.3; Sum, Inc, E-13). The custom-stat fixture item is T03's (below). |
| M-3, DC-16 | **Better fix of the same scope, reviewer's (a)-(c) not applied as written.** One source-kind flag on the catalogue entry: `ItemKind::Buff.ability_source: bool` (`#[serde(default)]`) and the curated header field `ability_source` (`CuratedItemFile.ability_source: Option<bool>`). The gate of 05 §13.1 depends on the enemy (`EnemyFlags::ABILITY_DEBUFF_IMMUNE`), which the scenario compiler knows when it lowers an item (L1, domain-model.md §18 "lowers one item in a scenario context"), so L1 drops the item's target-side debuffs (`vuln_add`, `target_vuln` groups, `strip_ability`, `strip_points`) there. This needs neither `EffectDef.ability_source`, nor `MultGroupDef.ability`, nor a second 54-slot `vuln_add_ability` row (which would have grown every `StatVec` by 54 slots for a per-scenario constant); it also gates Polarize's point strips and any future strip slot without a new row. Rule documented on the field, in domain-model.md §12.2 and §15.1. |
| M-4, DC-13 (d) | Rows `strip_flat_per_hit` (per-hit base-armor points; the 05 §9.4 qualifying-hit rule stays in the stage, E-5.11), `strip_points` (P_pts, E-5.10) and `strip_companion` (companion % strips in Σ_add, Sharpened Claws; not gated by 05 §13.1). The reviewer's alternative of reusing `strip_aura` was not taken: Corrosive Projection carries `aura_str` (Coaction Drift), a companion strip does not. Names follow the existing `strip_*` rows; the symbols name 05's `armor_flat_strip`, `armor_pts_strip`. |
| M-5, C-37, ENG-19 (model part) | Ruling C-37: one row `doughty_rank` (b_r = 0.5 + 0.1·rank; Max, Inc, E-4, "02 E-2.5a"), never summed into `cd_abs`; the crit stage computes E-2.5a per instance and the compat path places it per D-014. `CritResolved.doughty` (ENG-19) is the engine fixer's. |
| M-6, DC-18 | Authoring types in `curated.rs`, each with the common header (`schema`, `sources`, `notes`) and `deny_unknown_fields`: `WeaponOverrideFile` (`overrides/weapons/<slot>/<slug>.toml`: `id`, `trigger`, `magazine: MagazineOverride { size, infinite, battery }`, `reload: ReloadSpec`, `bow`, `volley`, `[[passive]]`, `[[attack]]` = `AttackFireOverride { name, trigger, spool, kohm, ramp_start, semi_cap, charge_time, charge_fixed, magazine_override, gauge, sniper_combo, roles, [[attack.passive]] }`), `AttackOverrideFile` (`overrides/attacks/<weapon-slug>.toml`: `weapon`, `[[attack]]` = `AttackRecord { name, headshot_1x, hs_unique, speargun_throw, radial_parent_part, torso_only, [[attack.forced]] (ForcedProcRule), parent, no_parent, roles }` per 02 §4.10, `[[group]]` = `AttackGroupOverride { members, combinable, summed }`), `EnemyOverrideFile` (`overrides/enemies/<slug>.toml`: `enemies`, `replace_parts`, `default_part`, `[[part]]` = `PartOverride` with every `BodyPart` field optional), `ProgenitorFile` (`overrides/progenitor.toml`: `default: ProgenitorSpec`, `[[weapon]]` = `ProgenitorRow { id, spec, source }`) and `EnemyAliasFile` (`aliases/enemies.toml`: `[[alias]]` = `EnemyAlias { unique_name, wiki, source }`). Split: firing tables and passives in `weapons/` (T20-T22, T29), attack structure and 02 §4.10 records in `attacks/` (T18). `UNLOADED_DIRS` doc names the §8 owners; the loader still skips `overrides/` and `aliases/` (T18 reads them with these types). Test `curated::tests::override_and_alias_files_parse`. Adding them to `data/curated/schema.json` needs `api/codegen.rs` (model-records, below). |
| DC-1 | `CounterEvent::AnyInput` (`per_event = "any_input"`: every light, slide, aerial or wall input; heavies and slams add none). Chosen over `Inputs(Vec<InputKind>)` because `InputKind` holds exactly those four kinds and `CounterEvent` stays `Copy`. §11.2, §16.13 Melee Animosity updated. |
| DC-2 | `proc_on_event` accepts `on = "proc"` without `on_status` (= any delivered status, π_any of 02 E-2.17); `on_status` with another `on` is still rejected. New `ProcOnEventParams.limit: ProcLimit { PerInstance (default), PerEvent }` (readable `limit = "per_event"`). `TriggerId::OnAnyStatus` (class (b)), appended after `OnPull`. The unit test that pinned "on = proc needs on_status" now pins the relaxed rule. |
| DC-3 (breaking, approved) | `ProcAfterTicksParams { combined: StatusSet, stacks_at_least: u8, adds }` (was `combined: StatusType, ticks: u8`); readable `combined` takes one name or a list (`StatusesRepr`), `ticks` stays an alias of `stacks_at_least`; magnitude slot `mech.<n>` = p_deb (docs on `Mechanic::ProcAfterTicks`, §11.2). |
| DC-4 | `MechanicKind::StackPresentStatuses` / `Mechanic::StackPresentStatuses(StackPresentStatusesParams { statuses: StatusSet, ragdoll: bool })`, magnitude N = rank + 1 (04 E-4.20). Engine skeleton added (below). |
| DC-5 | Row `glaive_volatile_chance` (p_vol, 07 E-7.36; Sum, Inc). Volatile removed from the `spawn_attack` docs (`Mechanic::SpawnAttack`, `SpawnAttackParams.fraction`, `SpawnEvent::Bounce` kept with "no catalogue user") and from §11.2. |
| DC-6 | `HitFilter.flags: InstanceFlags` (new bitflags, `TENNOKAI`; readable `flags = ["tennokai"]`); rows `tennokai_window` (T_tk, Max, Inc; 0 = the 2 s default) and `tennokai_every` (n_tk, Max, **Unknown**: it replaces a chance by a spacing). |
| DC-7 | `HitFilter.min_distance: Option<f64>`: T-27 d strictly greater (04 §3.2 "d > 15 m"); chosen over `ResolvedStat::Distance` because `stat_at_least` is ≥ and the spec gate is strict. A gate (derived class GATE). |
| DC-8 | `ResolvedStat::Radius` (`"radius"`), `Per::CompressionEff(CompressionMode)` with `CompressionMode { Adds, Multiplies }` (`effect.rs`): eff_a when the attack's mode matches, else 0, so one Multiplies effect on the G_F group and one Adds effect on A cover the page's three modes without a scope construct. The attack field (`Attack.compression`) is model-records' (below). |
| DC-9 | `StackModel.read: ReadTiming { BeforeInstance (default), AfterShot }`. §16.13 Double Tap encodes TV-04-25 exactly (`value = { base = -0.20, add = [{ coeff = 0.20, per = ["stack"] }] }`, `max = 21`, `read = "after_shot"`). |
| DC-10 | `StackModel.gain_on: Option<Cond>` (the gain event with filters; `when` is then the activity condition; its class joins the derived class). The reading of `Cond::All`/`Any` as a gain event (one trigger conjunct = the event, the others filters at the event) is documented on `Cond` and in domain-model.md §12.1. |
| DC-11 | `EffectDef.dot_scaling: Option<bool>`, only on element targets (`element`, `elem_nc.<t>`; rejected elsewhere); `None` = the 03 §9.3 default (true, false for `target_weakness`). |
| DC-12 | `sc_mul` is M_sc,w (`sc_mult_w`); new `MultStage::ScVuln` (`"sc_vuln"`): one target-side M_sc,t factor per group (Pageflight, Dante ×1.5). Whether custom p.k is weapon side (`sc_mul`, 00 §6.3) or target side (a `sc_vuln` group, 02 E-2.11) is the spec round's; both are expressible. |
| DC-13 (a), (c), (e) | Rows `part_body_pen` (ΣBP; Sum, Dec, E-7), `cc_set` and `sc_set` ("set to"; Max, Unknown; placement in E-5/E-8 is a question to 02), `infinite_ammo` (Any, Inc, 06). |
| DC-14 | `Frame.passives: Vec<EffectDef>` (`#[serde(default)]`; applied when the frame is the build's frame or T-16 implies it) and its source `rules/frames.toml` `[[frame.passive]]` (`FrameRuleRow.passives`). `ExtraHitParams.status_duration_add` kept (removing it would break for nothing) and documented as having no catalogue user; §16.8 Toxic Lash and the §16.13 test row no longer carry it. |
| DC-15 | `Per::AbilityDuration` (static Dur_e of the caster). |
| DC-17 | `TargetPred::Debuffed(Box<str>)` (named ability debuff, never simulated: uptime), `TargetPred::Eximus` (the scenario's Eximus switch: derived class GATE, not (a)), `EffectDef.uptime: Option<UptimeSpec { on: ValueExpr, period: ValueExpr }>` (only on conditional effects; EV u = on/period, MC on/off process). Simulated rule for `Marked`, `Incapacitated`, `Debuffed` in §12.2. |
| DC-19 | `rules/game_constants.toml` = `GameConstantsFile { [[constant]] GameConstantRow { key, value, source } }`, a `RULE_TABLES` entry and `CuratedRules.game_constants`. Owner proposed: T03b (owner of `rules/`, pipeline.md §6.1); the manager names it. `Rules.co_default` (04 §2.5 D2-D6) is not given a curated table: its defaults are qualitative rules of the spec, so the data area ingests 04 §2.5 as a fifth spec table (below). |
| DC-21 | `StackModel.duration` doc: 0 = no expiry in every class (E-4.9 with D = ∞). The pipeline.md §7 validator wording (`durations ≥ 0`) is the data area's. |
| DC-22 | `StackModel.default_count: Option<u16>` (default m_e of a user count; Piercing Navigator 0). §15.2: "+Nx" binds as `nK`. Fixture items are T03's. |
| DC-24 | `WeaponFilter.none_traits: WeaponTraits`, `WeaponFilter.weapons: SmallVec<[UniqueName; 1]>`, `RoleFilter.triggers: SmallVec<[Trigger; 2]>` (fire-mode trigger class). `TriggerId::Combo(n)` documented as M(c) ≥ n; `Cond::derived_class` gives it COMBO (not (b)), like `Per::ComboTier`. |
| DC-25 (model part) | `MultStage::Spot` doc corrected (inherited by DoT through `Part_dot = Part`, D-095). The `devouring_attrition` group in `mult_groups.toml` is T03b's (below); §16.13 states that `random_multiplier` names no group. |
| DC-26 | `CuratedItemFile.noncounting: Vec<UniqueName>` (set files). |
| DC-27 | One rule: binding fields are kept in the bundle form (generated JSON and `bundle.bin`) as provenance; no consumer outside the data build reads them. Matches the fixture as it is (no fixture change); `effect.rs` module doc and §15.1 updated. |
| API-6 | New module `wfd_model::sets`: `set_counts(&Bundle, &Build) -> SmallVec<[(SetId, u8); 4]>` (09 E-9.40: frame and active-weapon general/exilus/aura slots plus `companion_set_mods`, distinct identities, `noncounting`, member cap), with `set_slot_items(&Build)` and the pure `count_pieces(items, sets, ids)`; unit test `sets::tests`. `legality::set_counts` (T04) delegates to it and `compile/sets.rs` (T06) calls it. |
| API-12 (model part) | `RivenTraitDef.vintage_companion: bool` (`#[serde(default)]`): a vintage trait that generation must not produce on companion rivens (09 §12.3). |
| API-16 (model part) | `RankCurve::value(&self, max, r, max_rank) -> f64` (09 E-9.13; a rank above R reads as R, a short table takes its last entry); unit test `effect::tests::rank_curve_values`. |
| M-19 (model part) | `BuffGroup::Squad` doc: never Corrosive Projection or Shield Disruption (T-23 only; T19 rejects such a buff). `BuffGroup` doc: a UI grouping, not the 05 §13.1 source kind. |
| ENG-2 (model part) | domain-model.md §12.2: the `id` of `CondStacks(id)` indexes the engine's condition table (the table itself is the engine fixer's). |
| C-39 | domain-model.md §17 rows "DoT-only multipliers" and "Hit-outcome gate" reworded as R-2 constructs without a catalogue member; the stale "fixture item still has the gate form" text removed. Tokens unchanged, so the coverage-test exemption stays. |
| T03b-R2 (model part) | Docs: the sub-index of `arcane<n>` is n (`ElemOrder::Slot`, `SlotDef.element_order`, domain-model.md §13), UNVERIFIED until the 01 spec round words it. |
| T03b-R5 (model part) | `ToggleDescriptor.field` doc: an `opt.` path is never written by calculator panels, so such a toggle (T-36) is `custom`. |

### Rejected or without a model-core part

| Item | Reason |
|---|---|
| ENG-7, ENG-15, API-1, C-36 | Engine types only (`CompiledBuild`, `CompiledScenario`, `Engine::timeline`); no type in model-core files. |
| M-1 | Fixed on the weapon (`ExaltedScaling` per-rank variants, `Attack.exalted_s`; weapon.rs, model-records): with per-rank data on the record no rule table or DSL exalted-rank scalar is needed. |
| M-7 … M-18 (except M-19's doc) | Their types are in model-records' files (`weapon.rs`, `enemy.rs`, `enums.rs`, `scenario.rs`, `build.rs`, `api/**`); notes for them below where an item touches a model-core type. |
| API-3, API-5, API-7, API-8, API-9, API-11, API-14, API-15, API-17, API-20, API-23 | Crate APIs, `bundle.rs` or `api/**`: no part in model-core files. |
| DC-20 | `LIST_KEYS` (wfd-model `tests/fixtures.rs`) and `data/fixtures/README.md` belong to the fixture (T03, data area). |
| C-38 | Accepted with no model change (the reviewer's fix: four per-element value params, default 0); fixture and 04 §5.5 wording are T03's and the spec round's. |
| LINT-GLAIVE | No part in model-core files (`xtask/src/lint_engine.rs`: crates fixer; `MeleePlanKind::ALL`: model-records). `cargo xtask lint-engine` still reports the two known "Glaive" findings in this worktree. The new registry rows (`glaive_volatile_chance`, `tennokai_*`) are model vocabulary through `STAT_ROWS`, so they are exempt already. |
| T02c-R5, T02c-R6, T03c-3 | Manager and architecture rulings (AD-11, AD-13, manager-log); no model type. |
| T03c-2, T03c-TriggerScaling-Wave | `weapon.rs` doc changes (model-records). |
| M-3 (a), (b), (c) as written | Replaced by the item-level flag and the L1 gate (see "Applied", M-3, DC-16). |

### Edits outside the area's files (ruling 5)

- `crates/wfd-model/src/frame.rs` (no area lists it): `Frame.passives` (DC-14).
- `crates/wfd-model/src/sets.rs` (new) and `lib.rs` (`pub mod sets;`, crate doc names the shared pure rules): API-6.
- `crates/wfd-engine/src/mechanics/mod.rs` and new `mechanics/stack_present_statuses.rs` (T14's files): the exhaustive
  `mechanic_impl` match needs an arm for the new kind (DC-4; skeleton with `todo!("T14")` like the other kinds), and
  the dispatch test builds `ProcAfterTicksParams` with the new fields (DC-3).
- `crates/wfd-model/tests/documents.rs`: the bundle round trip sets the new fields (`ability_source`,
  `vintage_companion`, `Frame.passives`) and adds effects with every new DSL construct.
- `crates/wfd-model/tests/domain_examples.rs`: §16.13 rows follow the new contract (tests updated, none removed):
  Melee Doughty (`doughty_rank`, ruling C-37), Melee Animosity (`any_input`), Galvanized Scope (`gain_on`), Toxic Lash
  (no `status_duration_add`); 28 rows added for the new constructs.
- `crates/wfd-model/src/stats.rs` test `registry_shape`: `N_STATS` 296 → 308 (the count pinned the old registry).
- `frontend/src/api/generated/BuffGroup.ts`: regenerated (doc comment only); frontend lint, typecheck and tests pass.

### For model-records (exact changes; the merge applies them)

- `crates/wfd-model/src/api/codegen.rs` `CURATED_FILE_SCHEMAS` and `curated_schema_json()`: add
  `("overrides/weapons/**", "WeaponOverrideFile")`, `("overrides/attacks/*.toml", "AttackOverrideFile")`,
  `("overrides/enemies/*.toml", "EnemyOverrideFile")`, `("overrides/progenitor.toml", "ProgenitorFile")`,
  `("aliases/enemies.toml", "EnemyAliasFile")`, `("rules/game_constants.toml", "GameConstantsFile")` and the matching
  `g.subschema_for::<…>()` calls; then `cargo xtask gen-schema` (M-6, DC-18, DC-19).
- `weapon.rs` (DC-8): `Attack.compression: Option<Compression { eff: f64, mode: crate::effect::CompressionMode }>`
  (`#[serde(default)]`), keeping or retiring `compression_eff`; `Per::CompressionEff` reads it.
- `weapon.rs` or `enums.rs` (M-6, 06 §4.3 bow list): a bundle field for "a bow beyond `Class = Bow`" (Artemis Bow), e.g.
  `WeaponTraits::BOW`; `WeaponOverrideFile.bow` maps onto it. If M-9 adds `AttackRoles::STUN_GATED` and M-15 adds
  `Attack.zoom_level`, `AttackRecord.roles` already carries the role and `AttackRecord` gains `zoom_level: Option<u8>`.
- domain-model.md §5 `Frame`: add `pub passives: Vec<EffectDef>, // frame passive effects when this is the build's
  frame (04 §5.11; rules/frames.toml)`, and change "Frames carry identity, slot layout and Helminth facts only" to
  include the passives (DC-14).
- domain-model.md §6: `ItemKind::Buff` gains `inspiration_key` (existing) and `ability_source: bool` (05 §13.1);
  `SetDef` lists `noncounting` (existing); `RivenTraitDef` gains `vintage_companion: bool` (API-12) and the existing
  `coeff`, `sign`, `spliced`, `recipes`, `inspiration_key`.
- `scenario.rs` `SquadAuras` doc and domain-model.md §9.1 (M-19): squadmates' Corrosive Projection and Shield Disruption
  enter only through T-23 (`squad_cp`, `squad_shield_disruption`), never as buff items.
- `api/opt.rs` `RivenPolicy::Search.quality` doc (API-12): "u of 04 E-4.18 (0 … 1), applied to every trait".

### For other areas

- Engine (T06, T13, T14): lower the 05 §13.1 gate at L1 from `ItemKind::Buff.ability_source` and
  `EnemyFlags::ABILITY_DEBUFF_IMMUNE`; read `doughty_rank` in the crit stage (E-2.5a); implement
  `stack_present_statuses`; `compile/sets.rs` calls `wfd_model::sets::set_counts`; `RankCurve::value` is the per-rank
  evaluator.
- Crates (T04): `legality::set_counts` delegates to `wfd_model::sets::set_counts`; `riven_traits_for` filters
  `vintage_companion` on companion rivens.
- Data (T03 fixture, T03b rule tables, T18): fixture Melee Doughty → `stat = "doughty_rank"` (and the §17 row "Melee
  Doughty" with token `doughty_rank` once it exists; `encoding_check` needs the token); fixture custom item for
  `heatInheritFaction` (`heat_inherit_faction`); Toxic Lash fixture without `status_duration_add` and a Saryn
  `[[frame.passive]]`; Melee Animosity `per_event = "any_input"`; `ability_source = true` on Molecular Prime and the
  other ability debuffs (Magus Accelerant and Theorem Contagion stay false); Piercing Navigator `default_count = 0`;
  Arcane Crepuscular bound as `n2`; `mult_groups.toml`: remove or document `devouring_attrition` (DC-25) and add the
  `sc_vuln` groups when Pageflight or Dante are curated; `rules/game_constants.toml` (owner to be named) and 04 §2.5
  as a fifth spec table for `Rules.co_default` (DC-19); pipeline.md §7 "durations ≥ 0" (DC-21). New §17 rows for the
  constructs of this pass are added when the fixture has an item for each (the coverage test checks every token).
- Spec round: where `cc_set` and `sc_set` enter E-5 / E-8 (02); custom p.k placement (00 §6.3 vs 02 E-2.11); 01
  §4.10.1 sub-index of `arcane<n>`; 04 §5.4 Doughty wording (C-37); 04 source-kind column (OQ-523).

---

## 2026-11-27 · Contract review fixes (model-records)

Area: `crates/wfd-model/src/{weapon.rs, enemy.rs, enums.rs, scenario.rs, build.rs, bundle.rs, pick.rs, api/**,
message/**}` and the modules they use (here `frame.rs`, `lib.rs` and the new `sets.rs`), the generated
`frontend/src/api/generated/**` and `data/curated/schema.json` (regenerated, never edited), domain-model.md §1-§9 and
server-api.md. Input: `docs/project/inputs/contract-review-pass1.json`; the manager's rulings of the section above
apply. Every item below was checked against the code and the spec before the change. `BUNDLE_SCHEMA_VERSION` stays 1
for every bundle-layout change listed here (no bundle has been built; ruling on T01d, item T03c-3).

### Changes per item

| Id | Change (types, signatures, files) or reason for no change |
|---|---|
| M-1 | `weapon.rs`: `ExaltedScaling` is now the five values of 01 §2 `exalted_model` with the per-rank values of Table 4.3-A: `BaseXStr { s: [f64; 4] }` (JSON `base_x_str`), `MultInA { m: [f64; 4] }` (`mult_in_A`), `Peacemaker { p: [f64; 4] }`, `None`, `OutOfScope`; `deny_unknown_fields`. New `Attack.exalted_s: Option<[f64; 4]>` (serde default) for an attack whose model-1 ratios differ (Noctua's active attack). **Deviation from the reviewer's text** (same scope, recorded per ruling 1): the reviewer kept `BaseByStrength` and `None` "for compact-index stability" next to new `Model1/2/3`, which leaves two model-1 variants, one of them unable to evaluate T-31; with no bundle built (T01d ruling) index stability buys nothing, so the old `BaseByStrength` and `Partial(f64)` are replaced. Persisted-form change: the one fixture user, Glory in `data/fixtures/mini/weapons/exalted.json`, now reads `{ "base_x_str": { "s": [75, 100, 125, 150] } }` (Table 4.3-A). Tests: `weapon::tests::exalted_models_use_the_spec_names` (new); `tests/documents.rs` pinned `Partial(0.5)` and now uses `BaseXStr`. domain-model.md §4 updated. |
| M-2, M-3, M-4, M-5 | No part in these files: stat registry, effect DSL, rules and item kinds (model-core). |
| M-6 | The override-file types belong in `curated.rs` (model-core). The part in `api/codegen.rs` (mine) cannot land here, because the types do not exist in this tree; the exact change is under "For model-core" (1). |
| M-7 | `api/catalog.rs` `EnemyDetail`: new optional `spawn_level: Option<u16>`, `defaults: Option<EnemyDefaults>` (the model type; `None` when every default is off), `overguard_context: Option<Box<str>>`, all `skip_serializing_if`. Placed on the detail, not on `EnemySummary`: the target pane already needs the detail for T-03 parts and the Eximus kinds. server-api.md §5.5 updated; sample extended. |
| M-8 | `build.rs`: the four polarity maps (`WeaponItemDoc`, `WarframeDoc`, `WeaponItem`, `FrameLoadout`) are `BTreeMap<SlotId, Option<Polarity>>`: absent = innate, JSON `null` = Forma'd to no polarity (approved breaking change). TS `{ [k in SlotId]?: Polarity \| null }`. server-api.md §4 and domain-model.md §9.1-§9.2 updated; `tests/documents.rs` inserts `Some(..)` and checks a `null` entry. |
| M-9 | `enums.rs`: `AttackRoles::STUN_GATED = 1 << 28` (`stun_gated`), documented on the type (06 E-6.24, `W:Zymos` L33); `HEADSHOT_ONLY` alone has no stun gate. domain-model.md §3 updated. T18 sets it on Zymos "Headshot Explosion". |
| M-10, API-9 | Option (a), doc only: `OptRequest` (type doc), `Objective.window_s`, `.heavy`, `BuffPolicy.strength`, `.portfolio` and `RankedBuild.input` state that the server writes T-01, T-09, T-20, each ranked build's buff set and the other scenario inputs the search set into the scenario of every `RankedBuild.input`; `toggles.capacity` stays the input's; `/api/calc` on the code reproduces `score`. server-api.md §8.1 gains the paragraph. optimizer.md §1/§7 and `presets.rs` are not mine (below). |
| M-11 | Doc and ruling amendment, no type change. The T01d ruling row "Resolved `Scenario` not postcard-safe" lists two fields; the tree has **six** skipped fields: `CoStatusCount.n`, `Stealth.rank`, `MeleePlanSel::HeavyLoop.heavy_cancel`, `MeleePlanSel::BuildSpend.k` (new with M-14), `MeleePlanSel::DataAttackLoop.t_cyc`, `CondOverride::Uptime.stacks`; `Toggles::default()` already fails (verified: `co_status_count.n` is `None`). Stated on `scenario::Scenario` and in domain-model.md §9.2; whoever first postcard-encodes a resolved scenario applies `dual_serde!` or hashes another encoding. |
| M-12 | `api/calc.rs`: `CondClass::U` (`"u"`). server-api.md §5.6 (`conditions.classes[].id`) and §6.1 (`ConditionView.class`) widened; samples use `u`. |
| M-13 | `api/calc.rs` `ViewEv`: new optional `form_duration_s` (06 E-6.14, T-39 switches included) and `per_use` (06 E-6.14a; its presence flags the attack gauge-gated); `per_magazine` documented as the damage per form magazine for form attacks. server-api.md §6.1 updated. |
| M-14 | `scenario.rs`: `MeleePlanSel::BuildSpend { k: Option<f64> }` (`#[serde(default, skip_serializing_if)]`, TS `k?: number`); `None` = the weapon's M_cap; `{ "build_spend": {} }` parses (approved breaking change). `MeleePlanParam.default` documents `null` for it. Tests: `tests/documents.rs` pinned `k: 6.0`/`12.0` and now uses `Some(..)`, plus a `None` round trip and the `{}` form. server-api.md §4, domain-model.md §9.3 updated. |
| M-15 | `weapon.rs`: `ZoomLevel.enables: Vec<AttackIdx>` (serde default): the `ZOOM_ONLY` attacks that exist only at that level (Komorex "3.5x Zoom Radial Attack", TV-06-32); a `ZOOM_ONLY` attack no level lists exists at every zoom level. domain-model.md §4 updated. |
| M-16 | `enemy.rs`: `EnemyFlags::GUARDIAN_AURA_IMMUNE = 1 << 23` (set by data on the Demolisher family; E-5.27's `boss` and Guardian-Eximus exclusions stay on `BOSS` and the T-23 kind). Chosen over `DEMOLISHER`: the stage reads the effect, and a later 05 amendment (05 §7.6 also names capture targets) is data only. |
| M-17 | `enemy.rs`: `party_scaling: Option<Vec<f64>>` (was `[f64; 4]`; JSON and TOML form unchanged) so the open 05 question on P_5/P_6 can be carried either way: the last entry applies to larger squads until 05 answers (documented). New `Enemy.bolstered_og_factor: Option<f64>` (serde default; `None` = 1, Techrot Babau 0.25). The Archon convention (05 §4.5 "in Archon Hunts" rows are unconditional record data; marked UNVERIFIED) is on the `Enemy` doc and in domain-model.md §5. The curated enemy row (`curated.rs`, model-core) keeps `[f64; 4]`; T18 converts. |
| M-18 | Doc rule on `ScenarioDoc.custom` and domain-model.md §9.1/§9.3 (T-26 row): `abilityCombo` (`p.u`) is a T-11 alias; resolve (T04) moves it into `toggles.ability_combo` when T-11 is off and drops it when T-11 is set; import (T10) writes T-11. New optional `CustomStatSchema.toggle: Option<ToggleId>` marks the alias. server-api.md §4 and §5.6 updated. |
| M-19 | Doc rule on `SquadAuras` and domain-model.md §9.1: squadmates' Corrosive Projection and Shield Disruption enter only through `EnemySetup.squad_cp` / `.squad_shield_disruption`; T19 rejects a squad-aura buff of either. server-api.md §4 comment. |
| API-1 | Model part only: `TimelineRequest.seed` doc (the E-8.16 key of the replayed run; absent = `eval.seed`; required when that is `"auto"`, else 422) and `GroupRef.group` doc (units in `CalcReport.groups` order, `Engine::units`). server-api.md §6.2 comments. The engine signature is the engine fixer's. |
| API-3 | No part in these files: the feature-flag fix is superseded by the T02c-R5 ruling (mini fallback with a cargo warning, no feature flag). |
| API-5 | `bundle.rs`: new `Bundle.retired_keys: Vec<(StableKey, UniqueName)>` (serde default), disjoint from `stable_keys`, which now documents "every entry names a record". Chosen over "a key without a record is retired" because it keeps T02b's `every_stable_key_is_indexed` true and keeps the uniqueName, so a re-added uniqueName gets its old key. Test loaders set it (`tests/fixtures.rs` empty, `tests/documents.rs` one entry). domain-model.md §8 updated. |
| API-6 | New module `crates/wfd-model/src/sets.rs`: `pub fn set_counts(bundle: &Bundle, build: &Build) -> SmallVec<[(SetId, u8); 4]>` (09 E-9.40: distinct identities over fgen0-7, fexilus, aura0-1, gen0-7, exilus and `companion_set_mods`; `SetDef.noncounting` never counts; ranks ignored; sorted by set id). Choice recorded on the function: declared companion pieces count whatever `companion_kind` says (E-9.41 is a violation, 09 §1.5 rule 1); the T02b stub doc of `legality::set_counts` said "when `companion_kind` allows them". `lib.rs` documents the one-function exception to "types only". Test `set_counts_follow_tv_09_09` (TV-09-09's three rows on the mini fixture, plus another set, an arcane slot and the noncounting rule) in `tests/fixtures.rs`. domain-model.md §6 updated. |
| API-7 | Doc only: `RankedBuild.code` says it is produced by `wfd-buildcode` (AD-18), filled in every event and result, and that the encoder call versus a sink stamp is the optimizer tasks' choice; the dependency change is the crates fixer's. |
| API-8 | `api/opt.rs` `RankedBuild`: new optional `capacity: Option<CapacityReport>` (under `constraints.capacity.mode`) and `violations: Vec<Violation>` (skip if empty). `OptResult.capacity` documented as equal to `best.capacity`. server-api.md §8.1 sentence. |
| API-11 | `api/opt.rs`: `OptResult.riven_sets: Vec<RivenSetRow>` (skip if empty) and `RivenSetRow { traits: Vec<Box<str>>, best: RankedBuild }`. |
| API-12 | Model-records part: `RivenPolicy::Search.quality` documented as u of 04 E-4.18 (u = 1 gives e_1: v_hi for a bonus, v_lo for a curse). server-api.md §8.1 comment. `RivenTraitDef.vintage_companion` is item.rs (model-core). |
| API-14 | `api/calc.rs`: `CalcReport.riven: Vec<RivenTraitRange>` (skip if empty), `RivenTraitRange { slot, trait_id, role?: TraitRole, range?: ValueRange }`, `TraitRole { Positive, Negative }` (the fields of `legality::TraitRange`). `RivenTraitSchema.range` re-documented as a static hint, absent in API v1 (not removed: that would break the frozen DTO). server-api.md §5.6 and §6.1 updated. |
| API-15 | `api/calc.rs`: `CapacityReport.riven_defaults: Vec<RivenDefault>` (skip if empty), `RivenDefault { slot: SlotId, drain: bool, polarity: bool }` (09 E-9.59, TV-09-18). server-api.md §6.1 updated. |
| API-16 | No part in these files (`RankCurve::value` is effect.rs, model-core; the function list is T04's). |
| API-17 | Doc option: `OptRequest` (type doc), `input`, `Constraints.must_include`/`.prohibited`, `OwnedShard.item`, `BuffPolicy.allowed` state that `input.x` maps every local key of the whole request and that the server resolves the lists through it. server-api.md §8.1 paragraph. |
| API-20 | `api/opt.rs` `Score`: per-band table on the type and per-field docs (08 E-8.26: band 2 primary = removed pool fraction, tie = `dps_sustained[auto]`), matching `wfd-engine` `ev::score::Score`. |
| API-23 | `api/data.rs`: `DataEvent::Failed { error, report: Option<Box<DataReport>> }` (skip if none). server-api.md §9 now names `DataReport` for both events. |
| DC-1 … DC-5, DC-7, DC-9 … DC-13, DC-15 … DC-17, DC-19, DC-21, DC-22, DC-24 … DC-27 | No part in these files (effect DSL, mechanic kinds, stat registry, curated, rules, item kinds; fixtures and §10-§17 texts). |
| DC-6 | No part landed: the new `InstanceFlags` type belongs with `HitFilter` (effect.rs, model-core). If model-core puts it in `enums.rs` (mine), the merge keeps that. |
| DC-8 | Model-records part: `weapon.rs` `Attack.compression_mode: CompressionMode` (serde default `multiplies`; `Multiplies` → a `G_F` factor, `Adds` → A) next to the kept `compression_eff` (`None` = "Doesn't Work" or not listed). Smaller than the reviewer's `compression: Option<Compression { eff, mode }>` beside the old field, which would hold eff twice; every fixture file keeps parsing. `ResolvedStat::Radius` and `Per::CompressionEff` are effect.rs (model-core). Test `compression_mode_defaults_to_multiplies`. domain-model.md §4 updated. |
| DC-14 | Model-records part: `frame.rs` `Frame.passives: Vec<EffectDef>` (serde default), documented with the T-16 → Saryn and the "never a second time" rule of 04 E-4.14; `frame.rs` is a module of `bundle.rs`, not one of model-core's listed files, so it is done here. domain-model.md §5 Frame block and paragraph updated; `tests/documents.rs` fills it. The Toxic Lash `status_duration_add` removal (§16.8, fixture) is model-core's and data's. |
| DC-18 | As M-6: types in `curated.rs` (model-core), codegen rows under "For model-core" (1). |
| DC-20 | `tests/fixtures.rs` `LIST_KEYS`: `rules.melee.finishers` keyed by (`class`, `weapons`), and `data/fixtures/README.md` rule 3 table row split accordingly (outside my files, below). |
| LINT-GLAIVE | Model-records part: `api/schema.rs` `pub const MeleePlanKind::ALL: &'static [MeleePlanKind]` (11 kinds, declaration order) with test `melee_plan_kind_all_is_complete`. The lint itself (`xtask/src/lint_engine.rs`) is the crates fixer's; `cargo xtask lint-engine` still reports the two "Glaive" problems here. |
| C-36, ENG-2, ENG-7, ENG-15, ENG-19 | No part in these files (compiled engine tables, `CritResolved`, `CompiledScenario`); ENG-15's TimelineRequest part is API-1. |
| C-37, C-38, C-39 | No part in these files (stat registry row, fixture item, §17 text). |
| T02c-R5 | No part in these files (overview.md AD-11, T04 build.rs, T39). |
| T02c-R6 | server-api.md §10: the `refresh` feature embeds `data/curated/`, `data/spec_tables.toml` and `data/generated/spec/` through `OUT_DIR` with an empty placeholder while the spec directory is missing (a refresh then fails with `DatagenError::Config`). overview.md, pipeline.md and work-breakdown.md T11 are the manager's. |
| T03b-R2 | No part in these files (domain-model.md §13 is model-core's). |
| T03b-R5 | server-api.md §5.6: `control.kind` gains `"custom"`, and a table documents the `field` forms (`ScenarioDoc` path, `\|`-joined paths, `buffs`, `build.`, `opt.`). `api/tests/shapes.rs`: the `ControlSchema.kind` entry of `TYPE_DIFFERENCES` removed (no longer needed). Code fix (smallest, chosen over re-marking T-36 in data): `frontend/src/schema/visibility.ts` `isGenericField` returns false for `opt.` fields and `custom` controls, with a test (below). |
| T03c-2 | Reviewer's rejection of a model change accepted; `HeavyClassRow.total` doc amended (a "–" class has no row: σ_h = 1, E-7.40 rule 2). domain-model.md §4 note. |
| T03c-3 | Nothing to do: the T01d ruling covers it; the same ruling covers every layout change above. |
| T03c-TriggerScaling-Wave | `TriggerScaling::Wave` doc: light and slide waves E-7.20 with S_j, heavy waves E-7.20b with H_j. |

### Edits outside this area's files (ruling 5)

- `data/fixtures/mini/weapons/exalted.json`: Glory's `exalted` in the new M-1 form (the only fixture user; without it
  the fixture no longer parses).
- `data/fixtures/README.md`: rule 3 table, `melee.finishers` keyed by (`class`, `weapons`) (DC-20).
- `crates/wfd-model/tests/documents.rs`: constructions follow the new fields and types (M-1, M-8, M-14, M-15, M-17,
  API-5, DC-8, DC-14), plus the `build_spend: {}` and polarity-`null` checks. Tests that pinned the old contract and
  were updated to the new one: the bundle sample's `ExaltedScaling::Partial(0.5)`, `party_scaling: Some([..])`,
  `BuildSpend { k: 6.0 }` and `{ k: 12.0 }`, and the polarity maps.
- `crates/wfd-model/tests/fixtures.rs`: `load_mini` sets `retired_keys`; `LIST_KEYS` finishers key (DC-20); new test
  `set_counts_follow_tv_09_09` (API-6).
- `crates/wfd-model/src/lib.rs` (`pub mod sets;` and the crate doc), `crates/wfd-model/src/frame.rs` (DC-14).
- `frontend/src/schema/visibility.ts` and `frontend/src/schema/SchemaControl.test.tsx` (T03b-R5).
- Regenerated, not edited: `frontend/src/api/generated/**` (`cargo xtask gen-ts`), `data/curated/schema.json`
  (`cargo xtask gen-schema`: the new flag names and two doc strings).

### For model-core (the merge reconciles)

1. M-6, DC-18: once `curated.rs` defines the override-file types, add to `api/codegen.rs` `CURATED_FILE_SCHEMAS` one
   row per file pattern, `("overrides/weapons/**", "WeaponOverrideFile")`, `("overrides/attacks/**",
   "AttackOverrideFile")`, `("overrides/enemies/**", "EnemyOverrideFile")`, `("overrides/progenitor.toml",
   "ProgenitorFile")`, `("aliases/enemies.toml", "EnemyAliasFile")` (with the names model-core chooses), one
   `g.subschema_for::<…>()` line each in `curated_schema_json`, then `cargo xtask gen-schema`.
2. The weapon override type should be able to author what this pass added to `Weapon`/`Attack`: `exalted`
   (`ExaltedScaling`, Table 4.3-A per weapon), `Attack.exalted_s`, `Attack.compression_eff` with
   `Attack.compression_mode`, `ZoomLevel.enables`, and the role `stun_gated`.
3. Curated enemy data: `Enemy.bolstered_og_factor` and the flag `guardian_aura_immune` need an authoring field;
   `curated.rs`'s `party_scaling: Option<[f64; 4]>` may become `Option<Vec<f64>>` to match `Enemy.party_scaling`
   (T18 converts otherwise).
4. Curated frame data (`rules/frames.toml` or wherever frames are curated): an effect list for `Frame.passives`
   (DC-14), and the §16.8 Toxic Lash encoding without `status_duration_add`.
5. M-18: an optional `toggle: Option<ToggleId>` on `ItemKind::CustomStat` would let the server fill
   `CustomStatSchema.toggle` from data instead of matching the inspiration key `abilityCombo`.
6. domain-model.md §6 (this area's section) shows `Item`, `ItemKind`, `SetDef` and `RivenTraitDef`: model-core's
   additions to `item.rs` in this pass (DC-16 `ability_source`, API-12 `vintage_companion`, …) need their lines there
   at the merge.
7. API-6: `sets::set_counts` reads `Item.set` and `SetDef.noncounting`; DC-26's curated `noncounting` feeds the
   latter.

### For the other areas

- crates (T04, T18 code): `legality::set_counts` delegates to `wfd_model::sets::set_counts` and its doc loses "when
  `companion_kind` allows them" (API-6); `GameData::is_retired` reads `Bundle.retired_keys`, and the in-app refresh
  (`StableKeySource::Embedded`) reads both key lists (API-5); `legality::TraitRange`/`TraitRole` may reuse
  `api::{RivenTraitRange, TraitRole}`; the LINT-GLAIVE lint can enumerate `MeleePlanKind::ALL`.
- engine: `Engine::timeline` takes the seed and `Engine::units` returns units in `CalcReport.groups` order, as the
  `TimelineRequest` and `GroupRef` docs now state (API-1, ruling C-32).
- manager / T41: optimizer.md §1/§7 and `wfd-opt/src/presets.rs` docs for the M-10/API-9 rule, §6.2 step 6 for
  `OptResult.riven_sets`, §7 step 4 for `RankedBuild.capacity`/`violations`, and the `quality` definition (API-12).
  frontend.md (PAR-16 range hint) can point at `CalcReport.riven`.
- T18: emits `Weapon.exalted` from Table 4.3-A (Noctua's active attack `exalted_s`), `compression_mode`,
  `ZoomLevel.enables`, `stun_gated` on Zymos "Headshot Explosion", `guardian_aura_immune` on the Demolisher family,
  `bolstered_og_factor` (Techrot Babau 0.25), `Frame.passives`, `Bundle.retired_keys`.

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `gen-ts --check`, `gen-schema --check`, `doc-check` pass; `npm --prefix frontend run
lint`, `typecheck` and `test -- --run` pass. `cargo xtask lint-engine` reports the two known "Glaive" problems
(`compile/melee.rs:30`, `mc/keys.rs:36`), left to the crates fixer's LINT-GLAIVE lint change.

---

## 2026-11-27 · Contract review fixes · merge integration (model-core + model-records)

The integrator's reconciliation of the two model sections above (their "For model-records" and "For model-core" lists).

- `sets.rs` (API-6, written by both fixers): model-core's version is kept (it adds the member cap `N_S ≤
  |SetDef.members|`, the shared helpers `set_slot_items` and `count_pieces`, and a unit test); model-records' note on
  declared companion pieces is added to its doc. Model-records' TV-09-09 test in `tests/fixtures.rs` runs against it.
- `CompressionMode` (DC-8): both fixers defined one (`effect.rs` and `weapon.rs`). One enum remains, in `effect.rs`
  (`Per::CompressionEff`), with `Default = multiplies`, `PartialOrd`, `Ord`; `Attack.compression_mode` uses it. The
  reviewer's `Attack.compression: Option<Compression>` is not added (model-records kept `compression_eff` and added
  `compression_mode` beside it).
- `Frame.passives` (DC-14, added by both): one field; the doc joins both texts (source `rules/frames.toml`
  `FrameRuleRow.passives`).
- `api/codegen.rs`: `CURATED_FILE_SCHEMAS` and `curated_schema_json` gain `GameConstantsFile`, `WeaponOverrideFile`,
  `AttackOverrideFile`, `EnemyOverrideFile`, `ProgenitorFile`, `EnemyAliasFile`; `data/curated/schema.json`
  regenerated (M-6, DC-18, DC-19).
- `WeaponTraits::BOW` (bit 15): the bundle field that `WeaponOverrideFile.bow` maps onto (06 §4.3 bow list, M-6);
  generated TS regenerated.
- `EnemyRuleRow` (`rules/special_dr.toml`): `party_scaling` is `Option<Vec<f64>>` like `Enemy.party_scaling` (M-17),
  and `bolstered_og_factor: Option<f64>` is the authoring field of `Enemy.bolstered_og_factor`.
  `EnemyFlags::GUARDIAN_AURA_IMMUNE` is authorable through the existing `flags` field.
- domain-model.md §6: `ItemKind::Buff` shows `inspiration_key` and `ability_source`, `SetDef` shows `noncounting`,
  `RivenTraitDef` shows `coeff`, `sign`, `spliced`, `recipes`, `inspiration_key`, `vintage_companion`; §4
  `WeaponTraits` lists `PSEUDO_EXALTED`, `NECRAMECH`, `BOW`.
- Not done (needs an owner decision): authoring fields in `WeaponOverrideFile` / `AttackFireOverride` for
  `Weapon.exalted`, `Attack.exalted_s`, `Attack.compression_eff`/`compression_mode` and `ZoomLevel.enables`
  (model-records' "For model-core" 2; T18 takes the first three from Table 4.3-A and `W:Primary_Compression`, so an
  override may not be needed), and `ItemKind::CustomStat.toggle` (M-18, optional).

---

## 2026-11-27 · Contract review fixes (engine)

Area: `crates/wfd-engine/**` (all of it for this pass, `Cargo.toml`, `error.rs` and `cancel.rs` included) and
docs/architecture/engine.md (§1-§6 and §14 rewritten to describe the code; §7.1, §7.4, §7.7, §7.9, §8.1-§8.4, §9,
§11.1 and §15 where these items touch them; ruling C-34). Input: the engine items of
`docs/project/inputs/contract-review-pass1.json` and the engine parts of M-3, M-4, API-1, API-3, API-6, API-16, DC-4,
DC-11, LINT-GLAIVE, C-31 … C-37, T02d-1, T02d-6, T03b-R2 and T03c-TriggerScaling-Wave, applied under the manager's
rulings above and on top of the merged model fixes. Every item was checked against the code and the spec first. Every
body stays `todo!("Txx")`: the changes are types, signatures and contract docs. No model type, generated file or
frontend file changed.

### Changes per item

| Id | Change (types, signatures, files) or reason for no change |
|---|---|
| ENG-1 (a) | New `EvalCtx<'a> { stage: StageCtx<'a>, cs: &'a CompiledScenario, coeffs: &'a [Coeff], conditions: &'a [u16] }` (`lib.rs`, `Copy`): rules, compat flags (D-014, D-056 …), trace, the compiled scenario (scaled enemy for `instance_on_layer`, the toggles T-05, T-07, T-08, T-11, T-34), the attack's dynamic terms and the build's condition ids. `ev::kernel::point(cx, ra, inst: &Instance, st, view)` (was `point(ra, st, view)`); `MechanicEv::ev_instance(cx, inst, ra, st, out, view, acc)`, `MechanicEv::ev_procs(cx, inst, ra, st, out, procs)`, `MechanicMc::mc_instance(cx, inst, ra, st, ev, out, rng, sink)` (approved breaking; `mechanic_skeleton!` follows). |
| ENG-1 (b), (d) | **Better fix of the same scope for (b)**: `McSink.damage: [(SourceKind, f64)]` is replaced by `McSink.hits: SmallVec<[DerivedHit; 2]>`, derived instances on the weapon side that the simulator evaluates once per view of pass V (both `og_present` timelines) or routes once, instead of a per-view damage array: a per-view array would make every damage mechanic call `instance_on_layer` for four views itself, while weapon-side emission keeps the enemy side in one place and the mechanic called once per instance (E-8.16 ordinals advance once). `McSink.procs: SmallVec<[ProcApply; 4]>` (was `(StatusType, Anchor)`): `ProcApply { status, anchor, source, stacks, duration, snap: Option<ProcSnapshot> }`, so a Toxic Lash forced Toxin DoT (00 E-14, no "+1") inserts per 03 §6.2, E-3.4. New `McSink.g_mult` (×G of the instance, `random_multiplier` 04 §3.2; 1 by default, manual `Default`), `McSink::new`, `clear`. `EvAcc.hits: SmallVec<[DerivedHit; 2]>` (typed extra hits; `extra` is the kernel's expected damage of them). |
| ENG-1 (c) | New module `crates/wfd-engine/src/instance.rs` (owner proposed: T14): `InstanceKind { Direct, Radial, ExtraHit, Duplicate, LingeringTick }` (08 §4.1), `Instance<'s> { kind, anchor, attack, shot: &ShotRec }`, `TierOutcome { Rolled { k, c }, Expected { dist: TierDist, c: [f64; 3] } }`, `ProcOutcome { Rolled([u8; N_ST]), Expected(ProcMass) }`, `InstanceOutcome<'s> { inst, part: HitPart, w: HitWeaponSide /* at crit factor 1 */, tier, procs }`, `DerivedHit { source, kind, w, crit_scaled, weight, status: XhProc, class: InstanceClass, gate_factor }`, `ProcApply`. Test `instance_contract_types_are_copy`. |
| ENG-2 | `compile/conditions.rs`: `CompiledCondition { source: EffectRef, key: EffectKey, class: ClassSet, kind: CondKind }`, `CondKind { Stacks(Box<StackCond>), Switch { on, period }, Target(TargetPred) }`, `StackCond { gain: Cond, active: Cond, stacks: Option<StackModel> }` (rank applied). **Placed on `CompiledScenario.conditions: Vec<CompiledCondition>`**, allocated at L0 like the `mech.<n>` slots, not on `CompiledBuild` as the reviewer wrote: the id must be stable from L1 (a pick's `Coeff` carries `CondStacks(id)`) to L4 and across the optimizer's candidates. The build part is `CompiledBuild.conditions: SmallVec<[u16; 4]>` (active ids, ascending, ≤ `MAX_COND_VARS`) and `SparseContrib.conditions: SmallVec<[u16; 1]>`. The "slot terms" are the `Coeff`s that read the condition (no duplicate field). Dynamic terms reach the kernel through `EvalCtx.coeffs` (the reviewer's "pass `&[Coeff]` to point"; no `ResolvedAttack.dyn_terms`). The id is the `u16` of `StateVar::CondStacks`, `StateVar::Switch`, `GateSet::ids`, `McEventKind::ConditionExpiry`/`Switch`, `McState.conditions`/`switches`; `PointState.cond_stacks`/`switch_on` are indexed by the position in `CompiledBuild.conditions`. `MAX_COND_VARS` documented as the per-build limit (L2 rejects more). |
| ENG-3 | `schedule/mod.rs`: `ShotRec.melee: Option<MeleeHit>`; `MeleeHit { kind: MeleeKind, input, strike, s_phys: [f64; 3], forced: [f64; N_ST], r_in, heavy, m, m_b, gain, gain_extra, n_anim, n_thr, gunblade_pellets }` (`Copy`); `MeleeKind` = the 13 kinds of 07 §7.1; `ShotFlags::{SLAM, RADIAL, MELEE_HIT, STEALTH_OK, MELEE_CONTACT, ANIM_READ, INPUT_START}` (bits 7-13; 07 §7.5). |
| ENG-4 | `resolve/composition.rs`: `ratios(ctx, base, sv, stance_phys, el, conv: &[ConvResolved], tw: &TargetWeakness)` (approved breaking); `ConvResolved { from: DamageTypeSet, to: ConvTo { Type(t), TargetWeakness }, fraction }`, `MAX_CONVERSIONS = 2`; `TargetWeakness { convert_to: Option<DamageType>, element: Option<DamageType> }` (Table 4.10-A per layer: Reactive Storm skipped on OG, Sentient Incision COR on OG); `ComposeInputs` (shares, P_t, pt, E_t, weakness value, conversions, the two `TargetWeakness`) in `ResolvedAttack.compose`; `compose(ctx, c, stance_phys, og, immune) -> Composition { ratio, ratio_q, w }` for per-strike (EC-01-34, `MeleeHit.s_phys`) and per-layer recomposition. `ResolvedAttack.ratio_q_og: Option<DamageVec>`, `StatusResolved.w_og: Option<[f64; N_ST]>`. `ElemEntry.weakness: bool` and `ElemOutcome.weakness: f64` carry the `target_weakness` entries, whose type is chosen per layer. |
| ENG-5 | `ResolvedAttack.{m_og, dot_only, g_extra_pellets, target: TargetTerms}`; `TargetTerms { vuln: [DamageVec; Layer::N] /* both E-5.19 groups folded */, strips: ArmorStrips, flat_per_hit }`; `StatusResolved.{dot_vuln, heat_inherit, heat_inherit_faction}` (the last is M-2's row). |
| ENG-6 | `resolve/scalar.rs`: `ABuckets { a, a_w }`, `base_scalar(ctx, base, a: ABuckets, g_f, co)` (approved breaking), `ScalarY.y_per_cx` and `ScalarY::at_split(c, c_x)` (04 E-4.3 `cond_flat_excluded`; `at(c)` = `at_split(c, 0)`, now implemented). `ResolvedAttack.a_w`; `CoResolved.{flags: CoFlags, mproj: MprojMode, c_x}`. Only two buckets: the registry has `base_dmg` (A, A_m on melee projectiles) and `base_dmg_universal` (A_w), so the reviewer's third `a_m` field would duplicate `a`. |
| ENG-7 | `CompiledBuild { attacks, sv, elements: SmallVec<[ElemOutcome; 2]>, coeffs: SmallVec<[SmallVec<[Coeff; 4]>; 2]>, mechanics: SmallVec<[MechSet; 2]>, conditions, sources }`, all per build attack k (approved breaking); `CompiledBuild::position`. `BuildPoint { attacks, sv, elements: &[ElemOutcome], coeffs: &[SmallVec<[Coeff; 4]>], mech: &[MechSet], conditions }`. `CompiledItem.per_attack` documented in build-attack order. Test `point_borrows_every_per_attack_part`. |
| ENG-8 | `Engine::resolve_point(cs, x: &BuildPoint, attack, gates: GateAssign) -> ResolvedAttack` (T13); `Engine::resolve` now delegates to it with `GateAssign::Mean` (implemented); `GateAssign { Mean, Fixed(u8) }` (`resolve/mod.rs`); `CompiledBuild::point()`. |
| ENG-9 | `enemy/layers.rs`: `InstanceClass { radial, melee: Option<bool> /* None = special, no dr_class */, tick, ms_att }`; `TargetStateView.{class, adapt_res, shield_up}`; new `instance_on_layer_types(..) -> DamageVec` (`instance_on_layer` unchanged, its sum); `LayeredHit.gate_factor` replaces `weak_point` and `tick` (g of E-5.25); `RouteOut.{og_broken, sh_broken}`; `route_layered(ctx, dmg, pools, t, en, thresholds, gate)`. `enemy/scaling.rs`: `ScaledEnemy.{caps_og, status_dr, dr_class, dr_class_og, special_dr: Option<u16>, unique_dr, flags: EnemyFlags, guardian_aura}`, `dr` documented as the innate factor; `scale_enemy(ctx, e, setup, toggles)` (T-28, T-03, T-32). Deviation: the Guardian aura is the scenario constant `ScaledEnemy.guardian_aura`, not a `TargetStateView` field (it never changes during a run). The reviewer counted the parameter additions as additive; they change the signatures of two uncalled `todo!` functions. |
| ENG-10 | `StatusResolved.caps_og`, `ScaledEnemy.caps_og` (03 E-3.2 with `og_present` true). |
| ENG-11 | `PointState.{switch_on: [f64; MAX_COND_VARS], rag, s_flat, og_present, hp_frac}`. |
| ENG-12 | `StateVar::{DistinctBelow(u8), DistinctAtLeast(u8), Switch(u16)}`. |
| ENG-13 | `MeleePlan.light_combo_fixed: Option<f64>` (T-10); `MeleeResolved.{stealth_sdb: Option<f64>, m_ab: Option<f64>, finisher: Option<FinisherMode>}`; `CoResolved.{count: CoCountMode, count_manual}` (T-05); the toggles are also readable through `EvalCtx.cs.toggles`. |
| ENG-14 | `MeleePlan.m_start: Option<f64>` replaces `start_count` (approved breaking); `melee_schedule` computes c(0) of E-7.31 from `ra.melee.initial_combo` and `k_tier` (doc). |
| ENG-15 | `CompiledScenario.ttk_max`. No seed in `CompiledScenario`: `eval.seed` may be `"auto"` (drawn by the frontend), so L0 cannot resolve it; the timeline takes the seed (API-1). |
| ENG-16 | `schedule::event_bound(ra, plan, horizon) -> Result<u64, EngineError>` and `MAX_SCHEDULE_EVENTS = 10^7` (an infinite rate is too long); `Engine::try_schedule(cs, ra, horizon) -> Result<Schedule, EngineError>`; `Engine::schedule` documents the precondition. `Workspace` is the EV warning and error channel: `warn` (deduplicated), `warnings`, `take_warnings`, `fail` (first error kept), `error`, `check`; documented on `Engine::ev`, `Kernel::score`, `Kernel::bound` (a failed score is `Score::WORST`). Test `workspace_carries_warnings_and_the_first_error`. |
| ENG-17 | `stage_registry.rs` doc: the C-21 registration rule for stages without a frozen function. engine.md §14: current ranges and counts (323 ids + TV-00-01, the check derives the list from the documents), the stage-name list split into T09's adapters and the names each implementing task registers, and an executing task for every TV-07 and TV-08 id. work-breakdown.md is the manager's (below). |
| ENG-18 | engine.md §8.2 holds the current E-8.16 and E-8.17 verbatim (anchors block, `hit_frac`, `xd/`), copied from 08 programmatically. |
| ENG-19 | Order contract on `SourceIndex` (slot, slot-layout position, effect: CDM0+ entries in ascending Incarnon tier, 02 E-2.5); `crit_multiplier_terms` doc follows. `CritResolved.{doughty_rank, doughty}`, `cd_abs` documented without Doughty; new stage `resolve::crit::doughty(r_pun_share, sc_w, b_r)` (02 E-2.5a) with the TV-02-14 test (ignored, T13); `StatusResolved.sc_w` (SC_w that E-2.5a reads). No per-entry CDM0+ array in `CritResolved`: only L3 needs the entries and stores `q`, `q_cond`. |
| ENG-20 | `VolleyInputs.attacks: [AttackIdx; MAX_VOLLEY_MEMBERS]` (8) beside the count; `ChildLink.member` (the member a child hangs off). |
| ENG-21 | `MeleeResolved.{tennokai_window, tennokai_every, wind_up_tk, power_spike, combo_gain_ext, heavy_eff_slam}`; `resolve_combo_refs(b, w, stance) -> MeleeTablesOwned` (T08b). |
| ENG-22 | `BlastFuse.anchor: Anchor`. |
| ENG-23 | `ExtraHitResolved.status: XhProc { Roll, Forced(StatusType), None }` replaces `forced`, plus `dur_add`, `on_pellet`, `on_detonation` (`melee_factor` is folded into `p` on melee attacks, documented); `ExtraHitOut.status` likewise; `SourceKind::FlatOnProc(u16)`. No separate detonation source: a detonation extra hit is the same 04 source (`ExtraHit`), keyed `"xd/"` only for the draws. 08 §8.2 lists no breakdown id for flat damage on proc; `outputs.rs` maps `FlatOnProc` to the effect's `xh.<EffectKey>` id (no new report id; spec question below). |
| ENG-24 | `ObjectiveSpec.units: SmallVec<[(EvalUnit, f64); 2]>` replaces `attacks` (the reviewer's first option; nothing constructs `ObjectiveSpec` yet), `ObjectiveSpec::attacks()` lists the members. The `combined` flag alternative could not express 08 §10's Σ_u over units that include a combined unit. Test `objective_attacks_are_the_units_members_once`. |
| M-3 | Engine part: the 05 §13.1 gate at lowering is documented in `compile/buffs.rs` (model-core's `ItemKind::Buff.ability_source` with `EnemyFlags::ABILITY_DEBUFF_IMMUNE`, now in `ScaledEnemy.flags`); the reviewer's (a)-(c) were replaced by model-core. |
| M-4 | `ArmorStrips.companion` (Σ_add), docs for `points` (`strip_points`) and `flat` (s_flat from `strip_flat_per_hit`); `effective_armor` doc with Σ_add; `TargetTerms`, `PointState.s_flat`. |
| API-1, C-32 | `Engine::timeline(cs, cb, unit, view, req: &TimelineReq)` with `TimelineReq { seed, run, limit }` (`mc/mod.rs`; approved breaking); `Engine::units(cs, cb) -> Vec<EvalUnit>` in `CalcReport.groups` order (T17). |
| API-3 | No engine part (superseded by the T02c-R5 ruling: no `embedded` feature). |
| API-6 | `compile/sets.rs` doc: the count is `wfd_model::sets::set_counts`, never counted in the engine. |
| API-16 | `compile/pick.rs` doc: per-rank values through `wfd_model::RankCurve::value`. |
| DC-4 | The kind's skeleton exists (model-core); the contract carries its output (`ProcApply.stacks` = N of E-4.20) and its trigger (`InstanceOutcome.procs` with KND and LIF). |
| DC-11 | `ElemEntry.dot_scaling: bool` (resolved default of 03 §9.3) and `ElemOutcome.elem_dot` (01 E-1.15); `combine` leaves `elem_dot` and `weakness` to L2 (documented). |
| LINT-GLAIVE | No part in engine files (the lint is the crates fixer's). `cargo xtask lint-engine` reports the two known findings (`compile/melee.rs:30`, `mc/keys.rs:36`) and no new one. |
| C-31 | `EngineError` is `#[non_exhaustive]`; `error.rs`, `cancel.rs`, `Cargo.toml` (comment) and the `lib.rs` crate doc name T17 as owner and the C-21 rule. work-breakdown.md §8 is the manager's (below). |
| C-33, T02d-1 | engine.md §7.9: band 2 per E-8.26 and "greater is better: lower band, then higher primary, tie, tie2"; the "Why the TTK bound is valid" band-2 sentence; `ev/score.rs` doc no longer calls it a conflict. |
| C-34 | engine.md §1-§6 and §14 rewritten to the code; §7.1 (`point`, `PointState`), §7.4 (`resolve_point`), §7.7 (`SourceKind`), §7.9, §8.1 (`McState` of 08 §6.2, heap key `(τ̂, phase, sub_key, seq)`), §8.2, §8.3 (two timelines), §8.4 (timeline seed), §9 (`Engine::units`), §11.1 (`TraceEntry.value`, `TraceSink`), §15 (`Cancelled`, `#[non_exhaustive]`, `message()`/`messages()`, where errors and warnings arise). |
| C-35 | engine.md §1 states `Result<McOut, EngineError>` and `Result<Timeline, EngineError>`; `Engine::mc` doc carries the note for T33 (keep the EV ranking on `Cancelled`). |
| C-36 | Answered by the spec round: 02 E-2.5 orders CDM0+ entries by ascending Incarnon tier and states that Incarnon perks are the only CDM0+ source (no custom stat). So `CompiledScenario.cdm0_plus_fixed` is not added (it would always be empty); the order is the `SourceIndex` contract (ENG-19). |
| C-37 | As ENG-19: `CritResolved.doughty_rank`, `doughty`, the `doughty` stage; never part of `cd_abs`. |
| T02d-6 | No part in engine files (`crates/wfd-opt/Cargo.toml`, work-breakdown.md §8). |
| T03b-R2 | `OrderKey.sub_index` doc: `arcane<n>` sub-index n, `inc<t>` t (UNVERIFIED until 01 §4.10.1 words it). |
| T03c-TriggerScaling-Wave | `ShotRec.strike_mult` doc: light and slide strikes and waves S_j (E-7.20), heavies and heavy waves H_j (E-7.20b). |

Breaking changes made: the approved ENG-1, ENG-4, ENG-6, ENG-7, ENG-14, API-1/C-32; and, outside the approved list,
on uncalled `todo!` items with the reviewer's own fix: ENG-9 (`scale_enemy`, `route_layered` parameters,
`LayeredHit` fields), ENG-23 (`ExtraHitResolved.forced`, `ExtraHitOut.forced` → `status`), ENG-24
(`ObjectiveSpec.attacks` → `units`), C-31 (`#[non_exhaustive]`). No test pinned an old contract; new tests:
`instance::tests::instance_contract_types_are_copy`, `compile::build::tests::point_borrows_every_per_attack_part`,
`ev::opt_kernel::tests::{workspace_carries_warnings_and_the_first_error, objective_attacks_are_the_units_members_once}`,
`mc::events::tests::a_new_sink_multiplies_by_one`, `resolve::crit::tests::tv_02_14_doughty_rounds_to_a_tenth_and_caps_at_50`
(ignored, T13).

### Edits outside this area's files (ruling 5)

- docs/architecture/domain-model.md §12.2 (state variables paragraph): the sentence "the `id` of `CondStacks` indexes
  the compiled build's condition table, … the slot and coefficient it feeds" contradicted ENG-2 as implemented; it now
  names `CompiledScenario.conditions`, the L0 allocation, `SparseContrib.conditions`, the build's active ids, the
  `Coeff` terms, and the new `StateVar` variants of ENG-12. No other model or generated file changed.

### For crates (wfd-opt, wfd-server)

- T32/T33 (`wfd-opt`): build `ObjectiveSpec.units` (one unit for the TTK metrics) and `BuildPoint` with the per-attack
  slices and `conditions`; read `Workspace::check` after `Kernel::score`/`bound`; match `EngineError` with a wildcard
  arm (`#[non_exhaustive]`). Nothing in today's `wfd-opt` code breaks.
- T34 (`wfd-server`): `/api/timeline` resolves `TimelineRequest.seed` (else the scenario's `eval.seed`; 422 when that
  is `"auto"`) into `TimelineReq { seed, run, limit }` and a `{ group: n }` target through `Engine::units`.
- The LINT-GLAIVE lint must keep exempting the two known identifiers; this pass adds no item-name identifier.

### For data

- Nothing required. The engine reads `EffectDef.dot_scaling` (DC-11) and `ElemSel::TargetWeakness` (Sentient
  Incision) as model-core defined them.

### For the manager (work-breakdown.md, optimizer.md; T41 for domain-model.md §18)

- §8 ownership: `crates/wfd-engine/src/instance.rs` → T14 (the instance contract the mechanics own; T15a and T16
  change it through CONTRACTS.md); `crates/wfd-engine/{Cargo.toml, src/error.rs, src/cancel.rs}` → T17 (C-31);
  `crates/wfd-opt/Cargo.toml` → T32 (T02d-6).
- T09: acceptance "every TV id of 00-09 (156 + TV-00-01)" → "(the ids the documents hold: 323 + TV-00-01 at this
  review)"; Provides: adapters for the frozen stage functions, the C-21 rule for the stages of engine.md §14 that later
  tasks register (`faction`, `zaw_assemble` T13; `melee_timing`, `combo_gain`, `heavy_hits` T08b; `heat_strip`
  T15a/T15b; `parity_buckets` T16).
- Acceptance additions (engine.md §14 assignment): T08b TV-07-17 … -28, -31; T13 TV-07-29, -30; T15a TV-08-17, -19,
  -24 … -26, -29 … -32; T15b TV-08-03 (EV), -18 (EV), -20, -21, -27, -28; T15c TV-08-22; T16 TV-08-18 (MC), -23.
- Provides additions: T08a `event_bound` (ranged), `Engine::try_schedule`; T08b `event_bound` (melee),
  `resolve_combo_refs`; T13 `Engine::resolve_point`, `compose`, `doughty`, `ScalarY::at_split`; T07
  `instance_on_layer_types`; T16 `Engine::timeline` with `TimelineReq`; T17 `Engine::units`; T06 the condition table
  (`CompiledScenario.conditions`, `SparseContrib.conditions`, `CompiledBuild.conditions`) and the per-attack
  `CompiledBuild`.
- optimizer.md (T41): `ObjectiveSpec.units`, the per-attack `BuildPoint`, `Workspace::check`.
- domain-model.md §18 (T41): `SparseContrib` lists `max_entries` (T02a) and `conditions`; `ElemEntry` gains `weakness`
  and `dot_scaling`; `CompiledItem` lives in `compile/pick.rs` with `readers`.

### For the spec round

- 08 §8.2 names no breakdown source for flat damage on proc (Cascadia Empowered, 04 §5.4), although 08 E-8.22 counts
  it in `direct_h`; the engine reports it under the effect's `xh.<EffectKey>` id until 08 names one.

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `gen-ts --check`, `gen-schema --check`, `doc-check` pass. Nothing the frontend
consumes changed (no generated TS, message key or toggle descriptor), so the frontend checks were not rerun.
`cargo xtask lint-engine` reports the two known "Glaive" findings (`compile/melee.rs:30`, `mc/keys.rs:36`), left to
the crates fixer's LINT-GLAIVE change.

---

## 2026-11-27 · Contract review fixes (crates)

Area: `crates/wfd-data/**`, `crates/wfd-buildcode/**`, `crates/wfd-datagen/**`, `crates/wfd-opt/**`,
`crates/wfd-server/**`, `xtask/**`, and overview.md, optimizer.md, server-api.md (non-DTO parts), testing.md,
frontend.md, pipeline.md and work-breakdown.md (task sections and §8, this pass only). Input: the items of
`docs/project/inputs/contract-review-pass1.json` assigned to the crates area, under the manager's rulings above; built
on the merged model fixes (`Bundle.retired_keys`, `wfd_model::sets`, `RankCurve::value`,
`RivenTraitDef.vintage_companion`, `CapacityReport.riven_defaults`, `CalcReport.riven`, `DataEvent::Failed.report`,
`MeleePlanKind::ALL`, the override-file types of `curated.rs`). Every item was checked against the code and the spec
first. No model type, generated file or message key changed; `BUNDLE_SCHEMA_VERSION` stays 1.

### Changes per item

| Id | Change (types, signatures, files) or reason |
|---|---|
| API-2, DC-28 (header) | `wfd-data` `codec.rs`: `pub struct BundleHeader { schema_version, data_version, content_hash: [u8; 32], created_at, game_baseline, licences: Vec<LicenceNotice>, counts: BundleCounts }` (serde derives; the field order is the postcard layout of pipeline.md §8.2) and `pub struct BundleCounts { weapons, items, enemies, frames, stable_keys }` (u32); `pub fn read_header(&[u8]) -> Result<BundleHeader, DataError>` (magic, prefix schema version, header decode; no hash, no body; `todo!("T04")`); `decode_bundle` documented as starting with it. Re-exported at the root. `serde` moved from dev- to normal dependency of `wfd-data` (existing workspace dependency). Tests: `tests/api.rs` `signatures_of_the_contract_review`, `bundle_header_is_plain_data`; ignored T04 assertions in `tests/load.rs` (round trip reads the header; `foreign_files_are_rejected` checks `read_header`). |
| API-4, DC-28 (encoder) | Reviewer's second option, chosen over a `zstd` feature: no C library in the run-time path, no feature combinations, no root-manifest change. `build.rs` keeps zstd level 19 for the embedded bundle; `encode_bundle` (run time: `wfd-datagen build --bundle`, in-app refresh) compresses with `ruzstd`'s pure-Rust encoder at its fastest level, the only compressing level ruzstd 0.9.1 implements (checked in its `src/encoding/mod.rs`: `Default`, `Better`, `Best` are "UNIMPLEMENTED"); the format is one zstd frame either way. Stated in `codec.rs`, pipeline.md §8.2, overview.md §3.1 (`wfd-data` row). |
| API-3 | Superseded by the T02c-R5 ruling (no `embedded` feature): `GameData::embedded` doc (fixture fallback with a `cargo:warning`, `xtask dist` refuses a fixture bundle), `tests/load.rs` comment, AD-11, pipeline.md §8.2, T04 and T39 updated (T02c-R5 below). The reviewer's side remarks (a broken `data/generated/` blocks recompiling `wfd-datagen`; regenerations rebuild `wfd-data`) stay as they are under the ruling. |
| API-5 | `GameData::is_retired(&self, StableKey) -> bool` (implemented: `Bundle.retired_keys` contains the key); `resolve` doc: retired key → `doc.item_retired` dropped with a warning, a key in neither list → `doc.key_unknown`. `wfd-datagen` `StableKeySource::Embedded` and `PipelineConfig::in_app` documented as taking the embedded bundle's `stable_keys` followed by its `retired_keys` (doc only, no type change: the union is what key assignment needs; the output splits it again). Test: pinned signature; ignored T04 assertions in `every_stable_key_is_indexed`. pipeline.md §5.3, §8.3, §9.2. |
| API-6 | `legality::set_counts` now delegates to `wfd_model::sets::set_counts(gd.bundle(), b)` (body written); doc lost "when `companion_kind` allows them" (declared companion pieces count; E-9.41 is a violation of `check`). |
| API-7 | `crates/wfd-opt/Cargo.toml`: `wfd-buildcode = { workspace = true }` (no cycle; pure Rust). `optimize` doc: it fills `RankedBuild.code` with `wfd_buildcode::encode` of `GameData::to_doc` of the ranked input. overview.md §3.1 row and diagram, optimizer.md §1, `Cargo.lock` (dependency edge only). |
| API-9, M-10 | Option (a), doc only: `optimize` doc, `presets.rs` doc, optimizer.md §1 ("Keys and scenario of the results"), §7 step 1, §10.2: every `RankedBuild.input` carries the scenario it was scored in (window, T-09, T-20, portfolio row's buffs, T-03 `body`, preset window and T-02 `all_max`; `toggles.capacity` stays the input's), so `/api/calc` reproduces `score` (08 §10 as the spec round reworded it). Ignored T33 test `ranked_builds_reproduce_their_score`; testing.md §6 row; T33 Provides and acceptance. |
| API-10 | `finalists.rs` doc and optimizer.md §7 step 3: re-rank by the MC mean when the metric is `dps_window` and the E-8.24 flag fires for any finalist (`opt.log.mc_rerank`, `RankedBuild.ev_rank` keeps the EV rank); other metrics report only; "rank by MC mean" stays a UI option. T33 Provides. |
| API-12 | `legality::riven_class(gd, WeaponId) -> Option<RivenClass>` (E-9.50) and `legality::riven_traits_for(gd, WeaponId) -> Vec<&RivenTraitDef>` (T2, T5, no `vintage_companion` trait on companion rivens), `todo!("T04")`. `riven.rs` doc and optimizer.md §6.2 step 6 use them and define `quality` as u of 04 E-4.18 (u = 1 gives e_1: v_hi for a bonus, v_lo for a curse). |
| API-13 | `legality`: `PickPolarity { Polarized(Polarity), Unpolarized, Unknown }` (E-9.14 and E-9.19 treat "no polarity" and a riven's `unknown` differently, which the reviewer's `Option<Polarity>` could not carry: better fix of the same scope), `SlotCost { drain: i16, polarity: PickPolarity, default_drain: bool }` with `SlotCost::min_charge(&self) -> i16` (drain lower bound for `MainCandidate.drain` and the suffix table), `slot_cost(gd, b, slot, &Pick) -> Option<SlotCost>` (E-9.12, E-9.59, X-STANCE), `slot_charge(SlotCost, Option<Polarity>) -> i16` (E-9.14 c_ω, or −β_ω of E-9.15 for stance and aura mods), `CapacityModel<'a>` with `new(gd, context: &'a Build, mode, forma)` and `report(&self, &[(SlotId, SlotCost)]) -> FormaReport` (slot ids for `riven_defaults`); `min_forma_with` documented as this model over the build's own slots. Bodies `todo!("T04")`. `capacity.rs`, `problem.rs` (`MainCandidate.drain`) docs, optimizer.md §5.2, T32 Provides ("calls the legality capacity functions", no DP of its own). |
| API-14 | `legality::TraitRole` is now `pub use wfd_model::api::TraitRole` (same variants, a superset of derives; no implementation existed), so `CalcReport.riven` copies `TraitRange` fields unchanged; `riven_range` and `GameData::schema` docs: the hint travels in `CalcReport.riven`, `RivenTraitSchema.range` stays absent. `routes/calc.rs` doc, frontend.md (`RivenEditor`). |
| API-15 | `min_forma` doc names `CapacityReport.riven_defaults` (E-9.59, TV-09-18); `SlotCost.default_drain` and `PickPolarity::Unknown` carry the inputs. |
| API-16 | `legality::fuse_valence(u16, u16) -> u16` (E-9.71) and `legality::shard_cav(gd, b) -> u8` (N_cav), `todo!("T04")`; TV-09-01 through `slot_cost`/`slot_charge`, TV-09-06 through `wfd_model::RankCurve::value`: T04 acceptance text names each. |
| API-17 | Doc: `optimize` doc, optimizer.md §1, frontend.md (persistence), T33 and T35 sections: `input.x` maps every local key of the request and the optimizer resolves the key lists through it. |
| API-18 | work-breakdown.md: T33's acceptance runs the request fixture `crates/wfd-opt/tests/fixtures/opt_rifle.json` (T33's, written in the `x`-mapped form of `scenarios/real/` so it resolves on the mini and the real bundle) from `cargo test -p wfd-opt`; the CLI line moved to T34, whose `calc` line now uses `data/fixtures/scenarios/real/braton_prime_lancer_l100_sp.json`. Ignored T33 test `rifle_request_fixture_runs`. |
| API-19 | `wfd-opt`: `OptError::Cancelled` (cancel before the first scored build; `message()` = `engine.cancelled`, an existing key, so no new message key; the terminal event is `Cancelled { result: None }`) and `pub fn validate(engine, data, req) -> Result<(), OptError>` (`todo!("T33")`; the 422 path of `POST /api/optimize`). `optimize` doc: the input build is scored right after compiling the scenario, so every later cancel has a result. Tests `validate_signature`, `opt_error_messages` (extended). server-api.md §8.1, §8.3, optimizer.md §1, §9, `routes/optimize.rs`. |
| API-21 | Docs: `wfd_buildcode::encode` (input must already carry `x`; callers encode `GameData::to_doc`), `decode` (route flow decode → resolve → to_doc; warnings and `retired_items`), `GameData::to_doc`, `routes/{build,calc}.rs`, server-api.md §7 paragraph. No `encode_resolved` helper (optional in the item; the flow is two calls). |
| API-22 (approved breaking) | `normalise_stances(raw, stance_ids: &BTreeMap<Box<str>, StanceId>, report)` and `heavy_def(w, tables, rules, report: &mut Report)`; T18 is the only caller (none exists). work-breakdown.md T02c block, pipeline.md §5.3. |
| API-23 | DTO done by model-records; docs: `DatagenError::Validation` (sent as `DataEvent::Failed.report`), `routes/data.rs`, pipeline.md §9.2, T34. No accessor added: the variant's field is public. |
| M-6, DC-18 | Types are model-core's (`curated.rs`); here: pipeline.md §5.3 rows name `WeaponOverrideFile`, `AttackOverrideFile`, `EnemyOverrideFile`, `EnemyAliasFile`; §6.1 names every authoring type, the owners of `overrides/` and `aliases/` and that curators author against `schema.json`; T18 Provides reads them. DC-18's `stance/` corrections need no new type: `stance/` files are `CuratedKind::Stance` item files. |
| M-7 | `GameData::enemy_detail` doc (the 05 §4.1 defaults), frontend.md (`EnemyPicker` applies them). |
| M-8 | `min_forma` doc: mode `current` reads `Option<Polarity>` maps (absent = innate, `null` = Forma'd to none). |
| M-9 | pipeline.md §5.3 (role from `overrides/attacks/`), T18 Provides. |
| M-11 | `keys.rs` doc lists the six skipped fields and `Toggles::default()`. |
| M-12 | `GameData::schema` doc lists class `u`. |
| M-18 | `GameData::resolve` and `schema` docs, `import_inspiration` doc (`p.u` → `toggles.ability_combo`), T10 Provides, frontend.md (`CustomStatsDialog`). |
| M-19 | pipeline.md §7 new check row "Squad auras" (error), `validate/mod.rs` doc, T19 and T25 rows. |
| DC-8 | pipeline.md §5.3 row "Primary Compression" (`compression_eff`, `compression_mode`), T18 Provides. |
| DC-14 | pipeline.md §5.3 Frames row (`[[frame.passive]]`), T03b and T18 Provides. |
| DC-19 | Owner named: T03b owns `data/curated/rules/game_constants.toml` (owner of `rules/`, pipeline.md §6.1; T03b Owns line and §8). 04 §2.5's D1-D6 table is the fifth spec table `co_defaults` (pipeline.md §5.2 example, §8.1 `spec/` list, T18 Provides); `spec_tables/mod.rs` test `pipeline_md_example_parses` pinned four tables and now pins five (updated to the new contract). |
| DC-21 | pipeline.md §7 "durations ≥ 0 (0 = no expiry)", `validate/mod.rs` doc, T19. |
| DC-29 | pipeline.md §8.1 `enemies/<module>.json` (split by wiki sub-module), §6.1 and T25 "27 custom stats (26 plus the companion input)". |
| LINT-GLAIVE | `xtask/src/lint_engine.rs`: `model_vocabulary()` adds every `MeleeClass::ALL` variant and `wiki_name()` and every `MeleePlanKind::ALL` variant; new `spec_vocabulary(root)` reads `docs/mechanics/0N-*.md` at lint time (via `spec_sync::read_mechanics`, `split_cells`): the leading identifier of each code span in the first column of every `\| ID \| Symbol \|` table (`symbol_table_ids`), and the whole-identifier quoted strings from the `E-8.16` line to the next heading of 08 (`mechanic_id_strings`); empty without `docs/mechanics/` (test workspaces), an error when 08 has no such ids. `lint_workspace` exempts the union; `Report.spec_vocabulary` counts. Tests `melee_classes_plans_and_spec_identifiers_are_exempt` (`MeleeClass::Glaive`, `PlanKind::GlaiveCycle`, `"glaive_volatile"`, `glaive_throw_ct`, `part_sonar_mult` pass; `glaive_prime`, `"Glaive Prime"`, `sonar_bonus` fail) and `spec_tables_and_draw_ids_are_read`. `cargo xtask lint-engine` now passes on the current engine (504 spec identifiers). overview.md I-2 and testing.md §2.5 amended. |
| ENG-17 | work-breakdown.md: §2.2 rule (a task that writes a stage function later adds its own `stage_registry.rs` entry through CONTRACTS.md; T09 registers what exists), T09 Provides and acceptance (every TV id of 01-09 read from the Markdown, 323 + TV-00-01 on 2026-11-27), every TV-07 and TV-08 id assigned: T08b TV-07-17, -19, -20, -21 (table used), -23..-28, -31; T13 TV-07-22, -29, -30; T14 TV-07-18; T18 TV-07-21's heavy hit lists; T15a TV-08-17, -18 (EV), -19, -24, -25, -26, -28..-32 and TV-07-28's dps_burst; T15b TV-08-20, -21, -27; T15c TV-08-22; T16 TV-08-23, -18 (MC). The stage names of engine.md §14 and its TV ranges are the engine fixer's (C-34). |
| ENG-18, C-34 | No part in these files: engine.md belongs to the engine fixer (ruling C-34). |
| C-31 | work-breakdown.md §2.2 rule, T17 Owns (`Cargo.toml`, `error.rs`, `cancel.rs`), §8 row. `EngineError` `#[non_exhaustive]` is the engine fixer's. |
| C-35 | Note for T33 in `optimize` doc, `finalists.rs` doc and optimizer.md §7 step 3 (a cancelled MC keeps the EV-ranked finalists). engine.md §1 is the engine fixer's. |
| C-40 | T12 Owns and the §8 row gain the root `playwright.config.mjs` shim. |
| T02b-1 | work-breakdown.md T02b block (`min_forma_with`), optimizer.md §5.2 (`CapacityRule::effective`, through `CapacityModel`). |
| T02b-3 | work-breakdown.md T02b block, T11 Provides (warnings appended in document order), pipeline.md §8.3, `GameData::resolve` doc, `routes/calc.rs` doc. |
| T02b-4 | work-breakdown.md T02b block and T10 Provides (three-tuple). |
| T02c-R1 | pipeline.md §5.2 example: "Data attack" after "Attack" (12 columns); the spec-tables test now asserts the example's header equals the 04 §2.14 header row. |
| T02c-R2 | §2.2 rule, T18 Owns and §8 row: the shared datagen files to T18, changed by T05 and T19 through CONTRACTS.md. |
| T02c-R3 | T05 Provides and acceptance (`check_updates` with a mock-HTTP test), T34 Provides, `routes/data.rs` doc. |
| T02c-R4 | Ruling recorded: work-breakdown.md §2.3 and testing.md §10 (`cargo xtask ci` not a merge gate before T38; `--keep-going` informational). No change to `ci.rs`. |
| T02c-R5 | AD-11 fallback sentence reworded (mini fixture plus `cargo:warning`; `xtask dist` refuses a fixture bundle), pipeline.md §8.2, T04 and T39, `GameData::embedded` doc. |
| T02c-R6 | AD-13, overview.md §2 diagram, §3.1 `wfd-server` row and §4 item 5, pipeline.md §9.2, T11 Provides (`data/spec_tables.toml`; embedding through `build.rs` into `OUT_DIR` with an empty placeholder; refresh then fails with `DatagenError::Config`); `PipelineConfig::in_app` doc states why `validation` is `None`. |
| T02c-R7 | pipeline.md §4.1 absent list (`loadstring`, `loadfile`; `require` is the stub). |
| T02d-2 | T11 Owns and §8 row (the data-status and image handlers in `routes/{data,img}.rs` until T34). |
| T02d-3 | server-api.md §2: 501 `api.not_implemented`. |
| T02d-4 | optimizer.md §1 `pub cancel: CancelToken`. |
| T02d-5 | optimizer.md §9 job-id stamping. |
| T02d-6 | T32 Owns and §8 row: `crates/wfd-opt/Cargo.toml` (T33 through CONTRACTS.md). The dependency added for API-7 is this pass's, recorded here. |
| T02d-7 | Closed: `"api.not_implemented": "Not available yet: {route}."` is in `frontend/src/i18n/en/server.json` (checked); nothing to do. |
| T03b-R3 | Spec text is the spec round's (05 §4.5). pipeline.md §5.3 "Enemy special DR": a row without a module record is reported, not an error, and attached when the record appears. |
| T03b-R5 | Code and server-api.md §5.6 were model-records'; frontend.md `OptionsPanel` states that `opt.` fields and `custom` controls are not rendered by the generic panel. |

### Other documents updated to describe the code

overview.md (§2 diagram, §3.1 `wfd-data`, `wfd-opt`, `wfd-server` rows and dependency diagram, §4, AD-11, AD-13, I-2),
optimizer.md (§1 API, `OptError`, result fields `capacity`, `riven_sets`, `gap_classes`, `ev_rank`, `violations`,
§5.2, §6.2, §7, §9, §10.2), server-api.md (§1.2 step 2, §2, §7, §8.1, §8.3), testing.md (§2.5, §6, §10), frontend.md
(§4 tree, §5 persistence), pipeline.md (§4.1, §5.2, §5.3, §6.1, §7, §8.1-§8.3, §9.2), work-breakdown.md (§2.2, §2.3,
T02b, T02c, T02d, T03b, T04, T05, T08b, T09, T10, T11, T12, T13, T14, T15a-c, T16, T17, T18, T19, T25, T32-T35, T39,
§8).

### Edits outside the area's files (ruling 5)

- `Cargo.lock`: the new dependency edges (`wfd-opt` → `wfd-buildcode`, `wfd-data` → `serde`); no new package.
- None else: no model file, generated file, fixture, curated file or frontend file changed.

### For engine

- ENG-17: freeze the names and signatures of the stage functions engine.md §14 names without a function (`faction`,
  `melee_timing`, `combo_gain`, `heavy_hits`, `zaw_assemble`, `heat_strip`, `parity_buckets`) or rename the §14 rows
  to existing functions; update the §14 TV ranges (TV-01-01..39, TV-07-01..31, TV-08-01..32, …). Under the new §2.2
  rule each implementing task registers its own stage in `stage_registry.rs`.
- C-31: `EngineError` `#[non_exhaustive]` (error.rs). ENG-18, C-34, C-35: engine.md §1-§6, §8.2, §14.
- LINT-GLAIVE needs no engine change: `compile/melee.rs` (`MeleeClass::Glaive`) and `mc/keys.rs` (`"glaive_volatile"`)
  pass the widened lint.

### For data

- DC-19: `data/curated/rules/game_constants.toml` is T03b's (named here); its `GameConstantsFile` type exists. The
  `co_defaults` entry of `data/spec_tables.toml` is T18's when it writes that file.
- DC-29: the fixture's enemy files are already split by wiki sub-module (`data/fixtures/README.md`); pipeline.md now
  matches.

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `gen-ts --check`, `gen-schema --check`, `doc-check` (6 warnings, all on lines this
change did not write) and `lint-engine` pass. No generated TypeScript, message key or toggle descriptor changed, so the
frontend checks were not needed.

---

## 2026-11-27 · Contract review fixes (data)

Area: `data/curated/rules/**` (T03b, T03c tables), `data/fixtures/**` and `crates/wfd-model/tests/{fixtures,
rules_tables,melee_tables}.rs`. Input: the data-area parts of `docs/project/inputs/contract-review-pass1.json` items M-2,
M-6, M-18, API-12, API-18, DC-1, DC-14, DC-16, DC-18 … DC-20, DC-22, DC-23, DC-25, DC-27, C-37, C-38, T02c-R2, T02c-R5,
T03b-R3, T03b-R5, T03b-R6, under the manager's rulings above, built on the merged model fixes (model-core,
model-records) and checked against `docs/mechanics/` as the contract-review spec round left it (fc67d67). The fixture
edits are recorded as a script, `data/fixtures/tools/history/contract_review_2026_11_27.py` (README.md "Tools"), so they
can be audited; `manifest.json` `spec_rev` is fc67d67 and `data_version` `fixture-mini.3`. No model type changed; two
doc comments did (below).

### Changes per item

| Id | Change (files) or reason |
|---|---|
| M-2 | Fixture custom stat `wfd:custom/heatinheritfaction` (key 3726, `inspiration_key` `heatInheritFaction`, `stat = "heat_inherit_faction"`, `value = { param = "value" }`; 00 §6.3, 03 §10.3, TV-03-33), name and stable key; 27 custom stats. domain-model.md §17: "Custom stats (27)", and the row "Heat inherit (D-028) and the inherited faction bonus F_inh (03 §10.3)" with tokens `heat_inherit`, `heat_inherit_faction` (COVERAGE.md and `encoding_check` follow). |
| M-6, DC-18 | No override file is a data-area file (owners T18, T20-T22, T29, work-breakdown.md §8 as the crates fixer amended it). `rules/special_dr.toml` header: the 05 §4.3 part rows, Scaldra `part_dr` and Juggernaut part immunity go to `overrides/enemies/*.toml` (`EnemyOverrideFile`, owner T29, read by T18), not "(T18)". |
| M-18 | Fixture `wfd:custom/abilitycombo` cites the alias rule (domain-model.md §9.3 T-26: resolve moves it into `toggles.ability_combo`); it stays `unmodelled` (an item without effects, `EffectStatus::Unmodelled` doc). `ItemKind::CustomStat.toggle` was not added by the model merge, so the server marks the alias by its `inspiration_key` `abilityCombo` (for T34/T04). |
| API-12 | `rules/riven_traits.toml`: `vintage_companion = true` on the nine companion vintage traits of 09 §12.3 (`zoom`, `recoil`, `ammo_maximum`, `combo_duration`, `critical_chance_slide`, `finisher_damage`, `heavy_attack_efficiency`, `initial_combo`, `chance_to_gain_combo_count`; `W:Riven_Mods` L921-922); header documents the field. Fixture `zoom` carries it too. Test `rules_tables::riven_traits` pins the set and that no spliced trait is flagged. |
| API-18 | No data part beyond a README line: `scenarios/real/*.json` are the documents CLI and smoke checks use; optimizer request fixtures live with their crate (`crates/wfd-opt/tests/fixtures/`, T33). The work-breakdown.md change is the crates fixer's. |
| DC-1 | Fixture Melee Animosity: `per_event = "any_input"`. domain-model.md §17 row "Counters per input …" gains the token `per_event = "any_input"` (checked). |
| DC-14 | Fixture Toxic Lash without `status_duration_add`. Fixture frames Saryn (8003; `passives = [{ stat = "status_dur", value = 0.25 }]`; its Toxic Lash ability's `self_buff` is `wfd:buff/toxic_lash`) and Rhino (8002, below). `rules/frames.toml`: `[[frame.passive]]` rows for Ash (`status_dur_type.SLA` 0.50, `status_dmg_type.SLA` 0.25; 03 §5, TV-03-36), Lavos (`status_dur` 1.00 × `ability_duration`) and Saryn (`status_dur` 0.25), on the base rows (new for Ash, Lavos, Saryn) and copied on their Prime rows ("Variants carry their own list", `Frame.passives`); sources 04 §5.11, `W:Universal_Weapon_Bonuses` L99-103, `W:Ash/Abilities`, `W:Saryn/Abilities/Passive`. Not rows (header says why): Dante (04 §5.6: a `sc_vuln` factor behind a user flag no input carries), and the other 04 §5.6 passives (T25). domain-model.md §17 row "Frame passives (04 §5.11, E-4.14)" (`Frame.passives`; Saryn with Toxic Lash). Tests: `rules_tables::helminth_and_frames` (values, variants equal their base, unconditional), `fixtures::contract_review_encodings`. |
| DC-16 | Fixture: `ability_source` on every buff per 04 §4.2 and §5.7 "Source kind" (true: Roar, ally Roar, Eclipse, Electric Shield, Molecular Prime, Nourish, Piercing Navigator (Ivara augment), Sonar, Terrify, Toxic Lash, Xata's Whisper; false: flat crit chance (T-18 input), Magus Accelerant, Mecha Empowered, Phoenix Talons, Smeeta Charm). 04 §4.2 marks the §5.6 buffs too (the gate reads only target debuffs, so it changes nothing there). Docs of `ItemKind::Buff.ability_source` and `CuratedItemFile.ability_source` cited "OQ-523: Source names a Warframe or Helminth"; they now cite 04 §4.2 (below). domain-model.md §17 row "Warframe-ability debuffs against `ability_debuff_immune` (05 §13.1)" (`ability_source`; Molecular Prime and Terrify gated, Magus Accelerant not). |
| DC-19 | New `rules/game_constants.toml` (T03b's, named by the crates fixer): E-5.4 `steel_path_mult` 2.5, `archon_empowered_base` 2, `archon_empowered_per_player` 0.5, `icebind_base` 3, `icebind_per_player` 1; E-5.5 the k_exi points `k_exi_d0..d4` = 15, 25, 35, 50, 100 and `k_exi_k0..k4` = 1, 1.25, 2.5, 4.5, 6 (piecewise linear, constant outside; the slopes are 05's), `c_exi_defended` 0.25, `c_exi_undefended` 0.375, `health_offset` 900, `base_floor_mult` 1.1; each row cites 05 and `G:slider` / the wiki. Keys `"<equation id>.<name>"`; a stage that needs another game value asks T03b for a row. Fixture `game_constants` equals it. Tests: `rules_tables::game_constants` (key form, sources, E-5.5 slopes), the OWNED list, `every_file_cites_sources`. |
| DC-20 | Applied by model-records (LIST_KEYS and README key (`class`, `weapons`)); verified. Added: `fixtures::rule_rows_follow_the_curated_tables` runs `check_list_keys` over the curated rows whose authoring row is the bundle row (multiplier groups, toggles, riven traits, slot layouts, special DR, faction heads, Helminth, melee heavy_class / attack_triggers / stance_co / finishers), so the real 9-E table passes the extension key rule. |
| DC-22 | Fixture Piercing Navigator `stacks.default_count = 0`; Arcane Crepuscular "+3x" bound as `n2`. |
| DC-23 | (a) fixture `molecular_prime` and `custom_vuln` without type lists (every type) and `dot = none` (with T03b-R6); (b) the fixture's 15 toggle descriptors are the `rules/toggles.toml` rows (T-01 max 600, T-07 and T-20 `percent`, T-13/T-15 max 10, T-24 and T-25 `custom` with T-24's v10 bounds and null default, groups, labels `toggle.<id>.label`); (c) slot layouts are the curated rows (primary and melee gain `inc2`-`inc5`; melee slot order as curated); the Braton, Laetum, Phenmor and Kunai perks (families 1-4) are documented as engine-only fixtures (README, SOURCES.md); (d) the body-part fallback row; (e) Helminth restricted list complete (Eclipse, Roar, Xata's Whisper) and the fixture frame Rhino (8002: abilities from the Public Export / WFCD, Roar's `self_buff` and `helminth_host` = `wfd:buff/roar`) with its Host row. Riven traits gain `inspiration_key`, `pe_tag` (and Zoom's `vintage_companion`) of the curated rows; Hemocyte `mdps_frac` 0.20. Test `fixtures::rule_rows_follow_the_curated_tables` keeps every such row equal to its curated row (citations, and the riven recipes the fixture cannot carry, aside). |
| DC-25 | `rules/mult_groups.toml`: the unused `devouring_attrition` group removed (the reviewer's first option: no `mult` encoding of the ×21 remains to be misused; `random_multiplier` places its factor in G itself, domain-model.md §16.13); the header says so; `rules_tables::multiplier_groups` asserts the absence. |
| DC-27 | No fixture change (the rule keeps bindings in the bundle form, as the fixture does); README "File shapes" states it. |
| C-37 | Fixture Melee Doughty: `stat = "doughty_rank"`, `value = { max = 1.0, rank = { table = [0.5 … 1.0] } }` (b_r), no `per`, status `verified` (the encoding is exact now that the crit stage computes 02 E-2.5a). Test `spec_encodings_of_the_review_fixes` pinned `draft` and `cd_abs` and now pins the new contract. domain-model.md §17 row "Melee Doughty, a per-instance crit-damage term (02 E-2.5a)" (`doughty_rank`); the "Resolved-stat conditions" row's COVERAGE fixture is Primary Plated Round instead of Doughty. |
| C-38 | Fixture Theorem Demulcent: four effects (HEA, COL, ELE, TOX), each `order = "warframe_arcane"`, `when = in_zone`, `value = { param = "<elem>_bonus" }`, and four `percent` params 0 … 1.80, default 0 (04 §5.5 as the spec round worded it; 01 §4.10.1: a zero holds no position); status `verified`. TV-01-38 reads `tox_bonus = 1.80`. |
| T02c-R2 | No part in data files (work-breakdown.md §8, crates fixer). |
| T02c-R5 | README: without `WFD_DATA_DIR` and `data/generated/`, `wfd-data/build.rs` embeds `mini/` with a `cargo:warning`; `data_version` starts with `fixture-` so `xtask dist` refuses the bundle (checked in `contract_review_encodings`). |
| T03b-R3 | As the spec round resolved it (05 §4.5): `corpus:Protea Specter` (the Deadlock Protocol quest boss, `M:enemies/corpus` L7150-7164) joins the `attenuation_unknown` row; "Coda Duets" are the members' spawn form, documented on the Technocyte Coda data-gap row. Spot check in `special_dr_rows`. |
| T03b-R5 | `rules/toggles.toml` T-36 is `custom` (its `opt.` field is written only by the optimizer page), as the `ToggleDescriptor.field` doc already says; the frontend change was model-records'. `toggle_controls_match_their_values`: the custom list (T-36 in, T-08/T-09 out) and "every `opt.` field is custom". |
| T03b-R6 | Ruling applied: fixture target_vuln groups `dot = none`, T-20 `percent`, T-24 and T-25 `custom` (DC-23 (b)); `rules/toggles.toml` T-08 and T-09 are `optional_number` with the one-member-object convention documented on `ControlType::OptionalNumber` (and in the toggles header and server-api.md §5.6), so T12's tested `NUMBER_MEMBER` binding stays. The test checks the two fields serialize as one-member objects and `{}` gives the model defaults. |

Beyond the listed items (the "new model fields of this pass" the rule tables need): `rules/special_dr.toml` sets
`guardian_aura_immune` (M-16) on the 22 Demolisher-family records (both Demolisher rows; 05 E-5.27, `W:Eximus` L116)
and `bolstered_og_factor = 0.25` (M-17) on both Techrot Babau records (05 §4.1, E-5.7, `W:Overguard` L149); the header
lists the flag and the field; `special_dr_rows` checks both and gained the field in its once-per-enemy list.

### Edits outside the area's files (ruling 5)

- `crates/wfd-model/src/rules.rs`: `ControlType` docs (the one-member-object convention on `OptionalNumber`, type doc,
  `Custom`'s example T-24 instead of T-08). Ruling T03b-R6 puts the convention there. Regenerated:
  `frontend/src/api/generated/ControlType.ts`, `data/curated/schema.json`.
- `crates/wfd-model/src/item.rs` (`ItemKind::Buff.ability_source`) and `curated.rs` (`CuratedItemFile.ability_source`):
  the docs cite 04 §4.2 instead of the closed OQ-523 wording, so the field's contract is the one the data follows.
  `data/curated/schema.json` regenerated.
- `docs/architecture/server-api.md` §5.6: one paragraph on the `optional_number` one-member object.
- `docs/architecture/domain-model.md` §17: three rows added (Melee Doughty, Warframe-ability debuffs, Frame passives),
  three changed (Counters: `per_event = "any_input"`; Custom stats (27); Heat inherit with `heat_inherit_faction`), as
  model-core's "For other areas" asked once the fixture had an item for each; each new row needs its hand-computed value
  in `wfd-engine/tests/effects_coverage.rs` (T08, testing.md §3).
- Frontend checks (`npm --prefix frontend ci`, `lint`, `typecheck`, `test -- --run`) pass with the regenerated TS.
- Not edited: pipeline.md and work-breakdown.md. The crates fixer's section already describes `rules/game_constants.toml`
  (owner T03b), the `[[frame.passive]]` rows and the fifth spec table; editing the same passages here would only
  conflict at the merge.

### For other areas

- Engine (T06, T14, T07): apply `Frame.passives` of the build's frame; T-16 implies Saryn, found without naming it (I-2)
  as the frame whose ability `self_buff` is the T-16 buff (fixture Saryn; T18 fills `self_buff` from data). T07 reads
  the E-5.4 / E-5.5 values from `Rules.game_constants` under the keys above, `Enemy.bolstered_og_factor` and
  `EnemyFlags::GUARDIAN_AURA_IMMUNE`.
- Frontend (T12, T30, T31): `frontend/src/i18n/en/schema.json` keys are `toggle.t01.label`, while the real
  `rules/toggles.toml` (and now the fixture) use `toggle.T-01.label` and `toggle.T-01.opt.<value>` as frontend.md §8
  names them; the catalogue should follow the data.
- T18: emit `Frame.passives` from `rules/frames.toml`, `Rules.game_constants` from `rules/game_constants.toml`, the
  special-DR rows' `bolstered_og_factor` and flags; the fixture and the curated tables now agree row for row.
- T25: Dante's passive (a `sc_vuln` group plus a user flag, default on when Dante is the frame), Excalibur's
  Swordsmanship and the other 04 §5.6 passives.
- Manager / spec round: (1) custom p.k: 00 §6.3 and 04 §10 now put `status_chance_mult` on the target side (`sc_vuln`,
  M_sc,t), but the fixture item `wfd:custom/status_chance_mult` still targets `sc_mul` (M_sc,w), the only `sc_mul` user
  of the fixture; moving it needs a `sc_vuln` group in `mult_groups.toml` and another `sc_mul` fixture user (Mandonel
  field) for the §17 `sc_*` row, so it is left for an owner (DC-12 had no data part in this pass). (2) Prelude of
  Might: 02 E-2.5 / 04 §5.12 now name CDM0c `cd_base_cond` with threshold θ_P; the registry has no such row and the
  fixture keeps `cd_base_add` gated by `Cond::Attack` (C-36 follow-up). (3) 09 §12.3: `W:Riven_Mods` L921 adds that the
  splices of the vintage traits are "also unobtainable on companion Rivens" (Reload While Holstered, Melee Damage On
  Heavy Attack and Heavy Attack Wind Up Speed have no recipe without one); 09 does not say so, so no spliced trait
  carries `vintage_companion`.

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `gen-ts --check`, `gen-schema --check` and `doc-check` (6 warnings, none on lines this
change wrote) pass; `npm --prefix frontend run lint`, `typecheck` and `test -- --run` pass. `cargo xtask lint-engine`
reports the two known "Glaive" problems (`compile/melee.rs:30`, `mc/keys.rs:36`), LINT-GLAIVE being the crates
fixer's; the fixture's new names (Rhino, Saryn and their abilities) add no finding.

## 2026-11-27 · Manager · Rulings on the whole-contract review (pass 3)

Input: `docs/project/inputs/contract-review-recheck.json` (three xhigh rechecks after pass 2: 128 of 133 items
resolved; open ENG-17, DC-10, DC-11, DC-12, T03c-3; new findings ENG-R1 … ENG-R8, N-1 … N-9, NEW-CR-1 … NEW-CR-8).

- T03c-3: done by the manager (manager-log.md).
- N-1 (major): path (a). `WeaponOverrideFile.exalted: Option<ExaltedScaling>`, `AttackFireOverride.exalted_s`, and a
  zoom-level gate field on the attack record (`zoom_level` / `enables`), authored under `overrides/weapons/**` and
  `overrides/attacks/`, each value citing 01 Table 4.3-A or 06 §9.1; T18's Provides and pipeline.md §5.3 name this
  path; T19 validates the values against the spec tables' cited rows where it can.
- NEW-CR-1 (major): the placeholder rule also covers a missing `data/spec_tables.toml` (an empty embedded file; a
  refresh then fails with `DatagenError::Config` naming it), in AD-13, pipeline.md §9.2, server-api.md §10 and T11.
- N-9: `<slot>` in `overrides/weapons/<slot>/` is the bundle weapon file name; `modular` → T21, `archmelee` → T29.
- ENG-R5, NEW-CR-7: the engine section's "For the manager" Provides additions and the §8 owner of
  `crates/wfd-engine/src/instance.rs` (T14; T15a and T16 change it through CONTRACTS.md) go into work-breakdown.md now.
- Every other open or new item: accepted with the recheck's proposed fix, verified by the fixer first. Items that
  belong to T41 (documentation pass) are recorded in `docs/project/open-items.md` instead of being fixed now.

---

## 2026-11-27 · Contract review fixes (pass 3)

Input: `docs/project/inputs/contract-review-recheck.json` (open ENG-17, DC-10, DC-11, DC-12; new ENG-R1 … ENG-R8,
N-1 … N-9, NEW-CR-1 … NEW-CR-8), under the manager's pass-3 rulings above (N-1 path (a), NEW-CR-1, N-9, ENG-R5 and
NEW-CR-7 decided; every other item accepted with the recheck's fix; T03c-3 done by the manager, not touched here).
Every item was verified against the code and documents first; all of them hold, none was rejected, none deferred.
`docs/mechanics/` was not edited: no item needed a spec change. Breaking changes (all on uncalled `todo!` items or
unconstructed fields, the ENG-9 precedent): `Kernel::new` gains `engine` (ENG-R2), `schedule::event_bound` gains
`tables` (ENG-R3), `AssembledWeapon.m_str` becomes per attack (N-3). Additive: `AttackPred::Roles` (DC-10), the stat
rows `cd_base_cond` and `cd_base_cond_thr` (ENG-R7; `N_STATS` 308 → 310, rows travel by name), the authoring fields
`WeaponOverrideFile.exalted`, `AttackFireOverride.exalted_s`, `AttackRecord.zoom_level` (N-1),
`AssembledWeapon::m_str_of`, `Kernel::engine`. Regenerated: `frontend/src/api/generated/{ScenarioDoc,OptRequest,
RankedBuild}.ts`, `data/curated/schema.json`. `BUNDLE_SCHEMA_VERSION` stays 1 (ruling T01d: no bundle built).

### Changes per item

| Id | Change (files) or reason |
|---|---|
| ENG-17 | One assignment in both documents, chosen by what each vector needs: TV-07-18 → T14 (heavy Bleed DoT, E-13; T08b's heavy), TV-07-22 → T13 (wave CO terms; T08b's waves), TV-07-28's `dps_burst` → T15a, TV-08-28 → T15a (kernel: Melee Duplicate copy with its own crit and CO count), TV-08-03 (EV) and TV-08-18 (EV) → T15b (`dps_window` and landed/pending ticks need the window walk). engine.md §14 07 and 08 rows and work-breakdown.md T15a/T15b acceptance now agree (T08b, T13, T14 already did). The stage name `heat_strip` is split: `heat_strip` = 03 E-3.8 strip of k_h (T14; TV-03-07, -19, -20), `heat_strip_counter` = 08 E-8.6 (T15b, TV-08-07, -21) / E-8.7 (T15a, TV-08-08); `stage_registry.rs` doc, work-breakdown.md §2.2 (registrants T08b, T13, T14, T15a, T15b, T16) and engine.md §14 aligned. |
| ENG-R1 | Holds (`Engine::resolve` = `resolve_point(cs, &cb.point(), …)`, `BuildPoint` has no sources). The recheck's second option: L3 always passes the `cd_base_add` slot sum as one CDM0+ entry, exact while at most one entry is active (02 E-2.5: the case with current data); T17 counts the CDM0+ entries of `CompiledBuild.sources` and warns `rule.unverified { row = "02 E-2.5" }` above one. Docs: `resolve/crit.rs` (`crit_multiplier_terms`), `stats.rs` (`SourceIndex`), `compile/build.rs` (`sources`), engine.md §3 and §4, T17 Provides. |
| ENG-R2 | `Kernel { engine: Engine<'a>, … }`, `Kernel::new(engine, cs, objective, statics)`, `Kernel::engine()` (`ev/opt_kernel.rs`); `Engine::kernel` doc; engine.md §7.9; T15c Provides. `Engine` is `Copy`, so the kernel holds it by value (rules for the `StageCtx` of its `EvalCtx`, L3 `resolve_point`). |
| ENG-R3 | `schedule::event_bound(ra, plan, tables: Option<&MeleeTables>, horizon)` (`schedule/mod.rs`; a melee attack passes its plan and the resolved E-7.0b tables, a ranged attack `None`); `Engine::try_schedule` doc (`cs.melee` over the bundle); engine.md §5, §15; T08a, T08b Provides. |
| ENG-R4 | `instance.rs`: the emitting mechanic rolls a derived instance's procs with the derived ids of 08 E-8.16 (`xh/…`, `dup/…`, `xd/…`) and emits `ProcApply` (MC) or adds them through `ev_procs` (EV); `DerivedHit.status` is informational; `InstanceOutcome.w` is the c = 1 form and `extra_hit()` takes the crit-scaled form (`status/extra_hit.rs` `HitWeaponSide` doc). engine.md §2.1 paragraph; T14 Provides. |
| ENG-R5 | work-breakdown.md: `crates/wfd-engine/src/instance.rs` → T14 (Owns line, §8 row; §2.2 shared file changed by T15a and T16 through CONTRACTS.md); Provides additions of T06 (per-attack `CompiledBuild`, condition table), T07 (`instance_on_layer_types`), T08a/T08b (`event_bound`, `try_schedule`, `resolve_combo_refs`), T13 (`resolve_point`, `compose`, `doughty`, `ScalarY::at_split`), T14 (instance contract), T15a-T15c, T16 (`TimelineReq`), T17 (`Engine::units`); the T02a signature block updated (`ratios`, `base_scalar`, `scale_enemy`, `route_layered`) with a note that the code and engine.md are the reference. The T41 documents were fixed now instead of being deferred: optimizer.md intro (`ObjectiveSpec.units`, per-attack `BuildPoint`, `Engine::kernel`, `Workspace::check`), domain-model.md §18 (`compile/pick.rs`, `CompiledItem.readers`, `SparseContrib.max_entries` and `conditions`, `ElemEntry.weakness` and `dot_scaling`), because T06 (wave 1) reads §18. |
| ENG-R6 | engine.md §8.2 `Anchor { a, i, j }`; `enemy/layers.rs` `` `adapt_res[t]` ``; `cargo doc -p wfd-engine --no-deps` is clean (one more ambiguous link introduced and fixed here: `extra_hit()`). |
| ENG-R7, NEW-CR-8 | The registry rows of 02's symbol table: `cd_base_cond` (CDM0c, sum, Inc) and `cd_base_cond_thr` (θ_P, max, Inc), after `cd_base_add` (`wfd-model/src/stats.rs`; `registry_shape` pins 310). 04 §5.12 already says "`cd_base_cond`, not `cd_base_add`", so the gated-`cd_base_add` reading was not taken. L3 reads them into `CritResolved.q_cond` and `theta_p` (`resolve/mod.rs`, `resolve/crit.rs` docs; engine.md §4); the CC test is a reader (`compile/monotone.rs` `ReadQuantity::Resolved` doc; domain-model.md §10 table and notes; optimizer.md §4). domain-model.md §16.10 and the fixture re-encode Prelude of Might (`cd_base_cond` 3.0, `cd_base_cond_thr` 0.40, unconditional). The fixture's only CDM0+ user was Prelude, so the Braton perk Critical Parallel (`wfd:perk/braton/critical_parallel`, key 3516, family 4 index 0, `cc_base_add` and `cd_base_add` per variant, `W:Braton_Incarnon_Genesis` L107-115) joins it as an engine-only fixture like Survivor's Edge; `Cond::Attack` lost its only fixture user and is the fourth documented non-data token of `every_coverage_encoding_is_exercised` (COVERAGE.md; follow-up in open-items.md §4b). Tests: `domain_examples` (§16.10), `fixtures::contract_review_pass3_encodings`, `cd_*` token now also requires the two rows. |
| ENG-R8 | The allocation rule L0 applies is now stated (`compile/conditions.rs`, `compile/scenario.rs` `MechSlotTable`, engine.md §3, domain-model.md §10): the scenario's fixed sources plus the build's picks (calculator, no objective) or, with an objective, every bundle item compatible with the build's weapon at every rank the optimizer may pick, a superset of any pool built after L0. More than `N_MECH` (16) signatures fail L0 with `EngineError::MissingData`; T19's `effect-smoke` checks every weapon of the real bundle (T19 acceptance). No signature change. |
| DC-10 | `AttackPred::Roles(RoleFilter)` (`effect.rs`): an attack-role filter, as a conjunct of a gain event it filters the events by the attack that made them (Pain Points: weak-point hits of primary fire). `TriggerId::CountWithin` doc: the window is inclusive (last − first ≤ window), so `window = 0` with `hit_unit = pellet` counts the pellets of one shot (Combat Reload). domain-model.md §11.1, §12.1 (class table, gain-event paragraph), §16.13 rows Pain Points and Combat Reload; `domain_examples.rs` rows and the test `gain_events_filter_by_attack_role_and_by_pellets_of_one_shot`. |
| DC-11 | Fixture Electric Shield: its ELE line carries `dot_scaling = false` (history script below; 04 §5.6, 03 §9.3). Assertion in `fixtures::contract_review_pass3_encodings`; SOURCES.md. |
| DC-12 | `rules/mult_groups.toml`: the `sc_vuln` groups `custom_sc_vuln` (custom p.k), `pageflight`, `dante_passive` (02 E-2.11, 04 §5.6, §10), header documents the stage; `rules_tables::multiplier_groups` checks them. Fixture: `custom_sc_vuln` in `rules.json` (copied from the curated row), `wfd:custom/status_chance_mult` is `mult = "custom_sc_vuln"`, and the new buff `wfd:buff/mandonel_field` (key 3616; 04 §5.6 Mandonel row: P_t +1.00 IPS, E[RAD] +1.00 (Decision, UNVERIFIED), CC_abs +0.10, `cd_field_mul` 0.5, `sc_mul` 1.0; `ability_source` false, group `squad`) keeps a `sc_mul` user. Docs: `stats.rs` `sc_mul`, `rules.rs` `MultStage::ScVuln`, domain-model.md §14 table and §17 (SC row gains the token `ScVuln`, checked by a new `encoding_check` arm). |
| N-1 | Path (a): `WeaponOverrideFile.exalted: Option<ExaltedScaling>`, `AttackFireOverride.exalted_s: Option<[f64; 4]>`, `AttackRecord.zoom_level: Option<u8>` (`curated.rs`; index into `Weapon.zoom`, T18 adds the attack to `enables` and the role `zoom_only`); pipeline.md §5.3 row "Exalted Strength and zoom gates", T18 Provides, T19 Provides (checked against the cited 01 Table 4.3-A / 06 §9.1 rows; every exalted weapon has an `exalted` entry), T29 scope. `data/curated/schema.json` regenerated. |
| N-2 | `stats.rs` `strip_ability`: entries of `ability_source` items are dropped at lowering; the stage never zeroes the slot (Unairu Caustic Strike, 05 §9.3). domain-model.md §10 table comment and notes. |
| N-3 | `AssembledWeapon.m_str: SmallVec<[f64; 4]>` per attack (Noctua's `exalted_s`), with `m_str_of(&Attack)`; `ABuckets` doc: T13 adds the model 2/3 terms to `a`; `base_vector` doc; engine.md §3 comment; T13 Provides. |
| N-4 | `mult = "primary_compression"` in domain-model.md §16.13 and `domain_examples.rs`. |
| N-5 | `stats.rs` `cc_set`/`sc_set` cite 02 E-2.4/E-2.11; `enemy.rs` `party_scaling` and domain-model.md §5 cite 05 E-5.6 (P_5 = P_6 = P_4); `effect.rs` and domain-model.md §11 `ResolvedCurve::Step` have no Doughty example; domain-model.md §10 table comments and notes, §16.13 Gotva/Sagek row. |
| N-6 | `frontend/src/i18n/en/schema.json`: `condclass.u.label`, `condclass.u.help`; the T12 mock lists class `u` (`mocks/fixtures.ts`). |
| N-7 | The catalogue's toggle keys follow the data (frontend.md §8): `toggle.T-NN.label`/`.help` for all 43 toggles and `toggle.T-NN.opt.<value>` for every option of `rules/toggles.toml` (T-30, T-32, T-34 … T-36 options gained English text); the old `toggle.tNN.*` and the bare `opt.*` keys (which collided with the optimizer's `opt.*` message area) are gone. `SchemaControl.test.tsx` uses the new keys; new test in `i18n/messages.test.ts`: every label, help and option key of the fixture schema's toggles and every condition-class key has an English message. |
| N-8 | `ScenarioDoc.custom` doc and domain-model.md §9.3 T-26: x = 0 or absent = no alias; otherwise `round(x)` (half away from zero) clamped to 1..=12 with `doc.value_range { field: "custom.abilityCombo", min: 1, max: 12 }` when the clamp changed it. Fixture `wfd:custom/abilitycombo` parameter 0 … 12, step 1. T04 and T10 Provides name the rule. |
| N-9 | `<slot>` = the bundle weapon file name (pipeline.md §5.3 row and §6.1, work-breakdown.md T20-T29 intro); `overrides/weapons/modular/` → T21 (kitgun chambers, Catabolyst reload-triggered attacks), `overrides/weapons/archmelee/` → T29 (table rows). |
| NEW-CR-1 | The placeholder rule covers a missing `data/spec_tables.toml` too (an empty embedded file; `ingest_spec_tables` then fails with `DatagenError::Config` naming it): overview.md AD-13, pipeline.md §9.2, server-api.md §10, T11 Provides, `wfd-datagen` `PipelineConfig::spec_tables` doc. |
| NEW-CR-2 | optimizer.md §5.2 TTK bullet: band 2 primary = fraction of OG + SH + HP removed by `t_ttk_max`, tie = `dps_sustained[auto]` (E-8.26, C-33, API-20). |
| NEW-CR-3 | pipeline.md §5.3 "Enemy special DR": Protea is `corpus:Protea Specter`; only the `enemies = []` data gaps (Kuva Liches, Sisters and Hounds, Technocyte Coda with its Coda Duets, Lich Thralls) are reported. T03b-R2 docs (`rules.rs` `SlotDef.element_order`, `elements.rs` `OrderKey.sub_index`, domain-model.md §13) cite 01 §4.10.1 position 9 (Decision, UNVERIFIED). |
| NEW-CR-4 | `wfd_opt::optimize` writes the search's overrides into every `RankedBuild.input` and encodes `code` from it; the server (route and CLI) passes the request unchanged: server-api.md §8.1, `OptRequest` and `RankedBuild.{input, code}` docs (the "encoder or sink" alternative dropped), T34 Provides. |
| NEW-CR-5 | The exception of 08 §10 (a score an effect filter changed) in the ignore text of `wfd-opt/tests/api.rs` `ranked_builds_reproduce_their_score`, T33 acceptance and testing.md §6 (equality asserted on requests without effect filters). |
| NEW-CR-6 | `wfd-opt/src/lib.rs`: the `AtomicBool` sentence removed from `JobControl.cancel`; every pre-search problem of `validate` and of the start of `optimize` (objective messages included) is an issue of `OptError::Invalid`; `OptError::Objective` is an objective failure found during the search. optimizer.md §1. |
| NEW-CR-7 | As ENG-R5, plus T16 (`TimelineReq`), T17 (`Engine::units`), T34 (`/api/timeline` seed: `TimelineRequest.seed`, else `eval.seed`, 422 on `"auto"`; `{ group: n }` through `Engine::units`). |

### Fixture edits

`data/fixtures/tools/history/contract_review_pass3_2026_11_27.py` (README.md "Tools") made every fixture change above
(DC-11, DC-12, ENG-R7, N-8) on top of 2929f52; `manifest.json` `data_version` is `fixture-mini.4`. Adding two items
renumbered the dense item ids (frames' `self_buff`/`helminth_host`, Furis's `incarnon.tiers`); no test or scenario
pins a dense id. COVERAGE.md, SOURCES.md and README.md updated by hand.

### For later owners

open-items.md §4b: the `Cond::Attack` fixture gap (T21 or whoever adds the Athodai), Dante's user flag (T25), three
older `cargo doc` warnings in `wfd-model` (T01b/T41).

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `gen-ts --check`, `gen-schema --check`, `doc-check` (the 6 known warnings, none on
lines this pass wrote) and `lint-engine` pass; `cargo doc -p wfd-engine --no-deps` has no warning;
`npm --prefix frontend run lint`, `typecheck` and `test -- --run` pass.

## 2026-11-27 · Contract review fixes (pass 3 tail)

Input: `docs/project/inputs/contract-review-pass3-tail.json` (P3-1 … P3-6), all accepted by the manager with the fix
given there (P3-5: the first option). Each was verified against the current files first; all hold. Documentation and
doc comments only, plus one fixture flag; no signature change. `docs/mechanics/` not edited.

| Id | Change (files) |
|---|---|
| P3-1 | The ENG-R8 allocation rule (condition table and `mech.<n>` slots) covers every bundle item legal in some position of the build's search (the weapon's slots, Incarnon tiers and modular parts, plus the build frame's mods, aura, arcanes and shards, by 09 legality), at every rank the optimizer may pick, so frame-position mechanics such as Archon Continuity on an exalted weapon (02 E-2.17a) get their slots at L0: `compile/conditions.rs`, `compile/scenario.rs` `MechSlotTable`, engine.md §3, domain-model.md §10, work-breakdown.md T06 Provides; T19's `effect-smoke` acceptance counts the `N_MECH` signatures over that set. |
| P3-2 | pipeline.md §7 row "Exalted and zoom gates": a value that disagrees with its cited 01 Table 4.3-A or 06 §9.1 row is an error; a `Class = "Exalted Weapon"` record without an `exalted` entry is a warning counted against `data/validation/coverage/T29.toml` (minimum 0 until T29 raises it), so T19's `check` passes before T29. T19 Provides points at that row. |
| P3-3 | Fixture Mandonel field (`wfd:buff/mandonel_field`, key 3616): its RAD line carries `dot_scaling = false` (03 §9.3, weapon-made fields) through `data/fixtures/tools/history/contract_review_pass3_tail_2026_11_27.py` on top of cc80c6e; `data_version` `fixture-mini.5`; `fixtures::contract_review_pass3_encodings` now asserts `Some(false)` on every element line of every buffing field (a buff with a `cd_field_mul` line); README.md and SOURCES.md updated by hand. |
| P3-4 | `effect.rs` `ElemOrder::Slot` doc uses the rules.rs wording (01 §4.10.1 position 9 and E-1.8, a Decision, UNVERIFIED; T03b-R2, NEW-CR-3); `data/curated/schema.json` regenerated with `cargo xtask gen-schema`. |
| P3-5 | `heat_strip_counter` is one stage-registry entry: T15a adds it with the steady adapter (E-8.7), T15b extends that adapter for the window inputs (E-8.6) through a CONTRACTS.md entry: engine.md §14, work-breakdown.md §2.2, T15a and T15b Provides, `stage_registry.rs` module doc. |
| P3-6 | domain-model.md §16.10 heading names the per-weapon perk rows CDM0c and θ_P instead of a resolved-stat condition (also the `domain_examples.rs` comment); overview.md's effect-encoding example is Pain Points (`AttackPred::Roles`) instead of Prelude of Might. |

---

## 2026-11-28 · T06 · Engine compile L0-L2, monotone classes, elements

Implements work-breakdown.md T06: `Engine::compile_scenario` (= T13 `assemble` + T07 `scale_enemy` +
`compile::scenario::compile_with` + `compile::scenario::compile_melee`, which calls T08b's functions),
`compile_pick`, `compile_build`, the per-attack `CompiledBuild` (ENG-7), the condition table (ENG-2), the `mech.<n>`
allocation by the ENG-R8 / P3-1 rule, `StatVec` fixed point, the T-02 compile table, scope resolution, finalizers,
`monotone_classes`, `combine` and `ElementSolver`. Every change below is additive; no signature of T02a changed.
Documents that differ from the code: engine.md §3 and domain-model.md §18 (T41 brings them in line).

### Additions to frozen types (T06's files)

| Item | Change | Reason |
|---|---|---|
| `CompiledScenario.eximus: bool` | the scenario's Eximus switch (05 §7) | L1 evaluates the `target = "eximus"` gate for every pick and sees no scenario |
| `CompiledScenario.fixed_readers` | readers of the fixed sources | `monotone_classes(cs, pool)` must apply them to every pool (domain-model.md §10: "downgrade for the whole search") while the branch without a candidate's reader keeps `Inc`; `SparseContrib` has no reader field |
| `CompiledScenario::build_attacks()` | the build attacks (objective attacks, else every attack) | the order of `fixed[k]`, `CompiledItem.per_attack[k]` and `CompiledBuild.attacks` |
| `CompiledScenario.fixed` (doc) | one merged contribution **per build attack** (`build_attacks()` order) | the field was a flat list; contributions are per attack (ENG-7) |
| `MechSlotTable.xh` | the `xh.<k>` slots (≤ 8, more fail L0 with `MissingData { what: "xh.<k> slots" }`) | the registry row `xh` (8 slots, "p_xh by extra-hit kind") had no allocation |
| `StaticTerm.more`, `StaticTerm.vars` | further static scalars and dynamic variables of a finalized term | Gladiator (`set_piece` × `combo_tier_above_one`) and Plated Round (`resolved` × `reloaded_fraction`, TV-04-16) are products the single `per` could not carry; with `vars` the finalized term is a `Coeff` |
| `compile::scenario::compile_with`, `compile_melee` | public L0 steps | the engine entry point composes them; callers with an assembled weapon and a scaled enemy (tests, T32 caches) call `compile_with` |
| new modules `compile::{lower, sources}` | lowering of one source (`Raw`, `finish`, `Source`, `Env`, `StaticCtx`) and the build's picks / allocation pool / L0 body | T06's directory |
| `elements::{POS_*, hcet_index, final_type, order_key}` | the position classes after 10 (innate 11, non-combining 12) and helpers | "the classes after 10 are T06's constants" (`OrderKey` doc) |
| `stats::{to_fixed, fixed_to_f64, slot_aggregate}` | fixed-point conversion | one rounding rule (nearest 10^-9) for every contribution |

### Edits in other owners' files (each a `todo!("T06")` body or an enabling minimum)

- `crates/wfd-engine/src/lib.rs` (T17): the three `todo!("T06")` bodies of `compile_scenario`, `compile_pick` and
  `compile_build` delegate to `compile::*`; nothing else.
- `crates/wfd-engine/src/mc/keys.rs` (T16): `rng_mech` (FNV-1a) and `MechIdTable::insert` (collision check) are
  implemented, because T06's Provides include "MC mechanic id registration with FNV-1a collision check" at L0 and both
  were `todo!("T16")`; the two T16 tests `tv_08_02_fnv_ids` and `colliding_strings_are_an_error_naming_both` are
  un-ignored and pass. T16 keeps ownership.
- `crates/wfd-engine/Cargo.toml` (T17, C-31 rule): dev-dependency `proptest` (workspace) for `tests/properties.rs`.
- `crates/wfd-engine/tests/properties.rs` (T15c): created with T06's acceptance properties `incremental` and
  `permutation` (compile level, fixed seed); T13 adds `quantization`, T15c the rest and owns the file.

### Contract choices (documented in the code)

- **Lowering rule** (`compile/lower.rs`, `compile/conditions.rs` `decide`): domain-model.md §12.2 as one function.
  Class (u) sources (buffs, custom stats) apply their user inputs in every mode and their (a) sub-conditions follow
  T-02; a class (b) effect under `simulated` is `Coeff { slot, v, [CondStacks(id)] }` with a `Stacks` entry (gain event
  and filters with the chance at rank, activity condition, stack model at rank, Dur_e for `duration_scaled` buffs);
  class (c) is `u_e·v·m_e`; a `dot = "twice"` group with u_e < 1 (from `EffectDef.uptime`) is a `Switch` entry; a
  simulated threshold predicate is a coefficient on its `StateVar` plus a `Target` entry; timing stats with random
  own-event triggers enter as `u_e × max` (04 §4.3); `co_per_status` / `co_per_cold_stack` targets are class (a), off
  under `none`. The constant part of a stacking value (Double Tap's −0.20) applies while active: always with
  `read = after_shot`, else through `CondStacks` (exact for one stack).
- **Allocation** (ENG-R8, P3-1): calculator = fixed sources + the build's picks at their ranks + the build's set counts;
  objective = fixed sources + every bundle item whose PE slot type fits the weapon (exalted melee: melee mods,
  exalted ranged: primary and secondary), stances (melee), weapon and frame arcanes, frame mods, auras, shards (both
  Tauforged states), the weapon's Incarnon perks, all at every rank 0 ..= R, and every count of every set with a
  member in that pool. Conditions are deduplicated by value (`CompiledCondition: PartialEq`), so L1 finds a pick's id
  by recomputing its entry; a pick outside the allocation drops the term and is `has_unknown` (L1) or an
  `UnsupportedMechanic` (L2). Mechanic signature = the kind plus the compact JSON of its parameters.
- **MC ids at L0**: the fixed list and `"eff/<key>"` (and `"eff/<key>/phase"` for switches) of every condition. The
  derived ids of mechanic instances (`MechanicMc::mechanic_ids`, T14) are not registered yet: T14 adds that loop in
  `compile/sources.rs` step 6 when its `mechanic_ids` exist (allowed by this entry).
- **Non-combining element stats**: a constant `stat = "elem_nc.<t>"` lowers to an `ElemEntry { order: NonCombining }`
  (so `ElemOutcome.sums` and `elem_dot` hold it, with its `dot_scaling`); only dynamic non-combining terms are
  `Coeff`s on `elem_nc.<t>`, which the composition (T13) adds to η_t. `StatVec` `elem_nc` slots hold no constant.
- **`StatVec::to_f64`**: `sum`, `max` → x; `sum, clamp` → x (the consuming stage clamps, its constant lives with its
  equation); `any` → 1/0; `sum→(1+x)` and `sum→Π(1+x)` → 1 + x (one group per `mult.<n>`; a `Spot` slot reads
  `get − 1` = Σ s_σ).
- **Innate group at L2**: the attack's base primaries (B0_p > 0), a primary progenitor element, and the target of a
  base conversion of the attack (`convert_damage` with a fixed type: Chromatic Blade, E-1.13) enter `combine` as
  innate entries of value 0; Reactive Storm (`to = target_weakness`) does not (E-1.9).
- **`Per::Resolved` at L2**: `magazine`, `magazine_normal_form` (06 E-6.6; the normal form is the first build attack
  without the Incarnon-form role), `radius` (06 E-6.20) and `base_total` (01 E-1.4); the stats whose stage is later
  than L2 (CC, CD, SC, multishot, timing) are `UnsupportedMechanic` until T13 provides a hook. Cycles (a term whose
  slot feeds the stat it reads, or a ring) are `UnsupportedMechanic`.
- **Frame passives**: the build's frame, else the frame of a non-subsumable self-cast scenario buff's ability (spec 00
  T-16: Toxic Lash implies Saryn, D-037; found from `FrameAbility.self_buff`, never by name).

### Requests to the manager (work-breakdown.md §2.4; provisional choice applied)

1. **E-1.14 per-state element outcomes.** A combining element whose condition stays dynamic (class (b) under
   `simulated`, a class (c)/(u) element with u_e < 1, a simulated threshold) needs the per-state composition of 01
   E-1.14, but `CompiledBuild.elements` holds one `ElemOutcome` per attack and `BuildPoint` exposes no gated element
   entries. Provisional: L2 rejects it with `EngineError::UnsupportedMechanic` (no fixture item is affected; TV-01-28
   (c) is out of reach). Proposed fix: `ElemOutcome.gated: SmallVec<[(u16 /* condition id */, OrderedElem); 1]>` (or
   the full positioned list) so T13's `resolve_point` recombines per `GateAssign`.
2. **Per-instance hit filters.** `scope.hit.outcome`, `scope.hit.flags` (`tennokai`, DC-6), `pellet = extra_only` and
   hit kinds limited to DoT ticks or extra hits vary inside one attack, and `SparseContrib`/`Coeff` have no carrier for
   an instance predicate. Provisional: `UnsupportedMechanic` at L2, `has_unknown` at L1 (no fixture item uses them;
   the Tennokai mods of T08b/T13 will need one). Proposed fix: a `StateVar` per instance flag (e.g.
   `StateVar::InstanceFlag(InstanceFlags)`, 1 on qualifying instances) so the kernel gates the coefficient.
3. **Unsupported conditions**: `Cond::Any`, `combo(n)` (M(c) ≥ n, Amanata Pressure) and `Cond::Attack` on a resolved
   stat have no state variable; same provisional handling. `combo(n)` could be `StateVar::ComboAtLeast(u8)`.
4. **Spot-stage sources (T-32)**: the mult slot of a `Spot` group holds Σ s_σ; the location L_σ and node count ν_σ of
   each source (`EffectDef.spot` params) are not carried to L3. Proposed: carry them in `CompiledScenario` (they are
   scenario buffs) for T13's E-2.10.
5. **Acceptance command syntax.** `cargo test -p wfd-engine compile elements` and `cargo test -p wfd-engine --test
   properties incremental permutation` are rejected by cargo ("unexpected argument"): it takes one filter before `--`.
   The equivalent commands `cargo test -p wfd-engine -- compile elements` and `cargo test -p wfd-engine --test
   properties -- incremental permutation` were run (the same holds for other tasks' two-filter acceptance lines).

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check` and `cargo xtask lint-engine` pass; the acceptance lines above pass with `--`.

## 2026-11-28 · T06 · Review fixes (before acceptance)

Fixes of the independent review of T06 (17 issues: 15 fixed in code and tests, 2 are rulings for the manager,
requests 6 and 7 below). Every change is additive and in T06's own files (`compile/` except `melee.rs`, `stats.rs`,
`state.rs`); no T02a signature changed and no other owner's file was edited in this round. Where a statement below
differs from the first T06 entry, this one wins. Documents that differ from the code: engine.md §3, §7.1 and
domain-model.md §10, §12.2, §18 (T41 brings them in line).

### Additions to frozen types (T06's files)

| Item | Change | Reason, consumers |
|---|---|---|
| `StateVar::{Outcome { crit, status }, InstanceFlag(InstanceFlags), ExtraPellet, HitKinds(u8), Layers(LayerSet)}` | per-instance 0/1 gates of a scope (`state::hit_kind_bit`, `StateVar::is_indicator`, `StateVar::canonical_key`, `StateVarTable::insert`) | domain-model.md §12.2 "`Scope.hit.outcome` gate: gated per instance" and §12.1 `Scope.hit.flags` (Tennokai, §16.13); `pellet = extra_only`, kinds limited to DoT ticks or extra hits, layer-limited scopes on non-vulnerability targets. Resolves request 2 of the first entry. T13, T15a (EV: an outcome gate weights the term by its branch probability, e.g. P(k = 0)·P(no proc), domain-model.md §11.1), T16 (MC: live) read them |
| `Coeff` on a `max` row (doc of `stats::Coeff`) | a **gated override**: every variable is a 0/1 indicator (`StateVar::is_indicator`, or the `CondStacks` of a single-stack condition) and the row is `max(sv, coef)` while all are 1 | Gotva Prime / Sagek Prime `cc_set` / `sc_set` under `simulated` (§16.13); `max` rows had no dynamic carrier. T13 (crit and status stages), T15a, T16 |
| `SparseContrib.elem_statics: Vec<ElemStatic>`, `stats::ElemStatic` | element values pending a static scalar (shard count, set count, the build's Strength under T-33 `derive`, resolved stats), finalized by L2 | 04 E-4.10 under `derive` (Fireball Frenzy, Thermal Transfer, Venom Dose, Smite Infusion `+1.00 × Str`) was multiplied by a default 1.0; the Violet shard took a default count at L1 |
| `SparseContrib.provenance` | per-(slot, effect) constant rows behind `entries` and `max_entries` | `SourceIndex` rows per effect (ENG-19): the merged contributions credited every entry to their first effect |
| `CompiledItem.{by_set_count: Vec<SetVariant>, unsupported: Option<EffectKey>}`, `pick::SetVariant`, `CompiledItem::at_set_count` | a set member whose contribution depends on N_S beyond `Per::SetPiece` terms (`member_scale`, a value or uptime indexed by `set_piece`, Mecha Empowered's mark uptime) carries one contribution per count (`per_attack` = N_S 1); the first unsupported effect travels with the item | issue 4 (a `Switch` of the wrong count, a silent 1-piece default) and the L2 API below (L2 lowers nothing) |
| `CompiledScenario.{set_bonuses: Vec<SetBonus>, slot_layout: Vec<SlotDef>}`, `scenario::SetBonus` | set bonuses lowered at L0 for the allocation's counts; the slot layouts of 09 E-9.1 | L2 adds them without lowering (a count outside the allocation is lowered on demand) |
| `CompiledScenario::build_attacks()` | with an objective whose attacks are all Incarnon-form attacks of a weapon with a magazine, the first normal-form attack is appended last (a reference attack no objective unit names) | `magazine_normal_form` (06 E-6.6, Plated Round) must read the normal form's modded magazine, which the Incarnon-form attack's stat vector does not hold (normal-form-only perks such as Extended Volley). Positions of the objective's attacks are unchanged |
| `compile::build::{BuildSum, AttackSum, Placement, SourceRow, finalize}` (re-exported from `compile`) | the L2 API on compiled picks: `BuildSum::new(cs)` (fixed sources), `BuildSum::add(cs, placement, &CompiledItem, &StaticCtx)` in O(item), `finalize(b, cs, &sum, &ctx)`; `compile_build` is a wrapper (L1 per pick + add + finalize) | engine.md §3 "L2 incremental in search, 50-250 ns": the finalizers and the element assembly were private and L2 re-lowered every pick. Release, mini bundle, 8-mod Braton Prime: `compile_build` 20 µs (wrapper), clone of a 7-pick sum + `add` + `finalize` 0.64 µs, `finalize` alone 0.30 µs. T32 |
| `compile::lower::StaticCtx` | fields `sets`, `shards` are `Option` (unknown at L1); `StaticCtx::of(bundle, build)`, `set_only`, `shard_count`; `set_count` returns `Option` | no default count anywhere |
| `compile::pick::{compile_pick_ranked, pick_sources_ranked, riven_drain, set_dependent}` | stance rank (`Build.stance_rank`, 09 E-9.11, E-9.12: ξ(r) = baseDrain − r) and riven drain (09 E-9.59: d_u, else ξ0 + r with ξ0 = 18 − 8) | `Pick::Stance` carries no rank (L1 takes the maximum; L2 passes the build's) |
| `compile::sources::{item_legal, lower_set_bonus}`; `allocation_pool` filtered by `item_legal` | 09 legality of the objective pool: weapon mods by E-9.8 (`pe_type_ok`, `type_ok` on the compatibility-tree categories, `tags_ok` with derived `SEMI_AUTO` / `MODULAR_GUN`, X-EXALT lift and `exalt_req`, Cannonade trigger, Synth Charge base magazine), stances by tags, weapon arcanes by family (E-9.30), warframe mods and auras by PE type, warframe arcanes and shards always | ENG-R8 / P3-1 "by 09 legality": melee arcanes and sniper-only mods were allocated on a rifle and their readers downgraded `cc_*` (a rifle objective now keeps `cc_rel` `Inc`) |
| `compile::sets::member_scale_at` (replaces `member_scale`) | the scale of one count | per-count lowering |
| `MechSignature.key` (doc) | the compact JSON of the whole mechanic, not "(event, status, exclusive group)" | the code's rule since the first entry; a deviation from domain-model.md §10 for T41 |

### Contract choices (documented in the code)

- **No default for an unknown static scalar.** A stat term keeps it as a `StaticTerm`, an element value as an
  `ElemStatic`; a value that must be a number at lowering (a `TableBy` index, an uptime) indexed by the set count is
  lowered per count (set members), indexed by the shard count or by the build's Strength under `derive` it is
  `UnsupportedMechanic` (no fixture or catalogue row uses either). `Per::SetPiece` of a source outside every set is 0.
- **Strength under T-33 `derive`** (04 E-4.10): L2 finalizes set pieces and shard counts first, then Str = 1 + the
  `strength` slot, then the Strength terms (stat terms and element values), then `Per::Resolved`. A pending Strength
  or resolved term on the `strength` slot, or a dynamic term on that slot next to a Strength term, is
  `UnsupportedMechanic` (a cycle, or a Strength that is not one number).
- **Threshold predicates** under `simulated`: a `CondKind::Target` entry only for a nonlinear use (a `dot = "twice"`
  group, the notion `Switch` uses); a linear term reads the plain state variable (engine.md §3) and takes no position of
  the per-build `MAX_COND_VARS` budget. Supersedes "a simulated threshold predicate is a coefficient on its `StateVar`
  plus a `Target` entry".
- **Multi-stack presence**: the constant part of a class (b) value with more than one stack, read at value(τ⁻) under
  `simulated`, needs 1{stacks > 0}, which no variable holds: `UnsupportedMechanic` (single stacks and `read =
  after_shot` are exact). Supersedes "through `CondStacks` (exact for one stack)".
- **`max` rows**: one effect's constant monomials are summed into one `max_entries` value; a gated value is one
  monomial on indicators (a gated-override `Coeff`, or a `StaticTerm` that L2 finalizes into one, or into a raised
  constant without variables); anything else on a `max` row is `UnsupportedMechanic`.
- **Hit-outcome gates are readers in every mode** (domain-model.md §10): the crit part is monotone only as
  `at_least(k ≥ 1)`, the proc part only as `some`.
- **`SourceIndex`**: one row per (slot, effect) of every part (picks at their layout position, set bonuses after
  the slots, fixed sources last) and of every static finalized into a constant at L2; a row equal on every build
  attack is kept once (the index has no attack dimension). Element entries hold no `StatKey` slot (combining
  primaries have none) and are traced through `ElemOutcome`, not here.
- **06 E-6.6 in the L2 finalizer** (`build::magazine`): Incarnon-form attacks Mag_inc with bonuses ignored, bows
  (`WeaponTraits::BOW`, class Bow) and Epitaph-style weapons (`ReloadSpec::None`) Mag = 1, else the E-6.6 formula.
  T08a's `firing_stats` is still `todo!("T08a")`, so this is a second copy until request 9 is settled.

### Requests to the manager (work-breakdown.md §2.4; provisional choice applied)

6. **Ownership of the first entry's edits in other owners' files** (`tests/properties.rs` of T15c, `mc/keys.rs` of
   T16, `Cargo.toml` of T17; review issue 16): approve them or reassign them in work-breakdown.md §8. Open item for
   T14: the derived MC ids of mechanic instances (`xh/…`, `dup/…`, `xd/…`, `MechanicMc::mechanic_ids`, engine.md §8.2)
   are not registered at L0 yet; T14 adds that loop in `compile/sources.rs` step 6.
7. **Acceptance syntax** (review issue 17; request 5 stands): work-breakdown.md is not T06's file. The commands run are
   `cargo test -p wfd-engine -- compile elements` and `cargo test -p wfd-engine --test properties -- incremental
   permutation`; the same fix applies to every two-filter acceptance line.
8. **Warframe augment legality** (09 E-9.8 "an augment only on that warframe when the frame identity is set"): `Frame`
   has no compatibility category, so nothing links Excalibur to the `Excalibur` node of Chromatic Blade. Provisional:
   augments stay in the allocation pool (a superset). Proposed: `Frame.compat_category: Option<u8>` (the category bit
   of its augments), filled by T18.
9. **One implementation of 06 E-6.6**: once T08a's `firing_stats` exists, the finalizer's `magazine` and T08a's
   magazine must be one function (T08a calls T06's or the reverse).
10. **State of the first entry's requests**: 1 (E-1.14 per-state element outcomes) open; 2 resolved above; 3 partly
    open (`Cond::Any`, `combo(n)`, `Cond::Attack` on a resolved stat still `UnsupportedMechanic`); 4 open.

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check` and `cargo xtask lint-engine` pass; `cargo test -p wfd-engine -- compile elements` and
`cargo test -p wfd-engine --test properties -- incremental permutation` pass.

---

## 2026-11-28 · T07 · Engine enemy side (05)

Implements `crates/wfd-engine/src/enemy/**` (05 §4-§17: records, faction modifiers, NP-2 scaling, Steel Path, Eximus,
squad and mission factors, overguard, armor E-15, layers E-12/E-5.24, vulnerabilities, routing ST-9 and E-5.25,
shield gate CD-08, special DR, T-28) on the frozen types of the contract review. No model type, generated file,
message key or other task's file changed except `spec_constants.rs` (T13's file, whose doc asks each implementing
task to add its constants there).

**Two frozen structs gain one field each. In Rust that breaks every struct literal of them, so both are breaking
changes and need the manager's approval before T07 is merged (request T07-R3).** Every other change is an addition
(new types, functions, methods, `Default` impls); `ArmorStrips`, `TargetStateView`, `ScaledPart`, `InstanceClass`,
`LayeredHit`, `Pools` and `RouteOut` keep the field sets of T02a. One value changes: `ArmorStrips::default()`.

### Breaking changes (request T07-R3)

| Item | Change | Struct literals affected (all worktrees, 2026-11-28) |
|---|---|---|
| `ScaledEnemy` | One new field `ext: ScaledEnemyExt` holding every T07 addition (below). The frozen fields cannot carry them, and `CompiledScenario` holds no `EnemyInstance`, so the T-23 inputs (squad Corrosive Projection, Hydroid, flat strip rate, `pt_shield_type`, `shield_removed_externally`), B_A, the part flags and the notes have no other way to T13, T14, T15a/b, T16 and T17. | T06 `compile/testkit.rs` `stub_enemy` (L209) and `tests/properties.rs` `enemy` (L156); T09 `stage_registry.rs` `scaled_enemy` (L827, uncommitted). Each adds `ext: ScaledEnemyExt::default()` or ends with `..ScaledEnemy::default()` (new `Default`: an empty target). |
| `AdaptationState` | One new field `removed: u8` (bit j: ρ_j of `adapted[j]` reset by a Void proc; the Sentient 40 % stays, E-5.23). | None: the state is built by `Default` inside `Pools` everywhere (T09 uses `..Default::default()`). |

Alternatives for the manager (not done): (a) a field of `CompiledScenario` (T06's struct, only T06 constructs it)
instead of `ScaledEnemy.ext`, with the enemy functions taking it as an extra parameter (more signature changes,
the same approval); (b) encode `removed` in the unused bits 4-7 of `AdaptationState.gates_crossed` (no field, an
overloaded field). Merge order: T07 after T06 and T09, then the one-line fix in each of their literals.

### Additions (types and functions of `wfd_engine::enemy`)

| Item | Change |
|---|---|
| `ScaledEnemyExt` (new, `Copy`, `Default`) | `base_armor` (B_A of E-5.4, the f_flat denominator), `squad_cp` (Σ_CP 0.18·aura_str of T-23 `squad_cp`), `hydroid` (T-23 `armor_hydroid`), `flat_strip_rate` (r_flat, E-5.11), `shield_removed` (E-5.26 start rule), `pt_shield_type`, `notes: EnemyNotes`, `part_flags: [PartFlags; 2]` (index for index with `ScaledEnemy.parts`). Filled only by `scale_enemy`. |
| `PartFlags` (new) | `no_armor`, `no_faction_mod`, `status_ok`, `wp_bonus_ok` of 05 §4.3 (`non_body` implies the first two and clears `status_ok`); `Default` = an ordinary part. `parts::part_flags(p)`; `scaled_part(p, unique_dr)` fills only the frozen `ScaledPart` fields (`part_dr` 0 with T-28 off). |
| `ScaledEnemy` | `Default` (an empty target for `..` literals). Doc: `faction` is `Enemy.faction` (banes, head defaults); `phi[SH]`/`phi[HP]` already hold φ'_t of E-5.1 without adaptation (type_res and the Prosecutor auras folded in); `pools[SH]` is SH_max' with the T-23 strips of E-5.16; `shield_regen_possible` is now set: the precondition of the 05 §10.5 MC flag (a shield at the start of the layered pass and `shield_regen = normal`; MC raises the result flag only when it holds and its gap condition is met). Methods `hp_max()`, `shield_at_start()` (SH_max' > 0 and not removed externally), `target_strips(ctx, own, shields_first_ability, layered)` (merges the scenario's and the target's E-5.10 terms into the build's strips: squad CP, T-07 gated by `ability_debuff_immune` and by D-051, flat-only immunity, and the 05 §9.3 "shields first" casts: in the layered pass on a target that starts with a shield, Polarize's `own.points` and the shields-first ability strips leave the armor; otherwise the latter join `ability`), `effective_armor(strips, heat_strip, n_cor)` (A0 on `armor_strip_immune = all`, else E-5.10 with the Corrosive strip of 03 E-3.3 or of E-5.12 for Hydroid), `flat_factor(s_flat)`, `layered_pools(shield_ability, shield_points)` (SH_max'·(1 − s) − P, s = 0 on `shield_strip_immune`, 0 when removed externally). |
| `ArmorStrips` | Field set unchanged; method `sum_add()`. **`Default` is written by hand with `flat` = 1** ("no strip"); the T02a derive gave `flat` = 0, an enemy with all its armor stripped (no caller relied on it; `TargetTerms.strips` documents `flat` = 1). |
| `effective_armor_with(a0, strips, heat_strip, c_corr)` | E-5.10 with the Corrosive fraction given; `effective_armor` (frozen) is it with `corr_strip(n, false)`, the bare formula of an ordinary target. |
| `TargetStateView` | Field set unchanged; new `Default` (fresh target, direct non-melee hit, V = 1, `ms_att` = 1). Doc: `shield_up` is read on the health layer only. |
| `HitTerms` (new) | `no_faction_mod`, `no_armor`, `m_dps` of E-5.24 (part flags, E-5.22 M_dps); `Default` = an ordinary part without DPS-scaled DR; `HitTerms::part(en, i, m_dps)`, `.health_view()` (05 §18: arm = 1, no minimum of 1). |
| `instance_on_layer_with(ctx, w, layer, st, hit, en)`, `instance_on_layer_types_with(…)` | The E-5.24 stage with `HitTerms`; the frozen `instance_on_layer` and `instance_on_layer_types` are them with `HitTerms::default()`. The Treasurer's Toxin ticks are 0 on the shield layer whatever `shield_up` (on its own layer the shield is up), and on health while `shield_up`. |
| `LayeredHit::from_types(og, sh, hp, bypass, m_og, gate_factor)` | Builds the routed form from the three per-type results. |
| `try_scale_enemy(ctx, e, setup, toggles) -> Result<ScaledEnemy, EngineError>` | The checked form of `scale_enemy` (the `try_schedule` pattern), the entry point for `compile_scenario` (T07-R5). `InvalidBuild`: `doc.value_range` for a level outside `L0 ..= 9999` (05 §6.5), a squad size outside 1..4 (1..6 with `icebind`, E-5.4), squad aura counts outside `0 ..= party − 1` (`SquadAuras.count` doc: auras worn by squadmates) or more Coaction Drift wearers than auras, a shield strip outside 0..1, a negative flat strip rate; `doc.key_unknown` for `eximus` on a record with `eximus.off` (05 §7.3) or a kind its non-empty `eximus.kinds` lacks (05 §4.1; a record without kind data accepts every kind; what = `eximus_kind`), a Prosecutor element outside {HEA, COL, ELE, TOX} (E-5.27; what = `aura_prosecutor`), a T-03 `part(<name>)` the enemy lacks (what = `part`). `MissingData` for a scaling class, faction, special-DR entry, status row or `Rules.game_constants` key the bundle lacks. `scale_enemy` keeps its frozen signature; it panics on a bundle gap with a message naming `try_scale_enemy`. |
| Scaling helpers | `level_multiplier(curve, q) -> f32` (E-5.2 in binary32, `libm::pow`), `eximus_step(ctx, d)` (k_exi from the `E-5.5.k_exi_*` points), `party_factor(e, n)` (E-5.6, P_5 = P_6 = P_4), `GAME_CONSTANT_KEYS`. |
| Armor helpers | `corr_strip(n, hydroid)` (03 E-3.3, 05 E-5.12), `flat_factor(b_a, s_flat)` (E-5.11). |
| Layer helpers | `debuff_mult(n)` (`viral_mult` = `mag_mult`, 03 E-3.3). |
| `enemy::dr` | `EnemyNotes` (bit set: `ATTENUATION`, `ATTENUATION_UNKNOWN`, `FLAT_DR`, `ADAPTATION`, `NO_HEAD_PART`, `NO_WEAK_POINT`, `PART_UNKNOWN`, `SHIELD_PHASE_SKIPPED`, `SHIELD_IMMUNE`, `ABILITY_DISPEL`, `SQUAD_SCALING_UNMODELLED`, `ADVERSARY`); `attenuate(x, c_att, ms_att)` (E-5.21), `dps_multiplier(rules, en, x_dps)` and `dps_input(w0, phi, beams, rate, ms)` (E-5.22), `adaptation_of`, `adapt_res`, `adaptation_reset`, `adaptation_hit_cap`, `adaptation_after_instance` (E-5.23). |
| `enemy::parts` | `faction_default_parts(rules, slug)` (05 §4.3 F), `body_part`, `select_part(parts, &HitLocation) -> (Option<usize>, EnemyNotes)`, `scaled_part(p, unique_dr)`, `part_flags(p)`. |
| `spec_constants.rs` | The constants written in 05's and 03's equations (armor clamps and DR, level and party limits, Eximus overguard base 12, the Bolstered 0.5, Entropic armor 50 and DR 0.90, Guardian DR 0.90 and aura 0.90, the Prosecutor ρ values, Corrosive Projection 0.18 and Coaction Drift 1.15, Shield Disruption 0.18 and cap 0.80, the Corrosive c₁ 0.26 / Hydroid 0.50 / 0.06, Viral and Magnetic 2 + 0.25, the OG Void 1.5, the minimum of 1, the gate 0.1 s, the OG Cold 4 and VIP Puncture 3 caps, the boss Cold/Blast 4, the smoothstep 3) and the compatibility constants of D-039, D-043, D-044 and D-045 (`CompatTerm`: each inspiration curve term in its written form and operation order, `COMPAT_FIVE`, `COMPAT_TRANS`), each with its equation or register row. |

The E-5.4 and E-5.5 factors are read from `Rules.game_constants` under the DC-19 keys; the curves, the faction table,
the special-DR tables and the adaptation parameters from the bundle.

### Compatibility flags and touched rows of 05

Implemented, each a one-line `contains` test with its `// D-nnn` comment and a test that also checks that every other
flag leaves the stage's output unchanged (testing.md §2.2; `enemy::scaling::tests::enemy_compat_*`,
`enemy::layers::tests::enemy_compat_*`): D-038 (innate DR squared on ticks, cubed on armored health), D-039 (ticks ×3
on shields), D-040 (φ twice on armored-health ticks), D-042 (overguard f1 below Δ 45, f2 from it, Δ = L − L0), D-043
(the inspiration's Eximus multipliers on the default curves with the absolute-level step, rounded like the
inspiration; its armor reads the base armor with the D-051 option applied, min.pretty.js@7bb6 L7715, L8120), D-044
(the inspiration's faction curves, keyed by the faction slug of `Enemy.faction`), D-045 (f64 `f1(1 − s) + f2·s` with
the inspiration's terms in written order: `3·t^2 − 2·t^3`, `(k·Δ^E·√5)/5`, `Math.sqrt`; `round(round(x·100)/100)`,
armor rounded; exact values pinned from python3), D-049 (shield overflow discarded), D-051 (T-07 as `d − d·n` on base
armor before the clamps, skipped on Steel Path inside them; T-07 leaves Σ_add so Corrosive Projection multiplies),
D-503 (minimum of 1 whenever A0 > 0, after the innate DR; "before crit" cannot be reproduced because W carries the
crit factor).

Touched rows (engine.md §10, 08 §11.4; `TraceSink::touch_row` by feature presence, flag or not; tests
`enemy_touched_rows_of_scaling`, `enemy_touched_rows_per_instance`): `scale_enemy` records D-042, D-043, D-044,
D-045, D-046, D-047, D-050, D-051, D-052, D-055, D-502, D-503, D-506, D-507, D-508 (triggers in its `touch_rows`
doc); `target_strips` D-051; `instance_on_layer_types_with` D-038, D-039, D-040 (ticks only); `route_layered` D-048
(gate) and D-049 (shield overflow). Not detectable here: D-501, D-510 (the inspiration's per-enemy lists, T07-R2),
D-513 (the Void source, T14's `adaptation_reset` caller), D-505, D-509, D-511, D-512 (data rows with no engine path),
D-013 (02's crit stage).

Inert (no branch; pinned by `enemy_compat_inert_rows_pending_t07_r2`, which asserts that each flag changes nothing in
T07's stages): D-501, D-502, D-510 (the inspiration's per-enemy data, request T07-R2) and D-504 (a view definition of
the evaluators' `health` and `armor` views, T15a/T17). **The acceptance item "one test per compat flag of 05" is
therefore partial** until the manager rules on T07-R2 and D-504's owner implements it. Not in T07's stages: D-026
(the Heat strip `heat_strip` is the status stage's input to `effective_armor`, T14), D-030 and D-031 (evaluator
timing, T15a/T16), D-053 (status-cap semantics, T14).

### Decisions (05 leaves them open; provisional, UNVERIFIED where the spec is)

- An Entropic Eximus takes base armor 50 even on a record without armor (05 E-5.4 annotation, §4.5 row); its orb is
  taken as active, so `ScaledEnemy.flags` gains `ABILITY_DEBUFF_IMMUNE` (05 §13.1) and the L1 gate of M-3 sees it.
- The Entropic and Guardian Eximus DR rows combine with the record's `dr_class` multiplicatively (E-5.20 "stack
  multiplicatively").
- The boss caps COL 4 and BLA 4 (05 §4.4) are applied from `EnemyFlags::BOSS` as `min` with the record's caps (the
  `special_dr.toml` header calls them "rules, not rows"; a data build that also writes them changes nothing).
- An attenuation entry with an unknown parameter gives `ScaledEnemy.attenuation = None` and the note
  `ATTENUATION_UNKNOWN` (05 §15.1).
- E-5.23 ties: when no eligible type has health damage, the gate still adapts to the lowest-index eligible type (the
  tie rule read literally).
- `RouteOut.dealt[HP]` counts the health removed, overkill excluded.
- "Shields first" (05 §9.3) acts on the shield when the layered pass starts with one (SH_max' > 0 after the T-23
  strips, not removed externally); several shields-first ability strips enter E-5.16 as one fraction (their sum; only
  Pillage exists).

### Requests to the manager (work-breakdown.md §2.4)

- **T07-R1** (game numbers in `spec_constants.rs`): several of the constants above are game values written in 05's
  equations (Corrosive Projection 0.18, Coaction Drift 1.15, Shield Disruption 0.18 and 0.80, Entropic 50 and 0.90,
  Guardian 0.90, the Prosecutor ρ, the armor clamps, the Eximus overguard 12, the gate 0.1 s). DC-19 moved the E-5.4
  and E-5.5 values to `Rules.game_constants`; if the same should hold for these, T03b adds `"E-5.x.*"` rows and T07
  (or T13) reads them through `gc`. Provisional: spec constants with their E-numbers.
- **T07-R2** (D-501, D-502, D-510): these Compat rows switch to the inspiration's per-enemy data (`elemRes`,
  `innateDR`, immunities), which the bundle does not carry and which CLAUDE.md does not allow to be copied as game
  data. Options: (a) a compat-only table produced by the oracle harness (T36) for oracle runs; (b) no engine branch,
  the oracle harness avoids those enemies (05 OQ-522 list). Provisional: (b). Under (b), engine.md §10 and spec 00
  §4.6 should say that these three flags are inert, and T17's compat suite (testing.md §2.2: "for each `CompatFlags`
  flag, a targeted fixture where only that register row's output changes") needs an exception for them, or the
  flags leave `CompatFlags::INSPIRATION` (T01c's generated file); under (a) T07 adds the branches and replaces the
  inert test.
- **T07-R3** (breaking changes above): approve `ScaledEnemy.ext` and `AdaptationState.removed`, or choose an
  alternative; T06 and T09 then add `ext` to their three `ScaledEnemy` literals.
- **T07-R4** (build-side shield strips, 05 §9.3, E-5.16): the stat vector has no row for (i) the ability strips that
  act "shields first" (Pillage 0.25·Str is an ordinary `strip_ability`, so it strips armor in every pass and never the
  shield) and (ii) the player's own Shield Disruption aura (E-5.16's aura term, cap 0.80 shared with the squad's;
  `strip_aura` is E-5.10's Corrosive Projection, and `SquadAuras` counts squadmates only, so TV-05-27 (b)'s four
  auras need a party of five). T07's interface takes (i) already (`target_strips(…, shields_first_ability, …)`,
  `layered_pools(shield_ability, …)`); the rows are T01a's model, the lowering T06's and T13's. Until then T13 passes
  0 and the deviation stands.
- **T07-R5** (engine.md §6): name `try_scale_enemy` as the entry point of `compile_scenario` (T06) and the new items
  of the tables above (`ScaledEnemyExt`, `HitTerms`, the `_with` functions, the methods); `scale_enemy` keeps its
  frozen signature and panics on a bundle gap.
- Observation for 05 §22 (no register row): the inspiration multiplies health by its party factor after the two
  roundings (`Math.round(…)·n`, min.pretty.js@7bb6 L8050, L8112-8114; only records with `showPartyCount`, L7751), the engine
  before them (E-5.6 inside B). With D-045 on and a party above 1 the two can differ by the rounding step.

### For other tasks

- T06 (`compile_scenario`): call `try_scale_enemy` (it returns `InvalidBuild`/`MissingData`) instead of
  `scale_enemy`. The 05 §13.1 lowering reads `ScaledEnemy.flags` (Entropic included). The test kits' `ScaledEnemy`
  literals add `ext: ScaledEnemyExt::default()` (T07-R3).
- T13 (`TargetTerms`): pass the build strips through `ScaledEnemy::target_strips(ctx, own, shields_first_ability,
  layered)` and compute A_eff with `ScaledEnemy::effective_armor` (target rules) rather than the bare
  `effective_armor`; f_flat is `ScaledEnemy::flat_factor(s_flat)` with s_flat = qualifying hits ×
  `strip_flat_per_hit` + `ext.flat_strip_rate`·τ; the T-32 weak spot is a `Spot` factor on `parts[0]` (or `parts[1]`
  for `torso`); the part's `part_dr` goes into `TargetStateView`, its flags into `HitTerms::part(en, i, m_dps)`, with
  M_dps from `dps_input` and `dps_multiplier`; `ms_att` per E-5.21; `ext.part_flags[i].status_ok` and `.wp_bonus_ok`
  are 02's.
- T14: `debuff_mult` is E-3.3's Viral/Magnetic function; the Heat strip (and D-026) is the heat stage's input to
  `effective_armor`; caps are `ScaledEnemy.caps` / `caps_og` (the Evensong rule is attack-dependent and stays in the
  status stage); a Void proc calls `adaptation_reset` (and touches D-513 for a Xata's Whisper source).
- T15a, T15b, T16: the layered pass starts from `ScaledEnemy::layered_pools(shield_ability, shield_points)`, fills
  `TargetStateView.adapt_res` with `adapt_res(adaptation_of(rules, en), &pools.adaptation)` and `shield_up`, calls
  `instance_on_layer_types_with` with the instance's `HitTerms`, builds `LayeredHit::from_types` and calls
  `route_layered` (gate on in MC, off in the EV TTK); the `health` view passes `HitTerms::health_view()`, the
  `overguard` view uses `caps_og`; D-504 belongs to the views; MC raises the 05 §10.5 flag only when
  `shield_regen_possible` holds.
- T17: report `ScaledEnemy.ext.notes`: `ATTENUATION`, `FLAT_DR`, `ADAPTATION` map to the existing keys
  `enemy.special_dr.attenuation`, `.flat`, `.adaptation`; the other notes have no message key yet (T01b's area).
- T09: the enemy stage adapters keep their `TargetStateView`, `ArmorStrips` and `InstanceClass` literals; the
  `ScaledEnemy` literal adds `ext` (T07-R3) or uses `scale_enemy` on a fixture record.
- T18: `EximusData.og` defaults to false; every Eximus-capable record outside the 05 §4.1 Archwing/Warden/Prosecutor
  list needs `og = true` (the fixture has it); `eximus.kinds` empty means "no kind data" (every kind accepted).
- Manager / T41: engine.md §6 lists the fields and functions above (T07-R5).

### Review fixes (fix run of 2026-11-28)

The first submission added fields to `ArmorStrips` (`immune`, `hydroid`), `TargetStateView` (`no_faction_mod`,
`no_armor`, `m_dps`), `ScaledPart` (`no_armor`, `no_faction_mod`, `status_ok`, `wp_bonus_ok`) and seven fields to
`ScaledEnemy`, and called that additive. Those structs are back to their T02a field sets (the data moved to
`ScaledEnemyExt`, `PartFlags`, `HitTerms` and `ScaledEnemy::effective_armor`); the two remaining field additions are
recorded as breaking (T07-R3). Also fixed: the register rows are touched (none were); Pillage acts shields first
through the new arguments; the Treasurer's Toxin ticks deal 0 on the shield layer in the views too; D-043 with D-051
applies the option to the Eximus armor; the D-043/D-044/D-045 arithmetic follows the inspiration's written order and
`Math.round` exactly; Eximus on non-capable records, unlisted kinds and non-primary Prosecutor elements are rejected;
`shield_regen_possible` is set; tests for TV-05-22 (neutral), TV-05-39 (Hyekka with T-28 off), EC-05-39 (Toxin kill
with the shield up), the inert flags and the touched rows.

---

## 2026-11-28 · T08a · Engine ranged firing stats and schedule (06)

Implements work-breakdown.md T08a: `resolve::firing::firing_stats`, `schedule::ranged::ranged_schedule`,
`schedule::segment::segments`, the ranged part of `schedule::event_bound`, `Engine::schedule` and
`Engine::try_schedule` (the melee branches stay `todo!("T08b …")`, so T08b's merge fills them). Spec 06 §4-§10. Every
change is additive. One model addition (`AttackRoles::RELOAD_FROM_EMPTY`, review fix) with the regenerated
`frontend/src/api/generated/{AttackDetail,VisibilitySchema}.ts` and `data/curated/schema.json` (`cargo xtask gen-ts`,
`cargo xtask gen-schema`); no other model type and no frontend source changed. Affected tasks: T13 (L3 sets the
scenario fields and calls the new helpers; its units hold a volley group's lead), T15a-T15c and T16 (they read the
schedule, its gates and the steady values), T17 (touched rows, remaining compat rows, units), T09 (TV-06 twins),
T18/T19 (data conventions and gaps below).

### Additions (backward compatible)

| Item | Where | Why |
|---|---|---|
| `ScheduleInputs.first_mark: FirstMark` (`Hud`, `Never`, `EveryShot`) | `resolve/firing.rs` | 06 E-6.13's exceptions (Incarnon forms, robotic weapons: never; Epitaph: every shot) are weapon facts the generator cannot see. Nothing outside `firing.rs` constructs `ScheduleInputs`. |
| `ScheduleInputs.bow: bool` | `resolve/firing.rs` | 06 E-6.26/E-6.29: bows (the 06 §4.3 test, not in Incarnon form) have EFR = 1/(CT + T_rel) and ρ = 1. |
| `TimingValues`, `TimingBase::eval(&add, form)`, `TimingSums::{plus, positive}`, `ReloadStyleInputs::reload_time(a_left, from_empty, mag, rs)` | `resolve/firing.rs` | 06 E-6.1-E-6.9 at one evaluation point of 06 §5.9 (static sums plus the active buffs); shared by `firing_stats`, the generator and the event bound. |
| `falloff`, `falloff_progenitor`, `falloff_eff` (06 E-6.20, E-6.21), `flight_time` (E-6.22), `out_of_range` (06 §8.4) | `resolve/firing.rs` | For L3 (T13): Φ_eff into G_F, `ScheduleInputs.flight_time` and `out_of_range` at the T-27 distance. TV-06-11 and TV-06-33 test them. |
| `schedule::grid(t) -> i64` | `schedule/mod.rs` | The CD-14 / 08 E-8.0a grid, `round_half_even(t·10^6)`. |
| `SteadyCycle { cycle, means }`, `SteadyMeans { ramp, pellets, first, last, peacemaker }`, `steady_cycle(ctx, attack, roles, f)`, `reload_triggered_cycle(&primary)`, `sniper_combo_mult(count, c_min)`, `peacemaker_mult(b_pm, pm)`; re-exported from `schedule` with `segments` | `schedule/ranged.rs` | 06 §10 (E-6.26-E-6.29, the E-6.28 walk) and the steady means of 06 §10.4 (η_rmp, η_pel, first/last fractions, M_pm); `CycleStats` stays unchanged (T08b builds it). η_snp needs the pellet pmf and stays the EV evaluator's (E-6.16a). |
| Spec constants of 06 (`FIRE_RATE_FLOOR`, `SEMI_CAP_DEFAULT`, `CHARGE_DIVISOR_FLOOR`, `AMMO_EFF_CAP`, `RELOAD_DIVISOR_FLOOR`, `BATTERY_DELAY_FLOOR`, `BEAM_RAMP_*`, `KOHM_COST_DIVISOR`, `SECONDS_PER_MINUTE`, `SNIPER_COMBO_*`, `STEADY_MAX_MAGAZINES`) | `spec_constants.rs` (T13's file; "each implementing task adds the constants its equations need", with the E-number) | I-1: the numbers are written in 06's equations, like the `0.9`, `2700` and `300` of `armor_dr` that domain-model.md §7 counts as formula constants. Ruling requested (T08a-R7) for the game-balance ones. |
| `AttackRoles::RELOAD_FROM_EMPTY = 1 << 29` (`reload_from_empty`) | `crates/wfd-model/src/enums.rs` (T01a's file, §2.1); regenerated TS types and `schema.json` | 06 §9.5: "Reload From Empty …" fires at a reload from empty, "Partial Reload …" otherwise. Replaces the engine's test of `"empty"` in the attack key's slug (review; I-2: items reach code as attack data, not as name text). T18 sets it with `reload_triggered` (the reload-triggered hand list of 06 §4.3, by an `attack_roles.toml` name rule or `overrides/attacks/`). domain-model.md §3's role list does not name it yet (manager's file). |
| `ChildLink.root: AttackIdx` | `resolve/firing.rs` | The firing-level attack at the root of a link's chain: the firing attack, a volley member or a reload-triggered attack (06 §9.5). `child_hits` matches a root link to the shot records of that attack. `member` keeps its ENG-20 meaning. |
| `ChildHits.stun_gate: bool` | `schedule/mod.rs` | 06 E-6.24 (Zymos): the record carries the stun gate next to `headshot_gate`, so a consumer of `ChildHits` alone applies both (review). Only `schedule/ranged.rs` constructs `ChildHits`. |
| `ScheduleInputs::retain_children(keep)` | `resolve/firing.rs` | L3 drops the zoom-only links whose zoom level is not active (06 §9.1, T-38) with their descendants and renumbered parents (TV-06-32). |

### Contract notes for the consumers

- `firing_stats` fills the data-derived inputs and computes `efr`, `t_mag`, `duty` with `steady_cycle` on them; L3
  (T13) sets the scenario fields (T-12 `sniper.fixed`, T-27 `flight_time`/`out_of_range`, T-38 `sniper.aiming` and the
  zoom-only links, T-39 `form.switch_counted`, T-40 `reload.timed_reload`, T-42 `gauge_uses_per_min`, `timing_buffs`,
  and `cost_factor` = 1 − u for an infinite-ammo state with uptime u) and then recomputes `efr`, `t_mag` and `duty`
  with `steady_cycle`, because those fields change the walked cycle. `firing_stats` reads the `infinite_ammo` row as
  the uptime (the `any` aggregate gives 1).
- Schedule conventions: a volley pull emits one record per member with the pull's index, the pull's cost on the lead
  record and 0 on the others. Only the lead of a volley group is scheduled (06 E-6.14b "one schedule for the group"):
  a non-lead member's `ranged_schedule` has no records (its `cycle` is the group's per-member rate) and its
  `event_bound` is 0, so an evaluation unit of a volley group holds the lead (T13/T17 `units`), and a member reported
  on its own (CD-12) is the share of the lead's records whose `attack` is that member. The reload-triggered instance
  of 06 §9.5 is a shot record of its own attack at the reload start (flag `LAST`, cost 0); a reload-triggered
  attack's own `ranged_schedule` is empty and its steady values come from `reload_triggered_cycle(primary)`; the
  primary's schedule emits the triggered instances' children ("their children follow 9.2-9.3": `ScheduleInputs.children`
  holds their links with `root` = the triggered attack) and its `event_bound` counts them. `ChildHits.count` is f(a)
  per parent instance (the parent's instance count is p_i or 1 by `ChildLink.per_projectile`); `times` lists every
  hit time, also past the horizon. The gates are inherited through the chain: `ChildLink.needs_head`/`needs_stun`
  and `ChildHits.headshot_gate`/`stun_gate` are those of the child or of any link above it (Zymos spores carry both;
  the gate tests the root instance's part and the target). An out-of-range shot of the firing attack (06 §8.4) has no
  child; the reload-triggered instances are projectiles (no range limit) and keep theirs.
  `ReloadRec.reloaded_fraction` = (Mag − max(0, a_left))/Mag. `CycleStats` of a gauge-gated attack is all zero (no
  steady metrics, 08 E-8.14); a gauge use's `cycle_start` is its charge start s_m − CT (charge attacks) or s_m.
- Data conventions (T18): the hitscan range default of 06 §8.4 (`M:Weapons.lua` L360-363: `Hit-Scan` without `Range`
  has 300 m) is written into `Attack.range` (`out_of_range` reads `None` as no limit; never the module's `0` for
  other shot types); the Cedo glaive's 5 s (06 §6.4, hand table 4.3) is written into `Attack.reload_override`, which
  is T_ret of a `RETURNING` attack (scaled by reload speed only with `SPEARGUN_THROW`); `RELOAD_FROM_EMPTY` marks
  "Reload From Empty …"; an exalted bow may carry `INFINITE_AMMO` or Magazine 0: it keeps its nock (R3).
- `firing_stats` reads ΣFR as L1 lowered it: the bow ×2 of E-6.1 is a `ScopeFactor` of the "(x2 for Bows)" effects,
  applied by the lowering (T06), so `firing_stats` applies no bow factor; an end-to-end test of the bow weighting
  needs T06's lowering (T13's assembly tests).
- Compatibility profile: the generator has one flag test per row for D-075, D-076, D-078, D-079 (rate cadence only;
  the inspiration's Kohm handling is unknown, so the pellet spool is kept), D-601, D-602 and D-608 (TV-06-03, -04, -05,
  -06, -07, -15, -31 test them). D-066 (sniper multiplier 1.5 with the option off) is an L3 setting of
  `sniper.fixed` (T13/T17). `firing_stats` touches D-066, D-075 … D-080, D-082, D-083, D-601 … D-603, D-605 … D-608,
  D-611 by the code path (D-080 only for a negative ΣFR or ΠM_fr ≠ 1, where the inspiration's
  BD/(1 + speed)·(1 + speed_mult) differs from E-6.5); D-081 (needs t_win), D-084 (only matters with a first/last
  effect), D-085 (L3) and the data rows D-609/D-610 are left to T17.
- Stage registry: engine.md §14 names the stage `schedule` for TV-06; no adapter is registered (`stage_registry.rs` is
  T09's file and the twin input format is T09's). The TV-06 vectors run as unit tests of `schedule::ranged` and
  `resolve::firing` (acceptance below); T09's 06 twins can point their `pending` at those tests or the manager can
  ask for an adapter.

### Requests to the manager (work-breakdown.md §2.4; provisional choice applied)

- T08a-R1 (spec gap, 06 E-6.4): the `charge_rate` bucket has no place in E-6.4, which names only ΣFR. Provisional:
  CT = CT0 / max(0.1, 1 + ΣFR + Σcharge_rate). The only catalogued source, Archgun Ace "+50% Fire/Charge Rate" (04
  §5.4), would then count twice on a charge weapon if curated on both rows; the curators should put it on one row.
- T08a-R2 (model gaps, for T18/T19 and a model owner): (a) a data `ReloadDelay = 0` on a non-battery weapon (Vectis
  Prime, Mag 2) has no field, so E-6.10's "no delay" holds only through Mag = 1 and bows; (b) the Shedu delay exception
  (`rs_scales_delay`) has no field (always true); (c) attack-level battery fields (Tenet Plinx "Alt-Fire") have no
  field: an attack with its own `Reload` uses the magazine style with that time (TV-06-21(b) exact at RS = 0); (d)
  resolved by `AttackRoles::RELOAD_FROM_EMPTY` (review fix); (e) the Vadarya Prime lightning-strike exception of E-6.13
  has no field; (f) Munitions Grit / Plentiful Mayhem (multishot costs ammo, E-6.7) has no stat row, so L3 cannot set
  the form cost cost0·MS/MS0 (TV-06-38 is tested with `timing.cost0` set by hand); (g) EC-06-84 (Athodai alt-fire with
  AE := 0 under ammo-efficiency or infinite-ammo buffs) is not modelled; (h) ΠM_fr of E-6.2 has no registry row
  (`fire_mult` = 1).
- T08a-R3 (Decisions where 06 §5.9 is silent, UNVERIFIED): a timing buff is on over [start, start + D) on the grid;
  an infinite duration ("until the magazine ends") ends at the reload start; the cost of a shot and its charge time
  use the buffs at its cycle start τ; n_load and n_regen use the Mag at reload start; a MAG_BURST in an infinite-ammo
  state fires the shots a full magazine pays at the unmodified cost, and its steady EFR uses that BC (E-6.26 with
  N_mag = ∞ would be ∞/∞); a whole-magazine attack in an infinite-ammo state (u = 1) does not end its magazine, and
  with an uptime 0 < u < 1 it costs the expected Mag·(1 − u) per shot (06 §5.9, c = a = Mag at the magazine start),
  its magazine ending by E-6.8 (1/(1 − u) shots when that divides); a bow marked infinite (exalted bows: `INFINITE_AMMO`
  or Magazine 0) keeps its Mag-1 nock cycle, its reload and cost0 = 1 per arrow, because the data `AmmoCost` of an
  exalted bow is energy, out of scope (06 §11.3 "Mag 1 nock cycle kept", E-6.26 "exalted bows"); a `RETURNING`
  attack without an attack-level `Reload` (a data error the build reports) falls back to the weapon's reload time,
  else 1/FR, only to keep its schedule finite.
- T08a-R4 (acceptance line): `cargo test -p wfd-engine schedule::ranged firing` is rejected by cargo (one test name
  before `--`); the equivalent `cargo test -p wfd-engine -- schedule::ranged firing` passes (64 tests). The manager
  should amend work-breakdown.md T08a's acceptance line (or split it into two commands).
- T08a-R5 (vector parts outside T08a; engine.md §14 assigns TV-06-01..45 to T08a, the manager should move these):
  TV-06-16 (kitgun assembly, 06 §11.1) is `assemble` (T13); TV-06-08(b) and the η_snp of TV-06-08 (E-6.16a pmf) are
  the EV evaluator's (T15a/T15b); the TV-06-27 Zymos outcomes (0/0 on a body hit, 1/0 on an overguarded target) apply
  the gates in the evaluators (T15a/T16; T08a tests the links and the gates of the records); TV-06-32's 0 at 2× zoom
  is L3's zoom selection (T13; T08a tests `retain_children` and the 1-per-projectile link); TV-06-21(b) beyond RS = 0
  needs attack-level battery fields (R2(c)); TV-06-38's form cost cost0·MS/MS0 needs a Munitions Grit row (R2(f));
  TV-06-11(e) is a multi-target reference only (tested as arithmetic of `falloff`).
- T08a-R6 (spec conflict, 06 E-6.26 against E-6.7 and E-6.11): for an ordinary bow in an infinite-ammo state (c = 0),
  E-6.11 has no magazine end and so no nock reload (shots CT + 1/FR apart), while E-6.26's bow row gives
  1/(CT + T_rel) "the nock is part of the cycle". Provisional: the steady EFR follows the walk, 1/(CT + 1/FR) (under
  D-075 the compat walk's 1/(CT + T_rel)), so `dps_burst` and the window agree; exalted bows are not affected (R3).
  No source says whether a bow nocks with infinite ammo (UNVERIFIED).
- T08a-R7 (I-1 ruling): the 06 constants with a game value (`SEMI_CAP_DEFAULT` 10, E-6.3; `AMMO_EFF_CAP` 0.75, E-6.7,
  Hotfix 44.1.3; `BATTERY_DELAY_FLOOR` 0.5, E-6.9; `FIRE_RATE_FLOOR` 0.05, E-6.2; `CHARGE_DIVISOR_FLOOR` 0.1, E-6.4;
  `BEAM_RAMP_START_DEFAULT` 0.2, `BEAM_RAMP_TIME_DEFAULT` 0.6, `BEAM_RAMP_DECAY_DELAY` 0.8, `BEAM_RAMP_DECAY_TIME` 2.0,
  E-6.15; `KOHM_COST_DIVISOR` 3, E-6.18; `SNIPER_COMBO_BASE` 1.5 and `SNIPER_COMBO_MILESTONE` 3, E-6.16) are written
  inside 06's equations, so they are kept as formula constants (domain-model.md §7 counts `armor_dr`'s 0.9, 2700 and
  300 the same way). If the manager rules them game values instead, T03b adds `game_constants.toml` rows keyed
  `E-6.3.semi_cap_default`, `E-6.7.ae_cap`, `E-6.9.battery_delay_floor`, `E-6.2.fire_rate_floor`,
  `E-6.4.charge_divisor_floor`, `E-6.15.{ramp_start_default,ramp_time_default,decay_delay,decay_time}`,
  `E-6.18.kohm_cost_divisor`, `E-6.16.{combo_base,combo_milestone}` and T08a reads them from `Rules.game_constants`
  (`StageCtx.rules`).

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `cargo xtask lint-engine`, `cargo xtask gen-ts --check`, `cargo xtask gen-schema
--check`, `cargo doc -p wfd-engine --no-deps` (no warning).

---

## 2026-11-28 · T08b · Engine melee: tables, timing, combo, plans, schedule

Implements `crates/wfd-engine/src/{compile/melee.rs, resolve/melee.rs, schedule/melee.rs}` (07 §4.2, §5-§9): E-7.0b
table resolution (`resolve_combo_tables`, `resolve_combo_refs`, `MeleeTablesOwned::tables`), T-30 plans
(`plan_selection`, `melee_plan`), `melee_resolved`, `melee_schedule` (all ten plans of 07 §8.1 with the hit, heavy and
combo records of 07 §8.2), the melee event bound, the E-7.37 steady quantities, and the stage-registry entries
`melee_timing`, `combo_gain`, `heavy_hits`. Affected tasks: T06 (L0 calls), T08a (`event_bound`), T09 (stage vectors),
T13 (L3, `compose` per strike), T14 (mechanics read the hit records), T15a-T15c, T16 (records, keys), T17 (`Engine`).

### Interface changes (work-breakdown.md §2.1; the two breaking ones wait for the manager, below)

| Where | Change | Reason |
|---|---|---|
| `wfd-model` `weapon.rs` (T01a's file) | **Breaking for struct literals**: `MeleeTables` (all fields public) gains the required fields `data: Option<&MeleeData>`, `attacks: &[Attack]`, `durations: [Option<ComboDuration>; N_COMBO_TYPES]`, `heavy_swing: Option<ComboDuration>`, `co_ratios: [Option<&[f64]>; N_COMBO_TYPES]`, and the methods `duration`, `co_ratio`; new type `ComboDuration { secs, fallback }` | The E-7.3 and E-7.5 fallbacks are medians over every table of the bundle, E-7.21 needs the equipped stance's 9-D row, and the schedule needs the weapon's 9-C rows and the data of the attacks a plan emits (heavy, 9-C, throws, explosions): the timing and schedule stages see only `MeleeTables`, so the engine resolves these with the combos. `MeleeTables` is not serialized (no TS or schema change) and only the engine constructs it (no literal outside `compile/melee.rs` today), but a struct literal elsewhere would stop compiling |
| `compile/melee.rs` | `MeleeTablesOwned` gains `weapon`, `durations`, `heavy_swing`, `co_rows` (index into `Rules.melee.stance_co`) and **loses `Eq`** (f64 fields; nothing compares it with `Eq` today); `MeleePlan::new`; `CompiledMelee::plan`; `compile_melee(b, w, stance, toggles, combo) -> Option<CompiledMelee>` (L0's melee part in one call, for T06); `median`, `tau_class`, `stanceless_factor`, `tau_heavy` (E-7.3, E-7.5); `MeleeTablesOwned::tables_for(b, w) -> Option<MeleeTables>` over the assembled weapon (its melee data and its attacks: an assembled zaw's synthesized slams and fire rates, E-7.42; `melee_schedule_for` uses it, review fix) | The owned form carries the bundle-wide results into every `tables()` call (computed once at L0) |
| `compile/melee.rs` | `MeleePlan.light_combo_fixed` doc follows 07 E-7.31/E-7.18: T-10 fixes M_b of the default-row instances only; heavies and the Lifted duration read the count (the doc said "M = V") | Spec wins (work-breakdown.md §2.4) |
| `resolve/melee.rs` | `MeleeResolved` gains `as_bonus` (ΣAS, for `cycle_loop`'s data fire rate), `wind_up_speed` (1 + ΣWU, E-7.6 charged throws), `p_vol` (`glaive_volatile_chance`), `distance` (T-27 d of the hit times; 0 from `melee_resolved`, set at L3 like `stealth_sdb`; review fix) and `proj_speed` (1 + ΣPS, 06 E-6.22; review fix); `swing` is T_sw at AS 1.0 (∞ when the tables give none), `combo_dur` 0 = undefined (E-7.12); pure stage functions `snap_base_speed`, `attack_speed`, `wind_up`, `combo_duration`, `combo_mult`, `combo_mult_bonus`, `strike_gain`, `gain_probability`, `expected_gain`, `tennokai_spacing` (E-7.17 ceil(1/p_tk)), `heavy_efficiency`, `wave_falloff`, `melee_instance_base` (E-7.20/E-7.20b); stage adapters `stage_melee_timing`, `stage_combo_gain`, `stage_heavy_hits` | Only `melee_resolved` constructs `MeleeResolved` |
| `resolve/melee.rs` stage adapters | Input keys are the ones of T09's twin `tests/spec_vectors/07.toml` (wip/T09 25971e1): `melee_timing` `fr_src`, `tol`, `fr_w`, `sum_as`, `d_k`, `n_k`, `sum_s`, `wu0`, `sum_wu`, `t_sw`; `combo_gain` `dmg_pct`, `p_acc`, `x_cur`, `c`, `k_tier`, `m_cap`, `m_bcap`, `d0`, `pct`, `flat`, `hae`; `heavy_hits` `base`, `flat`, `b_ref`, `mult`, `heavy`, `a`, `m`. Any other key, or a non-object input, is `StageError::BadInput` (review fix: the first version read `as_sum`, `s_sum`, `dmg`, `s` and ignored unknown keys) | One key set for T08b and T09 (T08b-11) |
| `schedule/melee.rs` | `MeleeSteady { closed_mb, period, schedule }` and `melee_steady(ctx, ra, plan, tables) -> Result<MeleeSteady, EngineError>` (E-7.37: closed form, or the periodic rule with the state key at every heavy execution or loop start, 1000 cycles / 3600 s bound; `MissingData` for a missing D_K or T_sw as the event bound, `ScheduleTooLong` for a periodic run over the bound; `schedule.cycle` is the measured period; `Result` since the review fix, no caller yet); `melee_event_bound(ra, plan, tables, horizon)` (a NaN or infinite horizon is `ScheduleTooLong`, as the ranged part); `melee_schedule_for(b, ctx, cs, ra, horizon)`; `trait SlashProcs` (π_i of E-7.13b per instance: attack, kind, forced Slash, M_b), `StaticSlash` (the plan attack's static terms), `melee_schedule_with(ctx, ra, plan, tables, horizon, &dyn SlashProcs)`, `melee_steady_with` (T08b-5; review fix); `HeavyRec` is also written for heavy slams and glaive detonations, with `h` = 0 | T15a needs the period and keys (TV-07-28) |
| `schedule/mod.rs` (T08a's file) | `MeleeHit` gains `m_dmg: f64` (the combo multiplier the instance's damage takes) and the doc of `m` states M(c̄⁻) of the hit's count (07 §8.2) and points to `m_dmg` (review fix; no behaviour of T08a's changes). `event_bound`'s melee branch: with `plan` and `tables` `Some`, `melee::melee_event_bound`; a melee attack without them is `MissingData` | Spec 07 §8.2 lists M(c̄⁻) on every hit record, and the damage needs the multiplier the instance takes (heavy waves: none); the frozen `m` doc said the former, the first version wrote the latter |
| `lib.rs` (T17's file) | The melee branches of `Engine::schedule` and `Engine::try_schedule` call `schedule::melee::melee_schedule_for` (`try_schedule` returns its result; `schedule`, whose caller checked the bound, takes the `Ok` value and the empty melee schedule otherwise) | work-breakdown.md T08b Provides ("the melee part of `Engine::schedule` / `Engine::try_schedule`"); T08a wrote the ranged part on its branch the same way |
| `spec_constants.rs` (T13's; each task adds its constants) | 07 melee section: `MELEE_FR_GRID`, `MELEE_FR_TOL_PE`, `MELEE_FR_TOL_WIKI`, `STANCE_DMG_PERCENT`, `MELEE_AS_FLOOR`, `COMBO_TIER_SIZE`, `COMBO_CAP`, `COMBO_BONUS_CAP`, `COMBO_DUR_FLOOR`, `COMBO_REGEN_RATE`, `HEAVY_EFF_CAP`, `TENNOKAI_CHANCE`, `TENNOKAI_WINDOW`, `WAVE_FALLOFF_DIST`, `WAVE_SPEED` (E-7.43, 30 m/s), `MELEE_ROUND_EPS` (the E-7.13 rounding and E-7.17 ceil guard; `ARITH_EPS` keeps its documented scope), `DOT_BASE_TICKS` (03 E-3.1, for E-7.13b), `MELEE_KEY_UNIT`, `MELEE_STEADY_MAX_CYCLES`, `MELEE_STEADY_MAX_TIME`, `MELEE_STEADY_TAIL` | I-1 |
| `stage_registry.rs` (T09's; C-21 rule, ENG-17) | entries `melee_timing`, `combo_gain`, `heavy_hits` | engine.md §14 |

### Manager approval requested (work-breakdown.md §2.1, §2.2)

- **A-1 (breaking)**: the five required public fields of `MeleeTables` and the dropped `Eq` of `MeleeTablesOwned` (table
  above). §2.1 asks for approval before the merge. A backward-compatible form would need `MeleeTables` to stop being a
  plain all-public struct (a constructor plus `#[non_exhaustive]`, itself breaking), so the change is proposed as is.
- **A-2**: `spec_constants.rs` is T13's file and not in the §2.2 shared-file list, but its module doc says "each
  implementing task adds the constants its equations need here" (I-1 leaves no other place); T08a did the same. A
  ruling that engine tasks append their section there would close it.
- **A-3**: `lib.rs` (T17) and `schedule/mod.rs` (T08a) carry T08b's melee branches (table above), as T08a's branch
  carries the ranged ones. Both branches edit the same lines of `Engine::schedule`, `Engine::try_schedule` and
  `event_bound`: the merge keeps T08b's melee block and T08a's ranged lines (each branch leaves the other part a
  `todo!` naming its owner), and both doc paragraphs of `event_bound`. `MeleeHit.m_dmg` is a separate hunk. A trial
  `git merge-tree` of wip/T08a 7be5bb9 with this branch conflicts only there and in two append-append places that keep
  both sides: the end of `spec_constants.rs` (06 and 07 sections) and the end of this file (both entries).

### At the T08a/T08b merge

- `Schedule.segments`: T08a's `segment::segments` is `todo!` on this branch, so `Gen::finish` leaves it empty. The merge
  adds `segments: SmallVec::from_vec(segment::segments(&shots))` to `Gen::finish` (as `ranged_schedule` does) and
  removes the `#[ignore]` of `schedule::melee::tests::melee_segments_cover_the_shots`, which checks it. Owner: whoever
  merges T08a and T08b (manager); the edit is in T08b's file.
- `Engine::try_schedule` on a melee attack is tested through `schedule_for_inputs` (the body of
  `melee_schedule_for` behind its `ResolvedAttack` read); an `Engine`-level test needs `compile_scenario` (T06) and
  `resolve` (T13) and belongs to T17's tests.

### Record semantics for the consumers (T13, T14, T15a-T15c, T16, T17)

- One `ShotRec` per instance, in fire-time order (instances of one time in emission order, 07 §8.4: a strike, then its
  9-C or wave instances). `ShotRec.attack` is the instance's own attack: light, aerial and wall strikes the Normal
  Attack (or the plan attack's `normal`), slide strikes the synthesized slide attack if any, heavy strikes
  `HeavyDef.attack`, spawned instances their 9-C `attack_idx`, slams, throws and explosions their data attacks. `index`
  counts per attack. `strike_mult` = S_j, H_j or s_j (1 for `as_data` rows and data attacks). `weight` = 1, p_vol for a
  Volatile explosion, 0 for a slam part.
- Hit times: `hit` = `fire` at d = 0. At `MeleeResolved.distance` d > 0: waves `fire + d/30` (E-7.43), projectile 9-C
  rows and `data_attack_loop` instances of a `Projectile` attack with a ShotSpeed `fire + d/(ShotSpeed·proj_speed)` (06
  E-6.22; `proj_speed` is the plan attack's 1 + ΣPS), thrown glaives `release + d/(ShotSpeed·proj_speed)` (E-7.36),
  with the Volatile explosion and the detonation at the throw's hit time; the Tennokai window is paused during the
  glaive's flight (E-7.17). A light-type instance in flight takes `combo` = c̄⁻, `m`, `m_b`, its gain, its Tennokai
  event and its Relentless Combination events at its hit time (the gain applies after the instance, E-7.13); an
  instance of a heavy keeps the execution's c̄⁻ (E-7.18) and queues its Relentless Combination events at its hit time.
- `MeleeHit.m` = M(c̄⁻) of the hit (07 §8.2; M_h, the execution's, on the strikes and instances of a heavy, heavy slams
  and detonations; the count, not T-10, on light-type instances, E-7.31), which the Lifted duration reads (03 §8.9).
  `MeleeHit.m_dmg` = the combo multiplier the damage takes (07 §7.4, EC-07-01): M_h on heavy strikes, heavy slams,
  glaive heavy detonations and `heavy_combo` 9-C instances of a heavy (1 on heavy waves, `heavy_combo` false); 1 on
  every other instance (normal attacks are not multiplied, 07 §6.2). `m_b` follows E-7.18 (heavy rows at the
  execution's c⁻, T-10 and the ability combo on the default row). `heavy` = h on the strikes of heavy h and the
  instances they spawn, 0 elsewhere.
- `MeleeHit.forced` holds the stance entry's procs (light strikes, heavy strikes, gunblade shots and waves of a
  `Ranged` entry, light or heavy); data attacks (slams, throws, explosions, `as_data` rows of light inputs and of
  heavies, `data_attack_loop`) carry their `ForcedProcs` in `StatusResolved.forced`, so their `forced` is zero.
  `s_phys` is in IMP, PUN, SLA order (from `Strike.phys`, which is SLA, IMP, PUN).
- `gain` = g per gain event (per pellet for a gunblade shot, `gunblade_pellets`); `gain_extra` = the instance's
  expected points on the c̄ path minus g·(events): p_gain·p_acc, the curse and its Relentless Combination application
  event (heavy strikes, heavy spawns and heavy slams included). A slam part (`MeleeKind::SlamPart`) has no `MELEE_HIT`
  flag, no damage, gain or procs.
- Flags: `MELEE_HIT` on every instance but slam parts; `STEALTH_OK` on every damage instance (07 §7.5, the
  unsourced kinds UNVERIFIED, OQ-733); `MELEE_CONTACT` on light, slide, aerial, wall and heavy strikes, slams and heavy
  slams (07 §7.5; `cycle` instances are not contacts, review fix); `HEAVY` on heavy strikes, heavy slams, detonations
  and `heavy_bonus` rows; `SLAM` and `RADIAL` on slams and heavy slams, `RADIAL` on explosions; `ANIM_READ` on throws
  and Volatile explosions; `INPUT_START` on the first instance of each input; `TENNOKAI` on Tennokai heavies and their
  instances.
- `Schedule.cycle` (`CycleStats`) follows the generator's timing: light-type plans one loop of the light combo
  (`build_spend` and `tennokai` their light part) or one `cycle_loop` / data cycle at the T_cyc the generator uses;
  `heavy_loop` the two-heavy cycle at the steady count IC (`full_regen` wait, `heavy_cancel`); `slam_loop` T_slam;
  `heavy_slam_loop` max(T_slam, the wait at IC); `glaive_cycle` one throw cycle at IC; `efr` counts damage instances
  (weight-weighted). `MeleeSteady.schedule.cycle` is the measured period.

### Spec alignment and data gaps (work-breakdown.md §2.4; provisional choices applied)

| # | Item | Choice and request |
|---|---|---|
| T08b-1 | 07 §5.2 says the pipeline recomputes τ_class and f_sl (and E-7.5 τ_heavy is a median), but no model field holds them | The engine forms them from the bundle's tables at E-7.0b resolution (the same medians); a median over an empty set leaves the duration `None`, and the event bound and `melee_steady` report `EngineError::MissingData` ("combo duration D_K (07 E-7.3)", "heavy swing time T_sw (07 E-7.5)"); the generator never times a heavy without T_sw |
| T08b-2 | Mini fixture (T03): no stanceless Neutral has a Duration (f_sl), no heavy combo has a Duration (τ_heavy), and `MeleeData.fr_base` holds the unsnapped wiki values (Nikana Prime 1.08, Machete 0.917; E-7.1 gives 65/60, 55/60) | Stanceless light loops and every heavy plan of the fixture weapons stop at `MissingData`; T03 could add one stanceless Neutral and one heavy combo with their wiki Durations and snap `fr_base`. The unit tests build their inputs by hand |
| T08b-3 | E-7.17 "enabled by any Tennokai mod": no stat says a Tennokai mod is equipped, and mods whose only effect is gated on the `tennokai` hit flag (Master's Edge) carry no Tennokai row | Enabled when `tennokai_chance`, `tennokai_window` or `tennokai_every` is nonzero, p_tk = 0.15·(1 + `tennokai_chance`), n_tk = `tennokai_every` or ceil(1/p_tk). Request: a curation rule (every Tennokai mod carries a Tennokai row) or an `any` stat row; the `tennokai` plan without one runs n_tk = ceil(1/0.15) = 7 inputs and an ordinary heavy. In the `tennokai` plan the window opens at the phase's own n_tk-th qualifying event (E-7.30 t_event; review fix), elsewhere at every n_tk-th event of the run |
| T08b-4 | E-7.14 Power Spike δ_PS has no stat row | `MeleeResolved.power_spike` = 0; the schedule implements the decay. Request: a registry row (`max`, values 20/15/10/5) |
| T08b-5 | E-7.13b π_i "as `02` computes them" (SC from M_b(c̄⁻_i), Hunter Munitions, Internal Bleeding, per pellet, immunities) is the status kernel's, which the schedule does not see | **Request, open.** The generator queries π_i per instance in time order through `SlashProcs` (attack, kind, forced Slash, M_b of the instance), per pellet times the pellets of a gunblade shot, for light instances, heavy strikes, heavy-spawned 9-C and wave instances and heavy slams (review fix: the first version used one static value per instance, no pellets, nothing on heavy spawns). `melee_schedule`/`melee_steady` pass `StaticSlash` (the plan attack's static `sc·w_SLA + forced_SLA` plus the instance's forced Bleeds), an approximation of the EV path. Proposed owner of the 02 provider: T13 (L3 resolves every attack of the weapon and calls `melee_schedule_with`), or T15a if the manager puts the EV schedule call there |
| T08b-6 | E-7.45 pellets per gunblade shot need the shot attack's resolved MS | c̄ uses the data multishot of the shot's attack (T-26 custom multishot not in c̄) |
| T08b-7 | 9-C rows of light inputs other than gunblades and waves (Nepheri, Verdilac, Tatsu): E-7.13 names no gain | The `Ranged` entry's stance rule once per strike (Decision, UNVERIFIED); one Tennokai event with the input |
| T08b-8 | Desert Wind slam gain 0 (E-7.13), the Hysteria opening heavy as a slam instance (07 §9.8) | Not modelled: no data field marks them and item names may not appear in code (I-2). Request: a `MeleeData` flag or a 9-C-like row |
| T08b-9 | `HeavyStrike.spawns` | A strike with `spawns` is a `Ranged` heavy entry: its spawned instance replaces the strike (gunblade heavy shots); heavy-trigger rows that no strike spawns (exalted heavy waves) follow the first strike |
| T08b-10 | Glaive detonation and Volatile explosion of a throw | The throw's child explosions (`Attack.parent`), the heavy one the detonation; without a parent link, by roles (`CHARGED` for the charged throw). The quick-throw cycle is 1 / FireRate_Throw with no regeneration wait (E-7.36 as written) |
| T08b-11 | Stage-vector JSON shapes for T09 | `melee_timing`, `combo_gain`, `heavy_hits` with the input keys of T09's twin (table above); unknown keys are errors |
| T08b-12 | E-7.4 Valkyr Talons: ΣWU = ΣWU_talons + ΣWU_regular needs the regular melee weapon's wind-up sum, which the single-weapon scope does not carry, and no data field marks the talons (I-2) | Not modelled: WU uses the attack's own `WindUp` sum. Request: an L3 input (T13: the regular melee weapon's ΣWU added to the talons' stat vector) or a 04 scope rule (T19), plus a `MeleeData` flag |
| T08b-13 | E-7.21 joins a stance to its 9-D row by the stance item's English display name (`StanceCoRow` has no id) | A name mismatch silently gives r_in 1.0. Request (T18/T03c): a resolved stance id (or `ItemId`) on `StanceCoRow`, filled by the pipeline, which the engine then uses instead of the name |
| T08b-14 | Flight times at d > 0 (07 §8.4, E-7.36, E-7.43) | Decisions where the spec is silent (UNVERIFIED, OQ-711): the next glaive throw starts no earlier than the previous throw's detonation (the generator walks one throw at a time; at d = 0 nothing changes); spawned projectiles use the plan attack's 1 + ΣPS; a Tennokai window is usable from its event's time on (t_event ≤ τ_ex), and a qualifying wave or projectile counts at its hit time |

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `cargo xtask lint-engine`; `cargo test -p wfd-engine melee` runs TV-07-01..-06, -08,
-09, -11, -13..-17, -19..-21, -23..-28, -31, one test per plan of 07 §8.1 (both glaive throw kinds, `heavy_cancel`)
and the E-7.0b unique override, stance combo and FromWeapon fallback. TV-07-21 runs on in-memory variants of fixture
records (a unique table with its own Heavy beside the stance, an exalted fixed stance with its own Heavy and no Wall,
an exalted weapon without a table, the Telos Boltace, a stanceless table without Neutral); the damage numbers of
TV-07-03, -08, -17, -19, -23, -24 that need crit, composition or G members are T13's (their twins), the dps_burst of
TV-07-28 T15a's.

---

## 2026-11-28 · T04 · `wfd-data` and legality (09)

T04 implements every body of the T02b skeleton and of the contract review's additions in `crates/wfd-data/**`; no
public signature changed (`tests/api.rs` pins them unchanged), no model type, message key or generated file changed.
Every test that was `#[ignore = "T04 …"]` runs. New tests: `tests/legality.rs` (the acceptance cases, the `x`-map
decode, resolution issues, catalogue, details, schema, search, candidates, the extension-file merge, the reference
validator), `tests/spec_vectors_09.rs` (TV-09-01 … TV-09-18, one test each), `benches/load.rs` (`bench_load`).

### Crate files and dependencies (work-breakdown.md §2.1)

- `crates/wfd-data/Cargo.toml` (T04's file): dependencies `postcard`, `ruzstd`, `blake3`, `serde_json` (now a normal
  dependency: the JSON loader and the effect views), build-dependencies `wfd-model`, `serde`, `serde_json`, `smallvec`,
  `thiserror`, `postcard`, `blake3`, `zstd` (overview.md §3.1 lists serde_json, postcard and zstd; `build.rs` also
  deserializes, validates and frames the bundle, so it needs the model and the library's own error type), dev-dependency
  `criterion` and `[[bench]] load` (`harness = false`). Every one is already in `[workspace.dependencies]`; no new
  workspace dependency. `arc-swap` is not added: it is the server's (it swaps `GameData` snapshots), nothing here
  uses it. `Cargo.lock` gains the edges (`zstd` 0.14.4, `blake3` 1.8.7, `criterion` 0.8.2 and their trees).
- `build.rs` includes the library's `src/{error,framing,json_dir,validate}.rs` with `#[path]`, so the embedded bundle and
  `GameData::from_json_dir` are read, validated and framed by the same code. A relative `WFD_DATA_DIR` is taken from the
  workspace root (the acceptance's `WFD_DATA_DIR=data/fixtures/mini`), else from the crate directory. Without
  `WFD_DATA_DIR` and without `data/generated/` it embeds `data/fixtures/mini/` with one `cargo:warning` per build of
  the crate (ruling T02c-R5) and watches `data/` so that creating `data/generated/` rebuilds the bundle. It also sets
  `WFD_EMBEDDED_DATA_VERSION` (rustc-env) for whoever wants the embedded version without decoding.
- `BundleHeader` and `BundleCounts` moved from `codec.rs` to `framing.rs` (re-exported unchanged as
  `wfd_data::{BundleHeader, BundleCounts}`). File format details the plan leaves open: both prefix integers are
  little-endian; the header's `schema_version` must equal the prefix's (else `DataError::Corrupt`); trailing bytes after
  the postcard body are `Corrupt`.
- `CapacityModel`'s private fields are T04's precomputed context (the skeleton said so).

### Additions to the JSON layout (for T18, pipeline.md §8.1)

- `retired_keys.json` (optional, `[[key, uniqueName], …]` sorted by key) fills `Bundle.retired_keys`; absent = none.
  pipeline.md §8.1 lists no file for `Bundle.retired_keys` (API-5); T18 emits it when it has retired keys.
- `names/<locale>.json`: every file of `names/` is a locale (only `en.json` exists).

### Choices where spec 09 or the model leave room (work-breakdown.md §2.4; provisional, for the manager)

| # | Point | Sources | Provisional choice |
|---|---|---|---|
| T04-1 | A stance mod without `CompatibilityTags` | 09 E-9.8 ("matched by tag … a stance without tags never fits"); fixture `KatanaCmbThreeMeleeTree` (Blind Justice) carries the `Nikanas` category and no `NIKANAS_STANCE` tag | literal (review fix): a stance is matched by tag only; one without tags never fits, so the fixture's Blind Justice fits no weapon. The tests that need it give it the tag its real record carries (`Fx::tag_blind_justice`); an extension file cannot add a field to an existing record. Request to T03: give the fixture's Blind Justice the `NIKANAS_STANCE` tag |
| T04-2 | Two perks for one evolution (TV-09-15 "→ incarnon.tier") | 09 E-9.60; `Build.incarnon: [Option<u8>; 4]`; domain-model.md §9.2 (duplicate slot entries are malformed) | a second `inc<t>` entry is `doc.slot_duplicate` (the build cannot hold two perks of one tier); `incarnon.tier` covers t > T(W) and an index past the tier's list |
| T04-3 | Two subsumed abilities (TV-09-14 (d) "→ helminth.count") | 09 E-9.32 H1; one `FrameLoadout.subsumed` | a second `subsumed` entry keeps the first and adds `helminth.count` (validation never blocks, 09 §1.5) instead of `doc.slot_duplicate`. With the frame identity set, every self-cast buff that is restricted or subsumable and not one of the frame's own abilities needs the Helminth slot too, so two of them are `helminth.count` (09 §10: "T-14 and T-15 together … H1 on any other frame") |
| T04-4 | Six shards (TV-09-13 (b)) | 09 E-9.31; `SlotId::Shard` is 0..=4, `FrameLoadout.shards` has five places | a document cannot carry a sixth shard (`shard5` does not parse); `check_slot` reports `shard.count` for `SlotId::Shard(i ≥ 5)` |
| T04-5 | `shard.bonus` (TV-09-13 (c)) | 09 E-9.31; a shard item is one colour and one bonus | the bonus belongs to the colour when the item's path `wfd:shard/<colour>/<bonus>` (domain-model.md §2) names the colour of its `ItemKind::Shard.color`; a mismatch is `shard.bonus` (the only way the data can break the rule). The reference validator rejects a shard item whose uniqueName is not of that form (a known colour slug and a bonus), so the rule never passes unchecked; a mismatch of a well-formed name stays a load-time-legal bundle because TV-09-13 (c) needs it to reach legality. A bonus field on `ItemKind::Shard` would remove the naming dependency (T01a, if wanted) |
| T04-6 | A riven trait with value 0 (T02b's gap) | 09 E-9.54 (sgn = 0 counts in neither n_pos nor n_neg), E-9.56 (no L) | no violation of its own: role and range absent (the `TraitRange` table); the layout rule sees the remaining traits |
| T04-7 | An unpolarized mod in an ANY slot | 09 E-9.14 "π_ω = ANY ∧ π_m ∉ {UMB, unknown}" | literal: matching (halved). In a polarized slot it is a mismatch |
| T04-8 | Forma types in the report | 09 E-9.19 ("by Forma type (Forma, Umbra Forma)"); `CapacityReport` has `forma` and `umbra_forma` | Omni, Stance and Aura Forma count as `forma`. The DP offers every target an allowed Forma type reaches (review fix): Forma to the mod's standard polarity or to none; Umbra Forma to UMB for an Umbra mod; ANY through Omni Forma (every slot but the stance slot, aura slots included) or Stance / Aura Forma on their own slot, for every mod ANY matches (polarized non-Umbra and unpolarized mods, T04-7; stance and aura mods β = 2b); a riven of unknown polarity only to none (E-9.59); the minimum is kept |
| T04-9 | Which U a `cap.exceeded` names | 09 E-9.18; `cap.exceeded [used, capacity]` | `current`: the best assignment of the build's layout; `any_forma`: the smallest U of any layout; `budget(N)`: the smallest U with at most N Forma (TV-09-02 (a): 61). The warframe's violation carries the slot `fgen0` (the weapon's has none), the only field that tells the items apart |
| T04-10 | Warframe capacity | 09 E-9.16 (warframe MaxRank 30); `FrameLoadout` has no rank | C_cap = 30 · (1 + reactor); innate polarities only with the frame identity (none otherwise) |
| T04-11 | Exalted and robotic weapons' mod type and arcane family | 09 E-9.4 (`pe_type_ok` per slot), E-9.30 ("as their slot class"); `WeaponSlot::Exalted` / `Companion` do not say primary or secondary | from the weapon class, else its category names (`Pistol`, `Tome`, `Thrown`, `Secondary` → secondary; `Primary`, `Rifle`, `Shotgun`, `Sniper`, `Bow` → primary; melee data → melee); unknown → either side |
| T04-12 | Declared companion pieces (E-9.41) | 09 E-9.41; the model has no companion-mod kind | a piece of PE type `Companion` fits when its `CompatibilityTags` are empty or one tag name contains the companion kind (`KUBROW`, `SENTINEL` …); a ranged weapon mod (PE `Primary`/`Secondary`) is a robotic-weapon piece and needs `sentinel` or `hound`; anything else (melee weapon mods, warframe mods) never fits |
| T04-13 | `aura1` without the frame identity | 09 §2.1 "`aura1` only on Jade" | checked only when the frame is known (`Frame.aura_slots`), like the Helminth rules without identity (09 §10 Decision) |
| T04-14 | Riven family comparison | 09 E-9.51 | `Riven.family` equals `Weapon.riven_family` ignoring ASCII case and surrounding spaces; an absent family is bound to the weapon it sits on |
| T04-15 | H2 on a host frame (review fix) | 09 E-9.32 H2 holds for every subsumed ability | `helminth.replaced` fires whenever the replaced native ability's self buff is self-cast; only when H3 already reported `helminth.host` for the same subsumed ability and the replaced buff is the host buff is H2 not repeated |
| T04-16 | A stance_fixed weapon without a stance entry (review fix) | 09 E-9.15, E-9.19 ("whose fixed Zenurik stance always gives 2b") | the capacity problem uses `MeleeData.fixed_stance` when the build has no stance, so Exalted Blade has β = 10 with or without the entry; `Build.stance` itself is not filled |
| T04-17 | Physical riven traits (E-9.57) | 09 E-9.57; 04 §8.1 (Impact / Puncture / Slash → `sum_phys[t]`) | a trait is physical when its template targets `phys.<t>` (`StatKey::Phys`), not by trait id; the share is read from the weapon's first attack (T04-R1) |

### Requests to the manager (work-breakdown.md §2.4)

| # | Gap | Spec | Provisional choice |
|---|---|---|---|
| T04-R1 | E-9.57's default attack | 09 E-9.57 "the weapon's default attack (`_TooltipAttackDisplay`, else the first attack)"; `Weapon.attacks` is "wiki order, then synthesized" and has no default-attack marker | the first attack of `Weapon.attacks`. Either T18 emits the `_TooltipAttackDisplay` attack first (then T04's validator can assert nothing more and the doc comment of `Weapon.attacks` should say so; T01a), or T01a adds an optional `Weapon.default_attack: Option<AttackIdx>` (serde default `None` = first attack) and T04 reads it. Affects the `riven.physical` warning only |
| T04-R2 | Effect texts of the detail views | server-api.md §5 (`effects_text`, `SetView.bonus_text`, `EffectView.scope_text`: `Message[]`); frontend.md §8 | returned empty: no message area defines keys for rendering an effect, a set bonus or a scope as a `Message`. Needs an open item naming the task that owns those keys (a `message/effect.rs` area; T01b or T19, with T35 rendering them) and the follow-up (T04's successor in `catalog.rs`) that fills the fields; until then server-api.md should mark the three fields as known-incomplete (T41). T35's perk picker and data pages show no effect descriptions meanwhile |

### Read side (server-api.md §5; for T11, T34, T35)

- `effects_text`, `SetView.bonus_text` and `EffectView.scope_text` are empty, known-incomplete (T04-R2): no message
  area has keys for rendering effects yet (frontend.md §8). `EffectView.condition.class` is read from the effect's `class` flags (`schedule` → `schedule`,
  then `a`, then `c`/`u` → `c`, else `b`); the full derivation of domain-model.md §12.1 is the engine's (T06).
- Label keys the frontend catalogue does not have yet (T35 adds them): `plan.<id>.label`/`.help`, `custom.<inspiration
  key>`, `riven.trait.<id>` (when the trait has no label), `param.<key>` and `param.<key>.<value>`. `view.*` and
  `condclass.*` exist.
- `MeleeView.plans` lists the 07 §8.1 plans whose attack or combo the weapon has; `StanceView.combos` resolves 07 E-7.0b
  per stance; `ScenarioSchema.slot_layouts` carries the weapon layout plus the warframe's slots for each weapon slot
  (`exalted` uses the exalted-melee layout).
- `search`: a `faction` filter keeps enemies only, `item_kinds` and `stat` keep items only; scores 1000 exact, 800
  prefix, 600 word start, 500 substring, 100-199 in-order fuzzy; ties by key.
- `candidates`: the items of the slot's kind (weapon general and exilus slots: only mods whose PE type fits the
  weapon, 09 E-9.4), each through `legality::check_slot` at maximum rank (the `subsumed` slot through `check` with the
  scenario's buffs); the reason is the first violation that is not a warning. A document that does not resolve gives no
  candidates. Ordered by score, legal first, name, key.

### For later owners

- T03 (fixture data seen while writing the vectors): Torid's categories lack `Rifle` and `Assault Rifle` (09 §3.1
  launcher chain); Point Strike, Vital Sense and Infected Clip carry `M:Mods` drains (2, 2, 4) where PE gives 4, 4, 6
  (EC-09-73), so the fixture's Braton scenario reports 4 Forma where the PE drains would need more; Glory has no
  categories, so no mod fits it; Blind Justice lacks its stance tag (T04-1: with the literal E-9.8 it now fits no
  weapon, so the fixture's Nikana scenarios report `compat.tags` until T03 adds the tag). The vectors build their own records and do
  not depend on these.
- T32/T33: `CapacityModel::report` runs the E-9.19 DP (BTreeMap states, at most 2^9) per call; `check_slot` clones the
  build. Both are fine for pools and leaves of the size optimizer.md §5 expects; T37 measures.
- T37: `bench_load` on the mini fixture (43 KB encoded): 0.76 ms (`cargo bench -p wfd-data --bench load -- --quick`,
  2026-11-28 after the review fixes, shared 4-core machine); the real bundle is measured once `data/generated/` exists.
- Spec gap left open: EC-09-56 (the report noting that a never-polarized weapon may need one Forma to unlock Swap
  Polarity) has no field in `CapacityReport`; not reported.
- T11/T34: `GameData::embedded` decodes on every call; keep the result. `resolve` returns `Err` for the document issues
  of `message/doc.rs` it cannot drop (unknown weapon or enemy, malformed slots, parameters, custom ids, attack
  duplicates) and drops the rest with a warning.

---

## 2026-11-28 · T10 · Build codes and inspiration links

Implements the `wfd-buildcode` bodies of the frozen T02b API (signatures unchanged: `encode`, `decode`, `migrate`,
`import_inspiration -> (CalcInput, CodeSource, ImportReport)` of T02b-4, `export_inspiration`), the alias file
`data/curated/aliases/inspiration.toml`, and a fixture extension. No `wfd-model` type changed. Affects T34 (routes
`/api/build/*`), T36 (export), T04 (the ignored tests of `tests/game_data.rs`), T18/T29 (alias data).

### Dependencies (work-breakdown.md §2.1)

- `crates/wfd-buildcode/Cargo.toml`: `miniz_oxide`, `base64`, `lz-str` (the planned codec set of overview.md §3.1),
  plus `toml` and `serde` (the embedded alias file), `arrayvec` (`Riven.traits`); dev `proptest`. All were already in
  `[workspace.dependencies]`; `Cargo.lock` gains `lz-str` 0.2.1.
- Root `Cargo.toml` (T01a's file; review fix): `[workspace.dependencies] serde_json` gains the feature
  `float_roundtrip`, for every crate. Decoding must give back exactly the f64 that was encoded (AD-18 round trip), and
  with the feature set in one crate only, Cargo feature unification would turn it on only in builds whose package
  graph links `wfd-buildcode` (`-p wfd-opt`, `-p wfd-server`, `--workspace`), so `cargo test -p wfd-engine` and the
  server binary could parse the same bundle or document JSON to different f64 values (the default parser misreads
  about 10 % of shortest-text values by one ulp; AD-19 wants identical numbers across configurations). Parsing floats
  is exact everywhere now, about 2× slower on floats. Backward compatible; no crate manifest changed but
  `wfd-buildcode`'s (which drops its own feature line). Affects every crate that parses JSON (T04, T09, T11, T18).

### Behaviour the API docs now state (for T34, T36, the frontend)

- Code format (AD-18): canonical JSON = slots sorted by `SlotId` (09 §2.1 order, stable), every object member whose
  removal deserializes back to the same `CalcInput` dropped (bottom-up, so all-default objects such as `toggles`,
  `eval`, `variant` disappear), keys sorted, compact; raw DEFLATE level 9; base64url without padding. `decode`
  returns the canonical form of the encoded document (equal to it when its slots were in slot order). Input forms:
  bare code, `?b=` / `/?b=` / full URL (other parameters and `#…` ignored), surrounding whitespace, trailing `=`.
  The inflated size is capped at 1 MiB (`Corrupt { stage: deflate }` above it). `migrate`: `v = 0` and a non-object
  are `Corrupt { json }`, `v > DOC_VERSION` is `VersionUnsupported`; the result carries `v = DOC_VERSION`; no version
  step exists yet. Sample codes of v1 (the eight scenario fixtures) are in `crates/wfd-buildcode/tests/codes/v1/`
  (`<name>.code` → `<name>.json`), kept forever; `WFD_WRITE_CODES=1 cargo test -p wfd-buildcode --test codes` wrote
  them and must not be rerun for v1.
- `encode` needs finite numbers: JSON has no NaN or infinity (serde_json writes `null`), so such a document would give
  a code that `decode` rejects (`Corrupt { json }`). Documents parsed from JSON cannot hold one; T33 must not put one
  into a generated riven (`RankedBuild.code`). A debug build asserts it in `encode`; the signature stays infallible.
- Inspiration import: a URL or query with `p=` uses `n` to choose LZString or base64 as the site does
  (`searchParams.get("n")` truthy, min.pretty.js@7bb6 L9786-9792: a non-empty `n`, so `n=` is base64 and `n=0` is
  LZString; the first `p` and `n` count); a bare value is tried as LZString, then base64 (`atob`, Latin-1). An LZString
  value longer than 8 KiB (`MAX_LZ_CHARS`; a full real link is under 1 KiB) is not decompressed: LZString output grows
  quadratically with the input, so a 1 MB body could otherwise expand to about 1e11 UTF-16 units (`Corrupt { lz }`
  for a `p=` link; a bare value then goes on to base64). Text that is no link → `Unrecognized`; a `p=` link that does not
  decode → `Corrupt { lz | base64 | json }`. **A link whose weapon (`w`) or enemy (`e`) has no mapping is
  `CodeError::Invalid` with the `import.unmapped` messages of `w` / `e`** (a document needs both; every other
  unmapped field only goes into the report). Each unmapped field is in `report.unmapped` and also an
  `import.unmapped` message in `report.warnings`. Unit conversions (riven `v`, `jv`, `o.*.val` percentages) are
  `import.converted`; inspiration defaults (`o.v.stucks = 0` → 10, a set buff with `val = 0` → the buff item's
  default value, `o.ms.val = 0` → 1, the heavy start combo 12 that the link does not carry, an empty `l` → the
  enemy's spawn or base level, a missing `jv` → 0.6) are `import.default_applied`; clamps are `doc.value_range`
  warnings (`l` 1-9999, `jv` 0.25-0.60 (00 §6.1 T-24; the site's input `min="25" max="60"`, L7954-7985), `o.v.stucks`
  1-10, `o.d.val` 0-0.99, `o.ms.val` 1-50, `o.t` 0-10, `o.sc.val` 1.5-100, `o.ac.val` 1-12, and `custom.abilityCombo`
  per N-8). `j` takes the seven elements of T-24 (toxin, cold, heat, magnetic, electricity, radiation, impact; 09
  E-9.70 V2); any other `j` is unmapped with its `jv`. Also reported as `import.unmapped`: a riven row with a value
  but no key `p` (`r.<n>`), a perk whose `mId` is not its slot number (`m.<i>`), and `p.u` when `o.ac` is set.
- Mapping choices (09 §2.4 otherwise): `o.hs` → T-03 `head` / `body`; `o.m` → T-02 `all_max` / `none`; buffs `o.r z x
  l n j g` → the buff item whose `ItemKind::Buff.inspiration_key` is the link key, in the order `reCalc` writes
  them, with `value = val/100` omitted when it equals the item's default (canonical form); custom stats `p.<k>` → the
  custom stat id of the fixed `I:feat` §9 table (`ScenarioDoc.custom` key = `ItemKind::CustomStat.inspiration_key`,
  e.g. `"base"`, `"abilityCombo"`), 0 = absent; `p.u` → T-11 per M-18/N-8, ignored when `o.ac` is set. Riven rows:
  the trait with that `inspiration_key`; for a key two traits share (`base`, `speed`) the one with a coefficient in
  the riven's column; value by the trait's `input` (percent `x/100`, `−x/100` for exactly Ammo Efficiency and Chance
  to Gain Combo Count, keyed by trait id as 04 §8.2 lists them (Weapon Recoil has b < 0 but is `±x %` → `±x/100`),
  faction `x − 1`, absolute `x`), computed on the decimal text so `111.4` gives exactly `1.114`; tested on the full
  curated `riven_traits.toml` table (`test_support::mini_with_curated_riven_traits`). Slot 18 and
  perks: `genesis_installed` stays `None` (09 §2.1: installed by default on an Incarnon weapon; never false);
  `{mId, pId}` → `inc<mId−17>` `Perk { index }` with `index = pId` unless `[[incarnon]]` remaps it. `x` is filled from
  the bundle's key table for every session-local key the document references (weapon, enemy, slot items, shards,
  buffs, modular parts; not the items behind a perk index or a custom stat id), so the result is already
  `GameData::to_doc`-shaped.
- Export (`https://warframe-damage.com/?p=…&n=1`, members in `reCalc` order, all 30 slots and every `o` / `p` key):
  `ExportUnsupported { feature }` names the document field (`build.weapon_item.rank`, `build.slots.fgen5`,
  `scenario.enemy`, `scenario.toggles.<field>`, `scenario.buffs.<uniqueName>`, `scenario.custom.<id>` …). Values the
  import would read back as something else are refused too, so export → import is the identity on every document the
  export accepts: a level outside 1-9999, a progenitor outside T-24 (element, or `v10` outside 250-600), a riven trait
  of value 0, `co_status_count` `manual` without `n` in 1-50, `external_viral` outside 1-10 (0 reads back as 10),
  `armor_strip` outside 0-0.99, `strength` outside 0-10, `sniper_combo` outside 1.5-100, `ability_combo` outside
  1-12, a buff value 0 where the item's default is not 0 (`scenario.buffs.<uniqueName>.value`), a custom stat of value
  0, and `custom.abilityCombo` (the import writes it to T-11). `eval` and
  `profile` are not link content and are not checked (the oracle harness sets them itself). A key the bundle lacks is
  `Invalid([doc.key_unknown])`. Riven rows carry the site's label `t` and tag `a` (`element`, `phys`, `SMITE`) from its
  riven catalogue (min.pretty.js@7bb6 L14709-14752), because `showRiven` applies values by tag.
- Both directions work on `GameData::bundle()` only (no `resolve` / `to_doc` call), so they are tested now on a test
  loader of the mini fixture (`src/test_support.rs`); `tests/game_data.rs` repeats them through
  `GameData::from_json_dir` / `resolve` / `to_doc`, `#[ignore = "T04 …"]` until T04 lands.

### `data/curated/aliases/inspiration.toml` (format; owner T10, read only by `wfd-buildcode`, embedded)

`schema = 1`, `sources`, tables `[weapons]`, `[enemies]`, `[items]`, `[parts]` (inspiration name → uniqueName),
`[[shard]] { name, unique_name, tauforged }`, `[[incarnon]] { weapon, slot 19-22, p_id, index }`. Lookup order: alias
table, then the item's `inspiration_name`, then the English name (exact, then case- and space-insensitive), ties by
slot item kind, highest max rank, smallest key. Content now: the 86 inspiration mod names that the Public Export gives
several records (canonical = the `InternalName` of the Module:Mods/data entry), and the shard names of the three
fixture shards. A uniqueName the loaded bundle lacks is skipped.

### Fixture extension (work-breakdown.md §2.2) and an edit outside the Owns line

- `data/fixtures/mini/extra/T10.json`: the six pistol mods of the user's Furis link the base fixture lacks (Creeping
  Bullseye, Lethal Torrent, Primed Target Cracker, Primed Heated Charge, Pistol Elementalist, Galvanized Diffusion;
  keys 3950-3955, dense ids 129-134 after the 129 base items; identity from Module:Mods/data and PE, `unmodelled`
  with no effect lines). An extension file written later sorts after `T10.json` only if its name does; ids follow file
  order.
- `data/fixtures/mini/SOURCES.md` (T03's file): a new section "Extension records" with one row per record, because
  `fixtures::every_record_cites_a_source` requires every uniqueName there. Additive; no base row changed. Not
  covered by the §2.2 extension mechanism: request T10-4 below.

### Requests to the manager (work-breakdown.md §2.4; provisional choice applied)

| # | Question | Provisional choice |
|---|---|---|
| T10-1 | 09 §2.4 says the import never rejects a link; a link with an unknown weapon or enemy cannot become a document | `Invalid` with `import.unmapped` for `w` / `e` (above). Alternative: a placeholder enemy with a warning |
| T10-2 | 81 of the 498 enemy names of the site (`samples/enemies-min.json`) differ from the wiki names (`Executioner/Garesh`, `Supressor`, `Carrier (Enemy)` …); our enemy uniqueNames are `wfd:enemy/<sub-module>/<slug>` with a slug rule T18 fixes | no `[enemies]` entries yet; T18 (or T29 with `aliases/enemies.toml`) adds them once the slug rule exists. Weapon names were not checked (the site's weapon list is not in `research/external`) |
| T10-3 | The real bundle's Archon shard uniqueNames are not decided (the fixture uses `wfd:shard/<colour>/<bonus>`); the site names 18 shard bonuses (plain and tauforged, min.pretty.js@7bb6 L5266-5427) | `[[shard]]` rows only for the fixture's three shards; the owner of the shard items adds the rest |
| T10-4 | Work-breakdown §2.2 lets a later task add fixture records only as `data/fixtures/mini/extra/<task>.json`, but T03's `fixtures::every_record_cites_a_source` requires every uniqueName of the merged bundle in `mini/SOURCES.md`, so no extension file can pass without an edit of T03's file (reviewer finding on T10) | the additive "Extension records" section of `mini/SOURCES.md` stays (reverting it fails `cargo test --workspace`). Proposal for T03: the test also reads `mini/extra/<task>.SOURCES.md`, and T10's section moves there. Needs the manager's ruling |

---

## 2026-11-28 · T05 · Data pipeline: sources, fetching, parsing

T05 fills its own files of `wfd-datagen` (`src/{fetch,lua,wiki,pe,wfcd}/**`, `tests/fixtures/upstream/**`) and writes
`data/sources.lock.toml`. No shared file of T18 changed (no `Cargo.toml`, `lib.rs`, `config.rs`, `error.rs`,
`progress.rs`, `cli.rs` edit; no new dependency); every frozen signature of T02c is unchanged. The four Lua sandbox
specs (`lua/mod.rs`) are no longer ignored and pass.

### Additions (T05's files; for T18, T19, T34)

- `fetch::PoliteClient` (`fetch/client.rs`, pipeline.md §3.1): `new()`, `with_options(ClientOptions)`, `get`,
  `get_if_none_match` (`HttpResponse { status: 200 | 304, etag, last_modified, body }`), `stats() -> ClientStats`.
  HTTPS to `ALLOWED_HOSTS` only (a redirect is followed only to an allowed host; `http://`, ports and user-info are
  refused as `HostNotAllowed`); one request at a time per host and ≥ 1 s between two requests to a host, enforced by a
  per-host gate that every client of `PoliteClient::new()` in the process shares (a turn is held from the request to
  the end of its body; threads sharing a client and separate clients, e.g. repeated `POST /api/data/check` calls and a
  concurrent refresh, are spaced alike; T34 needs no client of its own); retries on 429/503/509 and connection errors,
  including a connection lost or stalled while the body is read (3; `Retry-After` seconds or HTTP date, capped at
  60 s; else 2-4-8 s); other statuses fail at once with `DatagenError::Fetch { status: "<code>" }`; a 404 is remembered
  for the client's life (one client per `fetch_sources`/`fetch_from_lock`/`check_updates` call, i.e. per run);
  timeouts: connect 10 s, response headers 60 s, each read of the body 60 s (an idle timeout, so a large input on a
  slow link is fine), the whole body 15 min (`ClientOptions::max_body_time`); cancellation is checked before every
  request and every 50 ms of a wait. Proxy from the environment; TLS roots from `SSL_CERT_FILE` when it names a PEM
  bundle (a re-terminating proxy publishes its CA there), else the WebPKI roots of ureq.
- `fetch::SourceCache` (`fetch/cache.rs`, §3.3): `index.json` maps the input URL to `{ file, sha256, etag,
  last_modified, revid, fetched_at, status }` (§3.3's fields plus `file` and `last_modified`); files are written
  atomically; wiki revisions are keyed by `https://wiki.warframe.com/w/<Title>?oldid=<revid>`. New cache file
  `latest.lock.toml`: the newest inputs the cache holds, in the lock format, written by every `LockMode::Latest` fetch
  and read by a build in that mode (so the in-app refresh's `build()` knows which revisions "newest" means).
- `fetch::SourcesLock` (`fetch/lock.rs`) with `WikiPin { revid, timestamp, sha256 }`, `PePin { build_label,
  index_etag, index_last_modified, manifests, sha256 }` and `PePin::label()`, `WfcdPin { tag, files }`: `read`,
  `parse`, `to_toml`, `write`, `merged`, `has`. The written layout is that of §3.3 with these additions so
  `--from-lock` checks every input by content: each wiki entry pins `sha256` of the module text, `[pe.sha256]` pins
  each manifest's SHA-256 beside its content hash, and `[pe]` records `index_last_modified` (RFC 3339) of the index;
  `build_label` is written only when DE's real label is pinned (never derived, T05-R1). Every SHA-256 is written in
  §3.3's `sha256:<hex>` notation (bare hex is read too). `[pe.manifests]` and `[wfcd.files]` are written as
  sub-tables, which is the same TOML as §3.3's inline tables; the §3.3 example still parses, and the committed lock is
  byte-for-byte what `to_toml` writes (both tested). The file header names the format and that a pin may be set back
  by hand and checked with `fetch --from-lock` (the wiki baseline of T05-R5). `data/sources.lock.toml` was rewritten by
  `fetch --update-lock --only pe` (same Public Export pins; the wiki and WFCD pins kept, only their notation changed).
- `fetch::Upstream` (the four endpoints; `Default` is the real one, tests point it at a local server) and
  `fetch::stamps(&SourcesLock) -> Vec<SourceStamp>`: the form of `FetchReport::inputs` and `Manifest.sources` that
  `check_updates` reads: wiki `{ "wiki", title, revid, timestamp }`; Public Export `{ "pe", "index_en.txt.lzma",
  index ETag, index Last-Modified }`, `{ "pe", "buildLabel" (fetch::PE_BUILD_LABEL), DE's label }` only when the lock
  pins one, and `{ "pe", manifest, content hash }`; WFCD `{ "wfcd", file, "<tag>@sha256:<hex>" }`.
- `FetchReport` semantics (its field docs, T02c's struct unchanged): `inputs` lists the sources the fetch restored or
  fetched plus the lock's other sources whose inputs the cache holds with the pinned SHA-256 (so `--only wiki` into an
  empty cache lists the wiki only); the Public Export part includes the index stamp, which names the version of the
  manifests, also after `--from-lock` (which needs no index file). `build_label` is `Some` only when the fetch read the
  index (an online Latest fetch of the Public Export; `None` for `--from-lock`, `--only wiki|wfcd` and offline).
- For T18's `build()`: `fetch::read_inputs(cfg) -> SourceInputs { lock, wiki: Vec<WikiSource>, pe, wfcd }` (no
  network; `Pinned`/`FromLock` read the lock file's inputs, `Latest` the cache's `latest.lock.toml`; each file checked
  by SHA-256, a missing one is `DatagenError::Offline` naming it) and `SourceInputs::parse(limits, report) ->
  ParsedSources { wiki: WikiRecords, pe: PeRecords, wfcd: WfcdRecords }`, `SourceInputs::stamps()`.
- Fields of the records created empty by T02c (their names and paths unchanged): `WikiRecords { modules, weapons,
  kitgun_combos, enemies, damage_types, stances, modular, mods, mod_sets, default_upgrades, item_compatibility,
  arcanes, warframes, archwings, necramechs, operators, upgrade_types, enums, ignored }` with `parse`, `from_modules`,
  `counts`; `PeRecords { build_label, hashes, weapons, railjack_weapons, upgrades, mod_sets, arcanes, relics_skipped,
  warframes, abilities, sentinels, textures }` with `parse` (`build_label` is `PePin::label()`); `WfcdRecords { tag,
  files }` with `parse`, `items`. The wire structs (`wiki::{WikiWeapon, WikiAttack, WikiFalloff, ShotType, WikiEnemy,
  EnemyGeneral, EnemyStats, WikiDamageTypes, WikiHealthType, WikiDamageType, Bypass, WikiStance, WikiCombo,
  WikiComboAttack, WikiModular, KitgunParts, KitgunChamber, KitgunGrip, KitgunLoader, ZawParts, ZawStrike, ZawGrip,
  ZawLink, WikiMod, WikiModSet, WikiDefaultUpgrade, WikiArcane, WikiWarframe}`, `pe::{PeWeapon, PeLevelStats,
  PeUpgrade, PeUpgradeEntry, PeUpgradeValue, PeModSet, PeArcane, PeWarframe, PeAbility, PeSentinel, PeTexture}`,
  `wfcd::{WfcdItem, WfcdLevelStats}`; not `wiki::TypePercent`, a positional `{ type, percent }` pair) keep unknown
  fields in `rest`, nested ones included; `wiki::de::count_unknown` counts those not in the type's `KNOWN_UNUSED` list
  into `Report.unknown_fields` (the full cache has none). `PeUpgradeValue.reverse_value_symbol: Option<bool>` types
  upstream `reverseValueSymbol` (2 values, both `WeaponMeleeComboPointsOnHitMod` at `-0.01165`; display only, 04
  derives that riven stat's sign from the stat). Upstream shapes the wire structs accept beyond §4.1: Lua lists that arrive as `{}` or as sparse
  tables (`Procs = { [1] = "", [3] = "" }`), per-hit `Procs` elements that are a name, `""` or a list of names (now
  `Vec<Vec<_>>`), `AuraPolarity` as a list (Jade), Public Export `description` as a list of lines.
- Constants and functions added: `wiki::{WIKI_API_URL, WEAPON_MODULES, ENEMY_MODULES, cache_file_name}`,
  `wfcd::{WFCD_DIST_TAGS_URL, tag_of_version}`, `pe::index_label`, `fetch::PE_BUILD_LABEL`,
  `fetch::time::{http_date, http_date_to_rfc3339, rfc3339_to_basic}`, `lua::{INFINITY, NEG_INFINITY, MAX_EVAL_TIME,
  eval_wiki_modules_within}`.
- Lua wall-clock limit (beyond §4.1, which names only instruction and memory limits): the instruction hook counts VM
  instructions, so work inside a C library call (a backtracking `string.find`/`match`/`gsub`) escapes it. Each module
  also has a wall-clock limit, `lua::MAX_EVAL_TIME` (60 s; `eval_wiki_modules` keeps its frozen signature and uses it,
  `eval_wiki_modules_within` takes another): the hook checks the clock, and each module is evaluated on its own thread
  that is abandoned if still busy at the limit (a C call cannot be interrupted); the module fails with its title
  (`DatagenError::Lua`, "time limit exceeded"). The abandoned thread keeps its Lua state (≤ the memory limit) and its
  core until the call returns or the process exits: acceptable for the CLI; for the server's refresh it is a bounded
  leak that only a hostile wiki edit causes. `LuaLimits` is unchanged (a new field would break struct literals).
- `fetch` semantics where pipeline.md §2 left a choice: `LockMode::Pinned` (the CLI's `build` without `--offline`)
  restores the locked inputs the cache lacks, as `--from-lock` does; `--from-lock` keeps inputs already present with
  the locked SHA-256 (a rerun after an interruption downloads only the rest) and honours `--only`; `Latest` with
  `offline` checks the cache's `latest.lock.toml` inputs; a `maxlag` API refusal is waited out with the §3.1 back-off.
  `check_updates` makes exactly 3 requests (wiki revids of the 29 modules, the PE index with `If-None-Match` set to the
  active index stamp's ETag, as T02c's doc and pipeline.md §9.2 say; a 304 is "Public Export unchanged" and downloads
  nothing; a 200 compares the manifest hashes, so a new index with the same manifests is no change; then the npm
  dist-tags) and with `offline` is `DatagenError::Offline`. `DataCheck.pe_build_label` is DE's label only when the
  active bundle pins one and the index is unchanged, else the stand-in `index-<Last-Modified>` (T05-R1).
- `fetch` CLI: progress and `data.log.fetched` lines on stderr, a summary on stdout.

### Requests to the manager (work-breakdown.md §2.4; provisional choice applied)

| # | Finding | Provisional choice |
|---|---|---|
| T05-R1 | pipeline.md §3.2 "the live `buildLabel` is read from the index metadata": the index has no build label (`DS:pe` §1.1: 16 `<file>!<hash>` lines; no manifest carries one either); DE's `buildLabel` is in the world state (`api.warframe.com`, not allowed; `DS:pe` §1.7 read it through warframestat.us; `https://content.warframe.com/dynamic/worldState.php` on an allowed host answers 404, checked 2026-11-28) | revised after review: the pipeline never presents a derived value as DE's label. The lock records the facts, `index_etag` and `index_last_modified = "2026-10-28T17:14:19Z"`, and has a `build_label` only when DE's real label is pinned by hand. Where a label is shown (`FetchReport.build_label`, `DataCheck.pe_build_label`, `PeRecords.build_label`, the bundle name `wfdata-<build_label>-…` of §9.2) it is `PePin::label()`: DE's pinned label, else `index-20261028T171419Z`, which reads as an index time and is safe in a file name. Needs: pipeline.md §3.2/§3.3/§9.2 (the field and the bundle name) and the doc of `DataCheck.pe_build_label` (wfd-model `api/data.rs`, "Public Export build label") to say "DE's label, or the index time when none is known", or the manager names an allowed source of the real label |
| T05-R2 | T05 acceptance "counts 911 weapons, 1,984 attacks": `DS:wiki` counted all 8 `Weapons/data` sub-modules; pipeline.md §11 excludes `Weapons/data/railjack` (157 records, 144 `_IgnoreEntry`, 157 attacks) | the `full_cache` test asserts 911 − 157 = 754 weapons and 1,984 − 157 = 1,827 attacks over the 7 modules read (ignored entries included, as `DS:wiki` counts them); the acceptance line should read 754 / 1,827 |
| T05-R3 | T05 acceptance "132 stances" (`DS:wiki` §2, §8): at the same revision (2815256) `Stances/data` evaluates to 134 entries with a `WeaponType` (106 stances and 28 `StancelessStance` weapon-type tables) plus `__Legend`; 133 distinct `StanceName`s; no reading gives 132 | the test asserts 134 (and 28 shared tables); `DS:wiki` and the acceptance line need the corrected count |
| T05-R4 | pipeline.md §4.1 "entries with `_IgnoreEntry = true` are skipped": every entry of `Mods/data.Sets` (19) and `Mods/data.DefaultUpgrades` (89) carries the flag, so skipping would drop all mod sets and innate upgrades the join needs | skipped (listed in `WikiRecords::ignored`) in the keyed tables of weapons, kitgun combos, enemies, stances, mods, arcanes and frames; `Sets` and `DefaultUpgrades` kept with `ignore_entry = true`. §4.1 should name the exception |
| T05-R5 | `data/sources.lock.toml` pins: three modules changed after the spec's wiki baseline (latest revision at or before 2026-11-24, `research/tools/wiki-pins.tsv`): `Mods/data` 2822705 → 2825722 (2026-11-27, +5 mods), `Weapons/data/misc` 2797735 → 2825505 (2026-11-25, +1 weapon), `Enemies/data/grineer` 2800568 → 2825561 (2026-11-26, same text) | the committed lock pins the baseline revisions for the wiki (what `DS:wiki`, the spec citations and the acceptance counts were measured on; the three entries were set from `wiki-pins.tsv` with the SHA-256 of their text, and `fetch --from-lock` into an empty cache verified them); the Public Export and WFCD pins are today's (unchanged since 2026-10-28 and 2026-11-14). A data task that wants the newer wiki revisions runs `fetch --update-lock` and commits the lock with its data |
| T05-R6 | pipeline.md §3.2 names `GET https://registry.npmjs.org/@wfcd/items` for version discovery: that document is 4.7 MB (2.2 MB abbreviated); `https://registry.npmjs.org/-/package/@wfcd/items/dist-tags` on the same host answers `{"latest":"1.1276.51"}` (22 bytes) | the fetcher and `check_updates` ask the dist-tags endpoint (`wfcd::WFCD_DIST_TAGS_URL`; it also accepts a full document's `dist-tags.latest`); `WFCD_REGISTRY_URL` stays the documented constant. §3.2 could name the dist-tags URL |
| T05-R7 | work-breakdown.md T05 acceptance `cargo test -p wfd-datagen --lib fetch lua wiki pe wfcd` is not valid cargo syntax (cargo takes one test-name filter before `--`) | run as `cargo test -p wfd-datagen --lib -- fetch lua wiki pe wfcd` (61 tests pass); the acceptance line needs the `--` |
| T05-R8 | pipeline.md §3.3 lock example: shows `[pe] build_label` (which the pipeline cannot know, R1), no `sha256` per wiki module, no `[pe.sha256]`, no `index_last_modified` | the real format is the one above (`data/sources.lock.toml`, tested to be `to_toml`'s output; the §3.3 example still parses). §3.3 should show it: `"Module:…" = { revid, timestamp, sha256 = "sha256:…" }`, `[pe] index_etag, index_last_modified`, `[pe.manifests]`, `[pe.sha256]`, `[wfcd] tag`, `[wfcd.files]` |
| T05-R9 | pipeline.md §4.1 "Modules are untrusted code" names an instruction and a memory limit; neither bounds time spent inside a C library call (a backtracking string pattern) | the wall-clock limit above (`lua::MAX_EVAL_TIME`, 60 s, abandoned thread). §4.1 should name it and the abandoned-thread caveat |

Until the manager rules on R2, R3 and R7, the T05 acceptance is met only as these requests read it: the test command
with `--`, and the counts 754 weapons / 1,827 attacks over the 7 weapon modules §11 reads, and 134 stance entries
(106 stances + 28 shared tables); the acceptance line and `DS:wiki` keep the old numbers (neither is T05's file).

### Checks

`cargo test -p wfd-datagen --lib -- fetch lua wiki pe wfcd` (local mock server: ETag/304, revid, 429 + `Retry-After`,
`Retry-After` capped and as an HTTP date, 509, a dropped connection, a trickled body (per-read timeout), a stalled body,
the whole-body bound, 503 retry limit, 404 memory, request spacing across threads and clients, one request at a time
per host, cancellation, redirects, `--update-lock`, `--from-lock` by revid, hash and
tag, `data.lock_input_gone` for each source, SHA-256 mismatch, batch halving at the result-size limit, `maxlag`,
offline, `check_updates` (by ETag); `FetchReport` inputs with `--only`; sandbox limits incl. the wall-clock limit on a
C-bound pattern; typo aliases; every fixture module converts; the committed lock in `to_toml`'s form);
`cargo run -p wfd-datagen -- fetch --from-lock` into an empty cache (17 downloads, 26 MB, every input matches the lock);
`cargo test -p wfd-datagen -- --ignored full_cache` on that cache (all 29 modules convert and parse in about 1.4 s, no
unknown field; counts as above and the `DS:pe`/`DS:wfcd` counts); fmt, clippy, workspace tests, spec-sync.

---

## 2026-11-28 · T09 · Spec-vector harness and twins

T09 adds the machine twins of every spec test vector (`crates/wfd-engine/tests/spec_vectors/{00..09}.toml`: 323 TV ids
of 01-09 read from the Markdown plus `TV-00-01`, 1368 cases), the transcription check (`tests/spec_conformance.rs`),
the execution harness (`tests/spec_vectors.rs`; shared code `tests/spec_vectors/twin.rs`), 27 scenario files of its own
(`tests/spec_vectors/scenarios/`: variants of the 00 §3.8 build and the enemy setups of 05 §24 over the mini fixture)
beside the four T03 scenarios the twins name in `data/fixtures/scenarios/`, the stage-registry adapters of the 24 frozen
stage functions plus `mc_u` (`src/stage_registry.rs`) and `cargo xtask spec-vectors [--check]`
(`xtask/src/spec_vectors.rs`). Every stage function is still a `todo!` body, so every case is `pending` on the task
that makes it pass (external ones excepted); no non-pending case exists yet.

### Interface changes (additive)

- `crates/wfd-engine/Cargo.toml` (owner T17, ruling C-31): `[dev-dependencies] toml`, `wfd-data` (both workspace
  dependencies; `wfd-data` does not depend on the engine, so no cycle). `Cargo.lock` gains the two edges, no package.
- `stage_registry`: the 24 entries of engine.md §14 (`base_vector` … `oracle_compare`), and `mc_u` (08 E-8.16: `{ seed,
  run, anchor: [a, i, j], name, ordinal }` → `{ u }` through the frozen `McRng`, TV-08-02's keyed uniforms); the new
  function `run_stage(name, input) -> Result<Value, StageError>` (`UnknownStage` for an unregistered name). Adapter
  conventions (module doc): fields named after the spec symbols, defaults for omitted neutral terms, an unknown field is
  `BadInput` (a misspelt field would silently take its default), per-type values as `{ "IMP": … }`, status sets as id
  lists, integers also as `"0x…"`, non-finite numbers as `"inf"`/`"-inf"`/`"nan"` (JSON has none). Stages that need
  a `StageCtx` read the reserved input field `"$ctx"` = `{ rules, compat }`, which the harness adds (the mini fixture's
  `rules.json`; every `CompatFlags` name for `profile = "compat"`): the frozen signature `fn(&Value) -> Result<Value,
  StageError>` has no context parameter. An adapter only translates JSON and calls engine code: `crit_tiers` returns
  the tier distribution of 02 E-2.7 and nothing else; the tier factors of E-2.8 are T13's `crit_factor` (R-T09-5).
  The registry test checks that every frozen name is registered, not the entry count, so a later task's entry needs no
  edit of T09's tests.
- `combine_elements` positions: `slot` 0-7, `at = "exilus"` (8), `"arcane"`/`"incarnon"` (9), `"frame_arcane"` (10),
  `"innate"` (11, 01 §4.10.1 table), `"non_combining"` (12; the "then" of `OrderKey::class_rank`). T06 aligns the two
  constants `RANK_INNATE`/`RANK_NON_COMBINING` with its own if they differ.
- `xtask/src/main.rs`: `mod spec_vectors;` and `run: Some(spec_vectors::run)` (the C-21 two-line edit).

### Twin format (engine.md §14 example refined; for the implementing tasks)

- Fields: `source`, `title`, `kind` (`stage` | `scenario` | `external`), `stage`, `scenario`, `setup` (the inputs in
  words where no machine form exists yet), `pending`, `executor` (external: task and test), `profile` (`game` |
  `compat`), `tolerance`, `note`, `input`, `expect`, and `[[vector."…".case]]` entries that override any of them; an
  external case does not inherit the vector's `pending`.
- `scenario`: a path starting with `data/` is relative to the workspace root (T03's `data/fixtures/scenarios/…`, never
  copied), any other path relative to `tests/spec_vectors/` (T09's variants). A scenario file must deserialize into a
  `CalcInput` and name only stable keys of the mini fixture (`scenario_files_are_calc_inputs_over_the_mini_fixture`;
  resolution itself is T04's).
- Tolerance `{ rel (default 1e-9), abs (default 0), exact = [keys], keys = { key = abs | { rel, abs } }, mc }`: a
  number passes when |a − e| ≤ max(abs, rel·|e|) with the key's own bounds where `keys` names it (a value printed to
  another precision than its case, e.g. 00 §3.8's 4 and 7 decimals); keys in `exact` compare bit for bit. Only `exact`
  keys do: an integral literal is compared by tolerance (05 §24 states f64 results to 1e-12 relative, and A_eff =
  2700·(1 − 0.8) is 539.9999999999999), so the true integer and binary32 outputs are listed in `exact` (codes, Q, q32
  numerators, counts, tier histograms, the 05 binary32 scaling results). `mc = "ci99"` or `"e824"` compares a Monte
  Carlo mean probe (`….mc.mean`) with the stated value at the standard error of the engine's own run (`….mc.se`):
  2.5758·SE (08 §17: "MC within CI" vectors) or 08 E-8.24 (2.5758·SE + 0.02·|x̄|). No MC case carries a fixed bound.
  engine.md §14's `f32_exact = true` is replaced by the explicit `exact` list, because a flag cannot tell which
  outputs are binary32 values. A key names a path when it is the path, a prefix or suffix of it at a segment
  boundary, its last segment, or that segment without its index.
- Expectations: a key `name[i]` reads element i of an output list and a dotted key a nested field (`reloads[0].start`);
  arrays compare element by element at equal length. Scenario expectations are probe paths with numbers, checked
  against the frozen grammar of `src/probe.rs` now (`scenario_probe_keys_follow_the_probe_grammar`: index = DamageType,
  StatusType or integer; state selectors on view probes only), so a name T17's `ProbePath::parse` would reject fails
  today. Names follow the engine.md §11.2 table where it has one (`.Y`, `.A`, `.G`, `.cd_code`, `.cd_q`, `.e_c`,
  `.e_k`, `.fr`, `.stack_mean`, `.xh.k0`); the others are proposals for T17's registry. A layer or source is a name
  segment (`enemy.lambda.HP`, like `enemy.pool.HP`; `xh.toxic_lash.k0` where a scenario has two extra-hit sources),
  and burst and sustained variants are separate names (`e_c_burst`, `live_z_sustained[PUN]`). An input variant of a
  vector's row is its own case (one scenario each, its name in brackets: `[q44]`, `[multiplying]`), never a probe
  suffix.
- Transcription check readings (`twin::numbers_in`; testing.md §2.1 says "verbatim after stripping thousands
  separators"): also `x %` as x/100, `a/b` of two integers as the quotient (q = 58/32), k/32 for the integers of the
  clause that ends in the `(/32)` column notation of 01 §8 (`q 6, 6, 29 (/32)`, back to the nearest `;`, `:`, `|`, `(`
  or line break; an integer elsewhere in the vector gains no /32 reading), hexadecimal `0x…`, `∞`, and a leading
  `-`/`−` as a sign only when it does not follow a letter or digit (`E-2.5` is not −2.5). Expected strings must occur
  as substrings; an expected boolean needs a word of its polarity in the text (`true`, `legal`, `passes` …; `false`,
  `illegal`, `rejected`, `not` …) or a case `note` naming the key. A stated value that is deliberately not an
  expectation carries a `note` saying why (00 §3.8's crude TTK 3.08 s; 09 TV-09-01's "alternative rule" values,
  which a rejected rule gives).

### Pending assignment (engine.md §14 table, with the gaps filled)

The scenario cases follow the table. Stage cases name the owner of the function they call, where that differs from the
vector's row: `effective_armor`/`armor_dr` cases in 03 → T07; `crit_*`, `part_factor`, `status_chance` cases in 03 and
07 → T13; `dot_tick` cases in 04 and 07 → T14; `capped_poisson` in 02 and 04 → T15a; `combine_elements` → T06 (its
function's owner). Where the table names no task or a task that cannot make the case pass:

- TV-02-22 and the Monte Carlo rows of TV-02-25 and TV-02-26 → T16 (they need the MC simulator; the table lists 02
  under T13, which T16 depends on).
- TV-04-14 (condition state machine) and TV-04-47 (Laetum under `simulated`): the time walks → T14, the stationary EV
  forms of E-4.9 → T15a (`ev/cond_stacks.rs`); TV-04-08 (EV of E-4.2, computed as 08 E-8.10) → T15a. The 04 row names
  no task for them.
- TV-08-03: EV → T15b, MC reference (seed 0) → T16, E-8.24 → T17; TV-08-05 and TV-08-06: EV → T15b, exact model, MC
  within CI and E-8.24 → T17 (the table's "T17: -03, -05, -06 (EV vs MC, E-8.24)").
- 09 (`executor` T04, `crates/wfd-data/tests/spec_vectors_09.rs`) and TV-07-10, TV-07-12, TV-07-21's heavy hit lists
  (`executor` T18) are `external`; the harness counts them.

### Requests to the manager (§2.4; provisional choice in effect)

- **R-T09-1 (stage `schedule`).** engine.md §14 lists `schedule` as the stage of the 06 row, but neither among T09's
  adapters nor among the names a later task registers. `ranged_schedule` takes a `ResolvedAttack`, which only T08a's
  `firing_stats` produces, so T09 cannot write the adapter. Provisional: T08a registers `schedule` (like T08b's
  `melee_timing`); the 06 twins name it with inputs in the 06 symbols (`fr0`, `sum_fr`, `mag`, `c`, `r0`, `trigger`,
  `t_win` …) and outputs `shots[i]`, `reloads[i].start/end`, `count`, `efr`, `t_mag`, `rho`, which T08a may refine.
- **R-T09-2 (spec vs work-breakdown.md).** T15b's acceptance quotes 00 §3.8 step 10 as "DoT 2,162.23, 34,381.33,
  23,885.83"; 00 §3.8 prints 2,152.50, 34,371.60 and 23,879.07 (and 00 is the source). The twin follows 00 (the spec
  wins); the acceptance line needs the 00 values.
- **R-T09-3 (stale counts).** testing.md §2.1 still says "156 vectors today"; the documents hold 323 + TV-00-01
  (T41's document).
- **R-T09-4 (probe grammar, T17).** The timelines of 03, the condition walks of 04 and the combo counters of 07 read a
  value at an instant: 63 probe keys use a selector `@t(<seconds>)` (an instant on the scenario's timeline) or
  `@shot(<n>)` (the n-th shot or strike), on attack and view probes. Request: T17 adds both to `StateSel` and to the
  grammar of `probe.rs` (a new enum variant each, additive). Until then the grammar test accepts exactly these two as
  requested extensions (`twin::REQUESTED_SELECTORS`) and nothing else.
- **R-T09-5 (stage names without a frozen function).** T13 registers `crit_factor` (02 E-2.8: `{ cc, p_vig, tier_add,
  cdm, h }` → `{ c: { "<k>": c_k }, ec }`, 12 cases of TV-02-01, -02, -03, -05, -13, -14, -18, -19 and TV-03-08), T16 registers `mc_stats` (08
  E-8.19 quantities outside `Summary`: `{ x, p }` → `{ se, qnt }`, `{ x }` → `{ p_kill, mean_killed }`, `{ r }` →
  `{ median_ci99_rank }`, TV-08-15), with the C-21 rule of engine.md §14 like `faction` and `heat_strip`; the field
  names are T09's proposal. Request: add both to the engine.md §14 list of later-registered names and to the T13 and
  T16 Provides.
- **R-T09-6 (assignments that differ from the engine.md §14 table).** Provisional, for the acceptance lines:
  `combine_elements` cases of TV-01-28 and TV-01-38 → T06 (the function's owner; T06's acceptance lists TV-01-01,
  -07..-11, -19, -21, -23 only); TV-07-08 (both cases, the E-1.9 composition of stance strikes) and TV-07-02's Blood
  Rush check (crit chance of E-2.4 with M_b) → T13, not T08b (they need T13's resolve, and T08b lands first);
  TV-08-20's two Monte Carlo cases (E-8.24 per view, MC within CI of the reference) → T17 (the table puts -20 under
  T15b, which cannot run MC; T17's `ev_vs_mc` corpus includes this fixture scenario); TV-00-01 step 10 state A → T15a
  (T15a's acceptance quotes 11,496.26 and 7,986.83; the table's "T15b (step 10)" holds for state B).
- **R-T09-7 (scenario files of the remaining scenario cases).** T09 wrote a scenario for every scenario case the mini
  fixture expresses (56 cases, 31 files: TV-00-01, TV-01-01, -35(a), TV-02-16, TV-03-01, TV-04-09, TV-05-01, -03, -05
  … -08, -19(a), -21, -28, -30, TV-06-33, TV-08-11, -20). The other 690 scenario cases (setups in words, `setup`)
  need items, enemies or modes the mini fixture lacks (most weapons and mods of 01-04 and 07: Hellfire, Cryo Rounds,
  Kuva Nukor, Jagged Edge …; Charger, Scaldra Flayer, Eidolons), synthetic inputs no item has (`B' = 100, A = 1.65`),
  or are EV-kernel quantities of a given distribution that have no scenario form (08 TV-08-24 … -31). T09 cannot add
  fixture records: `extra/T09.json` items fail T03's `manifest_coverage_counts_the_items`, which counts the items
  with the extensions against T03's `manifest.json`. Request: the task each case is pending on writes its scenario
  (adding records in `data/fixtures/mini/extra/<task>.json` with the manifest update through T03) or restates the case
  as a stage case of its own function, when it removes the `pending` line; the manager adds this to their Provides.
  Fileless scenario cases per task:
  - T06 (38 cases): TV-04-13, -16, -18, -23, -27, -39, -47
  - T07 (101 cases): TV-05-02, -04, -09..-11, -13..-23, -25..-29, -31..-36, -38..-43
  - T08a (24 cases): TV-06-11, -13, -16, -27, -32..-33
  - T08b (85 cases): TV-07-02..-06, -09, -13..-17, -19..-21, -23..-28, -31
  - T13 (251 cases): TV-01-02..-22, -24..-39; TV-02-05, -07..-13, -15, -17..-21, -23..-26; TV-04-01..-07, -10, -12, -15, -17..-18, -20, -24..-25, -29..-37, -41..-46, -48..-49; TV-07-02, -08, -22, -29..-30
  - T14 (110 cases): TV-03-04..-09, -11..-28, -32, -34..-36, -38..-40; TV-04-11, -14, -19, -21, -26, -28, -38, -40; TV-07-18
  - T15a (39 cases): TV-04-08, -14, -28, -47; TV-07-28; TV-08-04, -09..-10, -17, -19, -24..-26, -28..-32
  - T15b (10 cases): TV-08-03, -05..-06, -12, -18, -21, -27
  - T15c (5 cases): TV-08-13, -22
  - T16 (20 cases): TV-02-22, -25..-26; TV-08-03, -13, -17..-18, -23
  - T17 (7 cases): TV-08-03, -05..-06

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `cargo xtask spec-vectors --check`, `cargo xtask lint-engine` pass;
`cargo test -p wfd-engine --test spec_conformance` (every id has a twin, every expected value occurs in its vector's
text, every probe key follows the grammar), `cargo test -p wfd-engine --test spec_vectors` (no non-pending case
fails; the stage cases of registered adapters reach their stage function; the report lists the pending cases per
task) pass.

---

## 2026-11-28 · T11 · Server skeleton

T11 implements `crates/wfd-server/**` (work-breakdown.md T11) on the frozen `router` / `serve` signatures of T02d and
writes the data-status and image handlers in T34's `routes/{data,img}.rs` (T02d-2). No `wfd-model` type, message key,
generated file or root manifest changed. Items below are the interfaces T34 (and T12, T38, T39) build on and where the
code adds to or differs from server-api.md.

### `AppState` and its constructor (server-api.md §11; replaces T02d's `AppState { config }`)

- Fields: the active bundle, private: `ArcSwapOption<Active>` with `pub struct Active { data: Arc<GameData>, bundle:
  BundleIdentity }` (`BundleIdentity`: where it came from, `id`, `source`, `file`), so data and identity are swapped
  and read as one value and a request never reports one bundle's id with another's `data_version`; `interactive` and
  `optimizer: rayon::ThreadPool` (`interactive_threads` / `optimizer_threads`, AD-15), `jobs: JobRegistry`, `config:
  Config`, `http: ureq::Agent` (user agent `warframe-dps/<version>`, 120 s global timeout), `host: Arc<HostPolicy>`
  (the Host check's bound port), `data_dir: PathBuf` (`Config::data_dir()` resolved once). server-api.md §11 lists
  `data: ArcSwap<GameData>` and the next five; the `Active` pair, `host` and `data_dir` differ or are additions
  (T11-8, for T41).
- `AppState::new(config, data: GameData, bundle: BundleIdentity) -> anyhow::Result<AppState>` replaces T02d's
  `new(config) -> AppState`: a breaking change of a frozen signature (T11-7; `new(config)` could not hold data, and
  pool construction can fail). `AppState::without_data(config)` (`#[doc(hidden)]`, tests only, never used by
  `serve`): the same state with no bundle, so the route table, the 501 routes, the fallbacks and the middleware are
  tested on the real `router` before T04 (a handler that reads data panics there, answered 500 `api.internal`).
  Methods: `active() -> Arc<Active>` (data and identity together; panics only on a `without_data` state), `snapshot()
  -> Arc<GameData>` (keep it for the whole request or job), `activate(data, bundle)` (one store), `mc_chunks()` (2
  while an optimizer job runs, else
  `interactive_threads`; AD-15), `run_interactive(f: FnOnce(&AppState, CancelToken) -> T)` (spawn_blocking + the
  interactive pool installed + `CancelOnDrop`; server-api.md §11, for `/api/calc`, `/api/timeline`, `/api/explain`).

### Modules for T34

- `jobs`: `trait JobEvent` (implemented for `OptEvent` and `DataEvent`: SSE framing, terminal, progress),
  `EventLog<E>` (ring of `RING_CAPACITY = 1000`, ids from 1, `watch` of the newest id, closed after the terminal
  event, `progress` kept at most every `PROGRESS_INTERVAL = 250 ms`), `Job<E, R> { id, cancel: CancelToken, events:
  Arc<EventLog<E>> }` with `emit`, `finish(state, result, error)` (first call wins; closes the event log with
  `EventLog::close`, so every SSE stream of the job ends even when no terminal event was emitted, e.g. a panicking job
  marked `failed`; events emitted after it are dropped, so T34 emits the terminal event first), `request_cancel`,
  `is_running`,
  `status() -> JobStatus<R>` (`last_progress` = the newest progress event, also a throttled one),
  `JobTable<E, R>` (`start() -> Result<Arc<Job>, running_id>`: one running job per table; `get`, `running`,
  `cancel_all`; finished jobs pruned after `RETENTION = 1 h`), `JobRegistry { optimizer: JobTable<OptEvent,
  OptResult> ("opt-xxxxxx"), refresh: JobTable<DataEvent, DataReport> ("refresh-xxxxxx") }`. T34's flow: `start` (409
  with `ApiError::conflict(OptKey::JobRunning.message().arg("job", id))` on `Err`), run with `job.cancel` as
  `JobControl.cancel`, stamp `Started` with `wfd_opt::events::stamp_job` (T02d-5) before `emit`, then `emit` the
  terminal event and `finish`.
- `sse`: `stream(events: Arc<EventLog<E>>, after: u64) -> Response` (`text/event-stream`; replay after the
  `Last-Event-ID`, live events, `: keep-alive` every `KEEP_ALIVE = 15 s`, the stream ends after the terminal event, and
  at once without an event when the client resumes at or after it), `last_event_id(&HeaderMap) -> u64` (absent = 0),
  `frame(name, id, data)`. The body is `http_body_util::channel::Channel` fed by one task per subscriber.
- `cancel`: `CancelOnDrop` (`new`, `token`, `disarm`), `spawn_cancellable(f: FnOnce(CancelToken) -> T)` (a panic in
  `f` is resumed in the handler, so `catch_panic` answers 500).
- `extract::ApiJson<T>`: JSON bodies; 400 `api.bad_json { line, column }` (0, 0 when the body cannot be read), 413
  over the limit. `error`: `ApiError::{bad_json, payload_too_large, bad_host, bad_origin, internal, invalid(issues),
  conflict(msg)}`, `ok_json`, `new_error_id` (`e-` + 12 hex).
- `bundles`: `BundleIdentity`, `UserBundle { id, path, size, header }` with `entry(active_id) -> BundleEntry`,
  `bundles_dir`, `list_user_bundles` (headers through `wfd_data::read_header`; unreadable files logged and skipped;
  newest first by `created_at` parsed as an RFC 3339 instant (`time::parse_rfc3339`: fractions and offsets; an
  unparseable value sorts last), then id; only `BUNDLE_SCHEMA_VERSION`), `read_file_header` (the header from the
  first `HEADER_PREFIX` = 64 KiB of the file, the whole file only when that prefix does not hold it; `read_header`
  takes a byte slice, so no reader-based variant is needed from T04), `load_file`, `load_startup` (§1.2 step 2),
  `EMBEDDED_ID = "embedded"`. `routes::data::data_status(&AppState) -> DataStatus` for the activate route.
- `refresh_inputs` (feature `refresh`): `curated()`, `ingested_spec() -> InputTree`, `spec_tables() -> InputFile` for
  `PipelineConfig::in_app`; `spec_tables_missing()`.
- `routes::img::cache_path(data_dir, textureLocation)` (`<data_dir>/images/<sha256 hex>.png`) for T34's fetcher.
- `security` (`secure(router, Arc<HostPolicy>)`: `TraceLayer` spans and response records at `info`, §12.2;
  `HostPolicy`, which also accepts the `--listen` address itself as a host; `BODY_LIMIT`), `startup` (`bind`, `Bound`,
  `probe_instance`, `open_browser`, `url`, `browse_addr`: the banner and the browser use `127.0.0.1` for `--listen
  0.0.0.0` and `[::1]` for `--listen ::`, §1.2 step 5), `crate::SHUTDOWN_GRACE` (5 s: graceful shutdown drops open
  responses, an SSE stream for instance, after it or on a second Ctrl-C; the runtime then gives blocking tasks 1 s),
  `logging`, `config` (`Config::load(file, env)`, `ENV_KEYS`,
  `config_file_path`, `Config::data_dir`), `cli::serve_config`, `web` (`WEB`, `static_response`, `is_placeholder`,
  `PLACEHOLDER_MARKER` = `<!-- warframe-dps:placeholder -->`, for T39's `dist-smoke`), `time::now_rfc3339`.
- `router` wraps every route in `security::secure`; T34 keeps adding routes inside `routes::api()` (the
  `method_not_allowed_fallback` rule of T02d). `GET /*` now serves the embedded frontend instead of 501.
- None of T11's routes resolves a document (`GameData::candidates` takes the document itself), so the T02b-3 rule
  (append `resolve`'s `Ok` warnings to `CalcReport.warnings`) is T34's in `/api/calc` and the build-code routes.

### Embedding (`build.rs`; server-api.md §10, AD-13, T02c-R6, NEW-CR-1)

- `$OUT_DIR/web/`: a copy of `frontend/dist/` when `frontend/dist/index.html` exists, else the placeholder page.
  `$OUT_DIR/refresh/{curated/, spec/, spec_tables.toml}` with feature `refresh`; the placeholder of a missing
  `data/spec_tables.toml` is the list without tables `table = []` (it parses with `SpecTablesConfig::read`, so the
  failure is `ingest_spec_tables`' `DatagenError::Config` naming `data/spec_tables.toml`, as the T02c doc of
  `PipelineConfig::spec_tables` says; T18 implements that check), a missing `data/generated/spec/` is an empty
  directory.
- Change detection: Cargo reruns a build script on every build while a `rerun-if-changed` path does not exist (checked:
  the crate is then recompiled each time), so a missing input is watched through its nearest existing ancestor
  (`frontend/`, `data/`); creating it reruns the script. Cargo scans a watched directory recursively and no narrower
  existing path sees the input appear, so, while an input is missing: (a) `frontend/dist` missing: every build stats
  `frontend/` including `node_modules/`, and any write under `frontend/` (`npm ci`, Vite's dependency cache, the
  Playwright server target's `--data-dir frontend/test-results/server-data` logs and bundles) recompiles `wfd-server`
  once on the next build (T11-10 asks T12 to move that data directory out of `frontend/`); (b) `data/generated/spec`
  or `data/spec_tables.toml` missing (feature `refresh`, until T18): any edit under `data/` (fixtures, curated data,
  validation files) recompiles `wfd-server` once. Each ends when its input exists.

### Dependencies (work-breakdown.md §2.1; no new workspace dependency, root `Cargo.toml` unchanged)

`wfd-server` now uses the declared workspace dependencies of overview.md §3.1 (`tower-http`, `include_dir`,
`mime_guess`, `webbrowser`, `directories`, `tracing`, `tracing-subscriber`, `tracing-appender`) and `arc-swap`,
`rayon`, `ureq`, `sha2` (image cache names), `toml` (config file), `thiserror`, `wfd-datagen` (optional, feature
`refresh`, default on), `wfd-engine` with `parallel`. `http-body-util` moved from dev- to normal dependency with its
feature `channel` (the SSE body; avoids adding `futures` or `tokio-stream`); this crate enables tokio's `io-util`
(the single-instance probe). `Cargo.lock` gains the transitive packages.

### Choices where server-api.md is silent or differs (requests to the manager, work-breakdown.md §2.4)

Provisional choice for each: as implemented.

| # | Item | Provisional choice |
|---|---|---|
| T11-1 | §12.1 "environment (`WFD_*`)" | `WFD_` + key in upper case, `.` → `_` (`WFD_PORT`, `WFD_OPEN_BROWSER`, `WFD_OPTIMIZER_THREADS`, `WFD_INTERACTIVE_THREADS`, `WFD_MC_RUNS_DEFAULT`, `WFD_IMAGES_FETCH`, `WFD_LOG_LEVEL`, `WFD_LOG_FILE`; T12's Playwright names work unchanged). `data_dir` has no variable: `WFD_DATA_DIR` is the build-time input of `wfd-data/build.rs` (T04, pipeline.md §8.2), and a shell that builds with `WFD_DATA_DIR=data/fixtures/mini` would otherwise move the server's data directory there. Proposed: one sentence in §12.1 |
| T11-2 | §12.3 Host check with `--listen` on a non-loopback address (the LAN address the browser uses is not known in advance; every request would be 421) | also accept an IP-literal host on the bound port (DNS rebinding needs a host name); loopback names always. Proposed: one sentence in §12.3 |
| T11-3 | §10 `GET /api/img/{key}` for a key that is not an integer, names no record, or has no texture | 204 (unavailable), never 404; the detail routes answer a non-integer key with 404 `api.not_found` (`what` = `weapon` / `item` / `enemy`, `id` = the text) |
| T11-4 | §1.2 step 4: what the second instance prints | `warframe-dps is already running — http://127.0.0.1:<port>/` on stdout, browser opened unless `--no-browser`, exit 0 |
| T11-5 | §8.2 "`progress` events are throttled to 4 per second" | the job's `EventLog` drops a `progress` event within 250 ms of the last kept one (`JobStatus.last_progress` still shows it); the optimizer's own `PROGRESS_MIN_INTERVAL` (T02d) throttles first |
| T11-6 | §12.3 "Non-GET requests" | HEAD counts as GET; an `Origin` matches when it equals `http://<Host>` (ASCII case-insensitive); `Origin: null` is foreign |
| T11-7 | Breaking change of a T02d-frozen signature (work-breakdown.md §2.1: needs the manager's approval before merge): `AppState::new(config) -> AppState` → `AppState::new(config, data, bundle) -> anyhow::Result<AppState>` | as implemented: §11's `AppState` holds the data, which T02d's constructor could not take, and building the pools can fail. No caller outside `wfd-server` exists (T34 has not started). `AppState::without_data(config)` keeps the data-free route tests of T02d running on the real router |
| T11-8 | server-api.md §11 `pub data: ArcSwap<GameData>` | a private `ArcSwapOption<Active { data, bundle }>` behind `active()` / `snapshot()` / `activate()`: the identity of `Meta.bundle` and `DataStatus.active` is swapped with the data in one store, and `without_data` needs the empty state. Proposed: §11 shows `active: ArcSwap<Active>` |
| T11-9 | server-api.md §10 "the Vite dev server proxies `/api` to the Rust server" vs §12.3 Host/Origin checks: T12's proxy (`changeOrigin: false`) forwards `Host: localhost:5173`, so every proxied request is 421; with `changeOrigin: true` alone, a POST keeps `Origin: http://localhost:5173` and is 403 | the server stays strict (accepting the dev server's port or origin would let any page served on it through the checks); T12 changes `frontend/vite.config.ts` to `{ target, changeOrigin: true, headers: { origin: target } }` (http-proxy sets the target's `Host` and overrides `Origin`). Test: `tests/routes.rs::vite_proxy_requests_need_the_targets_host_and_origin`. Until T12 changes it, `npm run dev` against the real server fails; `dev:mock` is unaffected. Proposed: one sentence in §10 |
| T11-10 | Playwright's server target writes `--data-dir frontend/test-results/server-data` (T12), which recompiles `wfd-server` on the next build while `frontend/dist` is missing (Embedding above) | T12 moves the e2e data directory out of `frontend/` (for example the OS temp directory or `target/e2e-server-data`) |

### Tests that wait for other tasks

`GameData` has no constructor before T04. Run now, on the real `router` with `AppState::without_data`
(`tests/routes.rs`): the route table against §3 and the §8 owners, the 15 routes of T34 answer 501, SPA paths and
unknown routes (404 JSON, `Allow` on method mismatches), 421/403/413 (with and without `Content-Length`), 400
`api.bad_json` on `/api/candidates`, non-key detail segments 404 and image keys 204, a panicking handler 500, and the
Vite proxy's headers (T11-9). Run now on the binary (`tests/smoke.rs`): a `--bundle` file that does not load stops it
with exit 1 naming the file, after logging is set up. Also `tests/security.rs` (the middleware on a hand-built
router), `tests/sse.rs` (replay, `Last-Event-ID`, live events, keep-alive, end after the terminal event, end when a job
finishes without one, ring of 1000) and the unit tests (port fallback, second instance detection with a fake instance,
config layers, jobs, cancel-on-drop, static caching, Host policy, request logging at `info`, RFC 3339 ordering).

`#[ignore = "T04: …"]` until T04 is merged: `tests/routes.rs` (6: meta, catalogue and details with ETag/304/404,
schema and candidates, data status, images from the disk cache, a same-origin POST to `/api/candidates` with data) and
`tests/smoke.rs` (2: the binary prints its URL and `/api/meta` answers `app_id = "warframe-dps"`; a second instance
finds the first and exits 0). `refresh_inputs::tests::refresh_with_placeholders_fails_with_config_error` is
`#[ignore = "T18: …"]`. T11's acceptance (`cargo test -p wfd-server --test smoke` → `app_id`; "oneshot tests of every
implemented route on the fixture bundle") is therefore met only conditionally: T11 counts as accepted once the merge
that brings T04 in removes these 8 ignores and all of them pass (fixing any that fail in that merge). Checked before
the first commit with a temporary, uncommitted `from_json_dir` / `embedded` (the mini fixture's files, without
`extra/`, `by_key` = `None`): both smoke tests and meta passed; details, schema, candidates, data status and images
then stopped in T04's `todo!` bodies and have never run.

## 2026-12-01 · Manager · Rulings on wave 1

Input: `docs/project/inputs/wave1-followup-review.json` (key `requests`: 52 verified requests of T04 … T11 with a
recommended ruling each; key `vectors`: the engine spec-vector audit).

1. Recorded approvals already applied at the wave-1 merge: T07-R3 (`ScaledEnemy.ext`, `AdaptationState.removed`),
   T08b A-1 (`MeleeTables` fields, `MeleeTablesOwned` without `Eq`), T08b A-3 (`Gen::finish` fills
   `Schedule.segments`), and T11-7 (`AppState::new`, breaking; nothing outside wfd-server calls it).
2. Every other request is ruled as the review recommends (accept / accept with change / defer to the named task /
   spec question), with these confirmations:
   - Game constants (T07-R1, T08a-R7, T08b A-2): numbers written inside a numbered spec equation stay in
     `crates/wfd-engine/src/spec_constants.rs` with their equation id; only spec-named data symbols go to
     `Rules.game_constants`. `spec_constants.rs` is a shared file (owner T13); each engine task appends its own
     section through its CONTRACTS.md entry.
   - T06 request 9: one `resolve::firing::modded_magazine` used by both callers, with firing.rs semantics.
   - T07-R2: option (b) now: D-501, D-502, D-510 stay in the compatibility profile and are documented as inert;
     option (a) (an oracle-only table) is deferred to T36.
   - R-T09-1: the `schedule` stage adapter is registered now (T08a's code, one stage_registry.rs entry); a TV-06 case it
     cannot express becomes `external`, naming the T08a unit test. No case may stay pending on a finished task.
   - R-T09-7 / T10-4: extension records cite their sources in `data/fixtures/mini/extra/<task>.SOURCES.md`;
     `every_record_cites_a_source` reads those files.
   - T04-R1: the pipeline emits the `_TooltipAttackDisplay` attack first (T18); no model change.
   - T04-R2: `effects_text`, `SetView.bonus_text`, `EffectView.scope_text` are marked known-incomplete; T19 designs the
     effect message area and renderer, T35 fills the fields.
3. The vector audit found no disagreement between wave-1 engine code and the spec. The 11 failing T07 cases are a
   harness defect (an absent `vuln` defaults to 0 instead of the neutral 1, `stage_registry.rs` `a_instance_on_layer`);
   the 78 T08a cases need the `schedule` adapter; 139 passing cases lose their `pending` markers (pushing a vector's
   marker down to its failing cases first, as the audit describes).
4. Spec questions (05 §22 party-factor rounding D-row, 06 E-6.4 charge-rate, 06 E-6.26 bow EFR, 07 E-7.4 Valkyr
   Talons ΣWU) and the spec-side parts of accepted items (05 D-501/D-502/D-510 "inert", 06 EC-06-84 known gap, 07 E-7.17
   Tennokai enable Decision, the 07 Desert Wind / Hysteria slam gap) go to a spec round.
4b. Deferred items are recorded in `docs/project/open-items.md` and in the named wave-2/3 task sections of
   work-breakdown.md ("Carried from wave 1"), so the implementing agent sees them.

## 2026-12-01 · Wave-1 follow-up fixes (engine)

Applies the engine items of "2026-12-01 · Manager · Rulings on wave 1" (input
`docs/project/inputs/wave1-followup-review.json`). Each item was checked against the code first. Files of other owners
edited for this run, as the ruling allows: `stage_registry.rs`, `tests/spec_vectors.rs` (doc) and the twins 00, 01, 03,
05, 06, 07 (T09); `schedule/ranged.rs`, `resolve/firing.rs` (T08a); `compile/build.rs` (T06); `lib.rs` (T17);
`enemy/scaling.rs` (T07, doc only). Additive interface: `resolve::firing::modded_magazine`,
`schedule::ranged::stage_schedule` and its registry entry `schedule`; the JSON helpers of `stage_registry.rs` and
`compile::build::magazine` became `pub(crate)`. Spec-vector cases: at HEAD 98df83f every non-external case was
pending (0 run by `non_pending_vectors_pass`); now 238 run and pass. Pending runners before → after (cases, passing):
T06 102/64 → 38/0, T07 199/59 → 129/0, T08a 104/0 → 0/0, T08b 101/16 → 85/0, T13 403 → 408, T15a 49 → 54, T17 9 → 10
(T14, T15b, T15c, T16 unchanged); external T08a 0 → 6.

| Item | Change |
|---|---|
| R-T09-1 | `schedule::ranged::stage_schedule` + registry entry `schedule`: fills `FiringResolved` and `ScheduleInputs` from the 06 symbols as `firing_stats` does from the data, runs `schedule_firing` (to 2·t_win, counts over ŝ ≤ t̂_win) and `steady_cycle` in the case's profile; inputs and outputs in its doc. Unit test `stage_schedule_translates_like_firing_stats` (bit-equal to `firing_stats` on the fixture rifle and beam). All 75 TV-06 stage cases it can express pass (78 − TV-06-08(b), (c) − TV-06-12 compat). Twin 06 refinements of input fields and keys (values unchanged): TV-06-04 `cycle` → `t_cyc`; TV-06-09/-30/-45 Kohm `fr0_single = 0.7333, spool_shots = 5` (E-6.18 data and the E-6.17 fallback; the displayed 0.199809/0.200048 put TV-06-30's times 1.5e-6 off); TV-06-14 `peacemaker` as the E-6.19 table; TV-06-17 `trigger = "mag_burst"`; TV-06-21 `whole_magazine = true`; TV-06-28 `t_rel` → `r0`; TV-06-41 `members = 6`; TV-06-43(a) the "Grenade Bounce AoE" child. Scenario cases restated as `schedule` stage cases: TV-06-13 (all 10), TV-06-32 "no zoom" (`semi_cap = 8`), TV-06-33 flight times (`shot_speed`, `distance`, `sum_ps`). Not expressible, `external` with the T08a unit test: TV-06-11 (4, `tv_06_11_falloff`), TV-06-27 "Kuva Bramma per arrow" (the former case split in two) and "Opticor" (`tv_06_27_child_links_and_counts`, `tv_06_27_child_records_per_shot`). Re-pointed (none left on T08a): TV-06-08(b), (c), TV-06-27 "Kuva Bramma per shot", "Zymos [body]", "Zymos [head]" → T15a (E-6.16a pmf, η_snp, n_inst = E[p], the gates; T08a-R5); TV-06-12 "inspiration (D-081)" → T17 (D-081 is not a schedule rule); TV-06-16, TV-06-32 "3.5× zoom", TV-06-33 "Rubico at 500 m", TV-00-01 "step 2, firing (06)" → T13 (assembly, zoom selection, L3 falloff and firing; the probe stays T17's) |
| Audit (d): TV-05-11, -12, -26 | `stage_registry.rs` `a_instance_on_layer`: an absent `vuln` (field or type) is the neutral 1 of 05 E-5.19, as `TargetStateView::default`; the 11 cases pass and lost `pending = "T07"` |
| Ruling 3 (pending markers) | The 139 cases of `vectors.passing_pending` and the 11 above lost their markers; a vector-level marker was pushed down onto its still-failing cases first (twin.rs `cases` inheritance), so the case-level T06/T07 markers inside T13/T14 vectors (TV-01-01, -07 … -11, -19, -21, -28, -38, TV-03-07, -19) did not re-pend on T13/T14. 35 vectors edited (01, 03, 05, 07 twins) |
| T08a-R5, R-T09-6 (twins) | TV-06 parts as in R-T09-1; TV-01-28/-38 combine_elements pass (no case left on T06 for them); TV-07-02 Blood Rush, TV-07-08 (T13), TV-08-20 MC (T17) and TV-00-01 step 10 state A (T15a) were already so assigned: no change |
| T07-R5 | `Engine::compile_scenario` calls `enemy::try_scale_enemy(..)?`: an invalid enemy setup is `InvalidBuild` (bundle gap `MissingData`), not a panic. The enemy is now scaled before `assemble` (independent; this reports an invalid setup without T13's `assemble`). Test `lib.rs::compile_scenario_rejects_an_invalid_enemy_setup` (level 10000, party 5) |
| T06 request 9 | `resolve::firing::modded_magazine(weapon, atk, pct, flat)`, firing.rs semantics: the base (Mag_inc on form attacks with the E-6.14 fallback of `form_magazine`, ∞ without a magazine, 1 on bows and Epitaph, else the weapon's magazine; `magazine_override` read on form attacks only) is the private `AmmoClass`, which `firing_stats` now uses too, and the equation the private `magazine_equation`, which `TimingBase::eval` calls (it re-evaluates at the 06 §5.9 points from the stored base and holds no weapon, so it calls the equation, not `modded_magazine`). `compile/build.rs::magazine` calls `modded_magazine`. Behaviour change of the L2 reader: no override on non-form attacks; a form attack without charges takes its sibling's; a weapon without a magazine gives `None` (reader rejected), where an exalted weapon with Magazine 0 read 1. Test `firing::tests::modded_magazine_is_one_function_for_l2_and_the_schedule` on the fixture Incarnon weapon |
| T07-R2 | Engine part: the doc comments of `scale_enemy`'s touched rows and of `enemy_compat_inert_rows_pending_t07_r2` state the ruled option (b) (D-501, D-502, D-510 inert; option (a) T36); the spec and architecture text is the manager's |
| T07-R1, T08a-R7, T08b A-2 | No engine change: `spec_constants.rs` already holds the constants with their E-numbers in per-document sections (05 T07, 06 T08a, 07 T08b) |
| Not applied | Assigned to wave-2 tasks by the ruling: T06 request 1 (`ElemOutcome.gated`), T06 request 4, T08b-5 (T13); R-T09-4 (T17); T08b-13, T08a-R2 (T18/T19). Not engine code: T08b-2, R-T09-7/T10-4 (T03 files), T11-9, T11-10 (T12 files) and the documentation items. The 22 TV-08-02 `rng_mech` cases pending on T16 already pass (before this run too); outside the ruled scope, they keep their marker for T16 |

---

## 2026-12-01 · Wave-1 follow-up fixes (docs and data)

Applies the docs-and-data part of "2026-12-01 · Manager · Rulings on wave 1" (input:
`docs/project/inputs/wave1-followup-review.json`). One line per request id; every item was checked against the tree at
98df83f first. No frozen interface changed: two doc comments of `wfd-model` (`Weapon.attacks`,
`DataCheck.pe_build_label`; the TypeScript of `DataCheck` regenerated), one test helper removed, one fixture test
extended. `docs/mechanics/` not touched (the spec round's).

- T06 req 5/7, T08a-R4, T05-R7: work-breakdown.md acceptance lines with two or more test-name filters use
  `cargo test -p <crate> [--test x|--lib] -- <f1> <f2> …` (T05 L574, T06 L608 and L613, T08a L651, T13, T14, T15a,
  T15b, T15c (two lines), T19, T32); comment columns kept.
- R-T09-2: T15b's acceptance quotes 00 §3.8 step 10 state B (2,152.50, 34,371.60, 23,879.07; 00-overview.md L740-741).
- T07-R1, T08a-R7, T08b A-2: the formula-constant rule in domain-model.md §7 and overview.md I-1 (a number inside a
  numbered equation stays in `spec_constants.rs` with its equation id; `Rules.game_constants` only for spec-named data
  symbols, the DC-19 E-5.4/E-5.5 rows; a DE change edits the spec equation first); work-breakdown.md §2.2 and §8 list
  `crates/wfd-engine/src/spec_constants.rs` as a shared file (owner T13; each engine task appends its own
  `// ---- <doc> (<task>) ----` section through its CONTRACTS.md entry).
- R-T09-7 / T10-4: `every_record_cites_a_source` (`crates/wfd-model/tests/fixtures.rs`) also reads
  `data/fixtures/mini/extra/<task>.SOURCES.md` for every `extra/<task>.json` (a missing one fails), and its
  inspiration check covers `extra/`; T10's "Extension records" section moved from `mini/SOURCES.md` to
  `mini/extra/T10.SOURCES.md` (`mini/SOURCES.md` now lists the pairs); the pair rule and the scenario-case rule
  (a task removing a `pending` scenario case writes its scenario and pair, or restates the case as a stage case) are in
  `data/fixtures/README.md` "Extension files", work-breakdown.md §2.2 and §8 and engine.md §14. R-T09-7's blocker was
  indeed T10-4: the manifest coverage already counts extension items (`apply_extra`).
- R-T09-7 (found while applying it): `data/fixtures/tools/coverage.py` also counted `extra/*.json` items, so
  `fixture_io.save()` would have stored T10's six items in `manifest.coverage` and the loader would have counted them
  twice (`manifest_coverage_counts_the_items`); it now counts the base item files only, as README rule 5 says.
- T04-1 / T08b-2 (Blind Justice): the fixture stance `KatanaCmbThreeMeleeTree` has `compat.tags` [NIKANAS_STANCE]
  (`Module:Mods/data` `CompatibilityTags`; 09 E-9.8), through
  `data/fixtures/tools/history/wave1_followup_2026_12_01.py`, `data_version` fixture-mini.6; T04's workaround
  `Fx::tag_blind_justice` is removed (`crates/wfd-data/tests/support/mod.rs`; its two callers in `legality.rs` and
  `spec_vectors_09.rs` use the fixture record; the untagged stance case of TV-09-07 still builds its own untagged
  copy). The `data_version` bump changes the six `"fixture-mini.5"` literals of `crates/wfd-server/tests/routes.rs`
  (T11's file; `meta_names_the_app_and_the_bundle`, `catalogue_and_details_are_cached_by_data_version`,
  `data_status_lists_the_active_bundle`) to `"fixture-mini.6"`; no assertion is weakened.
- T08b-2 (rest), not applied, deferred in open-items.md §7: the `fr_base` snap (Nikana Prime 1.08 → 65/60, Machete
  0.917 → 55/60) would change T08b's unit tests in `schedule/melee.rs` that assert 1/1.08 on the fixture value (engine
  area; T13 with its approved edits of T08b's files); PE drains differ on 7 mods, not the 3 named (also Barrel
  Diffusion, Split Chamber, Rupture, Rifle Aptitude; EC-09-73) and move the Braton scenario's Forma count, and Torid
  needs a new `Assault Rifle` category row: a fixture fix run with a scenario check; the wiki Durations cannot be added
  as written, because the cached `Module:Stances/data` has no Duration for any fixture stanceless Neutral or heavy
  combo (the task that needs one adds a table through its extension pair).
- open-items.md §4b (Nourish): the Viral line of `wfd:buff/nourish` has `dot_scaling = false` (03 §9.3 names it), same
  history script; open-items.md §4b updated (T25's real data still owes it).
- T08b-13: not applied. `StanceCoRow.stance_id` does not exist yet; the ruling makes T18 add the model field and
  reader, after which the fixture and T03c's tables fill it (carried to T18, open-items.md §7).
- T08a-R5, R-T09-6: engine.md §14 table (00, 01, 02, 06, 07, 08 rows) and work-breakdown.md Provides and acceptance
  of T13 (TV-06-16, TV-06-32's zoom selection, TV-07-08, TV-07-02's Blood Rush check), T15a (step 10 state A,
  TV-06-08(b) and η_snp, TV-06-27 outcomes), T15b (TV-06-08(b) with T15a), T16 (TV-06-27 outcomes in MC), T17
  (TV-08-20's MC cases); TV-06-21(b) and TV-06-38 wait for T08a-R2 (c), (f) (T18, T19); TV-01-28/-38 stay T06's
  unless still failing after the follow-up (then T13). engine.md §14 also says the marker's remover edits T09's twin.
- R-T09-5: `crit_factor` (T13, 02 E-2.8) and `mc_stats` (T16, 08 E-8.19) with T09's field names in the engine.md §14
  stage list, the 02 row's stage list, and the T13 and T16 Provides; engine.md §14 also names `schedule` (T08a's
  function, registered by the engine follow-up fix, R-T09-1).
- T08b-5: T13's Provides name the 02 `SlashProcs` provider (`melee_schedule_with` / `melee_steady_with`,
  `StaticSlash` fallback).
- R-T09-4: engine.md §11.2 lists `@t(<s>)` and `@shot(<n>)` (`StateSel::At`, `StateSel::Shot`, T17); T17's Provides
  name them and the removal of `twin::REQUESTED_SELECTORS`.
- T07-R2: engine.md §10 and testing.md §2.2 document D-501, D-502, D-510 as inert compat rows (per-enemy data only the
  inspiration has), tested by `enemy_compat_inert_rows_pending_t07_r2`, the exception to one targeted fixture per
  flag; option (a) carried to T36. 00 §4.6 and 05 are the spec round's.
- T07-R5: engine.md §6 names `try_scale_enemy` as `compile_scenario`'s entry point and T07's additions
  (`ScaledEnemyExt`, the `ScaledEnemy` methods, `HitTerms` with the `_with` functions, `effective_armor_with`,
  `AdaptationState.removed`). The code change is the engine follow-up fix's.
- T04-R1: `Weapon.attacks` doc (weapon.rs) reads default attack first (`_TooltipAttackDisplay`, 09 E-9.57), then wiki
  order, then synthesized; pipeline.md §5.3 has the "Attack order" row; carried to T18.
- T04-R2: server-api.md §5 marks `effects_text`, `SetView.bonus_text`, `EffectView.scope_text` known-incomplete
  (T19 designs `message/effect.rs` and the renderer, T35 fills `catalog.rs`).
- T05-R1: pipeline.md §3.2, the §3.3 lock example and §9.2 say the label is `PePin::label()` (DE's pinned label, else
  `index-<Last-Modified basic>`); the doc of `DataCheck.pe_build_label` (`wfd-model` `api/data.rs`, T01b's area) says
  the same and `frontend/src/api/generated/DataCheck.ts` is regenerated (`cargo xtask gen-ts`; doc comment only).
- T05-R4: pipeline.md §4.1 names the `_IgnoreEntry` exception (`Mods/data.Sets`, `Mods/data.DefaultUpgrades` kept
  with `ignore_entry = true`); carried to T18.
- T11-9: `frontend/vite.config.ts` proxies `/api` with `changeOrigin: true` and `headers: { origin }` set to the
  target's origin; server-api.md §10 says so. Checked against `tests/routes.rs`
  `vite_proxy_requests_need_the_targets_host_and_origin` (target Host and Origin → passes; otherwise 421 / 403).
- T11-10: `frontend/playwright.config.ts` passes `--data-dir <repo>/target/e2e-server-data` (outside `frontend/`, under
  the gitignored `target/`).
- 4b of the rulings: "Carried from wave 1" lines in work-breakdown.md T13, T14, T15a, T15b, T16, T17, T18, T19, T20-T29
  (T29), T30, T31, T32, T34, T35, T36, T40 and T41, and open-items.md §7 lists every deferred request with its owner
  (including the scenario cases still pending on finished wave-1 tasks: manager to reassign, else T17).
- Not applied here (the ruling assigns them to others): the engine items (R-T09-1 adapter, the `vuln` default, the
  `pending` markers, T06 req 9, T07-R5 code) are the engine fixer's; every `docs/mechanics/` item is the spec round's;
  the documentation items with `before_wave2 = false` (R-T09-3, T05-R2/R3, T05-R6/R8/R9, T11-1 … -8, T11-7's §11) are
  carried to T41 (work-breakdown.md T41, open-items.md §7).

Checks: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `gen-ts --check`, `gen-schema --check`, `doc-check` (4 earlier warnings, unchanged),
`lint-engine`, `cargo xtask spec-vectors --check`; `npm --prefix frontend ci`, `run lint`, `run typecheck`,
`test -- --run` (103 tests).

---

## 2026-12-02 · Wave-1 recheck fixes

Applies the open items of `docs/project/inputs/wave1-followup-recheck.json` (W1F-V1 … V6; V3 was the spec round's,
done in 34fc395; V7 is the spec agent's) and the code follow-ups of the spec round of 2026-12-01, each checked against
the tree at 34fc395 first. `docs/mechanics/` not touched. Files of other owners edited, as the manager's brief allows:
the twins 00, 04, 05, 07, 09 and `tests/spec_vectors.rs` (T09), `enemy/scaling.rs` (T07), `legality/rules.rs` and
`tests/spec_vectors_09.rs` (T04). Interface: none changed (`companion_tags_ok` became the private `companion_type_ok`
with the private `companion_nodes`).

- W1F-V1: the 252 scenario cases pending on finished wave-1 tasks (T06 38, T07 129, T08b 85; T08a 0) are re-pointed in
  twins 00, 04, 05 and 07 (91 `pending` lines, 6 case-level lines added where a vector's cases split): T17 159 (enemy-side
  05 probes, the 04 compile values of TV-04-13/-16/-18/-23/-27/-47, the 07 combo, timing, plan, glaive, wave and table
  cases), T13 83 (per-type hits, routing, attenuation, X_dps, part radial factor, L3-fed strips of T07-R4, G_F of
  TV-04-39, the 07 heavy/slam/gunblade/Blood Rush damage; TV-00-01 step 5, TV-04-09 "armored health"; TV-07-08's inert
  vector-level line follows its T13 cases), T14 10 (DoT ticks, the Heat decay tail, Cold and boss caps). Each new owner
  writes the case's scenario file with its pair, or restates it as a stage case (T13, T14, T17 Carried lines;
  engine.md §14). `spec-vectors --check` pending lines: before T06 8, T07 61, T08b 22, T13 146, T14 58, T17 10; after
  T13 183, T14 68, T17 60 (T15a 35, T15b 10, T15c 2, T16 18 unchanged). Runners (cases): T06 38 → 0, T07 129 → 0, T08a
  0 → 0, T08b 85 → 0 (all four now pass), T13 408 → 491, T14 161 → 171, T17 10 → 169.
- W1F-V2: T08b-2's open fixture parts (PE drains of the 7 mods with the Braton Forma check, Torid and Glory
  categories, the Durations note) are T13's, through a fixture history script: work-breakdown.md T13 "Carried from wave
  1", open-items.md §7.
- W1F-V4: work-breakdown.md T36 "Carried from wave 1" and testing.md §5.2: until option (a), the oracle harness excludes
  the D-501, D-502 and D-510 enemies explicitly, by a list built from the oracle's own enemy data (`enemies-min.json`)
  and never bundled, because `touched_rows` cannot see them; open-items.md T07-R2 row.
- W1F-V5: open-items.md §7: R-T09-7's counts corrected (T06 38, T07 129, T08a 0, T08b 85) and re-pointed per V1; T06
  req 9, T07-R5 and R-T09-1 marked done (3dab962); the T07 observation (D-514), T08b-3 and T08b-8 rows updated.
- W1F-V6: `tests/spec_vectors.rs` `quiet_todo_panics` silences a `todo!` panic only when it is raised outside this test
  file (`is_quiet_todo`, by `PanicHookInfo::location`), so the runners' final assertion prints its per-case failure
  list again; test `only_todo_panics_outside_this_file_are_silenced`. `pending_t07` before: "T07: 129 pending cases,
  0 pass" and no list; after V6: the 129 failing cases listed (28 "panicked: not yet implemented: T17", 101 "scenario
  case without a scenario file"); after V1: "T07: 0 pending cases".
- D-514 (05 §22, `D514_SQUAD_SIZE_FACTOR_ROUNDING`): `enemy/scaling.rs` `scale_enemy` multiplies P_party into B_H
  (E-5.6) only without the flag; with it, the health pool after E-5.3 and after D-045's (D-043's) rounding; `touch_rows`
  records D-514 when P_party ≠ 1; `others_unchanged` lists the flag as read. Test
  `enemy_compat_d514_squad_size_factor_rounding`: the row's example B·Λ = 100.5, P_party = 3 gives 303 with D-514 and
  D-045, 302 with D-045 alone, 301.5 without D-045; the D-043 Eximus path 3·54747; only the health pool changes; touched rows.
- 09 E-9.41: `legality/rules.rs` `companion_rules` tests a companion piece's `Type` (its compatibility categories)
  against `cnodes(k)` (`companion_nodes`, `companion_type_ok`), no longer its `CompatibilityTags`; a robotic-weapon piece
  (PE PRIMARY or SECONDARY) fits sentinel or moa, not hound. `tv_09_09_set_counting` gives the Mecha pieces their Types
  (Mecha Overdrive `Kubrow Claws` under PE MELEE) and adds the new cases (predasite 3 and legal; Vigilante Armaments on
  moa legal, on hound illegal; Tek Assault on vulpaphyla legal; Hunter Command on sentinel illegal; Gladiator Might on
  every kind illegal); twin 09 TV-09-09 gains the six cases and the new setup text. The real data needs the companion
  tree as category rows: T18's Carried line.
- Carried lines (work-breakdown.md): T19, every Tennokai mod has a T_tk = 2 s entry and a `tennokai_chance` entry of 0
  does not enable Tennokai (07 E-7.17); T18 and T03c (new line), the combo-specials marks Desert Wind slam gain 0 and
  Hysteria heavy 1 (07 §4.4, 9.8).

---

## 2026-12-02 · T13 · Engine resolve (ST-1..ST-7) and assembly

Implements work-breakdown.md T13: the stage functions of `resolve/` (`base_vector`, `ratios`, `compose`, `quantize`,
`base_scalar`, `ScalarY::at_split`, `weapon_mult`, `part_factor`, `crit_chance`, `crit_multiplier_terms`,
`crit_tiers`, `TierDist::bins`, `doughty`, `status_chance`, `proc_weights`, `multishot`), `assemble` (kitgun 06 E-6.30,
zaw 07 E-7.42, progenitor 01 E-1.2, model-1 m_str per attack 01 E-1.1 with T-31), `Engine::resolve_point` with
`GateAssign` (`resolve/point.rs`; `Engine::resolve` already delegated to it), the stage-registry entries `faction`,
`zaw_assemble`, `crit_factor`, the 02 `SlashProcs` provider of the melee schedule (T08b-5), `StateVar::ComboAtLeast`
(T06 request 3), the T-32 spot sources (T06 request 4), the `quantization` property and one fixture history script.
Affected tasks: T14, T15a-T15c, T16, T17 (they read `ResolvedAttack`), T06 (`CompiledScenario.spots`, one L2 check),
T08b (the snapped Normal Attack rates), T09 (twins), T11 (data_version literals). Revised by the review fixes at the end
of this entry.

### Additions (backward compatible unless marked)

| Item | Where | Why |
|---|---|---|
| `ComposeInputs.innate_to: [DamageType; 4]` (final type of each primary, HCET order), `impl Default`, `ComposeInputs::new(base, sv, el, conv, layers)`, `ComposeInputs::ratios(ctx, stance_phys, og)` | `resolve/composition.rs` (T13's) | 01 E-1.9 adds an innate primary's base share to the final type of its group; `elem` (the `ElemOutcome.sums`) cannot say where it goes, and `compose` must recompose per strike and layer from the kept inputs alone. **A struct-literal of `ComposeInputs` outside T13 would need the field** (none exists; only T13 constructs it) |
| `conv_from_set` | `resolve/composition.rs` | `ConvFrom` → `DamageTypeSet` |
| `base_vector_converted(ctx, atk, w, sv, conv)` | `resolve/base.rs` | E-1.13 base conversions (Chromatic Blade, `convert_damage` with a fixed type) need the attack's mechanics, which the frozen `base_vector` does not take; `base_vector` = it with none |
| `a_factor(mode, a)` | `resolve/scalar.rs` | the clamped base-bucket factor of 01 E-1.11 / 04 §3.4 per `mproj_mode` |
| `crit_factor(k, cdm, h, sdb)`, `crit_code(x32)`, `TierDist::{p_crit, expected_factor, DISABLED}` | `resolve/crit.rs` | 02 E-2.8 (the `crit_factor` stage, R-T09-5), the NP-1 code of one x32, χ = 0 of E-2.6 |
| `weapon_mult_for(ctx, sv, slots, two_bucket)`, `faction_bucket(bane_of, sources)`, `bane_of(rules, slug)` | `resolve/weapon_mult.rs` | Eclipse/Garuda twice on two-bucket attacks (04 §3.4); 01 E-1.12 as a stage |
| `resolve::point::{resolve_point, a_buckets}` | `resolve/point.rs` (new) | the L3 body behind `Engine::resolve_point` |
| `resolve::slash::{ResolvedSlash, melee_schedule_resolved, melee_steady_resolved}` | `resolve/slash.rs` (new) | T08b-5: π_i of 07 E-7.13b from 02 (SC at M_b with the `ComboTier` coefficients of `sc_rel`/`sc_abs`, w_SLA, φ_SLA, the stance's forced Slash, immunity) for `melee_schedule_with` / `melee_steady_with`. Hunter Munitions and Internal Bleeding are proc-on-event mechanics of T14 and are not in π_i yet; `StaticSlash` stays the fallback of `melee_schedule` |
| `resolve::stages::{stage_crit_factor, stage_faction, stage_zaw_assemble}` and their three `stage_registry.rs` entries | `resolve/stages.rs` (new), `stage_registry.rs` (T09's, C-21 rule) | engine.md §14: `crit_factor` `{ cc, p_vig, tier_add, cdm, h, sdb }` → `{ c: { "<k>": c_k } (k = 0 … highest tier), ec }`; `faction` `{ target, bane_of, sources: [{ value, faction: "any" \| [slugs] }] }` → `{ f }`; `zaw_assemble` `{ strike: { damage, multi_base, cc, cd, sc, speed, plague_split }, grip: { damage, speed, hand }, link: { damage, speed, cc, sc } }` → `{ b_zaw, base, fr_src, fr_w60, cc0, cdm0, sc0, hand }` (the twins' name-based inputs were restated as numbers: the mini rules have 6 of the 17 factions, and parts by name would be item names in code, I-2) |
| `assemble::{ZawAssembly, zaw_assemble, model1_rank_factor, m_str_derive_factor}` | `assemble.rs` | 07 E-7.42 as a function (stage and `assemble`), the R_r of E-1.1, the T-33 `derive` factor L3 applies |
| `StateVar::ComboAtLeast(u8)` (indicator, canonical key 20) | `state.rs` (T06's; T06 request 3, carried to T13) | `combo(n)` (M(c̄) ≥ n, Amanata Pressure) lowers to a coefficient on it in every T-02 mode (`compile/conditions.rs`: the gain-event and activity paths); it was `UnsupportedMechanic`. **A new variant of a public enum**: an exhaustive `match` on `StateVar` outside the engine would need an arm (none exists in the workspace). The kernel (T15a) and the simulator (T16) read it from the combo model like `ComboTier` |
| `resolve::point::{PartInputs, SpotTerm, part_factors, stealth_sdb}`, `resolve::scalar::base_scalar_resolved` (re-exported from `resolve`) | `resolve/point.rs`, `resolve/scalar.rs` | review fixes: ST-6 as a pure function of the parts, the T-03 selection and the spot sources (02 E-2.10); SDB of 00 §2.4 by maximum rank; E-11 on the resolved CO terms (T-04's ρ_co = 1), the form the evaluators use instead of patching a `CoSpec` |
| `CompiledScenario.spots: SmallVec<[SpotParams; 2]>`, `compile::scenario::SpotParams { slot, torso, nodes }`, `compile::buffs::spot_params` | `compile/scenario.rs`, `compile/sources.rs`, `compile/buffs.rs` (T06's; T06 request 4, carried to T13) | review fixes: each T-32 source's L_σ and ν_σ from the buff's params (02 E-2.10). **A new field of a public struct**: a struct literal of `CompiledScenario` outside `compile/sources.rs` would need it (none exists) |
| Spec constants | `spec_constants.rs`, section `// ---- 01, 02, 04 resolve (T13)` | `COMPAT_D001_QUANT_GRID` (D-001), `DOUGHTY_CAP`, `DOUGHTY_PERCENT`, `DOUGHTY_RANK_SCALE`, `DOUGHTY_ROUND` (02 E-2.5a), `WP_HEAD_FACTOR` (00 E-7), `STEALTH_SDB_PER_RANK`, `STEALTH_SDB_RANK_CAP`, `STEALTH_SDB_PER_RANK_R40`, `STEALTH_SDB_MAX_RANK_R40` (04 E-4.16, 00 §2.4), `COMPAT_D211_HEAD_MULT`, `COMPAT_D211_HEAD_CRIT` (D-211), `COMPAT_D104_CYTE_FACTOR` (D-104), `ZAW_PLAGUE_SPLIT_TYPES`, `ZAW_HEAVY_SLAM_FACTOR`, `ZAW_SLAM_SC`, `ZAW_LEAP` (07 E-7.42, §9.9), `PROGENITOR_V10_SCALE` |

### What L3 fills, and the choices where the spec or the contract leaves room (documented in the code)

- **Gates (engine.md §7.4).** `GateSet.ids` = the conditions of the dynamic terms on the nonlinear rows (`phys.*`,
  `elem_nc.*`, `phoenix_talons`, `cc_set`, `sc_set`), ascending, ≤ 4 (`linearized` beyond). `GateAssign::Fixed(bits)`
  folds those terms in with the gate on (a stacking condition at its full stack count, a switch or single stack at
  1) or leaves them out; on `cc_set`/`sc_set` a term is the gated override `max(sv, coef)`. Every gate that is not
  split (all of them under `GateAssign::Mean`, those beyond the limit under `Fixed`) is folded at its mean where L3
  knows it: a switch at u_e = on/period. A stack or target gate has no mean at L3 (08 E-8.15, E-8.9 are the
  evaluators'), so its terms stay out unless split, and a mean is never folded into a `cc_set`/`sc_set` override
  (review fixes; request below). Every other `Coeff` stays the evaluators'.
- **ST-1.** Base conversions with a fixed target type act on Bw (E-1.13), `target_weakness` conversions after the
  physical step (E-1.9, at most 2). m_str: `assemble` stores Str·R_r with Str = T-20 under T-33 `manual` and R_r
  under `derive`; L3 multiplies the model-1 base by 1 + Σ`strength` under `derive` (the X_t part unscaled).
- **ST-2/3.** Table 4.10-A: the non-overguard layers take the `Rules.factions` weakness of the target's
  `damage_faction` (else `faction`), IMP excluded; the overguard layer converts nothing (Reactive Storm stays IMP) and
  gives `target_weakness` elements COR. `ratio_q_og`/`w_og` are `Some` only when the two rows differ, the attack has a
  weakness entry or conversion, and the target has overguard. D-007 (compat) multiplies the physical types by 1 + pt
  (the inspiration's ×1.3 at max rank) and drops pt on exalted weapons (`POWER_WEAPON`, JS L9258, L9498).
- **ST-4.** A = `base_dmg` plus the exalted model 2 (`m_r·Str − 1`; D-104: the factor 1.25·Str in G instead) and model
  3 (`p_r·Str`) terms at T-31; A_w = `base_dmg_universal` on melee-projectile attacks only (the fixture's Arcane
  Arachne puts its gun part in `base_dmg` and its glaive part in `base_dmg_universal` with a `melee_projectile`
  scope), 0 on `standard` attacks. CO: T-04 turns `adding` into `multiplying` with ρ_co = 1 and B_co = B_ref (00 §6.1
  T-04); T-02 `none` gives `none`; κ =
  `ms_proj_factor`; `c_x` = 0 (no row separates the flat-excluded C_cond entries of row 36, OQ-442); `CoSpec.off_with`
  is not applied (a `BuildPoint` names no items). D-058 (compat) multiplies the adding term by G_F.
- **ST-5.** `mult.<n>` slots by stage: G, G_F (twice on two-bucket attacks for `twice_on_two_bucket` groups),
  `overguard_only` → M_OG, `dot_only`; `spot` → M_son, `target_vuln` → V, `sc_vuln` → M_sc,t (D-212 compat: one
  additive factor). `g_extra_pellets` = Π (1 + x + coef)/(1 + x) of the G-group terms on `StateVar::ExtraPellet`.
  G_F also takes the range-falloff members of 00 §2.4: Φ_eff of 06 E-6.20/E-6.21 at the T-27 distance (non-AoE,
  non-radial attacks; an AoE or radial instance is at its epicentre, 06 §8.2) and the Exalted Blade wave falloff Φ_w
  of 07 E-7.43 on `LightWavesFrom` / `HeavyWavesFrom` attacks.
- **ST-6.** Direct part = `ScaledEnemy.parts[0]` (the body, `parts[1]`, for `TORSO_ONLY` / `HeadshotRule::NoBodyPart`
  attacks), radial part = `parts[1]` (for a `radial_parent_part` attack the parent's direct part); 1×-headshot attacks:
  Part_A 1 and h 1 on weak points; `wp_bonus_ok` gates ΣWP; non_body: Part_B 1; D-211 (compat) P 3, h 2 on headshots.
  M_son = Π_σ s_σ^(ν_σ·spot_σ) with spot_σ of E-2.10: on the direct hit when L_σ = `hit_part` and the hit part is the
  T-03 part, or L_σ = `torso` and it is the body part; on a radial instance when L_σ = `torso`, or L_σ = `hit_part`
  and T-03 selects the body (the `body` location, a fallback to it, or a `part(<name>)` naming the body part). L_σ
  and ν_σ come from `CompiledScenario.spots` (T-32 defaults for a group without an entry).
- **ST-7.** `cc_floor` 0 means "no floor source" (a negative CC stays negative, TV-02-06); `cc_set` > 0 replaces CC.
  `q` from `crit_multiplier_terms(CDM0, [cd_base_add], 0, …)`, `q_cond` with CDM0c = `cd_base_cond`, `theta_p` =
  `cd_base_cond_thr` when CDM0c ≠ 0; D-003 (compat) Q = x unquantized. `doughty` from the unquantized composition's
  PUN share and SC_w.
- **Status.** SC_w per E-2.11, SC = SC_set or SC_w·M_sc,t; forced procs = attack data + `forced.*`, 0 on immune types;
  caps = enemy caps + `stack_cap` (uncapped stays uncapped); `dot_k` = K_s·(1 + `elem_dot[s]`) for HEA, ELE, TOX, GAS
  (03 §9.3; SLA, BLA K_s alone; Heat's inherited value is the status stage's); `n_ext` = max(T-43/T-06, `external.*`),
  0 on immune types. `mask` = rolled, forced, external and extra-hit statuses minus immunities.
- **Multishot.** Child attacks keep their data multishot (the cluster count K_c, never ΣMS; 02 E-2.1); speargun
  throws 1; Acuity locks to MS0.
- **Firing (scenario fields of `ScheduleInputs`).** T-12 `sniper.fixed` (D-066 compat: 1.5 without T-12), T-38
  `sniper.aiming` and the zoom-only children (`retain_children`: a `ZOOM_ONLY` child listed by some zoom level exists
  only at the active level, the T06 rule of `compile/passives.rs`), T-27 `flight_time` and `out_of_range`, T-39
  `switch_counted`, T-40 `timed_reload`, T-42 `gauge_uses_per_min`, the 06 §5.9 timing buffs (a coefficient on a
  timing row whose one variable is a stacking condition gained on the attack's reload, reload from empty, first or last
  shot, at full stacks, for the stack duration or ∞), then `efr`, `t_mag`, `duty` from `steady_cycle`.
  `cost_factor` keeps `firing_stats`' value.
- **Melee.** `melee_resolved` on `cs.melee.tables.tables_for(b, w)` plus T-08 SDB (00 §2.4: 1 + 0.2·min(rank, 30), or
  1 + 0.15·rank on a weapon with maximum rank 40; rank: T-08 or the weapon's maximum), T-11 `m_ab` on ability-combo
  weapons, T-34, T-27 d.
- **Assembly.** A zaw's FR_w is snapped by E-7.1 (wiki tolerance) into `MeleeData.fr_base` and every attack's data
  rate; a zaw record without slams gets `Slam Attack` = `Leap·B_zaw` IMP (forced IMP) and `Heavy Slam Attack` =
  `3·B_zaw` BLA (forced LIF) appended (radial, CO `none`, the strike's CC and CDM, SC 0.10; 07 §9.9, Decision
  UNVERIFIED, OQ-719), a record with them is rewritten the same way. A weapon without attacks, a modular weapon
  without its parts, or an index the bundle lacks, is `EngineError::MissingData`.

### Edits in other owners' files

- `lib.rs` (T17): the `todo!("T13")` body of `Engine::resolve_point` calls `resolve::point::resolve_point`.
- `stage_registry.rs` (T09): the three entries (C-21 rule) and, in `unknown_stage_and_bad_input_are_errors_not_panics`,
  the example of an unregistered stage `faction` → `no_such_stage` (it is registered now).
- `state.rs`, `compile/conditions.rs` (T06; carried request 3): `StateVar::ComboAtLeast` and its two lowering arms.
- `compile/tests.rs` (T06): `compile_scenario_through_the_engine_entry_point` loses its `#[ignore]` (its blockers
  `assemble`, `scale_enemy` and the melee tables have landed); unchanged otherwise.
- `tests/properties.rs` (T15c): the `quantization` property (grid, half-step bound, sign, ties away from zero,
  idempotence, monotonicity, invariance under a uniform base scale).
- `tests/spec_vectors.rs` (T09): `pending_report_counts_tasks_and_executors` names T13 and T17 (review fixes).
- Twins (T09; the remover edits the twin, engine.md §14): 141 stage cases lose `pending = "T13"` (all TV-01
  quantization cases, every TV-02 stage case, the TV-03/-04/-07 crit, status and doughty cases, TV-01-22's seven
  `faction` cases and TV-07-07's three `zaw_assemble` cases, whose inputs are restated as numbers; vector-level markers
  pushed down first). The scenario cases still marked T13: see the review fixes (36 restated as `external` cases run by
  T13 unit tests, 15 with a scenario file wait on T17's probe, 299 stay `pending = "T13"`).
- `crates/wfd-server/tests/routes.rs` (T11): the six `"fixture-mini.6"` literals → `"fixture-mini.7"` (the fixture
  data_version bump below; no assertion changed otherwise).
- Fixture (T03; carried T08b-2, approved as an edit of T03's files): `data/fixtures/tools/history/t13_2026_12_02.py`
  snaps `MeleeData.fr_base` and the Normal Attack's data `FireRate` (FR_src of E-7.1) by 07 E-7.1 (Nikana Prime and
  the Telos Boltace 1.08 → 65/60, Machete 0.917 → 55/60), `data_version` `fixture-mini.7`; README.md "Tools" row and
  version. `schedule/melee.rs` (T08b's, the approved edit of open-items.md §7): the three `cycle_loop` assertions on
  1/1.08 (and 1/1.35) assert FR_w 65/60; the `data_attack_loop` of the slide attack keeps its data rate 1.08.

### Tests (acceptance `cargo test -p wfd-engine -- resolve assemble`, `--test properties quantization`)

`resolve::tests`: 00 §3.8 steps 2-4 end to end on `braton_prime_lancer_l100_sp.json` (CC 0.30, code 256, Q
2.000488519668579, CDM 4.401074743270875, MS 1.90, SC 0.26, FR 15.328, r and q 2/11/19/58 (/32), Σq 2.8125, Y 92.75,
W(0) 8.985156 / 49.418359 / 85.358984 / 260.569531, Σ 404.332031, proc weights); TV-01-01 compat Σq 2.875; TV-01-35
(a); TV-04-09 weapon side (adding Y 148.75, W per type, H_w 648.457031, k = 1 2853.907862; multiplying Y 241.15, H_w
1051.263281); TV-07-08 (both strikes), TV-07-29 (r_in, heavy column), TV-07-30 (both rows); `combo(n)` lowering;
the Slash provider. `assemble::tests`: TV-07-07 row 1 on the fixture zaw (B_zaw 216, base, 70/60, CC/SC, Dagger),
06 E-6.30 on the fixture kitgun, model-1 rank factor and progenitor. The un-ignored unit tests of `resolve/*` (TV-02-01,
TV-02-14 Doughty, E-2.7 tiers …). Spec vectors: 141 stage cases run (`non_pending_vectors_pass`).

### Not done (carried items; requests to the manager, work-breakdown.md §2.4)

- **T06 request 1, `ElemOutcome.gated`** (E-1.14 per-state element outcomes): not implemented. Recombining per gate at
  L3 needs the positioned entries of the constant part as well as the gated ones (`ElemOutcome` keeps only results),
  a `SparseContrib` carrier for a gated element and its L2 placement: changes in T06's `lower.rs`, `build.rs`,
  `stats.rs` and `elements.rs`. Dynamic combining elements stay `UnsupportedMechanic` at L2 (no fixture item uses one).
  Proposed: `ElemOutcome.{entries: SmallVec<[OrderedElem; 8]>, gated: SmallVec<[(u16, OrderedElem); 1]>}` filled by
  L2, and L3's `GateAssign::Fixed` recombining with `elements::combine`.
- **T06 request 3, second half (`Cond::Attack` on a resolved stat)**: still `UnsupportedMechanic` (no fixture user;
  the Prelude perk uses its own rows).
- **T07-R4 (`strip_ability_sf`, `shield_strip_aura`)**: not done; they are new stat-registry rows (T01a's model,
  `N_STATS` 310 → 312, generated TS and schema) plus lowering. `TargetTerms.strips` carries the existing rows only.
- **T08b-2 rest (PE drains of the 7 mods, Torid and Glory categories)**: not done. The drains change the capacity and
  Forma results of the fixture's Braton build that T04's 09 vectors (`crates/wfd-data/tests/spec_vectors_09.rs`),
  T10's code files and T11's routes assert; it needs its own run with those owners' tests re-derived, and Glory's
  categories need a source the fixture notes do not name. The `fr_base` snap is done (above). Durations: no T13
  scenario needed a melee table with a Duration.
- **T08b-4 (`combo_decay`)**: the row does not exist yet (T19); nothing to read.
- **Scenario files of the 299 cases still pending T13**: see the review fixes (request R-T13-1).

### Review fixes (2026-12-02, after the independent review of T13)

Code (each with a unit test in `resolve/tests_l3.rs` or `assemble.rs` unless named):

- **ST-6 spot rows (02 E-2.10).** The radial spot used `hit_i == body_i` on `ScaledEnemy.parts`, which always holds two
  entries, so radial instances never took M_son at T-03 body and a `torso_only` attack at T-03 head took a head spot on
  its body hit. Now `part_factors` (pure, `PartInputs`) applies spot_σ by L_σ and the T-03 selection
  (`t03_selects_body`: `body`, the `NO_HEAD_PART` / `NO_WEAK_POINT` / `PART_UNKNOWN` fallbacks, or `part(<name>)` of the
  body part); a `radial_parent_part` attack's radial instance is evaluated on its parent's direct part (06 §9.6).
  Tests: `tv_02_05_caller_rules` (every caller row of TV-02-05), `e_2_10_spot_rows_follow_t03`, `d211_compat_head_multiplier`.
- **T06 request 4 (carried): T-32 L_σ and ν_σ.** `CompiledScenario.spots` from the buffs' params (above); L3 reads them.
  Test: `t32_spot_params_reach_l3` (the fixture Sonar with `torso`/`hit_part`, 1 or 2 nodes, T-03 body or head).
- **T-04 ρ_co.** An `adding` attack under T-04 resolves to `multiplying` with ρ_co = 1 and B_co = B_ref (00 §6.1);
  `base_scalar_resolved` builds Y from `CoResolved`. Test: `t04_adding_uses_multiplying_with_rho_1` (the fixture bow's
  charged shot, ρ_co 0.5); `resolve::tests::y_at` uses it.
- **Gate fold (engine.md §7.4).** Switch gates are folded at u_e under `Mean` and beyond the split limit under `Fixed`
  (above). Test: `gate_fold_fixed_mean_and_split_limit` (Fixed bits, Mean, a `cc_set` override, five gates).
- **T-08 stealth (00 §2.4).** `stealth_sdb`: `1 + 0.15·rank` on maximum-rank-40 weapons. Test:
  `tv_04_12_stealth_bonus_by_maximum_rank` (every TV-04-12 row).
- **G_F range falloff.** Φ_eff of 06 E-6.20/E-6.21 at T-27 (T08a's functions, "L3 (T13) puts it into G_F") and Φ_w of
  07 E-7.43 on wave attacks were not applied. Tests: `tv_06_33_rubico_falloff_in_g_f`,
  `wave_falloff_enters_g_f_of_wave_attacks`.
- **Zaw slams (07 §9.9).** Synthesized when the record lacks them, SC 0.10 on both (above). Test:
  `assemble_zaw_tv_07_07_balla_peye_jai`.
- **fr_base snap (T08b-2).** The Normal Attack's `FireRate` is snapped with `fr_base` (the history script, amended
  before its first merge and re-run on the c1c556b fixture), and T08b's `cycle_loop` assertions read 60/65 (above).
- **Register rows (engine.md §10).** Touched whether or not the flag is set: D-001 on every quantization with a nonzero
  ratio, D-103 on a negative per-type ratio, D-211 on a headshot part, D-212 where two or more `sc_vuln` factors differ
  from 1 (where sum and product differ), D-007 on an exalted weapon with Phoenix Talons under compat.
- **D-007 compat** drops Phoenix Talons on exalted weapons (`POWER_WEAPON`). Test: `d007_compat_skips_exalted_weapons`.
- **E-1.13** base conversions move IPS only (`from = all` included); `conv_from_set`'s doc says so.
- **`resolve_point` on an index the weapon lacks**: `debug_assert!`, then a neutral resolved attack (no base, pellets,
  weights or procs) under the requested index; `assemble` rejects a weapon without attacks (`MissingData`), which makes
  the `first()` of the fallback an L0 invariant.
- **`target_vuln` group with a parameter type**: `compile/lower.rs` (T06's) reports `UnsupportedMechanic` for a source
  of such a group; L3 applies the group to no type instead of every type (no fixture or curated group has one).
- **Constants**: `COMPAT_D007_TALONS_FACTOR` (unused) removed; `COMPAT_D211_HEAD_CRIT`, `ZAW_LEAP` (the stage adapter's
  literal), `ZAW_SLAM_SC`, `STEALTH_SDB_PER_RANK_R40`, `STEALTH_SDB_MAX_RANK_R40` added.
- **`quantization` property** (`tests/properties.rs`, T15c's): a uniform base scale now asserts the ratios equal within
  1e-12 relative and q identical except within 1e-9 of a tie, and bit-identical ratios and q for a power-of-two scale
  (it tolerated a whole grid step).
- **TV-01-22** `faction` cases read the bane relations from the mini rules (`$ctx`) for grineer, kuva_grineer, corpus,
  orokin and murmur; Corpus Amalgam, Narmer and Techrot (not in the mini rules) keep their `bane_of` lists.

Vectors (the twins; T09's files, the remover edits them, engine.md §14). The 350 scenario cases this entry first
re-pointed from T13 to T17 are now:

- 36 restated as `kind = "external"` cases whose `executor` names the T13 unit test that checks every expected value
  on T13's functions (the precedent of T08a's TV-06 cases): TV-02-05's eight caller rows (`tv_02_05_caller_rules`),
  TV-04-12 (5), TV-06-16 (2, `tv_06_16_kitgun_assembly` on the vector's parts from `M:Modular/data`: Catchmoon +
  Gibber + Arcroid, Tombfinger + Tremor + Splat), TV-06-32 "3.5× zoom" (`tv_06_32_zoom_child_selection`: FR, FR_trig
  and the zoom-only child per level on the fixture sniper made a Komorex), TV-07-02's Blood Rush check (2,
  `tv_07_02_blood_rush_check`: E-2.4 with M_b from T13's melee schedule wrapper), TV-07-08 (2), TV-07-22 (11,
  `tv_07_22_exalted_blade_waves` plus T08b's flight test), TV-07-29 (3), TV-07-30 (2). The probe paths remain T17's.
- 15 with a scenario file keep `pending = "T17"` (only the probe is missing, the W1F-V1 rule): TV-00-01 steps (5),
  TV-01-01 (2), TV-01-35 (a), TV-02-16 (3; `tv_02_16_part_and_crit_inputs` checks the L3 inputs), TV-04-09
  (3), TV-06-33 "Rubico at 500 m" (`tv_06_33_rubico_falloff_in_g_f` checks Φ).
- 299 are back to `pending = "T13"` (TV-01 80, TV-02 71, TV-04 68, TV-05 58, TV-07 22): T13 re-pointed them without a
  ruling, and the carried line makes the remover write each scenario file with its fixture pair or restate the case.
  `pending_t13` lists them and fails until request R-T13-1 is ruled.

Requests to the manager (work-breakdown.md §2.4):

- **R-T13-1 (the 299 cases).** Most name records the mini fixture lacks (Hellfire, Nagantaka Prime, Kuva Nukor, Tenet
  Detron, Desert Wind, Corpus Amalgam …), and every one reads `Engine::probe` (T17's `todo!`). Writing their scenario
  files and extension pairs is a curation job of its own (sourced records for each item, `extra/<task>.SOURCES.md`).
  Proposed: assign them to T17 (probe owner) or split them over the curation tasks that add the items, as W1F-V1 did
  for the "probe or scenario file only" cases; until then they stay pending on T13, visibly.
- **R-T13-2 (`GateAssign::Mean` text, engine.md L39, §7.4; `resolve/mod.rs`).** L3 knows the mean of a switch only; a
  stack gate's mean (08 E-8.15) and a target predicate's probability (08 E-8.9) come from the evaluators. Proposed:
  the contract text "every dynamic gate at its mean" reads "every switch gate at u_e; stack and target gates are split
  or averaged by the evaluators", as implemented (or an additive `resolve_point` input of the evaluators' gate means).
- **R-T13-3 (D-002, 01 register).** Not implemented and not touched: the inspiration rounds the per-type values with
  CO inside (C depends on the target state, so the rounding would move to the evaluators for the compat profile) and
  with multipliers it names by item (Mirage/Eclipse, Sharpshot, `multiple`, frozen, Broadhead, `dbl_mult`, Madurai,
  Cyte), which needs a rules marker per `mult` group. Until a ruling, the oracle harness (T36) must not take the
  compat profile as reproducing D-002 for an attack with CO or one of those multipliers.
- **R-T13-4 (D-104 scope).** The register row is Neutralizer-only (`strengthType == "cyte"`); the model has no such
  marker, so the compat branch applies to every `MultInA` weapon (Lizzie included). Proposed: a weapon-level compat
  marker from the pipeline (T18) or an explicit exception list in the oracle harness (T36).
- **R-T13-5 (c_x, 04 E-4.3 row 36, OQ-442).** `CoResolved.c_x` stays 0: no stat row separates the flat-excluded C
  entries (Hitman's Opportunity on Dread Incarnon). Proposed: a `co_flat_excluded` row (T01a/T19) that L3 copies into
  `c_x`.
- **R-T13-6 (`target_vuln` by parameter type).** Now `UnsupportedMechanic` at L2; a carrier needs the source's type per
  group (a `vuln_add` lowering of the param type, or per-type slots). No curated group uses it yet.
- **R-T13-7 (zaw slam radius).** The class slam radius is not a data field; the synthesized slams carry no falloff,
  which the single-target evaluation at the epicentre does not need (07 E-7.32, 06 §8.2); the multi-target mode will.
- **Carried items still open**: T06 request 1 (`ElemOutcome.gated`), the second half of T06 request 3 (`Cond::Attack`),
  T07-R4 (two new stat rows, `N_STATS` 310 → 312 with the generated TS and schema), the rest of T08b-2 (PE drains with
  the Braton Forma re-derivation in T04's, T10's and T11's tests; Torid and Glory categories), as listed under "Not
  done": each changes other owners' files beyond this task's ownership by more than the carried line names. Proposed:
  re-assign them explicitly (T06 req 1 and 3 to T19 with T06's lowering; T07-R4 to T19; the fixture parts to a T03
  fixture round).
- **Edits in other owners' files to confirm**: besides those listed above, `compile/scenario.rs`, `compile/sources.rs`,
  `compile/buffs.rs` (the spots), `compile/lower.rs` (the `target_vuln` parameter check) of T06; `schedule/melee.rs`
  tests of T08b; `tests/properties.rs` of T15c; the twins and `tests/spec_vectors.rs` of T09. The first round's
  `compile/conditions.rs` (in place of `lower.rs` for `ComboAtLeast`: the lowering of a `combo(n)` condition lives
  there) and `crates/wfd-server/tests/routes.rs` (the data_version literals) are already listed.

Tests added: `resolve::tests_l3` (15 tests named above), the zaw slam assertions, and the per-type values of
`resolve_tv_07_08_stance_strike_composition` and `resolve_tv_07_30_gunblade_stance_physical`.

## 2026-12-02 · Manager · Rulings on T13

Input: the T13 entry above ("Review fixes", requests R-T13-1 … R-T13-7, "Not done", "Edits in other owners' files to
confirm"). New manager-added tasks: T13b, T03d and T17v (work-breakdown.md §1 table and their sections).

1. **R-T13-1 (the 299 scenario cases).** Every one reads `Engine::probe` (T17) and most name records the mini fixture
   lacks, so they are re-pointed to a new task **T17v Spec-vector scenarios** (depends on T17 and T13b; runner
   `pending_t17v`): T17v writes each case's scenario file with its fixture pair (`data/fixtures/mini/extra/T17v-<part>.json`
   and `.SOURCES.md`, every record cited), or restates the case as a stage or `external` case (§2.2), when it removes the
   marker. A case that fails on a finished task's code is reported as a defect of that task, never re-pointed again.
   T17 keeps its own 159 + 15 cases. Re-pointed by the manager at this ruling (twins 01 80, 02 71, 04 68, 05 58, 07 22).
2. **R-T13-2 (`GateAssign::Mean`).** Accepted as implemented: L3 folds a switch gate at its u_e (under `Mean`, and under
   `Fixed` beyond the split limit); stack gates (08 E-8.15) and target predicates (08 E-8.9) have no mean at L3 and are
   split or averaged by the evaluators (T16 samples every gate, so only the EV side is affected). engine.md L39 and
   §7.4 are amended by the manager; T15a's Carried line repeats it.
3. **R-T13-3 (D-002).** Deferred as a known gap of the compatibility profile: it does not reproduce D-002 for an attack
   with CO or with one of the multipliers the inspiration names (Mirage/Eclipse, Sharpshot, `multiple`, frozen,
   Broadhead, `dbl_mult`, Madurai, Cyte). T17 states the gap in its compat suite (no flag test pretends otherwise); T36
   classifies an oracle difference on such an attack as this known gap, not as a failure; T40 decides whether to move
   the rounding into the evaluators.
4. **R-T13-4 (D-104 scope).** T19 adds the marker as data: the weapons the inspiration treats as `strengthType ==
   "cyte"` (Neutralizer; cited to `min.pretty.js@7bb6`), as a curated rules entry or a weapon field, whichever is the
   smaller contract change (its CONTRACTS.md entry says which); T17's compat wiring makes the D-104 branch read it.
   Until then the branch applies to every `MultInA` weapon and T36 excludes those other than Neutralizer from D-104
   comparisons.
5. **R-T13-5 (c_x) and T07-R4 (strip rows).** T19 adds the registry rows `co_flat_excluded` (04 E-4.3 row 36, OQ-442),
   `strip_ability_sf` and `shield_strip_aura` (E-5.16, cap 0.80) together with the rows it already carries
   (`combo_decay`, `multishot_ammo`, `fire_mult`), in one `N_STATS` change with the generated TypeScript and schema, and
   the engine reads that go with them (L3 copies `co_flat_excluded` into `CoResolved.c_x`; L3 feeds the strip rows to
   `target_strips` and `layered_pools`; `melee_resolved` reads `combo_decay`), as edits of T13's and T06's files through
   its CONTRACTS.md entry, the precedent of `fire_mult`.
6. **R-T13-6 (`target_vuln` by parameter type)** and **T06 request 3, second half (`Cond::Attack`)**: accepted as
   `UnsupportedMechanic` at L2. They follow the `Cond::Any` rule: T19's effect-smoke lists every curated item that
   needs one, and an engine follow-up implements it then.
7. **R-T13-7 (zaw slam radius).** Accepted: synthesized zaw slams carry no falloff while the evaluation is single-target
   at the epicentre (07 E-7.32, 06 §8.2). Recorded in open-items.md as a precondition of any multi-target evaluation.
8. **T06 request 1 (`ElemOutcome.gated`, E-1.14)** goes to the new task **T13b Gated element outcomes** (high, depends
   on T13, runs beside T14): TV-01-28 needs it. T13b restates TV-01-28's cases as `external` where its unit tests check
   every expected value, and re-points the rest to T17v.
9. **T08b-2 (rest)** (W1F-V2: the PE drains of the 7 mods with the Braton Forma re-derivation in T04's, T10's and T11's
   tests; Torid's and Glory's categories; the Durations note) goes to the new task **T03d Fixture round** (high,
   depends on T13), through a fixture history script under `data/fixtures/tools/history/`.
10. **Edits in other owners' files**: approved after the fact, as listed in the T13 entry (T06's
    `compile/{scenario,sources,buffs,lower,conditions}.rs`, T08b's `schedule/melee.rs` tests, T15c's
    `tests/properties.rs`, T09's twins and `tests/spec_vectors.rs`, T11's `crates/wfd-server/tests/routes.rs`, T03's
    fixture through `t13_2026_12_02.py`). The owners keep their ownership.

---

## 2026-12-02 · T18 · Data pipeline: join, derive, spec tables, emit, bundle

T18 implements every body of its T02c skeleton files (`crates/wfd-datagen/src/{join,derive,spec_tables,emit,report}/**`,
`main.rs`), writes `data/spec_tables.toml`, `data/validation/base.toml`, `data/curated/rules/attack_roles.toml`,
`data/curated/overrides/{attacks/*.toml,co_names.toml}`, `data/NOTICE.md` and the first committed `data/generated/`
(effects empty, every item `unmodelled`; tier 2: the CO data on attacks and `Rules` from the spec tables). No frozen
signature of T02c changed (`join`, `normalise_stances`, `heavy_def`, `ingest_spec_tables`, `build`, `diff`, the CLI);
the record types created empty by T02c got their fields (`Joined`, `JoinedWeapon`, `SpecTables`).

### Interface additions (additive, serde defaults; work-breakdown.md §2.1)

| Addition | File | Why |
|---|---|---|
| `Battery.rs_scales_delay: bool` (default `true`), `FireSpec.reload_delay_zero: bool`, `FireSpec.no_first_flag: bool`, `Attack.battery: Option<Battery>` | `wfd-model/src/weapon.rs` (T01a's) | T08a-R2 (b), (a), (e), (c): the Shedu delay exception, data `ReloadDelay = 0` on a non-battery weapon, the Vadarya Prime `first` exception (06 E-6.13), attack-level battery fields (Tenet Plinx "Alt-Fire"). One-line readers in `wfd-engine/src/resolve/firing.rs` (T08a's): `no_lead`, `first_mark`, `reload_style` (attack battery first), `rs_scales_delay`; test `t08a_r2_data_fields_reach_the_schedule_inputs`. The pipeline fills `reload_delay_zero` and `Attack.battery` from data; the other two are hand values (`MagazineOverride.battery`, `AttackFireOverride.no_first_flag`) |
| `AttackFireOverride.no_first_flag: Option<bool>` | `wfd-model/src/curated.rs` (T01a's) | authoring field of `FireSpec.no_first_flag` (T22/T20 write the Vadarya Prime row) |
| `StanceCoRow.stance_id: Option<StanceId>` | `weapon.rs` | T08b-13: the pipeline resolves each 9-D row's stance by the stance item's English name (case-insensitive); `wfd-engine/src/compile/melee.rs` `stance_co_row` (T08b's) reads the id first and the name only when it is absent. The fixture and T03c's table may fill it too |
| `ComboSpecials.slam_gain: Option<u8>`, `ComboSpecials.heavy_slam_entries: Vec<u8>` and the same fields on `ComboSpecialsRow` (`specials()` copies them) | `weapon.rs`, `curated.rs` | T08b-8 (07 §4.4 "combo specials", 9.8, E-7.13): the Desert Wind slam gain 0 and the heavies whose `Slam` entries are instances (Hysteria heavy 1). Pipeline reader: `heavy_def` keeps the `Slam` strikes of the listed heavies (E-7.40 rule 1). T03c adds the rows; the engine reader (E-7.13 slam gain, 7.1 slam-type heavy instance) is still to be written in T08b's files (unassigned; open-items.md T08b-8) |
| `DataKey::Correction` = `data.correction` [what, detail] | `wfd-model/src/message/data.rs` (T01b's) | pipeline.md §5.3 "one data-report line per correction" (07 E-7.0, 06 §4.2 compound triggers, E-6.23 rule 3, enemy parts); English string in `frontend/src/i18n/en/server.json` (T12's), `messageKeys.ts` regenerated (`cargo xtask gen-ts`) |

`BUNDLE_SCHEMA_VERSION` stays 1: these fields change the postcard layout, but no bundle had been built before this
one (the reasoning of API-5 under the T01d ruling). Literal fixes for the new fields: `crates/wfd-model/tests/documents.rs`
(T01a's; the one `StanceCoRow` literal T08b-13 names, and the `FireSpec`, `Battery`, `Attack`, `ComboSpecials`
literals), the `Battery` literals of `firing.rs` and `schedule/ranged.rs` tests, `compile/melee.rs` `NO_SPECIALS`.
`data/curated/schema.json` regenerated (`cargo xtask gen-schema`).

### Edits of other owners' data files

- `data/curated/rules/categories.toml` (T03b): the 17 companion and beast-claw nodes of 09 E-9.41 (`W:Mod/Compatibility`
  L203-253: Companion, Beast, Kubrow, Kavat, Predasite, Vulpaphyla, Helminth Charger, Claws, Kubrow Claws, Kavat Claws,
  Predasite Claws, Vulpaphyla Claws, Helminth Claws, Robotic, Sentinel, MOA, Hound) are category bits 43-59, so a
  companion set mod's `compat.categories` carry `norm_type(Type)` (Mecha Overdrive `Kubrow Claws` under PE MELEE) for
  `wfd-data::legality::companion_type_ok`. Companion mods enter the bundle only as members of a mod set (the model has
  no companion-mod kind: `ItemKind::WeaponMod` with `compat.slot_type = companion`).
- `data/curated/aliases/inspiration.toml` (T10): the `[[shard]]` table now maps all 18 inspiration shard names (9
  bonuses, plain and tauforged, min.pretty.js@7bb6 L5266-5427) to the bundle's `wfd:shard/<colour>/<bonus>` items
  (T04-5, T10-3); the fixture's three uniqueNames are unchanged.

### Library contract (for T19, T34, T29)

- Build driver `emit::run_build`: parse (the wiki modules are evaluated once; `Module:Stances/data`'s raw value goes to
  `normalise_stances`), join, curated tree + override files (`derive::overrides::load_overrides`: the authoring types
  of M-6/DC-18 plus `CoNamesFile`), spec tables, `data/validation/base.toml` (`join::base::BaseValidation`: join
  thresholds, cross-source allow-list), derive, cross-source check, emit. **T19**: `effects::attach_effects` and
  `validate::validate` are not called yet (their bodies are `todo!`); T19 adds the two calls at the comment in
  `run_build` before `derive_bundle` (an approved edit of T18's file) and fills `EffectInputs`/`ValidationConfig`.
  The item records carry what T19 needs: `JoinedItem { wiki_mod, wiki_arcane, pe_upgrade, pe_arcane, wfcd, effects,
  status, effect_tier, auto_patched, sources, upstream_text, inspiration_name }`, copied into `Item` by
  `derive::items::derive_item`.
- Validation errors (unresolved CO rows, unknown proc names, bad references in override files, join thresholds) fail
  the build with `DatagenError::Validation`; everything else is a warning, conflict, correction or unmatched line of
  `REPORT.md` / `report.json`.
- `heavy_def(w, tables, rules, report)`: `tables` are the combo tables E-7.0b may draw a heavy from (the bundle's, or
  for an exalted weapon a slice holding its fixed stance's table: the only `ComboSource::Stance` table); κ_w is table
  9-B; the E-7.41 computation over a class is `derive::melee::check_kappa`, which reports disagreements with 9-B.
  `HeavyDef.attack` is the number of data attacks (the synthesized heavy follows them).
- `normalise_stances` orders the tables: stance tables by `StanceId`, stanceless tables by `MeleeClass`, unique tables
  by key; stances without a module table (beast postures, Conclave-only stances) get an empty table (reported).
- Stable keys: `data/generated/stable_keys.json` (live) and `retired_keys.json` (when not empty) are the previous
  tables of the next developer build; `StableKeySource::File` names `stable_keys.json` and the build reads the
  sibling `retired_keys.json`. New keys in uniqueName order; property test `derive::keys::tests::keys_are_never_reused`.
- `wfd-datagen build --out DIR` reads the keys from `ROOT/data/generated/` and writes only `DIR`; `data/NOTICE.md` is
  rewritten only by a build into the default directory.

### Decisions where the documents leave room (provisional; requests to the manager, work-breakdown.md §2.4)

| # | Point | Choice |
|---|---|---|
| T18-R1 | pipeline.md §5.3 "Primary Compression" names `W:Primary_Compression` (a wiki page), but no wiki page is a pipeline source (§1, §11 list Lua modules only) and its attack names ("Primary Fire + AoE") are not data `AttackName`s | imported as a T18 curated transcription: `data/curated/overrides/attacks/compression/primary_compression.toml` (`derive::overrides::CompressionFile`, read by `derive::compression::assign_compression`; an unresolved weapon or attack name is a build error). Each page row lists the data attacks it means (for "X + AoE" the direct attack and its radial children; TV-04-15 applies the bonus to Acceltra's Rocket Impact). Decisions: a conditional second value (Mausolon 444 % aiming during alt-fire, Quanta 8 % for the player-shot cube, Simulor by multishot, Sporothrix with Volatile Variant) is not modelled, the unconditional value is imported (Quanta's player-shot cube takes the 8 %); Vectis Incarnon (4 %, behaviour "N/A") is `multiplies` (UNVERIFIED); Trumna alt-fire ("127 %*", "Both", "Merged") has no `CompressionMode` and is not imported; "Doesn't Work", "Unequippable" and "Untested" rows are left out (`None`). Engine note (T13, `compile/build.rs` `ResolvedStat::Radius`): R_mod is read from the attack's own `radius`, which a direct attack ("Rocket Impact") does not have, so TV-04-15's bonus on the impact needs the radius of its radial child |
| T18-R2 | 05 §4.3 source T (the `W:Enemy_Body_Parts` tables) is likewise not a pipeline source | parts from rule M (`Multis`) and rule F (`rules/body_parts.toml` faction heads), patched by `overrides/enemies/` (T29); unparsable `Multis` strings are reported |
| T18-R3 | pipeline.md §5.1 puts WFCD first for names; WFCD title-cases names ("Primed Bane Of Grineer", "Ax-52") unlike the game, the wiki and the spec (00 §3.8, 04 §2.14 use the wiki spelling, and the CO catalogue resolves by it) | English names are the wiki `Name`; a WFCD name that differs other than in letter case is a reported conflict. `join::PRECEDENCE` (printed in `REPORT.md`) says so; pipeline.md §5.1 should follow |
| T18-R4 | testing.md §4 thresholds (WFCD→PE 668/668, wiki weapons→PE ≥ 825/872, wiki mods→PE ≥ 1,451/1,635) were counted over other module sets (Railjack included, T05-R2) | `data/validation/base.toml` holds the counts measured on the pinned inputs (`full_cache` test): WFCD 668/668, wiki weapons 711/743 (records with a DE-path InternalName, T18-R8), wiki mods 1,438/1,530, frames 119/119 (126 in testing.md: 119 records in `Warframes/data` at the pinned revision). **Open: needs the manager's ruling**; until then the acceptance's "join thresholds" check the measured minimums, and testing.md §4 and pipeline.md §5.1 should cite them once ruled |
| T18-R5 | 05 §4.1 `eximus_capable` reads `W:Eximus/Compatibilities` (not a source) | the stated fallback for every record (false for bosses, Sentient and Stalker, else true; `eximus.kinds` empty = every kind) plus the `eximus_capable`/`eximus_og` hand rows of `rules/special_dr.toml` |
| T18-R6 | 04 §2.14 rows 27 and 28 (`parent_variant`) give one data attack ("Toxin Cloud") two CO behaviours; `Attack.co` holds one | the attack keeps row 27 (reported); a per-parent CO needs a model field |
| T18-R7 | Weapons outside the bundle (amps, beast claws, gear, emplacements, vehicles, Parazon, Railjack; overview §1.3) | not emitted, listed as unmatched with their slot; 04 §2.14 rows 199-201 (amps) are reported as "outside the bundle's scope", not as unresolved rows |
| T18-R8 | uniqueNames: wiki records sharing one `InternalName` (archgun "(Atmosphere)" variants, the kitgun chambers' "(Primary)"/"(Secondary)" records), a weapon without one | the record without a parenthesised suffix keeps the PE uniqueName; when all have one, the record in the slot of the PE `productCategory`; the others `wfd:weapon/<slug of the wiki name>`. Modular parts (no `InternalName` in `Module:Modular/data`): the PE uniqueName of the one modular-part record of that name (handles, clips, tips, links), else `wfd:modular/<group>/<slug>` (a name join, reported) An `InternalName` that is not a DE path (`/Lotus/…`; the wiki's Enkaus `"Enkaus"`, Hand Grenade `"NpcThrowGrenadeWeapon"`) counts as missing (synthetic name, warning). A synthetic-name clash takes the suffix of the record's slot, then of its module and key (never the record's list position) |
| T18-R9 | Enemy slug rule (T10-2); domain-model.md §2 says `wfd:enemy/<wiki sub-module>/<slug of the wiki Name>` | `derive::names::slugify`: ASCII-lowercase, diacritics folded, every run of other characters one `_`, trimmed; `wfd:enemy/<sub-module>/<slug of the wiki key>`, the key of 05 §4.1's id `<sub-module>:<key>`: on the pinned data the `Name` slugs clash 10 times inside a sub-module (Hollow Thrax Centurion Duviri/Lua, Senta Turret Corpus/Orb Vallis, Cannon Battery …) and the keys never, so the key gives stable, readable names without suffixes; 23 of 1,020 differ from the `Name` slug. A slug clash gets the smallest free suffix `_2`, `_3` … (reported). **Request**: domain-model.md §2 should say "slug of the wiki key" |
| T18-R10 | Shard items (T04-5) | all 27 bonuses of 09 §9 E-9.31 as `wfd:shard/<colour>/<bonus>` (no effects); the inspiration's 18 names map to 9 of them |
| T18-R11 | 04 §2.5 defaults | every default carries `co_tested = false` (04 §2.14 "Data attacks that no row names receive the §2.5 defaults, with `co_tested = false`"); D4 and D5a ratios are computed per attack (total base of the parent / of the attack); `Rules.co_default` holds ρ_co = 1 for them |
| T18-R12 | E-7.1 tolerance on the Public Export rate | PE values are rounded to 6 significant digits on import (pipeline.md §4.2), so the snap tolerance is 1e-5 (spec: 1e-6 on the f32 value); a zaw's `fr_base` is its strike's data rate (E-7.42 assembles it); zaws get D0_cb = 5 (07 E-7.42) |
| T18-R13 | Spool cadences, Kohm, exalted ammo modes, trigger overrides are hand tables of `overrides/weapons/` (T20-T22, T29), none authored yet | until they exist, data `Spool` gives no `FireSpec.spool` (the engine schedules AUTO at the full rate, the Deth Machine Rifle rule of 06 §7.3) and exalted weapons keep their data magazine |
| T18-R14 | `math.huge` punch-through has no JSON form in a plain f64 field | written as `f64::MAX` ("unlimited"; display and multi-target only) |
| T18-R15 | 04 §2.6 (`co_ref = parent`: "for a weapon family row ... the pipeline recomputes ρ_co = B_listed(parent of this variant)/B_listed(a of this variant)") against 04 §2.14's column-note Decision ("the ratio is kept unchanged", naming the Braton family among its examples) | §2.14 is applied: every variant of a family row keeps the row's ρ_co. The data report lists each resolved row whose `B listed` differs from the data attack's total base (tolerance 0.5 or 1 %), and for a family row with `co_ref = parent` also the §2.6 per-variant ratio (rows 11, 14, 148: Zylok 0.6667 and Zylok Prime 0.7143 against 0.9021; Braton and Burston variants 1.0 against 0.9459 and 0.2364). **Request**: reconcile §2.6 and §2.14 |
| T18-R16 | 06 §4.3 hand list "returning projectiles" (speargun throws; Cedo glaive) and §6.4's T_ret = 5 s for the Cedo glaive; the model has no override field for T_ret (`AttackFireOverride` has none; CONTRACTS.md "T08a" data conventions put it in `Attack.reload_override`) | the roles are data in T18's `overrides/attacks/`: `returning` + `speargun_throw` on the seven speargun throws (Ferrox, Tenet Ferrox, Javlok, Scourge, Scourge Prime, Afentis, Afentis Prime; their T_ret is the data `Reload`), `returning` on the Cedo and Cedo Prime glaive. The 5 s is the constant `derive::weapons::CEDO_GLAIVE_RETURN`, written into `reload_override` of a `returning` attack that is not a speargun throw and has no data `Reload` (no weapon path in code). **Request**: an `AttackFireOverride` field for T_ret would let T20 own the value in `overrides/weapons/primary/cedo*.toml` |

Reproducibility: `created_at` is the newest input timestamp of the lock, `curated_rev` a SHA-256 of the curated TOML
files, `data_version` `<PePin::label()>+<8 hex of SHA-256(lock, curated_rev, spec_rev)>` (T05-R1), so two
`build --offline` runs write identical files.

### Review fixes (2026-12-02, independent review of T18)

- 07 E-7.40 rule 1: `heavy_def` keeps a unique or stance-defined heavy's `Ranged` entries as strikes with
  `HeavyStrike.spawns` = the bundle index of the data attack of the weapon's table 9-C row for that heavy
  (`heavy::heavy_spawn`: first row with trigger `heavy` h or every heavy, by bundle order; the synthesized `Heavy Waves`
  attack for a wave row); an entry without a row deals no damage and writes one warning per heavy (07 §9.7, OQ-727).
  Edun, Syam and Argo & Vel now have a `HeavyDef` (Edun's one-attack heavy spawns Polearm Throw for h = 1 and 2), Tenet
  Agendus heavy 1 spawns Energy Disk, and the Ranged entries of Arum Spinosa, Quassus, Caustacyst, Zenistar spawn their
  rows at their strike time. Quassus Prime's daggers stay unmapped (reported): the wiki record's InternalName
  `…/TnBrokenFrameWarfan/TnBrokenFramePrimeWarfanWeapon` is not the Public Export path of the 9-C row
  (`…/PrimeQuassus/PrimeQuassusWeapon`), a join gap listed as unmatched. `add_melee` checks every spawn against the resolved `MeleeData.triggers` and that
  `HeavyDef.attack` equals the number of data attacks (build errors; no `debug_assert`). Tests:
  `spec_vectors_07::rule_1_ranged_entries_spawn_their_9c_attacks`, and the `full_cache` test asserts that every
  weapon with a 9-C heavy row (gunblades excepted, 07 §9.5) has a `HeavyDef` whose spawns name its rows.
- Primary Compression (T18-R1): `derive::compression`, `overrides/attacks/compression/primary_compression.toml`
  (a T18 file under its own `overrides/attacks/` directory; the `overrides/attacks/<weapon>.toml` reader skips the
  subdirectory), test `derive::compression::tests::rows_set_effectiveness_and_mode`.
- 04 §2.14 column notes: `co::assign_co` writes one warning per resolved row, weapon and attack whose `B listed`
  differs from the data total base, with the §2.6 family ratio where it differs (T18-R15).
- pipeline.md §5.1 "faction damage-type table": `derive::rules::check_faction_table` compares the wiki
  `DamageTypes/data` `Health` entries with `Introduced` ≥ 31.5 (05 §5.1) cell by cell with the ingested 05 §5.1 table;
  a difference is a build error unless `rules/factions.toml` lists the 05 value under the faction's `exceptions`; a wiki
  entry without a 05 row (`Indifferent Facade`) or a 05 row without a wiki entry is a warning. Test
  `derive::rules::faction_table_tests`.
- `report::UnmatchedReason::OutOfScope` (new variant; the enum is `#[non_exhaustive]` for T18): wiki weapons the bundle
  does not place (overview §1.3; `derive::weapons::placement_of`) and items outside the item catalogue;
  `UnmatchedReason::InnateUpgrade` for records of `Mods/data.DefaultUpgrades` (T05-R4). `Unexplained` now lists only
  join gaps (wiki records with a DE path the Public Export lacks, WFCD records without a PE partner, enemy rows).
- Returning projectiles in data (T18-R16): `overrides/attacks/{ferrox,tenet_ferrox,javlok,scourge,scourge_prime,
  afentis,afentis_prime,cedo,cedo_prime}.toml`; the weapon-path table `RETURNING_HAND_TABLE` is gone.
- `frames::derive_frames` takes the report: a `rules/helminth.toml` host whose frame or ability item is not in the
  bundle is a warning (the nine host buffs are `wfd:buff/*` items of the buff curation; until it lands no frame has
  `helminth_host`). Duplicate frame records dropped by the join are reported as conflicts.
- `GeneratedJson::write` removes only stale files of the generated layout (`emit::GENERATED_TOP_FILES`, `*.json`
  directly under `emit::GENERATED_DIRS`); test `emit::tests::write_removes_only_stale_generated_files`.
- Not changed (kept as requests): T18-R4 (join minimums) and T18-R12 (E-7.1 snap tolerance 1e-5 on the
  6-significant-digit Public Export rate) await the manager's ruling.

### Checks

`cargo run -p wfd-datagen -- fetch --from-lock` (17 downloads, 26 MB); `build --offline --out target/gen1`, `--out
target/gen2`, `diff -r target/gen1 target/gen2 && diff -r target/gen1 data/generated` (identical);
`spec-tables --check`; `cargo test -p wfd-datagen` (spec-table snapshots, anchors of 00 §3.8, stable-key property test,
diff snapshot, TV-07-10, TV-07-12); `cargo test -p wfd-datagen -- --ignored full_cache` (join thresholds,
reproducible build, every melee weapon resolves a Neutral table except the spec's exceptions, all 1,200 kitgun combos
reproduced on damage and fire rate); `WFD_DATA_DIR=data/generated cargo test -p wfd-data`.

Measured on the pinned inputs (index-20261028T171419Z, WFCD v1.1276.51): 703 weapons (2,010 attacks), 1,366 items,
19 sets, 95 stances, 145 combo tables, 12 kitgun chambers, 11 zaw strikes, 119 frames, 1,020 enemies, 3,282 stable
keys (1 retired: Enkaus, T18-R8). Joins (the minimums of `data/validation/base.toml`): WFCD weapons → PE 668/668, wiki weapons → PE 711/743, wiki
mods → PE 1,438/1,530, wiki warframes → PE 119/119. Report: 273 warnings, 207 corrections, 529 unmatched records (after the review fixes; 183 attacks carry a Primary Compression value).
`data/generated/` 13 MB of canonical JSON; the encoded bundle (postcard + zstd) 745,540 bytes; `cargo bench -p
wfd-data --bench load -- --quick` 14.7 ms (target < 100 ms, pipeline.md §8.2).

## 2026-12-02 · Manager · Rulings on T18

Input: the T18 section above (its table "Decisions where the documents leave room", rows T18-R1 … R16, "Review fixes"
and the items it left). Licence: the user has not answered Q-U1; `data/generated/` is committed under the AD-11 interim
rule (this private repository, `data/generated/LICENSE`, `data/NOTICE.md`, nothing published).

1. **Provisional choices accepted**: R1 (`W:Primary_Compression` imported as a curated transcription with the page's
   line numbers; its conditional second values, Mausolon, Quanta's player-shot cube, Simulor and Sporothrix, and
   Trumna's alt-fire are known gaps for T20 and T40), R2, R3 (English names are the wiki `Name`; pipeline.md §5.1
   amended by the manager), R5, R7, R8, R10, R11, R13, R14. R6 (Toxin Cloud's per-parent CO, 04 §2.14 rows 27-28) is a
   known gap: a per-parent CO needs a model field; T40 decides whether it matters.
2. **R4 (join thresholds)**: the minimums measured on the pinned inputs are the thresholds (WFCD weapons → PE 668/668,
   wiki weapons → PE 711/743, wiki mods → PE 1,438/1,530, frames 119/119). `data/validation/base.toml` is their source
   of truth; a lock update re-measures them and may only raise a minimum (a lower count is a join regression to
   explain in `REPORT.md`). testing.md §4 and pipeline.md §5.1 amended by the manager.
3. **R9 (enemy slugs)**: accepted: `wfd:enemy/<sub-module>/<slug of the wiki key>` (the 05 §4.1 id; Name slugs clash
   10 times, keys never). domain-model.md §2 amended by the manager.
4. **R12 (E-7.1 tolerance)** and **R15 (04 §2.6 against §2.14, family-row CO ratios)**: spec round (07 E-7.1 states the
   1e-5 tolerance for Public Export rates stored to 6 significant digits; 04 decides between the per-variant
   recomputation of §2.6 and the kept ratio of §2.14 on the evidence). Until the round, the pipeline keeps its current
   behaviour (§2.14 applied; 1e-5).
5. **R16 (T_ret)**: T19 adds the override field for a returning projectile's return time to `AttackFireOverride`
   (model change with the generated TypeScript and schema; its CONTRACTS.md entry names it) and the pipeline reads it;
   T20 authors the Cedo and Cedo Prime glaive's 5 s in `overrides/weapons/primary/`, after which T19 or T20 removes
   `derive::weapons::CEDO_GLAIVE_RETURN` (an edit of T18's file through the CONTRACTS.md entry).
6. **Items T18 left**: Quassus Prime's heavy daggers (the 9-C row names a Public Export path the wiki record does not
   carry) → T22 (an alias or the corrected path, through a CONTRACTS.md edit of T03c's file); the Helminth host
   abilities (`wfd:buff/*`, nine warnings) → T25; the compression radius of a direct impact attack (engine,
   `compile/build.rs` reads the attack's own radius; TV-04-15 expects its radial child's) → T15a, as an edit of T06's
   file through its CONTRACTS.md entry.
7. **Edits in other owners' files** approved after the fact: T01a's `wfd-model/src/{weapon,curated}.rs` and
   `tests/documents.rs`, T01b's `message/data.rs`, T08a's `resolve/firing.rs` and `schedule/ranged.rs` test literals,
   T08b's `compile/melee.rs` (as listed in the T18 section). The owners keep their ownership.

---

## 2026-12-02 · T30 · Frontend loadout

T30 adds the loadout and share features (`frontend/src/features/{loadout,share}/**`, `frontend/src/i18n/en/
{loadout,share}.json`), the parity specs PAR-01, PAR-03, PAR-05 … PAR-16 and PAR-30 … PAR-32 (`frontend/e2e/parity/`)
and `frontend/e2e/keyboard.spec.ts`. No Rust type, generated file, message key or document changed. Frontend checks:
`npm --prefix frontend run lint`, `typecheck`, `test -- --run` and the T30 acceptance specs (both themes, against MSW)
pass; PAR-05 skips while the results feature is not registered (T30-R1).

### Interfaces (for T31, T35, T38)

- Registry modules (CONTRACTS.md T12 "Feature registry"): `loadout/LoadoutPane.tsx` (`LoadoutPane`),
  `share/ShareDialog.tsx`, `share/ImportDialog.tsx` (`DialogSlotProps`). The import dialog also shows and dismisses the
  shell's `bootDecode` report.
- Store use: `setWeapon(key, keep)` with `keep` from `loadout/weaponSwitch.ts` `legalKeep(doc, weapon)` (one
  `/api/candidates` request per occupied weapon slot against the document with the new weapon; warframe slots always
  stay; a riven stays when its class is the new weapon's riven class, 09 E-9.50, and it has no `family` or the weapon
  does not change, E-9.51 and T30-R8); the dropped items go to an undoable toast (`loadout/Toast.tsx`, local to the
  pane), whose Undo is offered only while the switch is still the last change (store `revision`). Only the latest
  weapon pick applies (`usePickWeapon` aborts the previous pick's candidate requests and re-asks when the document
  changed meanwhile). Every other edit is a named store action or `edit(label, recipe)`
  (warframe flags, clearing the frame identity: one undo step each).
- Controls of the loadout for custom toggles (spec 00 §6.1; the generic OptionsPanel does not render `custom` controls):
  T-24 and T-25 (`VariantControls`), T-30 (`MeleePlanSelect` under the stance: `toggles.melee_plan` with the 07 §8.1
  parameters), T-35 (`CapacityModeSelect` and `FormaTypes` in "Polarities and capacity"). T-38 (zoom, group `weapon`)
  is left to the target feature (frontend.md §4 OptionsPanel).
- Warframe polarities and capacity: `FramePanel` edits `build.warframe.polarities` (one select per frame slot, as the
  weapon's `PolarityEditor`), the frame grid shows the after-Forma polarity first, and with `frame_complete` on it
  renders `CalcReport.capacity.warframe` (`FrameCapacityBar`, E-9.17/E-9.18).
- Riven roles: `loadout/model.ts` `rivenRole(trait, v)` = sgn(v/b) and `rivenLayout(traits)` (09 E-9.54: 2 or 3
  positives, at most one negative, v = 0 has no role) drive the editor's layout check, its Save button and the card's
  "negative" badge (T30-R7). Riven polarity choices are Madurai, Naramon, Vazarin or unknown (09 §12.2).
- Share: the dialog takes the code of the EV report only when that report is the settled report of the current
  document (not `keepPreviousData` placeholder data); otherwise it encodes the current document through
  `/api/build/encode` (AD-18).
- Mocks: `src/mocks/extra/T30.ts` exports `weaponDetailT30`, `candidatesT30`, `withLoadoutReport` and `handlers`. It
  overrides `GET /api/catalog` (faction `weakness` and enemy `damage_faction`, T30-R2), `GET /api/weapons/:key` (the fixture's Incarnon tiers,
  stance and combos, kitgun/zaw parts, progenitor and melee views), `GET /api/items/:key` (Sentient Incision's
  `target_weakness` effect), `POST /api/candidates` (slot-aware, blocked reasons) and `POST /api/calc` (adds synthetic
  `capacity`, `capacity.warframe` for a complete frame, and `riven` ranges with roles by `rivenRole` to the base
  placeholder report). **T31**: a T31 calc override would shadow this one
  (extras are tried in file-name order, first match answers); compose `withLoadoutReport(report, req)` into it, or
  return nothing from its resolver so the request falls through to this one. All of it is synthetic, never engine
  output.
- e2e helpers: `frontend/e2e/parity/_loadout.ts` (T30): `openBuild(page, doc)` opens a document through the running
  target's `/api/build/encode` (so the specs run unchanged against the server, T38), `urlDoc`/`expectUrlDoc` read the
  document back from the URL code through `/api/build/decode`, plus fixture keys and grid helpers. Other parity specs
  may import it.

### Edits outside the Owns line

- `frontend/e2e/shell.spec.ts` (T12, request T30-R10): the narrow-layout test asserted the loadout placeholder text
  ("Weapon, mods, arcanes and warframe will appear here."), which the real pane replaces; it now asserts that the
  Loadout tab panel holds the weapon picker (a combobox named "Weapon"), which only the real pane has. T31 will meet
  the same kind of assertion for the Target tab.
- `frontend/src/mocks/extra/T30.ts`: the extension point T12 defined for feature tasks.
- `frontend/e2e/keyboard.spec.ts`: named in the T30 acceptance but not in work-breakdown.md §8 (request T30-R4).

### Requests to the manager (work-breakdown.md §2.4; provisional choice applied)

| # | Conflict or gap | Source | Provisional choice |
|---|---|---|---|
| T30-R1 | PAR-05 (weapon info panel) is T30's by §8, but its component `WeaponStatsPanel` is in `features/results` (frontend.md §4, T31) | work-breakdown.md §8, T31 Provides | **Binding interface for T31**: `WeaponStatsPanel` is a `region` whose accessible name matches /weapon stats/i ("Weapon stats"). `PAR-05-weapon-info.spec.ts` skips only while the shell's results placeholder ("Damage results will appear here.") shows, i.e. while no results feature is registered; once one is, a missing panel fails the spec (no silent skip). It then checks that the panel changes when a mod is added. Alternative: the manager moves PAR-05 to T31 |
| T30-R2 | PAR-11 needs the weakness element of the target (01 Table 4.10-A), keyed on 05's `damage_faction` (`FactionDamageOverride`, else the affiliation), not the affiliation `faction`, plus the Overguard row (Sentient Incision: COR on an Overguard layer). The API has neither the weakness (`FactionSummary { slug, name }`; `rules/factions.toml` has a `weakness` column) nor the damage faction (`EnemySummary.faction` is the affiliation) | frontend.md §6 row 11, 01 §4.10.4, EC-01-39, TV-01-27 | the tile reads an optional `weakness` on the catalogue's factions (`FactionWithWeakness`) and an optional `damage_faction` on its enemies (`EnemyWithDamageFaction`, `loadout/useLoadout.ts`); without `damage_faction` it falls back to the affiliation and labels the element "by affiliation, the damage faction may differ"; without a weakness it says "none known". Overguard presence is read from the report's enemy panel (`enemy.pools.OG > 0`, engine-resolved) and adds "Corrosive on Overguard". The mock supplies both fields. Proposed additive DTO changes: `FactionSummary.weakness?: DamageType` and `EnemySummary.damage_faction?: string` (slug; T01b's DTOs, filled by `wfd-data` `catalog.rs`, T04's successor); or, instead, an engine-resolved `target_weakness` element per layer in the report |
| T30-R3 | Data label keys the catalogue lacks: `riven.trait.<id>`, `param.<key>`, `stat.<key>` (CONTRACTS.md T04 "Label keys the frontend catalogue does not have yet": T35 adds them) | frontend.md §8 | rendered through `useDynamicT` with a readable fallback from the id (`loadout/names.ts` `humanize`); choice values that are damage types use the `damage.<T>.label` messages |
| T30-R4 | Owner of `frontend/e2e/keyboard.spec.ts` | work-breakdown.md T30 acceptance; §8 lists `e2e/{a11y,visual,pseudo-locale,share,import}.spec.ts` for T38 but not `keyboard` | created by T30 (loadout keyboard editing); add it to §8 under T30, or to T38 with the loadout cases kept |
| T30-R5 | The T12 `ComboBox` primitive with a controlled `inputValue` and caller-filtered `items` reopens its list on Escape: react-stately resolves the reverted text from `items`, which no longer holds the selected item | frontend.md §6 row 1 (Escape) | `WeaponPicker` uses React Aria's `ComboBox` directly: all weapons of the chip filters stay in the collection, the fuzzy search orders them and filters through `defaultFilter`. Proposed for T12/T38: the primitive takes a `defaultFilter` instead of a pre-filtered list |
| T30-R6 | Mod grid columns | frontend.md §3 (420 px pane), §10 tiles | two columns of tiles (name, polarity, drain, rank pips, set and curation badges, drag handle, menu, info) instead of four, which left about 60 px per name; Ctrl+Arrow moves by the visual grid (`GRID_COLUMNS` = 2) |
| T30-R7 | Riven trait role needs the sign of the coefficient b (09 E-9.54 sgn(v/b); b < 0 for Weapon Recoil, Ammo Efficiency and Chance to Gain Combo Count, `data/curated/rules/riven_traits.toml`); `RivenTraitSchema` has no coefficient sign | 09 E-9.54, 04 E-4.18 | the client keeps the three ids with b < 0 (`NEGATIVE_COEFF_TRAITS`, `loadout/model.ts`, sourced to E-9.54). Proposed additive change: `RivenTraitSchema.negated?: boolean` (true iff b < 0), filled from `riven_traits.toml` |
| T30-R8 | A weapon switch must drop a riven whose family is not the new weapon's (09 E-9.51 `riv.family = riv_family(W)`); the catalogue has no weapon riven family | 09 E-9.51, frontend.md §5 | `legalKeep` keeps a riven without `family` (bound to the weapon it sits on) and drops one with a `family` whenever the weapon changes (listed in the undoable toast). Proposed additive change: `WeaponSummary.riven_family?: string` (`riv_family(W)` normalised), so a family-bound riven survives a switch within its family |
| T30-R9 | The stance slot's innate polarity: `Weapon.stance_polarity` exists in the model (`crates/wfd-model/src/weapon.rs`, used by the capacity DP) but not in `WeaponDetail` | 09 §6.1, frontend.md §4 PolarityEditor | the stance slot's "innate" option reads "Innate (not known)" instead of a polarity. Proposed additive change: `WeaponDetail.stance_polarity?: Polarity` |
| T30-R10 | `frontend/e2e/shell.spec.ts` is T12's; its narrow-layout assertion named the loadout placeholder text that T30 replaces | work-breakdown.md §8 | edited by T30 (see "Edits outside the Owns line"); T12/T38 to accept the edit |

---

## 2026-12-02 · T31 · Frontend target and results

T31 adds `frontend/src/features/{target,results}/**`, `frontend/src/i18n/en/{target,results}.json`, the parity specs
`frontend/e2e/parity/PAR-{02,04,17..29}-*.spec.ts`, and three files outside that Owns line (listed below). No Rust
type, generated file, shell or foundation file changed; no dependency added.

### Components (frontend.md §4; registered by file name, features/registry.ts)

- `target/TargetPane.tsx` (`TargetPane`): `EnemyPicker` (React Aria ComboBox with faction sections; matches name or
  faction, every word, case and accents ignored; picking applies `EnemyDetail.spawn_level ?? base_level`,
  `defaults.steel_path`, `defaults.eximus`, `defaults.mission` in one undoable edit, never forced: M-7), `EnemyPanel`
  (= `EnemyInputs` level / party / Steel Path / Eximus / Eximus kind / mission / context overguard / shields weapons
  cannot damage, `MoreEnemyOptions` and `EnemyReadout`, below), `OptionsPanel` (below), `BuffsPanel`
  (`ScenarioSchema.buffs` by group, `ParamView` controls, the caster choice, below), `ConditionsControl` (T-02 mode +
  per-effect overrides of `CalcReport.conditions`; an uptime override edits u_e and the optional stack count m_e,
  empty = the maximum; overrides of effects the report no longer lists are listed with a remove button),
  `CustomStatsDialog` (T-26, grouped by a client table keyed by the custom-stat id, unknown ids under "other"; a stat
  with `toggle = "T-11"` edits `toggles.ability_combo`, M-18; "Reset all" clears both), `CombineAttacksDialog` (T-22:
  `null` = profile default, or a list of `WeaponDetail.groups` indices), `SimulationPanel` (T-01 window 1-60 s, a
  "long windows" switch up to 600 s; TTK horizon; T-29 runs and seed auto/fixed; re-roll = `reroll()`; auto-MC).
- `OptionsPanel` renders every toggle except groups `buffs`, `conditions`, `evaluation`, `enemy`, `build`,
  `optimizer`, `custom`, the id T-28 and fields `buffs*`, `build.*`, `opt.*` (each has its own component). Generic
  kinds go through T12's `SchemaControl`; a `select` with a `null` default (T-34) gets a switch plus the choice;
  `custom` toggles of this pane have components in `target/customControls.tsx`: T-05 `CoStatusCountControl`, T-30
  `MeleePlanControl` (plan from the descriptor's options, parameters from `ScenarioSchema.melee_plans`; exported with
  `planId`, `planParams`, `makePlan` for **T30**'s `MeleePlanSelect`, which may reuse it instead of a second editor),
  T-33 `StrengthModeControl` (advanced), T-38 `ZoomControl` (aiming; zoom level only when `WeaponDetail.zoom` is not
  empty), T-41 `PelletHitControl` (attacks with multishot > 1), T-43 `ExternalStatusesControl`. Other `custom`
  toggles render nothing here. T-09 on an explicit heavy attack (role `heavy`/`heavy_slam` or `is_heavy`) shows an
  "Always a heavy attack" note with the reason (row 4) above the normal T-09 control, which keeps the document's value
  and stays editable: its start multiplier sets c(0) of every heavy attack, explicit ones included (07 E-7.31). T-38's
  zoom select labels `zoom_level = null` "Default (…)" after the T-02 mode (highest level under `all_max`, none under
  `none`, 04 D-406; `simulated` has no stated default, so the label says "set by the conditions mode"); the model has
  no explicit "no zoom while aiming", and the help text points to aiming off (`toggles.aiming = false`). "Show
  advanced options" is `ui.panels["target.advanced"]`.
- Enemy inputs (00 §6.1 T-23, 05): party size shows for `party_scaled` enemies and for every enemy under the
  mission modifiers that read it (`empowered`, `archon_hunt`, `icebind`; 05 E-5.4, §7.5), range 1..4, 1..6 under
  `icebind`; leaving `icebind` (and picking an enemy) clamps it back, with the squad-aura counts (≤ party − 1).
  `context_overguard` shows only when `EnemyDetail.overguard_context` is set (M-7); `shield_removed_externally`
  (default on) for the flags `shield_weapon_immune` / `shield_displayed_type`, `pt_shield_type` for
  `shield_displayed_type` (05 E-5.26); picking an enemy resets these three. `MoreEnemyOptions` (collapsed,
  `ui.panels["target.enemyOptions"]`, open while any of its options differs from the default): `armor_hydroid`,
  `squad_cp` and `squad_shield_disruption` (count, Coaction Drift ≤ count), `shield_strips` (a list of final
  fractions), `flat_strip_rate`, `aura_guardian`, `aura_prosecutor` (count per element HEA/COL/ELE/TOX); the party
  field is here when the enemy does not scale with it (it bounds the squad auras). Every optional field is omitted at
  its default.
- `EnemyReadout`: the T-28 block shows when the enemy has DR that T-28 governs (`special_dr`, innate DR ≠ 0,
  `status_dr` ≠ 0) or while `unique_dr` is off (so it can always be switched back on); with T-28 off the innate and
  status DR rows read "(ignored: unique damage reduction is off)". Part DR is not in `EnemyDetail` /
  `BodyPartView`, so an enemy with part DR only shows the block only while T-28 is off (T31-R9).
- Buffs (T-37, T-33): a buff offers self/ally when it is T-13 Roar (its values are final, `strength_scaled` false,
  default ally: the caster feeds 09 E-9.32), has `default_caster = ally`, or is Strength- or Duration-scaled; T-14,
  T-15, T-16 are always self-cast (no choice). The ally's Strength field shows for Strength-scaled buffs, the ally's
  Duration (`Caster.ally.duration`) for Duration-scaled buffs; choosing the schema default with no number omits
  `caster`.
- `results/ResultsPane.tsx` (`ResultsPane`): `BaselineBar`, `HeadlineCards` (window DPS EV + `McRangeStrip`, burst,
  sustained, TTK of the layered view with the MC kill probability; Δ against the baseline), layer `Tabs` of the views
  present in the report (help text of `ScenarioSchema.views`; focus mode `ui.panels["results.focus"]`; cards or table
  `ui.panels["results.table"]`), one `AttackCard` per attack and per group (`ParityColumns` from `ViewMc.parity`; on
  the layered view `TtkColumns` instead: EV T_EV with its band, MC kill probability and median, groups included,
  08 E-8.20, E-8.21, E-8.23; role badges, sparkline, EV-MC deviation badge from the `ev.mc_deviation` warning whose
  `attack` arg is the attack's name or slug, or `group` arg the group's label or index, and `view` arg the view),
  `AttackTable` (same columns, the headline selection on the name, a "Timeline" action per row), the charts of
  `results/charts.tsx` (`DpsOverTimeChart`, `BreakdownChart` with source ids shown through `results.source.*`,
  `StatusUptimeChart`, `CritTierChart`, each in `ChartTableToggle`, mode in `ui.chartModes`), `WeaponStatsPanel` (a
  region named by its heading "Weapon stats": T30-R1), `ViolationsList`, `WarningsList` (the EV report's warnings
  plus the MC report's `ev.mc_deviation` warnings, once each), `AssumptionsList` (`results/ReportLists.tsx`), the
  lazy `HitTimelineDialog` and the Explain drawer.
- `HitTimelineDialog` (08 §8.9): the seed is the fixed `eval.seed`, else the last MC report's seed, else (no MC
  report: automatic simulation off) a seed drawn with `api/seed.ts` `drawSeed`, shown as "new seed … (no simulation
  result yet)" (API-1); a run-index field (0 … runs − 1, default 0) sets `TimelineRequest.run` (sent only when not
  0). Per hit, on the cards and as table columns: crit tier and factor c_k, effective armor and armor DR, stance and
  heavy-combo multipliers, extra hits by kind (`results.extra.<kind>` for `xata`, `toxic_lash`, `toxic_lash_tick`,
  `flat_per_status`; effect keys shortened), statuses applied, `statuses_added` (Primary Debilitate) marked
  separately, the one-tick value per DoT proc (`tick_values`), and the stacks labelled "before the hit (game order)"
  (CD-04). Absent optional fields show "–" in the table and nothing on the card.
- Explain: `results/ExplainDrawer.tsx` keeps the open probe in a small zustand store (`useExplainStore`) so a button
  in either pane can open it; `ExplainHost scope="results" | "target"` is mounted by each pane (works when only one
  pane is mounted, phone layout). Probe paths follow engine.md §11.2 (`results/select.ts` `probes`).

### Files outside the Owns line (requests to the manager, work-breakdown.md §2.2)

| File | Why | Proposed owner |
|---|---|---|
| `frontend/src/mocks/extra/T31.ts`, `T31.toggles.json` | CONTRACTS.md T12 "Feature tasks add handlers in `src/mocks/extra/<task>.ts`". They override `/api/schema` (the 43 descriptors of `data/curated/rules/toggles.toml`, snapshot command in the file header; `melee_plans` as `wfd-data` `catalog.rs` builds them), `/api/weapons/:key` (attack groups parent + children; two zoom levels on sniper rifles), `/api/enemies/:key` (Hemocyte's attenuation note), `/api/calc` (every present layer view plus "layered" with TTK, groups, MC parity, conditions of installed mods, draft warnings, touched rows, a scaled enemy panel, a weapon panel whose per-type damage follows the number of filled slots), `/api/timeline` (422 without a seed under "auto", like API-1; the optional per-hit fields of 08 §8.9; `run` changes the draws) and `/api/explain`. Synthetic numbers only. Extras win over the base mocks for every feature, so T30's and T35's mock runs see this schema too; the merge with T30's extras needs the recipe of T31-R11. | T31 (this entry) |
| `frontend/e2e/parity/t31-helpers.ts` | shared helpers of the T31 specs (mock share codes, `expectDoc`, `flip` for React Aria switches). `openBuild` opens `/?b=wfd1-mock-…`, which only the MSW target decodes: T34/T38 switch it to `/api/build/encode` for the server target. | T31 |
| `frontend/e2e/a11y.spec.ts` | the T31 acceptance names it ("plus `e2e/a11y.spec.ts` for its pages") while §8 gives it to T38; T31 created it with one `describe("target and results (T31)")` block: the chart table views, the combine-attacks and custom-stats dialogs, the hit timeline, "More enemy options", the Explain drawer from both panes, and the phone layout. Ruling requested (T31-R10). | T38 extends it |

### i18n (frontend.md §8)

- `en/target.json` holds, besides `target.*`, the `custom.<inspiration key>` labels the schema route names for the 27
  custom stats (`wfd-data` `catalog.rs`). **T30/T35** must not define `custom.*` again (a duplicate id fails
  `gen-i18n`). `plan.<id>.label|help` (melee plans) are not defined: the plan list uses `toggle.T-30.opt.<id>`;
  parameter labels are `target.plan.param.<key>[.<option>]`; buff parameter labels fall back to `target.param.<key>`.
- `target.pane.intro` contains "Enemy, options and simulation settings", which `e2e/shell.spec.ts` (T12) expects in
  the Target tab once the placeholder is gone.

### Requests to the manager (work-breakdown.md §2.4; provisional choice applied)

| # | Item | Provisional choice |
|---|---|---|
| T31-R1 | `CustomStatSchema` has no display group; frontend.md row 21 groups the dialog (damage, crit, status, weapon, melee, target). | Client table keyed by id, unknown ids under "other". Proposed: an optional `group` field (T01b/T34). |
| T31-R2 | `CalcReport.touched_rows` are bare ids; the Assumptions list (frontend.md §7) cannot show the decision's title. | Ids as chips. Proposed: a row-title message per register row (spec-sync output or `Meta`), T34/T41. |
| T31-R3 | `Explanation.formula`, `inputs[].label` and `contributions[].label` are `Message`s whose keys no `MessageKey` area defines yet. | The drawer shows the probe path when a label key has no message. T17 defines the keys (and their `en` messages). |
| T31-R4 | T-12 (sniper combo) has no `visible_if`; frontend.md row 20 shows it for sniper attacks only. | Rendered for every weapon, as the data says. Proposed: `visible_if = { weapon_class … }` or an attack role (T03b/T18). |
| T31-R5 | React Aria hides the page (`ariaHideOutside`) while a combobox popover is open; axe reports `aria-hidden-focus` (serious) for focusable elements outside. | PAR-17 runs axe with the list closed. T38 decides whether the axe fixture should skip that rule while a popover is open. |
| T31-R7 | T12's `Badge tone="accent"` (text `--accent` on `--surface-1`) fails WCAG AA contrast in the light theme (axe `color-contrast`, serious; the F-1 note says the light accent stays below 4.5:1 with any text colour). | Heavy-role badges use `tone="stat"`. T12/T38: drop or fix the accent badge tone in light. |
| T31-R8 | The root `.gitignore` line `target/` (cargo output, T01a) also matches `frontend/src/features/target/`, so files there are ignored. | T31 added them with `git add -f` (tracked files stay tracked); a new file in that folder needs `-f` too. Proposed: anchor the line as `/target/` (T01a). |
| T31-R9 | T-28 also turns off part DR (00 §6.1 T-28), but neither `EnemyDetail` nor `BodyPartView` carries part DR, so the target pane cannot tell that an enemy has it. | The T-28 block shows for `special_dr`, innate DR, status DR, and whenever T-28 is off. Proposed: a `dr` field on `BodyPartView` or a `has_part_dr` flag (T01b/T34). |
| T31-R10 | Files outside the Owns line: `e2e/a11y.spec.ts` (T38's by §8, named by T31's acceptance), `e2e/parity/t31-helpers.ts` (not `PAR-nn-*`), `src/mocks/extra/T31.ts` + `T31.toggles.json` (the T12 extras convention). | Kept as listed above; the manager rules on ownership. |
| T31-R11 | Mock merge with T30 (checked 2026-12-02 on a scratch merge of `wip/T31` and `wip/T30` 6bb211c; only CONTRACTS.md conflicts). Extras run in file-name order, so T30.ts's `/api/weapons/:key` and `/api/calc` shadow T31.ts's: a plain merge fails PAR-02, 19, 22, 23, 27, 28 (T31) and PAR-05 (T30). | Merge recipe, verified (all 35 parity specs of T30 + T31 pass, dark): in `T31.ts` import `weaponDetailT30` and `withLoadoutReport` from `./T30`, build `mockWeapon` on `weaponDetailT30(key)` instead of `weaponDetail(key)`, answer `/api/calc` with `withLoadoutReport(mockCalc(req), req)`, and delete T30.ts's `/api/weapons/:key` and `/api/calc` handlers. T35 not checked (no branch yet). Alternative: T12 adds a decorator chain to `mocks/handlers.ts`. |
| T31-R6 | The live server target: the parity specs open builds with mock codes. | T34/T38 switch `openBuild` to real codes; the assertions do not depend on mock numbers except `PAR-19` (pools follow the level) and `PAR-29` (reload after 35 rounds, Heat episodes on Furis). |

### Checks

`npm --prefix frontend run lint`, `run typecheck`, `test -- --run`; `npx --prefix frontend playwright test
e2e/parity/PAR-02 e2e/parity/PAR-04 e2e/parity/PAR-17 … e2e/parity/PAR-29 e2e/a11y.spec.ts e2e/shell.spec.ts
--trace off` (MSW target, dark and light); `npm --prefix frontend run build`.

---

## 2026-12-02 · Manager · Rulings on T30 and T31

Input: the T30 and T31 sections above. Both merged (799a3de, 930d889) with the mock composition of T31-R11
(8d9a2bf); every parity spec of T30 and T31 passes against MSW, PAR-05 included.

1. **Approved after the fact**: T30-R10 (T30's edit of `frontend/e2e/shell.spec.ts`, T12's file) and T31-R10 (T31's
   `describe` block in `frontend/e2e/a11y.spec.ts`, which stays T38's file; `frontend/e2e/parity/t31-helpers.ts` and
   `frontend/src/mocks/extra/T31.ts` with `T31.toggles.json` are T31's). T30-R1 (the region named /weapon stats/i is a
   binding interface) is satisfied by T31's `WeaponStatsPanel` and stays binding. T31-R11 is applied; a later feature
   task that adds MSW extras composes on the T30/T31 helpers the same way (T35).
2. **Additive DTO fields to T34** (server integration fills the API from the engine and the bundle; each is optional,
   so the frontend's fallbacks stay valid until then): T30-R2 `FactionSummary.weakness` and `EnemySummary.damage_faction`
   (01 Table 4.10-A keyed on 05's `damage_faction`); T30-R7 `RivenTraitSchema.negated` (sign of b, 09 E-9.54); T30-R8
   `WeaponSummary.riven_family` (09 E-9.51); T30-R9 `WeaponDetail.stance_polarity` (from `Weapon.stance_polarity`);
   T31-R9 part damage reduction in `BodyPartView` (05 §4.3). T34 adds them with `cargo xtask gen-ts` and `gen-schema`
   and records them in its CONTRACTS.md entry; a value the bundle does not carry (a riven family, part DR) is requested
   from T19 or the curation batch that owns it.
3. **T31-R6** stays as written: T34/T38 switch the parity specs' `openBuild` to real codes for the server target.


---

## 2026-12-02 · T03d · Fixture round

The rest of T08b-2 (W1F-V2; CONTRACTS.md "2026-12-02 · Manager · Rulings on T13", ruling 9; open-items.md §7, the
three T08b-2 (rest) rows). Every data change is made by `data/fixtures/tools/history/t03d_2026_12_02.py` (run once on
the fixture of ccr-659c593d-av1db8 at 096ae78; its docstring holds the derivations). No interface changed: no
`wfd-model` type, crate API, DTO or JSON layout; `Rules.categories` gains two rows (bits 19 and 20, appended, so no
existing bit moves). `data_version` fixture-mini.7 → fixture-mini.8.

### Data (`data/fixtures/mini/`, T03's files)

- **PE drains (09 §5.2, EC-09-73: PE wins).** Source: `ExportUpgrades_en.json!00_iIR9VcbRzLg4-0-6Yn7IrA` of the fetch
  cache (sha256 df5c898b…ad2, Last-Modified 2026-10-22), byte-identical to
  `research/external/cache/public-export/manifests/ExportUpgrades_en.json`. `base_drain`: Point Strike 2 → 4, Vital
  Sense 2 → 4, Infected Clip 4 → 6, Barrel Diffusion 4 → 6, Split Chamber 4 → 10, Rupture 2 → 4, Rifle Aptitude 2 → 4
  (the fixture held `M:Mods.BaseDrain`). Each record's `sources` and its `SOURCES.md` row cite
  `pe:ExportUpgrades#<uniqueName>`; `manifest.json`'s `ExportUpgrades_en.json` source names that snapshot (index
  line, Last-Modified 2026-10-22T18:32:53Z, sha256) instead of the cache directory of 2026-11-23.
- **Beyond the seven (found by the same comparison).** Every fixture item (base and `extra/T10.json`) was compared with
  PE on `baseDrain`, `fusionLimit` and `polarity`; the one other difference is Charged Chamber's `fusionLimit` 3 where
  the fixture held `M:Mods.MaxRank` 5. EC-09-73 names it ("Reach and Charged Chamber maximum rank 5 vs 3"), and PE's
  levelStats (+10/+20/+30/+40 % Damage on first shot in Magazine) are E-9.13 with x_max 0.40 at R = 3, so `max_rank`
  is 3 (the effect's maximum 0.40 is unchanged; no test or scenario uses the mod below maximum rank). Included because
  the round's purpose is that the fixture's drains and ranks match PE; the manager may rule it out (it is one field).
- **Categories (09 §3.1, E-9.4 chain(W)).** New rows `Assault Rifle` (bit 19) and `Exalted Weapon` (bit 20), both
  named in `data/curated/rules/categories.toml`. Torid (`M:Weapons` Primary / Launcher) Primary → Primary, Rifle,
  Assault Rifle; Glory (Secondary / Exalted Weapon) none → Pistol, Exalted Weapon. The other Primary / Rifle weapons
  (Braton Prime, Kuva Karak, Gorgon, Amprex, Acceltra, Stahlta) gain Assault Rifle: the same chain row, which the
  fixture could not express without the row (T18's generated bundle gives every one of them the same three nodes).
  Each weapon cites the chain row in `provenance.sources` (group `categories`) and in its `SOURCES.md` row. Effect on
  legality: Rifle mods now fit Torid (they failed `compat.type`); Glory's slot type follows its Pistol node (E-9.4),
  so its mods are checked against that node and X-EXALT instead of fitting nothing. No fixture mod has the Assault
  Rifle or Exalted Weapon type, so no other weapon's legality changes.
- **Durations note** (`data/fixtures/README.md` "Contents"): the cached `Module:Stances/data` (the manifest's revision
  and the fetch cache's revision 2815256, both converted with `tools/stance_e70.py`; `check_combo_tables.py` reports
  every table equal) has no `Duration` for any stanceless Neutral or any heavy combo of the fixture's tables; only
  Blind Justice's Neutral, Forward, Block and Forward Block and every table's Slide carry one. A scenario that needs
  one adds a table with a Duration through its own extension pair.
- `README.md` "Tools" row and version; `SOURCES.md` rows and the `categories` line of "Rules".

### Braton scenario re-derived (`scenarios/braton_prime_lancer_l100_sp.json`, unchanged)

E-9.12 ξ(r) = baseDrain + r at maximum rank: Serration 14, Split Chamber 9 → 15, Point Strike 7 → 9, Vital Sense 7 → 9,
Infected Clip (N) 9 → 11, Stormbringer (N) 11, Primed Bane of Grineer 14, Speed Trigger 9: unpolarized U 80 → 92 on
capacity 60 (no innate polarity, Catalyst). A matching Forma saves ξ − ⌈ξ/2⌉ (E-9.14): 7, 7, 7, 5, 5, 4, 4, 4. E-9.19:
before 4 Forma (U 57); after 5 Forma save 31 < 32, six save 35: **6 Forma, U = 57**; Budget(5) leaves U = 61. Under the
default T-35 `any_forma` the scenario stays legal (no violation), so no existing assertion changed value.

### Tests (edits of other owners' files, as the T03d Owns line allows)

- `crates/wfd-model/tests/fixtures.rs` (T03): new `mod_drains_follow_the_public_export` (the eight PE values, the
  `pe:ExportUpgrades#` citation, Charged Chamber's x_max, always). The full comparison of every fixture item with the
  PE snapshot on drain, rank and polarity runs only when the cache file (`$WFD_EXTERNAL`, else `research/external`)
  has the cited sha256 (`PE_UPGRADES_SHA256`, checked by a small SHA-256 in the test file, FIPS examples in
  `sha256_hex_matches_the_fips_examples`, so `wfd-model`'s Cargo.toml is unchanged); absent or another snapshot, it
  prints why and skips, so `cargo test` does not depend on the unpinned PE cache (research/tools/README.md; §2.3).
- `crates/wfd-data/tests/legality.rs` (T04): new `braton_scenario_capacity_follows_the_pe_drains` (the drains, U 92,
  6 Forma and U 57, `cap.exceeded` under `current` 92 and `budget 5` 61, none under `budget 6` and `any_forma`; the
  derivation in its doc) and `weapon_categories_follow_the_compatibility_chain` (the 09 §3.1 chain of each of the 11
  fixture primary weapons by class, and Glory's; Serration fits Torid; Hornet Strike and Barrel Diffusion fit Glory
  (E-9.4 Pistol node, E-9.5 with X-EXALT: no tag conflict), Serration fails `compat.type` on Glory).
- `crates/wfd-data/tests/spec_vectors_09.rs` (T04): TV-09-07's setup no longer sets Torid's categories to the launcher
  chain; it asserts the fixture record carries it (stronger, same vector).
- `crates/wfd-server/tests/routes.rs` (T11): the six `"fixture-mini.7"` literals → `"fixture-mini.8"`.
- T10's `crates/wfd-buildcode/tests/**`: no change needed (codes carry stable keys, not drains or categories; all pass).

### Effect on the frontend mocks (T30/T34; not edited here)

`frontend/scripts/gen-mocks.mjs` copies each item's `base_drain` into the MSW digest, and T30's
`withLoadoutReport` (`frontend/src/mocks/extra/T30.ts`) synthesizes capacity as Σ(drain + rank) with `forma` 0 up to
capacity, 2 up to 1.5 × capacity, else `null` plus a `cap.exceeded` violation. The reference Braton build now sums to
92 > 90, so in mock mode it shows `cap.exceeded` and `forma: null`, while the server reports it legal with 6 Forma
under `any_forma` (E-9.19). No unit or e2e test reads that value: on fixture-mini.8 vitest 202 passed, typecheck and
lint are clean, and the Playwright parity suite on the mock target passed 35 of 35 (dark project; the full 90-test
run did not finish within 15 minutes on the shared machine, and the server target was not run). **T03d-3** (request to T30/T34): replace the 1.5 × heuristic, for example
by the E-9.14/E-9.19 savings (ξ − ⌈ξ/2⌉ per slot, greedy, which is exact without innate polarities), or keep the
heuristic and accept that the mock differs from the server on heavy builds.

Checks: `cargo test -p wfd-model --test fixtures` (22 passed; the full PE comparison ran with `WFD_EXTERNAL` on the
cited snapshot and was skipped, with its message, on a copy changed by one byte);
`cargo test -p wfd-data -p wfd-buildcode -p wfd-server -p wfd-engine`; the §2.3 list (fmt, clippy, `cargo test
--workspace`, `cargo xtask spec-sync --check`).

### Seen, not changed (requests to the manager, work-breakdown.md §2.4)

- **T03d-1.** Other fixture categories differ from 09 §3.1 and from T18's generated bundle: the Telos Boltace holds
  Melee only (chain: Melee, Tonfas); the Furis and the Catchmoon carry a `Secondary` node that no chain row names
  (generated: Pistol only). Outside this round's list; proposed for the next fixture round with a check of the tests
  that read them.
- **T03d-2** (resolved in this round after review). `manifest.json` cited `ExportUpgrades_en.json` as
  "research/external/cache/public-export (2026-11-23)"; it now names the snapshot this round compared (see Data). The
  `ExportWeapons_en.json` and `ExportWarframes_en.json` sources keep the old form (this round took nothing from them).
- **T03d-3.** The frontend mock capacity heuristic (see "Effect on the frontend mocks").
- open-items.md §7: the three T08b-2 (rest) rows are done by this entry (the manager's file; not edited here).

---

## 2026-12-02 · T13b · Gated element outcomes (01 E-1.14; T06 request 1)

Implements work-breakdown.md T13b (CONTRACTS.md "2026-12-02 · Manager · Rulings on T13", ruling 8): a combining element
value gated by a dynamic condition no longer fails L2 with `UnsupportedMechanic`; L2 carries it at its position and L3
recombines the elements with `elements::combine` for every gate assignment. Affected tasks: T15a (`ev::gates` splits the
element gates named in `ResolvedAttack.gates` like any other gate; `GateSet.elem_mixed` / `elem_approx` below), T16 (MC
needs the exact live state, E-1.14 "no averaging": it recombines `ElemOutcome.gated` itself with
`ElemOutcome::recombine` from the live condition states; `GateAssign::Fixed` expresses only the first
`MAX_SPLIT_GATES` gates of `GateSet.ids` and mixes the rest, so it is not the MC path), T17 (traces may show
`ElemOutcome.gated`), T32 (the `ElementSolver` and `BuildSum` ignore gated entries: they exist only under `simulated`,
so under `all_max` and `none`, the optimizer's modes, there are none, user uptime overrides included), T14 and other
consumers of `ResolvedAttack.compose` (per-strike and per-layer recomposition: not valid when `gates.elem_mixed` is
set), T17v (TV-01-28 (c)), T41 (engine.md §3, §4, §7.4 and domain-model.md §12.2, §13, §18 do not describe the new
fields yet).

### Additions (backward compatible unless marked)

| Item | Where | Why |
|---|---|---|
| `ElemOutcome.entries: SmallVec<[OrderedElem; 8]>`, `ElemOutcome.gated: SmallVec<[GatedElem; 1]>`, `elements::GatedElem { conds: SmallVec<[u16; 2]>, elem: OrderedElem, dot_scaling: bool }`, `ElemOutcome::recombine(active)` | `elements.rs` (T06's) | T13's proposal (its entry, "Not done"): L3 needs the positioned constant entries (the innate group's members included) and the gated ones to recombine per gate. `sums`, `combined`, `elem_dot` stay the outcome with every gate off. Deviation from the proposal's `(u16, OrderedElem)`: a list of condition ids (a value gated by a conjunction, e.g. a stack count and a target filter) and the entry's `dot_scaling` (E-1.15: an active gated entry adds to `elem_dot`). **New fields of a public struct**: the one literal outside `elements.rs` (`stage_registry.rs`) already ends in `..Default::default()` |
| `SparseContrib.gated_elements: Vec<ElemGated>`, `stats::ElemGated { entry: ElemEntry, conds: SmallVec<[u16; 2]> }` | `stats.rs` (T06's) | the L1 carrier of a gated combining element (value per unit of the gate: per stack of a stacking condition, else the full value). Every literal of `SparseContrib` uses `..Default::default()` |
| `compile::lower::{Raw.gated_elements, RawGatedElem}`; `finish` resolves the gate variables to condition ids | `compile/lower.rs` (T06's) | lowering before allocation; `Raw::requests` names their conditions for the L0 allocation |
| `AttackSum.gated_elements: Vec<(OrderKey, ElemGated)>` | `compile/build.rs` (T06's) | positions at L2 (slot key, riven lines bottom-up with the constant lines); `finalize` fills `ElemOutcome.entries` and `.gated` |
| `resolve::point::split_gates(conds, coeffs, gated)` (third argument), `resolve::point::MAX_MEAN_ELEMENT_SWITCHES = 6` | `resolve/point.rs` (T13's; `pub(crate)` / `pub`) | `GateSet.ids` names the element gates too (engine.md §7.4), after the row gates (priority below); 2^6 = 64 joint states of the switches L3 mixes (not E-1.14's count, which includes class (b) stack states L3 does not enumerate) |
| `GateSet.elem_mixed: bool`, `GateSet.elem_approx: bool` (review fixes) | `resolve/mod.rs` (T13's) | `elem_mixed`: the composition outputs are a mixture over unsplit element switch states, so `ResolvedAttack.compose` does not compose to them; `elem_approx`: 01 `comp_approx`, a switch beyond `MAX_MEAN_ELEMENT_SWITCHES` was left off. **New fields of a public `Copy` struct**: no literal outside `Default` |
| `compile::conditions::DecideIn.combining: bool` (review fixes) | `compile/conditions.rs` (T06's) | the user-uptime rule below applies to combining elements only; the one literal is in `compile/lower.rs` |

### Rules (documented in the code)

- **Lowering (01 E-1.14, 08 §5.10, 04 §4.3).** A combining element target (a primary element at a combine position:
  `ElemSel::Type` or a parameter type, order not `NonCombining`) is a nonlinear use, like a `dot = "twice"` group
  (`compile/lower.rs` `combining_element_target`, fed into `DecideIn.nonlinear`): under `simulated` a class (c)/(u)
  effect with a default uptime u_e < 1 becomes a `Switch` condition and a threshold predicate a `Target` condition
  (never the point value u_e·v, which held slot 0 at all times and gave the rejected VIR 45/32 of TV-01-28); a class
  (b) effect is its `CondStacks` condition as before. A dynamic combining term becomes a gated entry when every gate
  variable names a condition of the table. Still `UnsupportedMechanic` (no carrier, no fixture or catalogue user):
  a gate variable that is not a condition (a shot mark, a per-instance scope gate, `combo(n)`), a gated value that
  also needs a static scalar (set count, shard count, Strength under `derive`), a dynamic `target_weakness` value.
- **User uptime on a combining element under `simulated`** (`compile/conditions.rs` `decide`, T06's file; review
  fixes narrowed it). `CondOverride::Uptime { u }` with 0 < u < 1 on a combining element under `simulated` is a
  `Switch` with u_e = u (on = u·period with the effect's default period; else on = its stack duration D and period D/u;
  else a unit cycle), not the constant u·v·m. TV-01-28's u = 0.5 is such a user uptime (Proton Snap has no default
  uptime; 00 §6.2 row (c)). Only under `simulated` (domain-model.md §9.4: Uptime is the class (c) input under
  `simulated`; 01 E-1.14: "all_max and none: point masses"; engine.md §7.4: no gate under `all_max` and `none`):
  there the override keeps the constant `u·v·m` of domain-model.md §12.2 (request R-T13b-4). Only on a combining
  element: a `dot = "twice"` group (Mecha, Vauban) keeps the constant as before T13b (request R-T13b-3).
- **External activity condition on a nonlinear target** (`decide`, review fixes). A class (c) external activity
  condition that is not the effect's trigger (`(External, Simulated) if !ext_trigger`) applies the effect's default
  uptime as a `Switch` on a nonlinear target (u_e < 1), as the not-simulated target predicates already did, instead
  of multiplying u_e into the term (01 E-1.14; 04 §4.3). This also covers a `dot = "twice"` group, like the existing
  predicate arm.
- **Split priority** (`split_gates`, review fixes). Row gates (the conditions of the nonlinear rows: CC thresholds,
  proc weights, `cc_set`/`sc_set`) first, ascending, as before T13b, so an element gate never displaces a gate T13
  split; then the conditions only element entries name: their stack and target gates ascending (unsplit, L3 leaves the
  entry off), then their switches ascending (unsplit, L3 still mixes them at the attack level). `GateSet.ids` is no
  longer globally ascending.
- **L3 (`resolve/point.rs` `resolve_gated_elements`, engine.md §7.4, R-T13-2).** Per gated entry and assignment: a
  split gate under `Fixed` is on (bit set; a stacking condition at its full stack count, as T13's fold) or off (the
  entry holds no position, EC-01-53); an unsplit **switch** (all of them under `Mean`, those beyond the split limit
  under `Fixed`) is mixed at its u_e: the attack is resolved in each joint state of the unsplit switches (independent,
  08 A-6) and `ratio`, `ratio_q`, `ratio_q_og`, `status.w`, `status.w_og`, `status.dot_k`, `crit.doughty` are the
  probability-weighted mixtures (E-1.14: E[q_t] = Σ P(σ)·q_t(σ), Σ P(σ)·w(σ)), `mask` the union, `gates.elem_mixed`
  set and `compose` the inputs of the most probable state, documented as not valid for recomposition (a per-strike or
  per-layer recomposition resolves each state with `GateAssign::Fixed` and mixes after composing; EC-01-53); an unsplit
  stack or target gate is off (no mean at L3, R-T13-2); a switch beyond `MAX_MEAN_ELEMENT_SWITCHES` is off with
  `gates.elem_approx` (01 `comp_approx`; E-1.14's fallback keeps a two-state enumeration per combining primary, so it is
  not smaller). Without gated entries L3 is unchanged (no extra work). This is the R-T13-2 "switch at u_e" for a
  combining element: the point value is forbidden by E-1.14, so the fold is the mixture (request R-T13b-2).

### Fixture (`data/fixtures/mini/extra/T13b.json` + `T13b.SOURCES.md`, work-breakdown.md §2.2)

Proton Snap (key 3960, `/Lotus/Upgrades/Mods/Sets/Spider/SpiderModC`, Toxin +1.00 and `sc_rel` +0.50 for 20 s on
`on_wall_latch`, rank 3), North Wind (3961, Cold +0.90) and Molten Impact (3962, Heat +0.90), melee mods with ids 135-137
after T10's 129-134, each cited to `Module:Mods/data` and `pe:ExportUpgrades`. Proton Snap's set membership is not
encoded (the Proton set bonus is damage reduction; no set record). **Merge note**: an `extra/T14*.json` written in
parallel sorts after `T13b.json`, so its dense item ids start at 138 once both are merged (the `id == position` check
of `crates/wfd-model/tests/fixtures.rs` names any mismatch). `mini/SOURCES.md` "Extension records" (T03's file) does not
list the new pair yet; the pair rule's test reads `extra/*.SOURCES.md` directly.

### Vectors (T09's twins; the remover edits the twin)

TV-01-28 (a) and (b) are `kind = "external"` cases run by `resolve::tests_l3::tv_01_28_fixed_masks_active_and_inactive`,
which asserts every expected value of both (ratio_q32 of every type and W(0) 761.0625 / 563.0625) at L3 through
`GateAssign::Fixed(1)` / `Fixed(0)`, and by `tv_01_28_point_mass_modes_match_the_masks` (the same values under `all_max`
and `none`, no gate). **(c) stays `pending = "T17v"`**: its keys are the EV evaluator's means read through the probe
(`ratio_q32_mean`, `hit.w_total_mean`), which need T15a's gate split and T17's probe; T13b's L3 `Mean` mixture gives the
same E[q] (VIR 30.5, HEA 14.5, BLA 29 /32, E[W(0)] 662.0625; `gated_element_under_mean_mixes_the_switch_at_u_e`), noted
on the case, but it is not the case's path. The `combine_elements` stage cases of TV-01-28 and TV-01-38 run (unchanged).
`cargo xtask spec-vectors --check`: T17v 297 pending lines (299 − 2).

### Tests

`elements::tests::elements_recombine_per_gate_state`; `resolve::tests_l3::{tv_01_28_fixed_masks_active_and_inactive,
tv_01_28_point_mass_modes_match_the_masks, gated_element_under_mean_mixes_the_switch_at_u_e (u = 0.5 and 0.25: every
mixed output, mask, compose), gated_element_stack_and_target_gates (a class (b) stacking element: Fixed at the full
stack count, out under Mean; a `Target` gate on, off and under Mean, split before the switch; a shot-mark gate stays
UnsupportedMechanic), compile_pick_lowers_a_gated_combining_element (L1: the gated entry, its switch 20 s / 40 s,
`has_unknown`)}`; review fixes: `resolve::tests_l3::{gated_element_default_uptime_under_simulated (the spec's main
path: a default uptime 10/40 under `simulated`, E[q]·32 VIR 15.25, HEA 7.25, BLA 43.5),
uptime_override_outside_simulated_is_no_gate (`all_max` and `none`), gated_element_recombines_with_an_innate_element,
gated_element_external_activity_condition_is_a_switch, gated_element_switches_beyond_the_mean_limit_set_elem_approx}`,
`compile::build::tests::riven_lines_bottom_up_count_gated_lines`; the Mean test asserts `elem_mixed`.

### Edits in other owners' files

- T06's `compile/{lower,build}.rs`, `stats.rs`, `elements.rs` (named by the T13b section), and also
  `compile/conditions.rs` (the user-uptime arm and the external-activity arm of `decide`, `DecideIn.combining`) and
  `compile/pick.rs` (`merge` carries `gated_elements`; `has_unknown` counts them): the L1 carrier cannot reach L2
  without them. **Not named by the Owns line: approval asked in R-T13b-3.**
- T13's `resolve/{point,mod,tests_l3}.rs`; T09's `tests/spec_vectors/01.toml` (TV-01-28). `stage_registry.rs` needed no
  change (its `ElemOutcome` literal already ends in `..Default::default()`).
- T03's fixture: only the new pair under `data/fixtures/mini/extra/` (no base file changed, no `data_version` bump).

### Requests to the manager (work-breakdown.md §2.4)

- **R-T13b-1 (period of a user uptime).** 08 E-8.18 draws an on/off process with the effect's on-time and period; a
  `CondOverride::Uptime` gives u_e only. Provisional (above): the effect's default period, else its stack duration as
  the on-time (Proton Snap: 20 s on, 40 s period at u = 0.5), else a unit cycle (UNVERIFIED; EV reads only u_e).
  Proposed: a spec sentence in 04 §4.3 / 08 E-8.18 for user uptimes, or an optional `period` on
  `CondOverride::Uptime` (T01a's model, a T16 concern).
- **R-T13b-2 (`GateAssign::Mean` for element switches).** Confirm the mixture reading of R-T13-2 for combining
  elements (engine.md L39 and §7.4 say "every switch gate at its u_e"; 01 E-1.14 forbids the point value). A mixture
  has no single `ComposeInputs`: under `Mean` `compose` holds the most probable state's inputs and `gates.elem_mixed`
  marks it invalid for per-strike recomposition (`Engine::resolve` uses `Mean`, so a stance strike recomposed from it
  would see one state: for u ≤ 0.5 no gated element at all). Proposed alternatives for the manager: (a) keep the flag
  (consumers re-resolve per state; the exact path is the gate split), (b) carry the per-state inputs (not possible in
  the `Copy`, heap-free `ResolvedAttack`; would need a side table), (c) T14/T15a recompose per gate state themselves.
- **R-T13b-3 (spec conflict, work-breakdown.md §2.4; and approval of the edits in T06's files).** domain-model.md
  §12.2's row "`CondOverride` present … Uptime → constant `u·value·m`" contradicts 04 §4.3 "Nonlinear use of a partial
  uptime" (a class (c) or (u) value with u_e < 1 in a nonlinear use is the mixture) and 01 E-1.14 for combining
  elements and `dot = "twice"` groups under `simulated`. Provisional choice: the spec wins for combining elements (the
  arm above, TV-01-28 needs it); a `dot = "twice"` group keeps the constant (no test or fixture covers the switch
  there; the class (u) default-uptime path of `decide` also keeps the constant for user buffs, T06's design). Asked:
  rule on the dot-twice groups and approve the edits of `compile/conditions.rs` (the override arm, `DecideIn.combining`,
  the external-activity arm) and `compile/pick.rs` (`merge` carries `gated_elements`, `has_unknown` counts them), which
  the T13b section's Owns line does not name. Docs for T41: engine.md §3 (L2 element order), §4 (`ElemOutcome` and
  `GateSet` fields) and §7.4 (element gates, split priority), domain-model.md §12.2 and §13, §18 (`gated_elements`).
- **R-T13b-4 (user uptime outside `simulated`).** Under `all_max` and `none` a `CondOverride::Uptime` with u < 1 on a
  combining element keeps the constant `u·v·m` (domain-model.md §12.2; provisional, pinned by
  `uptime_override_outside_simulated_is_no_gate`), which is the point value E-1.14 rejects for a combining primary; a
  mixture there would put a gate in a point-mass mode (engine.md §7.4, the optimizer's default, T32). 04 §4.3's
  T-02 table applies no u_e to class (c) under `all_max` (stacks = m) or `none` (0); domain-model.md §9.4 names Uptime
  the class (c) input under `simulated`. Proposed: outside `simulated` an Uptime override on a combining element is
  the point mass of the mode (active at v·m under `all_max`, off under `none`) or a document issue; or the manager
  accepts gates in those modes and T32 handles them.

### Review fixes

An independent review raised eight issues; all were checked against the code, the T13b section and the spec and
fixed: the uptime-override arm now applies only under `simulated` and only to combining elements (no gate under
`all_max`/`none`; R-T13b-3, R-T13b-4); `GateSet.elem_mixed` marks a mixed `compose` (R-T13b-2); the external
activity condition is a switch on a nonlinear target; `GateSet.elem_approx` flags a dropped switch, and the
`MAX_MEAN_ELEMENT_SWITCHES` doc no longer claims E-1.14's limit; `lower::finish` adds a gated entry's condition ids
only after every gate variable resolved (no orphan ids from a dropped entry); the split priority keeps row gates
first; the T16 and T32 statements above are corrected; the tests listed above cover the missing cases.

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `cargo xtask spec-vectors --check`; acceptance `cargo test -p wfd-engine -- resolve
elements compile` and `cargo test -p wfd-engine --test spec_vectors`.

---

## 2026-12-02 · T14 · Status effects and mechanics

Implements work-breakdown.md T14: the status functions of T02a (`status/`: rules and caps E-3.1-E-3.3, DoT ticks
E-13/E-3.4-E-3.6 with the "+1" of D-025, Heat §10 with the strip counter E-3.8 and the inherit rule of §10.3, Blast
§11, the Magnetic break §13, the distinct count and σ_S^{<j} of §14, Frozen E-3.11, ragdoll E-3.13, DoT detonation
E-3.14, negative SD §5.1, extra hits E-14 and 04 E-4.13a) plus a new `status::apply` (03 §6.2-§6.4 insertion,
replacement and external stacks, the ragdoll entry and the end of Lifted, applied to T16's `McState`); every mechanic kind of domain-model.md §11.2 in
`mechanics/` implementing `MechanicEv` and `MechanicMc` with `mechanic_impl`; the instance contract of `instance.rs`
(module doc "Who does what"); the stage-registry entry `heat_strip`; T06 request 6 (carried) and the 10 carried TV-05
scenario cases. Affected tasks: T15a and T16 (they call the mechanics and the status functions and build
`InstanceOutcome`s), T17 (probe path of the `external` cases and of the 5 cases with a scenario file), T17v (5 carried
TV-05 cases), T09 (twins, `stage_registry.rs`), T06 (`compile/sources.rs` step 6), T08a/T08b (request R-T14-4).

### Additions (backward compatible unless marked)

| Item | Where | Why |
|---|---|---|
| `InstanceOutcome.{seed, sc, class, v_sd}`; `InstanceOutcome::{mean_c, p_tier, p_tier_at_least, c_at, c_mass_at_least}` | `instance.rs` (T14's) | the procs a mechanic creates read the instance's DoT seed base `Y·(1+F)·G·b·Part_dot` at c = 1 (03 E-3.4; × c_k or E[c] by the mechanic), its SC_r (Xata's Whisper's Void roll 04 E-4.14, the Γ of 02 E-2.15-E-2.17), its class (05 E-5.20; derived instances inherit it) and V_sd,p (03 §9.4). **New fields of a public struct**: a struct literal of `InstanceOutcome` needs them (only T14's tests build one today; T15a and T16 fill them) |
| `ProcOutcome::Rolled` semantics, `DerivedHit` doc | `instance.rs` | immune types are dropped from the rolled procs; an IMP on a ragdolled target is kept (it still counts for Internal Bleeding, Hemorrhage, Magnetic Welt, 02 E-2.13/E-2.15) and dropped at application (`ApplyCtx::rag_before`, RAG of σ_S). The Melee Duplicate copy (`InstanceKind::Duplicate`) is the one derived hit the evaluator evaluates as a full instance with its own crit, status roll, forced procs and CO count, drawn with the `"dup/…"` ids at the parent's anchor (E-8.18, TV-08-28); `repeat_hit` only decides that it exists (MC) or its weight (EV); the mechanics draw on it with the `"dup/"` form of their ids (`mechanics::draw_id`). `DerivedHit.gate_factor`: the mechanic emits 1, the evaluator sets a copy's to its parent's. `McSink.g_mult`: the mechanics apply it to what they derive from H_w or the seed; the simulator to the instance's own weapon side and own procs only (module doc "Who does what"). No other field of `DerivedHit` or `ProcApply` changed |
| `MechInst.{index, mech_slot, xh_slot, group}`, `GroupMember` | `mechanics/mod.rs` | position in the `MechSet`, the `mech.<n>` slot (counters, `McState.mech`, `StateVar::Counter`), the `xh.<k>` slot, the earlier members of an exclusive `proc_on_event` group (02 E-2.16: `P = 1 − Π(1 − p_i)`, at most one proc per instance). **New fields of a public struct** (no literal outside `mechanics/` and T14's tests) |
| `MechanicEv::ev_tier_factor(cx, inst, ra, k) -> f64` (provided, default 1) | `mechanics/mod.rs` | 02 E-2.19 (Devouring Attrition): the kernel forms `E[c·Π g(k)]`, never `E[c]·E[g]` (TV-02-19, TV-04-38) for the direct damage, DoT seeds and crit-scaled derived hits. T15a calls it |
| `MechanicMc::mc_before(cx, inst, ra, st, shot)` (provided, no-op) | `mechanics/mod.rs` | state the instance itself reads, updated before its damage (P4a): `counter_bonus` resets by reload, the schedule counters n_anim/n_thr (07 §7.5), the commit of a hit unit of 04 E-4.21. T16 calls it for every mechanic before the instance's rolls, then `mc_instance` after |
| `mechanics::{instances, call_order, effect_key, bare_inst, fill_ids, MechScratch}` | `mechanics/mod.rs` | `instances(b, cs, &MechSet, ra)` builds an attack's `MechInst`s once per resolved attack (magnitudes from `ResolvedAttack.xh`/`mech`, ids hashed from the strings L0 registered), in `call_order` (random_multiplier, convert_damage, extra_hit, repeat_hit, proc_on_event (IMP-triggered, crit-triggered, any-proc, others), proc_after_ticks, flat_damage_on_proc, stack_present_statuses, counter_bonus, spawn_attack). `MechScratch.last_kind` is the last melee kind a hit counter saw. The evaluator protocol is in the module doc |
| `ProcSnapshot.mbd: f64`, `status::dot::mbd_base` | `status/dot.rs` (T14's file; T02a's frozen type) | MBD_p of 04 E-4.20, `B'·(1 + A)·(1 + F)·(1 + A_sd)·c_k·Part_dot` of the proc's source, without the CO term, G and b that the seed holds (04 Decision, OQ-441). `dot::snapshot` fills it from `ra` and the `InducingHit`; the mechanics' procs from the instance (`NewProc`). **New field of a public struct**: a literal needs it (T14's files and T09's `stage_registry.rs` `a_dot_tick`, `mbd: 0.0`); T15a and T16 build snapshots through `dot::snapshot` |
| `McState.frozen_thaw_us: i64`, `McState.mech: [MechScratch; N_MECH]`, `CondState.window: SmallVec<[i64; 4]>` | `mc/state.rs` (T16's) | the D̂ of the Cold stacks inserted at thaw (03 E-3.11 "fresh timers", OQ-305); per-`mech.<n>` scratch of the mechanics (04 E-4.21 reset events and hit units, the `per_event` limit of 02 E-2.17); the event times of a `count_within` trigger. `McState` and `CondState` are `Default`; no struct literal exists |
| `mechanics::gates::{outcome_gate, p_no_proc, crit_matches}` (new file) | `mechanics/gates.rs` | hit-outcome gates (`StateVar::Outcome { crit, status }`, domain-model.md §11.1, R-2): MC 1/0 from the instance's own rolls, EV `P(crit part)·P(status part)` with P(no proc) = Γ(1 − Σm/SC) of 02 E-2.12 (0 with a certain proc). T15a and T16 call it for the `Outcome` variable; tested on the 04 §5.12 Overwhelming Attrition `{ crit = none, status = none }` form |
| `mechanics::conditions::{stacks, gain, next_expiry, expire, advance, reset_event, consume, value, count_within}` | `mechanics/conditions.rs` | the 04 E-4.8 condition state machine on `CondState` for T16 (TV-04-14), and `TriggerId::CountWithin` (04 `hits_within`, R-2): fires when an event makes n events within the window (inclusive), consuming them; tested on the Final Tap, Triple Tap, Sudden Justice and Combat Reload rows |
| `mechanics::counter_bonus::{schedule_count, input_reset, enervate_mean}` | `mechanics/counter_bonus.rs` | input and throw counters read the schedule's n_anim / n_thr (Melee Animosity `reset_on = heavy`, Power Throw `reset_on = other_input`, 07 §7.5); a hit counter with `reset_on = heavy \| other_input` (R-2, no catalogue member) resets at a change of melee kind after a heavy, or at any change of kind; E-4.21 renewal-reward mean (TV-04-21) |
| `status::apply::{ApplyCtx, Applied, apply_one, apply, thaw, expire, dot_inst_tick, magnetic_break, detonate, init_external, ragdoll, ragdoll_immune, crowd_control, end_lifted}` | `status/apply.rs` (new) | 03 §6-§9 on T16's run state: what each application did (delivered, replaced entry, DoT slab index, Frozen, Blast detonation/fuse, Heat join, ragdoll) so the simulator schedules the events of 03 §7.1 (P1-P4). `ApplyCtx.rag_before` (RAG of σ_S: an IMP proc is discarded, not delivered, 02 E-2.13, 03 §6.4); `thaw(.., source)` (the freezing proc's attack); `init_external(.., t_end_us)` (the horizon end, where external Heat stops keeping its episode live); `ragdoll` / `crowd_control` (03 E-3.13 entry from a forced "Ragdoll" proc, cc_immune and overguard checked, D_RAG restart); `end_lifted` (03 §8.9: a non-melee direct, radial or extra-hit instance ends Lifted in P4b) |
| Status functions beyond the T02a stubs | `status/{rules,dot,heat,blast,magnetic_break,distinct,extra_hit}.rs` | `rules::{cap, cap_for, CapInputs, is_evensong, heat_strip, cold_cd, punc_cc, tau_sc, viral_mult, corr_strip, live_sc, first_tick, frozen_duration, heat_up_interval, heat_down_interval, lifted_duration}`, `dot::{dot_acc, proc_seed, tick_mult, dot_tick_on_overguard, group_tick, tick_time_us, snapshot, InducingHit, detonation_value, mbd_base}`, `heat::{inherit, inherit_external, join (.., external), pulse_value(_on_overguard), remaining_pulses, step_strip, strip_value, end, external (.., t_end_us) …}`, `blast::{stack_value, host_hit, insert, expire}`, `magnetic_break::{break_proc, BreakSource (with its `attack`), MagBreak}`, `distinct::{present, count, stacks, SeqCount, n_col_reported, co_count …}`, `extra_hit::{elemental_bonus_total, detonation_extra_hit}`. The frozen T02a signatures are unchanged |
| Stage `heat_strip` `{ k_h }` → `{ strip }`; `{ k_h, sd, dt }` → `{ k_h, strip }` (the E-3.8 decay tail after an episode end) | `stage_registry.rs` (T09's, C-21 rule; the adapter is `status::heat::stage_heat_strip`) | engine.md §14, 03 E-3.3/E-3.8; TV-05-33's decay-tail cases |
| `dot_tick` adapter output `{ tick, tick_og }` | `stage_registry.rs` | `tick_og` = the tick on overguard (× M_OG,p, 03 §9.4); TV-03-38 case 1 ("tick on overguard (M_OG 8)") now expects `tick_og = 282.8`: `tick` stays the weapon-side tick before the enemy side (35.35), as 00 E-13 places M_OG,p on the OG layer |
| Spec constants | `spec_constants.rs`, section `// ---- 03 status effects, 04 extra hits and mechanics (T14) ----` | `DOT_ACC`, `HEAT_STRIP_BASE`, `HEAT_STRIP_STEPS`, `HEAT_UP_INTERVAL`, `HEAT_DOWN_INTERVAL`, `COLD_CD_FIRST`, `COLD_CD_PER_STACK`, `COLD_CD_MAX_STACKS`, `COLD_CD_FROZEN`, `COLD_FREEZE_STACKS`, `FROZEN_DURATION`, `FROZEN_THAW_STACKS`, `PUNC_CC_PER_STACK`, `TAU_SC_PER_STACK`, `EVENSONG_PUNCTURE_CAP`, `EVENSONG_PUNCTURE_CAP_LOW`, `BLAST_HIT_MIN`, `MAG_BREAK_FRACTION`, `RAGDOLL_DURATION`, `LIFTED_NON_MELEE`, `BLAST_RADIAL_FACTOR`, each with its E-number |

### Edits in other owners' files (to confirm)

- `mc/rng.rs` (T16's): `philox4x32_10`, `McRng::set_anchor` and `McRng::next_u` implemented exactly per 08
  E-8.16/E-8.17 (the mechanics' MC side draws through them; T16 keeps ownership; request R-T14-5). The `mc::rng` unit
  tests (TV-08-01, TV-08-02, block overflow, anchor ranges) run. `tests/spec_vectors/08.toml` is unchanged (the
  review round restored T16's vector-level `pending = "T16"` of TV-08-01 and TV-08-02).
- `mc/state.rs` (T16's): the three fields above (`McState.frozen_thaw_us`, `McState.mech`, `CondState.window`).
- `mc/events.rs` (T16's): the doc of `McSink.g_mult` (who applies the factor: the mechanics to what they derive, the
  simulator to the instance's own weapon side and procs); no code change.
- `compile/sources.rs` (T06's; T06 request 6, carried): step 3 collects each allocated mechanic with its effect; step
  6 registers the strings of `mechanic_impl(m).mechanic_ids(&inst)` ("xh/…", "dup/…", "xd/…", "eff/…") in
  `CompiledScenario.mech_ids`, collision-checked like the rest (08 E-8.17). `tests/mechanics.rs`
  `derived_mc_ids_are_registered_at_l0` checks it.
- `stage_registry.rs` (T09's): the `heat_strip` entry and the `dot_tick` output above; `mbd: 0.0` in `a_dot_tick`'s
  snapshot literal.
- Twins (T09's) `tests/spec_vectors/{00,03,04,05,07}.toml`: every `pending = "T14"` removed (0 remain; `cargo
  xtask spec-vectors --check` reports no T14 line). Stage cases run on the registered adapters (the `03` stage cases
  pass in `non_pending_vectors_pass`). The 5 scenario cases with a scenario file (TV-00-01 steps 6 and 7, TV-03-01's
  Slash proc, TV-04-09's Slash DoT and Xata cases) are `kind = "scenario"`, `pending = "T17"` (only the probe is
  missing, the W1F-V1 rule and T13's precedent), with a `note` naming the T14 unit test that checks their values now.
  The 110 scenario cases without a scenario file (03 83, 04 25, 07 2) became `kind = "external"` with an `executor`
  naming the T14 unit test that checks every expected value of the case (the precedent of T08a's TV-06 cases, ruling
  R-T09-1, and of T13's 36; request R-T14-6); the executor text says that the probe path is T17's. TV-03-28's
  executor names both cap tests (`rules::cap` per row and `cap_for` on the resolved caps). TV-03-38 `[og]` reads
  `view[overguard]` (T09's transcription read `view[health]`). The 03.toml header comment says so.
- The 10 carried TV-05 cases (W1F-V1): TV-05-25 case 1, TV-05-26 cases 5-6 and TV-05-39 `[archon_t28_on]` restated as
  `stage = "instance_on_layer"` cases (a `note` names the restatement; the tick flags `tick`, `status_instance` and the
  inherited `melee` class are inputs: no T14 function computes the enemy side); TV-05-33's two decay-tail cases
  restated as `heat_strip` stage cases of T14's own adapter (`{ k_h = 4, sd = 0, dt }` → k_h 3 and 0; A_eff follows
  from the vector's `effective_armor` cases). Not restatable as a stage case of a T14 function and without the
  fixture records a scenario file needs, so re-pointed to T17v beside the vectors' other cases (request R-T14-6),
  each with a note naming the T14 unit test that checks its values now: TV-05-29 `[tick]` (T07's attenuation),
  TV-05-34 (per-view caps of T07's `scale_enemy`), TV-05-35 `[vay_hek]` (T07's boss caps on a record the fixture
  lacks), TV-05-39 `[archon_t28_off]` (T-28 is applied by `scale_enemy`; a stage case with the Archon's DR inputs
  would still give 400, one without them tests nothing).

### Choices where the spec leaves room (documented in the code)

- EV of the mechanics reads target-state probabilities as the Poisson tail of `PointState.mu` with the certain and
  external stacks (`p_at_least`, `p_present`), the shape 08 E-8.3 gives the kernel; T15a may replace them with its
  exact state model without changing the trait.
- `proc_after_ticks` EV (02 E-2.17b): the carried types of one instance are taken as independent, which is exact for
  one qualifying type (every catalogue user today) and an approximation of the multinomial enumeration otherwise.
- `stack_present_statuses` (Melee Afflictions, 04 E-4.20): MBD_p is the proc's `ProcSnapshot.mbd` (the page's formula
  without the CO term and G, as the Decision says); the Magnetic break proc (no weapon source) is left out of
  avg_ELE and an added stack's own MBD is its H_aff (Decisions, UNVERIFIED). The ragdoll trigger: a LIF proc on a
  Lifted target (03 E-3.13), never on `cc_immune` or overguarded targets; a forced "Ragdoll" proc is not visible
  yet (R-T14-4). EV mixes the instance's KND and LIF presence with the Lifted probability of `PointState`; the
  Frozen rule ("only Ragdoll") is not applied in EV (no Frozen probability in the point state).
- 04 E-4.13a: E_all includes the non-mod elemental bonuses of the source: provisional, against the spec's Decision
  (request R-T14-7; documented in `status/extra_hit.rs`).
- `proc_on_event` EV of a fixed status added on a carried status (Archon Continuity, 02 E-2.17a): the presence of the
  added status gains P(t ∧ ¬s) of E-2.18's `A_{t,s}` union (exact for the rolled and forced procs); the part of A_t
  from other sources (Encumber, triggered procs) is taken as independent of the rolled s and the Encumber correction
  ε_S is left out (approximation for the manager to accept).
- DoT detonation with external Heat (03 E-3.14 with §6.3, not covered by the spec): the own procs' pulses up to the
  horizon end are detonated and the procs leave the pool; the episode stays live with k_h = 4 (request R-T14-3).
- `enervate_mean` with a step ≤ 0 or a cycle longer than 10^7 units: the constant-chance closed form (E[L] =
  resets/p, mean x; p = 0: no cycle ends).
- The `limit = per_event` of `proc_on_event` in EV (02 E-2.17): pellet j of a shot of identical pellets succeeds only
  if none of the j earlier pellets did, `ω = (1 − p)^j` with p the marginal success chance of one pellet.
- `count_within` consumes its events at a firing and `reset_on = heavy | other_input` of a hit counter resets at a
  change of melee kind (both Decision, UNVERIFIED; no catalogue member is a hit counter with an input reset, and 04
  states only "k hit units within Δt").

### Requests

- **R-T14-1 (T16, `spawn_attack` timing).** `McEventKind::Child` names schedule records, so a spawned lingering
  attack (06 E-6.25) has no event carrier for its ticks: the mechanic emits every tick as a derived instance at the
  parent's time (EV: one derived hit weighted by chance × ticks). The totals are right; the timing within the window
  is not. No catalogue item of the bundle uses the kind yet. T16 adds a carrier (e.g. a `Spawned { effect, tick }`
  kind) when it builds the event loop, or rules the shortcut acceptable.
- **R-T14-2 (T06/L1, `counter_bonus` ranks).** `max_rank` and `reset_after_rank` need the pick's rank, which a
  compiled `MechanicInst` does not carry: the counter uses `max` and `reset_after` at the maximum rank. A rank field on
  `MechanicInst` (or the magnitude slot carrying it) would close the gap for a build below max rank (Secondary
  Enervate below max rank resets after r + 1 big crits, X-RANK). Needs a ruling before T15a and T16 depend on it.
- **R-T14-3 (spec, 03 E-3.14 with external Heat).** E-3.14 ends the Heat episode at a detonation; with T-43 external
  Heat (§6.3) the external source keeps the episode live until the window ends. Provisional (Decision, UNVERIFIED):
  the own procs deal their pulses up to the horizon end at once and leave the pool, the episode stays live, k_h stays
  4, no ramp-down. `heat::external` now takes the horizon end as t̂_exp, so pulses and N_rem are finite (before, t̂_exp
  = i64::MAX made the detonation count loop overflow). Proposed: add this to 03 §9.7.
- **R-T14-4 (T08b/T08a/T06, crowd-control procs on the schedule records).** 03 E-3.13's first entry, a forced
  crowd-control proc named "Ragdoll" (02 §4.7.2; `HeavyStrike.cc`, `ComboStrike.cc`, weapon ForcedProcs), never
  reaches the evaluators: `MeleeHit` (and `ShotRec` for weapon ForcedProcs) carries no crowd-control field.
  Proposed: an additive `MeleeHit.cc: SmallVec<[CrowdControl; 1]>` (T08b, from the strike's and heavy's `cc`) and the
  weapon's forced crowd control on the attack (T06/T13); T14's `stack_present_statuses::forced_ragdoll` then reads it
  (today false), and T16 calls `status::apply::crowd_control` in P4b. Until then Melee Afflictions misses the
  "ragdolling heavies" of 04 E-4.20 except by a LIF proc on a Lifted target.
- **R-T14-5 (T16, approval of the edits in `mc/rng.rs` and `mc/state.rs`).** T14's acceptance ("every mechanic kind in
  EV and MC") needs keyed draws, so T14 implemented `philox4x32_10`, `McRng::set_anchor`, `McRng::next_u` (the
  `mc::rng` tests TV-08-01, TV-08-02, block overflow and anchor ranges pass) and added the three `McState`/`CondState`
  fields the status functions and mechanics keep state in. Requested: approval after the fact (T16 keeps ownership
  and its TV-08-01/02 vector markers, restored in this round). T16 should replace `next_u`'s linear search of the
  never-pruned `OrdinalTable` (quadratic in a run's (anchor, mechanic) pairs) by a hashed or per-anchor table.
- **R-T14-6 (vector routing).** (a) The 110 `external` cases without a scenario file follow the R-T09-1 / T13
  precedent; nothing makes T17 run their probe. Proposed: confirm, or let T17v write their scenario files (with
  fixture pairs) when it writes its own, so the probes run too. (b) The 4 carried TV-05 cases re-pointed to T17v
  (TV-05-29 `[tick]`, TV-05-34, TV-05-35 `[vay_hek]`, TV-05-39 `[archon_t28_off]`): confirm the re-pointing (the
  carried line allowed only a scenario file or a stage case).
- **R-T14-7 (T13/T06, mod-only elemental sum).** 04 E-4.13a sums the elemental **mod** bonuses only; the resolved
  attack holds one elemental sum per type with arcane, buff and custom-stat bonuses in it. Proposed: an additive
  mod-only sum (e.g. `ComposeInputs.elem_mod`, lowered from the `Mod` item sources) that
  `status::extra_hit::elemental_bonus_total` reads. Until then Xata's detonation extra hit is overstated with
  non-mod elemental sources (documented in the function).
- **R-T14-8 (breaking changes of frozen interfaces, engine.md §2.1).** New required fields of public structs frozen by
  T02a: `InstanceOutcome.{seed, sc, class, v_sd}`, `MechInst.{index, mech_slot, xh_slot, group}`,
  `ProcSnapshot.mbd`. No literal exists outside T14's files and tests except `stage_registry.rs`'s one snapshot
  (updated); T15a and T16 build them. Requested: approval, and the engine.md §2.1 amendment of the struct listings
  (`InstanceOutcome { inst, part, w, tier, procs, seed, sc, class, v_sd }`, `MechInst { mechanic, magnitude, source,
  key, ids, index, mech_slot, xh_slot, group }`, `ProcSnapshot` with `mbd`) and of the `McSink.g_mult` text (the
  mechanics apply it to what they derive; the simulator to the instance's own weapon side and procs).

### Acceptance and checks

`cargo test -p wfd-engine -- status mechanics` (lib tests incl. every TV-03 vector test, TV-07-18, 00 §3.8 steps 6-7,
the TV-04 extra-hit and mechanic vectors and the R-2 construct tests: hit-outcome gates, `count_within`,
`counter_bonus.reset_on = heavy | other_input`; the review-round tests below), `cargo test -p wfd-engine --test
mechanics` (11: every kind in EV and MC on the 00 §3.8 Braton Prime scenario of the mini fixture and the fixture
Nikana Prime, and the L0 id registration), `cargo test -p wfd-engine --test spec_vectors` (and `-- --ignored --exact
pending_t14`: zero cases), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo
test --workspace`, `cargo xtask spec-sync --check`, `cargo xtask spec-vectors --check`, `cargo xtask lint-engine`.

### Review fixes (2026-12-02, second round)

An independent review raised 20 issues; each was checked against the code, work-breakdown.md T14 and the spec.

- **IMP on a ragdolled target** (02 E-2.13, 03 §6.4, EC-03-78): `ApplyCtx.rag_before` (RAG of σ_S) discards the proc
  (not inserted, not delivered); `SeqCount` mirrors it. Test `status::apply::tests::impact_on_a_ragdolled_target_is_not_delivered`.
- **External Heat** (03 §6.3): `heat::join(.., external)` keeps t̂_exp (the horizon end) and inherits from the external
  first source (`inherit_external`: E^dot = v, F_tick = F_inh, 0 when unset); `init_external` / `heat::external` take
  the horizon end; `detonate` counts the remaining pulses in closed form (`heat::remaining_pulses`, checked
  arithmetic), never ends an external episode and only detonates the own pool (R-T14-3). Test
  `status::apply::tests::external_heat_keeps_its_episode_and_detonates_finitely`.
- **Melee Afflictions MBD** (04 E-4.20 Decision): `ProcSnapshot.mbd` without the CO term, G and b; EV from
  `mbd_base(ra)·E[c]·Part`. TV-04-26's test now builds the live procs through `dot::snapshot` and repeats with a CO
  term and the combo multiplier M(c) = 3 in G (seed ≠ MBD, same H_aff and ticks).
- **Ragdoll and Lifted** (03 E-3.13, §8.9): `status::apply::{ragdoll, ragdoll_immune, crowd_control, end_lifted}`; the
  LIF-on-Lifted branch uses `ragdoll`; Melee Afflictions' MC and EV triggers use `ragdoll_immune` and
  `forced_ragdoll` (R-T14-4), and a LIF proc on a Lifted target counts as a ragdoll, not as Lifted. Test
  `status::apply::tests::ragdoll_entry_and_the_end_of_lifted`.
- **"dup/" ids** (08 E-8.16, E-8.17): every kind that draws per instance lists its plain ids, then their `"dup/"` forms
  (`mechanics::with_dup`; L0 registers both), and draws with `mechanics::draw_id`, which picks the `"dup/"` form on a
  Melee Duplicate copy. Test `mechanics::vector_tests::a_duplicate_copy_draws_with_the_dup_ids` (HM and IB: the copy's
  draws are ordinal 0 of `"dup/hm"` / `"dup/ib"` and leave the parent's ordinals alone).
- **`g_mult`**: the mechanics apply `sink.g_mult` to the extra hits (and the bug path's duplicated extra hit) and to
  the seeds of `proc_on_event` and `proc_after_ticks` procs; the contract text (instance.rs, mechanics/mod.rs,
  `McSink.g_mult`) says the simulator applies it to the instance's own weapon side and procs only.
- **Proc time and spawned ticks**: a mechanic's proc takes t_p from the event (MC `McEvent.t`) or the point (EV
  `PointState.t`), not the parent shot's hit time (`mechanics::NewProc`); a spawned template proc with a
  `proc_duration` override ticks `floor(D_s + ε)` times, matching its `ProcApply` duration.
- **`enervate_mean`**: bottom-up over h (no recursion), closed form for step ≤ 0 or very long cycles. Test
  `mechanics::counter_bonus::tests::enervate_mean_without_a_usable_step`.
- **Sources**: the thaw stacks take the freezing proc's attack (`thaw(.., source)`), the Magnetic break proc the
  attack of the newest Magnetic stack (`BreakSource.attack`). Test
  `status::apply::tests::thaw_and_break_entries_carry_their_source`.
- **`SeqCount`**: a LIF proc on a Lifted target ends Lifted; a Blast detonation keeps the external stacks; an IMP proc
  on a ragdolled target adds nothing. Test `status::distinct::tests::sequential_count_mirrors_apply_one`.
- **Archon Continuity EV** (02 E-2.18): see "Choices". Test
  `mechanics::vector_tests::archon_continuity_presence_is_the_union_of_e_2_18`.
- **`cap_for`**: test `mechanics::vector_tests::tv_03_28_cap_for_on_resolved_caps` (the fixture enemy's resolved
  caps equal TV-03-28's normal row; every row through `cap_for` with Evensong; normal 7, OG 5, capped 5; D-305).
- **`DerivedHit.gate_factor`**: doc corrected (the evaluator sets a copy's factor).
- **Vectors**: see "Edits in other owners' files" (5 cases to T17, TV-05-33 as `heat_strip` stage cases, 4 TV-05
  cases to T17v, TV-03-38 `[og]` probe, 08.toml restored).
- Not changed: the `counter_bonus` rank gap (R-T14-2 awaits a ruling); E_all (R-T14-7, provisional, documented);
  the breaking struct changes (R-T14-8 requests approval); TV-05-25 case 1 and TV-05-26 cases 5-6 stay
  `instance_on_layer` stage cases (they check the enemy side of a tick with its inherited class; no T14 function
  computes the enemy side and the scenario route needs fixture records the mini fixture lacks).

---

## 2026-12-02 · Manager · Rulings on T14 and T13b

Input: the T14 and T13b sections above (requests R-T14-1 … R-T14-8 and R-T13b-1 … R-T13b-4, their spec conflicts and
the items they left). New manager-added task: T13c (L2/L3 follow-ups, high; work-breakdown.md).

1. **Approved after the fact**: T14's edits of T16's `mc/rng.rs` and `mc/state.rs` (R-T14-5; T16 keeps ownership and
   replaces `next_u`'s linear `OrdinalTable` search by a hashed or per-anchor table), of `mc/events.rs` (the `McSink.g_mult`
   doc) and the `mbd` literal in T09's `stage_registry.rs`; T13b's edits of T06's `compile/conditions.rs` (the override
   arm, `DecideIn.combining`, the external-activity arm) and `compile/pick.rs` (R-T13b-3). Owners keep their ownership.
2. **R-T14-8 (breaking changes)**: approved; no literal exists outside the owners' files. engine.md §2.1 is amended by
   the manager (the `InstanceOutcome`, `MechInst` and `ProcSnapshot` listings and the `McSink.g_mult` text).
3. **R-T14-6 (vector routing)**: confirmed. (a) The 110 `external` cases without a scenario file stay `external`
   (R-T09-1 and T13 precedent; their values are checked by named T14 unit tests). (b) The 4 carried TV-05 cases
   re-pointed to T17v (TV-05-29 `[tick]`, TV-05-34, TV-05-35 `[vay_hek]`, TV-05-39 `[archon_t28_off]`) stay with T17v.
4. **To T16** (Monte Carlo builds the event loop and owns `mc/`): R-T14-1, a carrier for a spawned lingering attack's
   ticks (e.g. `McEventKind::Spawned { effect, tick }`) so they land at their own times; R-T14-2, the pick's rank on
   `MechInst` (additive, filled at L1 from the pick) so `counter_bonus` reads `max_rank` and `reset_after_rank` at it
   (Secondary Enervate below max rank, X-RANK; an edit of T06's L1 and T14's `counter_bonus.rs` through its CONTRACTS.md
   entry); R-T14-4, the crowd-control procs on the schedule records (additive `MeleeHit.cc` from the strike's and
   heavy's `cc`, the weapon's forced crowd control on the attack) so `stack_present_statuses::forced_ragdoll` reads them
   and P4b calls `status::apply::crowd_control`; MC recombines `ElemOutcome.gated` from the live condition states (not
   `GateAssign::Fixed`, which covers only the first 4 gates).
5. **To T15a** (EV kernel; gate splitting): R-T13b-2, option (a): `GateSet.elem_mixed` stays; under `Mean` `compose`
   is one state's inputs, so every consumer that recomposes (per-strike or per-layer, ENG-4) resolves each element state
   with `GateAssign::Fixed` instead (the exact path is the gate split); T15a's `ev::gates` splits element gates with
   the priority T13b set, and treats `elem_approx` as a linearized gate with `ev.approx.gate_split_limit`.
6. **To T13c** (new, L2/L3 follow-ups in T06's and T13's files): R-T14-7, an additive mod-only elemental sum (e.g.
   `ComposeInputs.elem_mod`, lowered from `Mod` item sources) that `status::extra_hit::elemental_bonus_total` reads, so
   Xata's detonation extra hit follows 04 E-4.13a; the T18 engine note (Primary Compression radius of a direct impact
   attack from its radial child, TV-04-15), moved here from T15a; R-T13b-3's `dot = "twice"` groups (Mecha, Vauban): a
   partial uptime under `simulated` is the mixture of 04 §4.3 and E-1.14 (the spec wins over domain-model.md §12.2),
   through the same switch arm as combining elements; and the outcome of the spec round below for R-T13b-4.
7. **Spec round** (xhigh, approved for spec rounds): R-T14-3 (03 §9.7 / E-3.14: a DoT detonation while T-43 external
   Heat is active; T14's provisional reading stays until then); R-T13b-1 (04 §4.3 / 08 E-8.18: the on-time and period
   of a user `CondOverride::Uptime`); R-T13b-4 (04 §4.3: an Uptime override on a combining element under `all_max` and
   `none`). domain-model.md §12.2 is amended by the manager to follow the spec for nonlinear uses.
8. **Known approximations** (open-items.md §11; T40 decides whether they matter): Archon Continuity EV without the
   Encumber term ε_S of 02 E-2.18; Melee Afflictions EV without the "Frozen target: only Ragdoll" rule (the point state
   has no Frozen probability). The orphan-condition pattern in T06's `lower.rs` coeffs loop (T13b's note) → T13c.

---

## 2026-12-02 · Manager · Rulings on T03d

T03d merged (6a8e649). T03d-1 (fixture categories that still differ from 09 §3.1: Telos Boltace, Furis, Catchmoon) →
T17v, through a fixture history script like T03d's. T03d-3 (the frontend mock's 1.5 × capacity heuristic reports the
reference Braton build as `cap.exceeded`) → T35, which composes its MSW extras on T30's and replaces the heuristic by
the greedy E-9.14/E-9.19 savings. The T08b-2 rows of open-items.md §7 are closed. The fixture-diff snapshot of T18's
`report::diff` test pops the last mini item and breaks with every new extension pair (integration fix 8cb2a08):
T19 makes it remove a named item.

---

## 2026-12-02 · SF18 · Spec follow-up for T18-R12 and R15

Manager-assigned follow-up (contract in the manager's note; branch `wip/SF18`, on top of the spec commit 58f3f7d that
settled T18-R12 and T18-R15, ruling 4 of "2026-12-02 · Manager · Rulings on T18"). The branch carries the docs and the
code together. No frozen interface changed; no model field, message key or dependency added.

### Code (T18's files)

- `crates/wfd-datagen/src/derive/co.rs`: 04 §2.6 "Family rows with `co_ref = parent`" as written. On every variant of a
  family row (more than one weapon) with `co_ref = parent` the pipeline writes ρ_co(v) = B(parent of v)/B(a of v)
  (total data bases, the data parent link; the D4/D5a computation) into `Attack.co.ratio`, with one report line per
  variant whose ratio differs from the listed one by more than 5e-5 (`LISTED_RATIO_ROUNDING`, Decision: half a unit
  in the fourth decimal, the most the §2.14 ρ_co column lists; 04 §2.6 states no tolerance); where the attack has no
  parent link or a base is 0 the listed ratio is used and reported. Every other row keeps its listed ratio and
  reports a `B listed` that differs from the data total base (unchanged text). The doc comment citing the withdrawn
  Decision T18-R15 and the report text "not applied (T18-R15)" are gone. The catalogue has no family `parent` row
  today, so the rule is tested on constructed rows on the mini fixture's weapon (`data/fixtures/mini`, not the
  build output): `derive::co::tests::{family_parent_rows_recompute_the_ratio_per_variant,
  family_parent_ratio_report_tolerance_is_the_listed_rounding, family_parent_rows_fall_back_to_the_listed_ratio,
  other_family_rows_keep_the_listed_ratio}`.
- `crates/wfd-datagen/src/spec_tables/co.rs` `co_spec`: row 36's `cond_flat_excluded` now sets
  `CoFlags::FLAT_EXCLUDED`, the flag `wfd-engine` `resolve::scalar` reads on a `multiplying` attack for the C_x term
  of 04 E-4.3 (OQ-442; §2.14 column notes). Before, `has_flag("flat_excluded")` did not match the longer name and
  Dread's "Incarnon Form Charged Shot" carried no flag. Because both catalogue flags map to one bit, `parse_catalogue`
  now rejects (`check_flat_flags`, Decision: a contradiction of E-4.3 fails the ingestion like an unresolved row)
  `flat_excluded` on a `multiplying` row and `cond_flat_excluded` on any other behaviour, so a `multiplying` spec
  carries `FLAT_EXCLUDED` only from `cond_flat_excluded` (today row 36 alone; rows 91, 101, 108, 109, 112, 116, 119,
  127, 128, 146, 149 carry `flat_excluded` on `adding` rows). Tests on the catalogue ingested from `docs/mechanics`:
  `spec_tables::co::tests::catalogue_flags_reach_the_co_spec` (rows 36, 11, 14, 148 by number; the only `multiplying`
  spec with the bit is row 36) and `flat_flags_contradicting_e_4_3_fail`. No computed number changes yet:
  `resolve::point` sets `CoResolved.c_x = 0.0` (no stat row separates Hitman's Opportunity; ruling 5 on R-T13-5 gives
  the `co_flat_excluded` row and the L3 copy into `c_x` to T19), so the C_x coefficient the flag selects multiplies 0
  until then.
- `crates/wfd-datagen/src/derive/melee.rs`: the `fr_base` comment cites 07 E-7.1's 1e-5 (the code already used it).

### Regenerated

`data/generated/spec/co_catalogue.json` and the `co_catalogue` insta snapshot: only rows 11, 14 and 148 changed
(`b_listed` "x or y (with Evolution II …)", ratio 1.0, `co_ref` self, flags `direct_target_only, flat_excluded`; row
11's data-attack cell lost "(parent Incarnon Form)"). Row 36's flag is the raw string `cond_flat_excluded` in the
snapshot, unchanged; its `CoFlags` mapping shows in the bundle. `data/generated/` (`build --offline`): exactly nine
attacks changed, all in `Attack.co`: the Incarnon radials of Braton, Mk1-Braton, Braton Prime, Braton Vandal,
Burston, Burston Prime (primary.json) and Zylok, Zylok Prime (secondary.json) to `self`, ρ_co 1.0, flags
`direct_target_only, flat_excluded`; Dread `incarnon_form_charged_shot` gains `flat_excluded`. `REPORT.md`: 273 → 270
warnings (rows 11, 14, 148 now report only the variants whose data base differs from the first `B listed` value:
Braton, Mk1-Braton, Braton Vandal, Burston, Zylok); `manifest.json` `spec_rev` and `data_version` follow. Licence:
AD-11 interim rule unchanged.

### Edits of other owners' files

| File | Owner | Change |
|---|---|---|
| `crates/wfd-engine/src/resolve/scalar.rs` | T13 | new `#[cfg(test)] mod tests` with `tv_04_50_incarnon_radial_rows`, on the committed bundle `data/generated/weapons/{primary,secondary}.json`: asserts that the eight attacks of rows 11, 14, 148 carry `adding`, ρ_co 1, `self`, `DIRECT_TARGET_ONLY \| FLAT_EXCLUDED`; computes the five directly hit values from each radial's bundle `CoSpec` and data base through `base_vector` (X as `incarnon_flat`) and `base_scalar` (B_ref 600/700/70/13 asserted from the data); checks the `none` arithmetic of the other-target values (not its selection) and the rejected readings of TV-04-50 (the parent ratio read from the bundle's parent link and bases; the bundle's own spec does not give them); no non-test line changed. Put here rather than in `resolve/tests_l3.rs`, which T13b is extending |
| `crates/wfd-engine/tests/spec_vectors/04.toml` | T09 (twin) | `[vector."TV-04-50"]`: five directly hit cases `external`, executor the T13 unit test above; five other-target cases `pending = "T17v"` with a note: no engine function applies `direct_target_only` yet (the `none` CO term on the other targets of a multi-target AoE) |

### Requests to the manager (files SF18 does not own)

The first SF18 commit edited `docs/architecture/engine.md` and `docs/data/pipeline.md` (owner: manager, T41 after
wave 3; work-breakdown §2.2, §8) without a recorded ruling; the review fixes revert both, and SF18 asks the manager to
apply the text below or rule otherwise.

- **SF18-R1, `docs/architecture/engine.md` §14, 04 row.** Range `TV-04-01..TV-04-50`, topic list plus "Incarnon radial
  rows", owner cell T13 extended by: "TV-04-50: the directly hit cases through `resolve::base::base_vector` and
  `resolve::scalar::base_scalar` on the committed bundle's radial attacks, unit test
  `resolve::scalar::tests::tv_04_50_incarnon_radial_rows`, added by SF18; its other-target cases wait for the
  `direct_target_only` selection, T17v".
- **SF18-R2, `docs/data/pipeline.md` §5.3, new "Condition Overload" row** (the table has none; §5.2 describes the
  ingestion): "`Attack.co` from the ingested 04 §2.14 catalogue rows (D1, resolved by weapon name and data
  `AttackName` with `overrides/co_names.toml`) and, for every other attack, the first matching default D2-D6 of 04
  §2.5 (D4 and D5a ratios computed per attack from the parent link); an unresolved row is a build error. A row's listed
  ρ_co is kept for every variant of a family row (04 §2.14 column notes), with one report line per weapon and attack
  whose data total base differs from `B listed`; the exception is a family row with `co_ref = parent`, where each
  variant v, the named one included, gets ρ_co(v) = B(parent of v)/B(a of v) (total data bases, without the Incarnon
  flat), one report line per variant whose ratio differs from the listed one by more than 5e-5 (half a unit in the
  fourth decimal of the ρ_co column; Decision), and the listed ratio with a report line where a base is 0 or the
  parent link is missing (04 §2.6). The catalogue flags become `CoFlags`; `cond_flat_excluded` (row 36, 04 E-4.3) sets
  `FLAT_EXCLUDED`, and ingestion rejects `flat_excluded` on a `multiplying` row and `cond_flat_excluded` on any other
  (`derive::co::assign_co`, `spec_tables::co::{CoCatalogueRow::co_spec, check_flat_flags}`)". Alternatively the
  manager states the report tolerance in 04 §2.6 itself.
- **SF18-R3, `crates/wfd-model/src/weapon.rs` (T01a), doc comment of `CoFlags::FLAT_EXCLUDED`.** It reads
  "Documentation of E-4.3", which is true on `adding` attacks only; on a `multiplying` attack the engine reads the
  bit as the `cond_flat_excluded` form (`resolve::scalar`, ENG-6). Proposed text: "On an `adding` attack,
  documentation of E-4.3 (B_co from B_ref); on a `multiplying` attack, the `cond_flat_excluded` form of E-4.3 (the C_x
  entries multiply B_ref; 04 §2.14 row 36, OQ-442). The pipeline sets it on a `multiplying` attack only from
  `cond_flat_excluded`." A doc comment only: no field, value or serialised form changes (the text appears in no
  generated TypeScript or schema file).
- **SF18-R4, `CoResolved.c_x` (T19 under ruling 5 on R-T13-5).** Until T19's `co_flat_excluded` row reaches L3, row
  36's flag selects a C_x coefficient that multiplies 0; TV-04-44 stays as it is until then.

### Spec check

The code shows no spec error. Open point for the manager: `direct_target_only` (04 §2.9, D4, TV-04-06's and TV-04-50's
other-target cases) has no engine reader yet (`CoResolved.flags` carries it; no evaluator selects `none` for the other
targets of a radial); the pending cases name T17v, which will need the multi-target evaluator's owner.

---

## 2026-12-02 · T19 · Effects machinery, validators, curation tools, effect smoke

T19 implements the T02c skeleton bodies of its modules (`crates/wfd-datagen/src/{effects,curated,validate,render}/**`),
writes `data/curated/rules/stat_lines.toml` and `data/curated/priority.toml`, adds `xtask/src/effect_smoke.rs`, and
regenerates `data/generated/` (tier 1: 475 of 701 weapon mods, 67.8 %: 400 `auto`, 75 `no_damage_effect`; REPORT.md
"Effect tiers"; counts after the review fixes below). It also does the carried items of its task section (wave 1, T13, T18). No frozen signature of T02c
changed (`attach_effects`, `validate`, `curate` CLI); `EffectInputs` and `ValidationConfig` got their fields.

### Interface additions (work-breakdown.md §2.1)

| Addition | File (owner) | Why |
|---|---|---|
| Registry rows `co_flat_excluded` (after `co_flat`; sum, Inc), `fire_mult` (after `lock_fire_rate`; `sum→(1+x)`, Inc), `multishot_ammo` (after `infinite_ammo`; any, Dec), `combo_decay` (after `combo_gain_ext`; max, Unknown: 0 = full reset), `strip_ability_sf` and `shield_strip_aura` (after `strip_points`; sum, Inc) | `wfd-model/src/stats.rs` (T01a) | T08b-4 (07 E-7.14), T08a-R2 (f) and (h) (06 E-6.7, E-6.2), R-T13-5 (04 E-4.3 row 36, OQ-442), T07-R4 (05 E-5.16). One `N_STATS` change with the next row |
| `MultSlot` 48 → 64 slots (`mult.<n>`, n < 64) | `stats.rs` | `rules/mult_groups.toml` declares 57 groups and L0 allocates one slot per group (`compile/sources.rs`), so every scenario on the real bundle failed with `MissingData { what: "mult.<n> slots" }` (found by the effect smoke). `N_STATS` 310 → 332; names travel as strings, no persisted document changes |
| `WeaponTraits::CYTE_STRENGTH` (bit 16, `cyte_strength`) and `WeaponOverrideFile.cyte_strength: Option<bool>` | `enums.rs`, `curated.rs` (T01a) | R-T13-4: the D-104 marker as a weapon field (a trait bit is the smallest change: no struct field on `Weapon`). Data: `data/curated/overrides/weapons/exalted/neutralizer.toml` (`cyte_strength = true`, cited to `min.pretty.js@7bb6` L9359-9362 and 01 §7 D-104); T18's `derive::weapons` maps it onto the trait. T17's compat wiring reads it; the D-104 branch in `resolve/point.rs` is unchanged |
| `AttackFireOverride.return_time: Option<f64>` | `curated.rs` | T18-R16: T_ret of a returning projectile (06 §6.4); `derive::weapons` copies it to `Attack.reload_override` after the data and the `CEDO_GLAIVE_RETURN` fallback. The constant stays until T20 authors both Cedo glaives (ruling 5 on T18) |
| `StatLineRule.template: EffectDef` → `Option<EffectDef>` | `curated.rs` | A rule without template maps a line without damage effect silently (04 §5.3), the convention of `rules/riven_traits.toml`. Breaking only for constructors; none existed (no file had been written) |
| Message area `effect` (`message/effect.rs`, new): `EffectKey` (13 keys: `effect.stat`, `.element`, `.faction`, `.mult`, `.mechanic`, `.vuln`, `.param`, `.when`, `.per`, `.stacks`, `.scope`, `.scope_factor`, `.set_bonus`) and `effect_messages(e, rank, max_rank) -> Vec<Message>`, `scope_text`, `value_at`; `KnownKey::Effect` | `wfd-model/src/message/{effect,mod}.rs` (T01b) | T04-R2: the effect message area and the render function beside the English renderer; T35 fills `effects_text`, `SetView.bonus_text`, `EffectView.scope_text`. English strings in `frontend/src/i18n/en/server.json` (T12's), `messageKeys.ts` regenerated |
| `TargetTerms.shields_first`, `TargetTerms.shield_aura` | `wfd-engine/src/resolve/mod.rs` (T13) | L3 copies `strip_ability_sf` and `shield_strip_aura` for the evaluators (T07-R4) |
| `ScaledEnemyExt.squad_sd`, `ScaledEnemy::layered_pools_with_aura(shield_ability, shield_points, own_aura)` | `wfd-engine/src/enemy/scaling.rs` (T07) | E-5.16: the build's own Shield Disruption joins the squad's (T-23) under the shared cap 0.80; `layered_pools` is unchanged (`own_aura` 0). Test `enemy_own_shield_disruption_joins_the_cap` |

`data/curated/schema.json` and `frontend/src/api/generated/` regenerated (`cargo xtask gen-schema`, `gen-ts`).

### Edits in other owners' files (for the integrator; T13b overlaps are marked)

- `crates/wfd-engine/src/resolve/point.rs` (T13; **T13b also edits this file**): `CoResolved.c_flat` adds and `c_x`
  copies `co_flat_excluded` (3 lines in the CO block); `target_terms` fills the two new `TargetTerms` fields.
- `crates/wfd-engine/src/resolve/mod.rs` (T13; **T13b also edits this file**): the two `TargetTerms` fields.
- `crates/wfd-engine/src/resolve/firing.rs` (T08a): `fire_mult: sv.get(StatKey::FireMult)` (was 1.0); the Munitions
  Grit form cost `cost0·MS/MS0` in Incarnon form when `multishot_ammo` is on (TV-06-38); doc; the test helper `sv`
  sets the neutral `fire_mult` 1; test `t19_fire_mult_and_multishot_ammo_rows`.
- `crates/wfd-engine/src/resolve/melee.rs` (T08b): `power_spike` from `combo_decay`; two assertions in
  `melee_tv_07_*`'s resolved test.
- `crates/wfd-engine/src/compile/monotone.rs` (T06): `FireMult` joins the schedule-mark fed slots.
- `crates/wfd-engine/src/enemy/scaling.rs` (T07): `squad_sd`, `layered_pools_with_aura`, one test.
- `crates/wfd-engine/src/stage_registry.rs` (T09): `stats_vec` starts `fire_mult` at its neutral factor 1.
- `crates/wfd-datagen/src/emit/mod.rs` (T18): `run_build` calls `effects::attach_effects`, `validate::validate`
  (before derive) and `validate::validate_bundle` (after derive), at the comment T18 left (approved edit).
- `crates/wfd-datagen/src/report/mod.rs` (T18): REPORT.md tables "Effect tiers" and "Coverage targets".
- `crates/wfd-datagen/src/derive/weapons.rs` (T18): the `return_time` and `cyte_strength` readers; the
  `CEDO_GLAIVE_RETURN` doc.
- `crates/wfd-datagen/src/fetch/{client,mod}.rs` (T05): the flaky `hosts_are_spaced_across_threads_and_clients`
  reads the gate's own send times (`HostGate::sent`, `#[cfg(test)]`) instead of the mock server's receive stamps,
  which a loaded machine can delay for one request and not the next; the bounds (≥ 300 ms, one at a time ≥ 380 ms)
  and the request counts are unchanged.
- `xtask/src/main.rs` (T01c): `mod effect_smoke;` and its `run` (C-21). `xtask/src/ci.rs` (T01c): the test
  `stubs_are_skipped_with_their_owner` used `effect-smoke` as its stub example; it now uses `oracle-record` (T36) and
  asserts that `effect-smoke` is no longer skipped.
- `frontend/src/i18n/en/server.json` (T12): the 13 `effect.*` strings.
- `data/curated/overrides/weapons/exalted/neutralizer.toml` (T29's directory): the D-104 marker only; T29 adds the
  `exalted` model there.

### Library contract (for T20-T29, T34, T35)

- Tier 1 (`effects::stat_lines`, `rules/stat_lines.toml`): weapon mods only (frame mods, auras, arcanes and stances
  are curated); the rank texts are WFCD `levelStats`, else Public Export `levelStats`, else the wiki `Description`
  (pipeline.md §5.1: descriptions WFCD first). An item is `auto` when every line maps, `no_damage_effect` when every
  mapped line is a weapon-panel stat or without effect; a line after a condition header ("On Kill:") must be one
  without damage effect, else the item stays `unmodelled` (04 §5.3); a set member whose only line is the set line
  stays `unmodelled` (its effect is the set bonus). Values: `Ranked { max, bind: "nK%"|"nKx"|"nK" }`, `linear` when
  every rank matches 09 E-9.13 within one display unit of the written number (09 §5.3: ±1 integer, ±0.1 one decimal),
  else a `table` of the written rank values (an X-RANK series). An import whose effect the item's slot cannot use is dropped (Harkonar
  Scope's "+12s Combo Duration" is the sniper combo, 06 E-6.16, not `combo_dur_flat`).
- Tier 3 (`curated::merge`): a file replaces the automatic effects; ids `e<i>` are assigned; the item-level `scope`
  fills effects with the default scope; the upstream fingerprint is checked against the current text of
  `upstream.field` (`wiki.Description`, `wfcd.levelStats`, `pe.levelStats`, `wfcd.description`): a change makes the
  item `stale`, and with the same token structure the bound values (`value`, `chance`, `stacks.max`,
  `stacks.duration`) are patched in the generated data (`auto_patched`); only `verified` and `draft` files become
  `stale`, and a changed value with a `table` curve is not patched (the item is `stale` without `auto_patched`). A `verified` file with an R-2 construct is
  capped at `draft` (a `data.correction` line names the construct).
- Validation (`validate`): every check of pipeline.md §7 plus the Tennokai window rule (T08b-3: every Tennokai mod
  carries `tennokai_window ≥ 2`; `tennokai_chance = 0` is no substitute) and the "Fire/Charge Rate" rule (T08a-R1:
  one `fire_rate` row, never `charge_rate`). Each has a passing and a failing fixture
  (`crates/wfd-datagen/tests/fixtures/curated/<check>/`). Coverage files: `data/validation/coverage/<task>.toml` with
  `task`, `dirs`, `[min_modelled]` per kind directory (T29 also `exalted`: the weapons with an `exalted` entry) and
  `[[allow_unmodelled]]`; absent files mean minimum 0. Targets `parity_set` (`priority.toml`) and `damage_arcanes`
  are reported in `report.json` and REPORT.md.
- `wfd-datagen curate todo|scaffold|rebind|render` work on the joined catalogue with every tier attached
  (`curated::cli::catalogue`); `scaffold` writes under the batch directory of the item's class (`weapon_mod/rifle/`…)
  and never overwrites; `rebind` rewrites the one `upstream = { … }` line and prints the binding, unbound-number and
  rank checks.
- `cargo xtask effect-smoke [<slug>…]`: tier-1 and curated weapon mods, with and without the item and every
  conditional effect forced on, compared per stat slot (static and gated coefficients), element and mechanic outcome
  on every attack of the reference weapons, against each effect's declared scope read from the data (in scope:
  changed in the declared direction; outside: unchanged; undeclared slots: unchanged; a scope matching no attack of
  the slot's reference weapons is a problem; banes also against an enemy of their faction); FNV-1a distinctness of
  every mechanic id string, the `N_MECH`/8 extra-hit bound per weapon over a superset of its search pool (every mod
  slot for exalted weapons), and the lists of curated items that need `Cond::Any`, `Cond::Attack` or a
  parameter-typed `target_vuln` group (all empty today). On the committed data: 382 items evaluated, 470 effects
  probed in and out of scope, 1,118 ids.

### Decisions where the documents leave room (provisional; requests to the manager, work-breakdown.md §2.4)

| # | Point | Choice |
|---|---|---|
| T19-R1 | `fire_mult` aggregate: 06 says "product of the static multiplicative factors"; no catalogue row gives two | `sum→(1+x)` (several sources add inside the factor; Decision, UNVERIFIED) |
| T19-R2 | `co_flat_excluded` authoring: C_x ⊆ C | an entry is written on `co_flat_excluded` only; L3 adds it to `c_flat` and copies it to `c_x` |
| T19-R3 | `combo_decay` monotone class | `Unknown` (0 is the full reset, so neither more nor less is always better) |
| T19-R4 | pipeline.md §6.2 names WFCD `levelStats` and the wiki `Description` without an order | WFCD first, then Public Export, then wiki (§5.1 "descriptions: WFCD, wiki"); Primary Acuity's wiki text lacks its "+350% Weak Point Damage" line |
| T19-R5 | "Exalted and zoom gates" where T19 can check: 06 §9.1 has no per-weapon zoom table | `exalted` values are compared with 01 Table 4.3-A parsed from the spec (developer builds only, `SpecSource::Docs`); a zoom level must exist on the weapon |
| T19-R6 | "Ranges and units: fractions plausible per stat (declared in the stat registry)": the registry declares no ranges | finite and |v| ≤ 1000, stacks ≥ 1, gain ≥ 1, durations ≥ 0, chances in [0, 1], Tauforged 1.5; a registry range column would sharpen it |
| T19-R7 | Rule invariant "every attack has ≥ 1 damage type": the bundle keeps the kitgun placeholder and the two Simulor `orb_launch` attacks with zero damage (01 EC-01-13) | a warning per attack, not an error (an error would fail every build) |

### Not done (left undone; reasons)

- **Non-catalogue curated items are not placed in the bundle** (buffs, custom stats, set bonuses and Incarnon perks):
  they are loaded and validated, and the build warns once, but creating their `Item` records (and Incarnon families)
  needs a `JoinedItemSource` variant and derive support in T18's `join/` and `derive/items.rs`. Affects T23 (sets),
  T25 (buffs, custom stats), T26-T28 (Incarnon). Proposed: a T18 follow-up or an explicit assignment.
- The WFCD-versus-wiki comparison of tier-1 values (both texts mapped, values compared) is not implemented.
- `Multishot` is not downgraded to `Unknown` when `multishot_ammo` makes the form cost read it (domain-model.md §10
  reader table); no item sets the row yet.
- The effect smoke evaluates weapon mods only (no arcane, frame item or buff is modelled yet) and archmelee mods are
  not probed (archmelee damage is out of scope, 00 §1.3); the derived mechanic-id strings are the engine.md §8.2 forms
  (`eff/<item>#<effect>` …), which T16 may refine.

### Review fixes (independent review of T19)

- Tier 1 and the Rank-scaling check accept a linear curve within one display unit (09 §5.3: "MUST equal the PE text
  within one display unit"; `render::display_unit`), so DE's rounded or truncated displays follow E-9.13: Primary and
  Pistol Acuity, Amalgam Serration, Critical Delay and nine more lost their `table`s (none is left in
  `weapon_mod.json`). Tests `effects_display_rounding_stays_linear`, `validate_rank_scaling_display_unit`.
- `curated::merge`: `auto_patch` returns `Err` (and patches nothing) when a changed bound value has a `table` curve;
  the item is `stale` without `auto_patched` and a `data.correction` warning says to re-curate. A fingerprint change
  makes only `verified` and `draft` files `stale` (domain-model.md §15.3); `unmodelled` and `no_damage_effect` keep
  their status (I-6) and still report the fingerprint.
- Validators: the exalted gate compares each `[[attack]] exalted_s` with the row's own or attack series of 01 Table
  4.3-A (`ExaltedRow.attack_values`; remarks marked UNVERIFIED excluded); rule invariants check a fire model per attack
  (a rate or charge time; children and modular parts inherit theirs) and a Neutral combo per melee weapon by E-7.0b,
  exempting the weapons E-7.0b names (Bayonet class, pseudo-exalted, Diwata without a stance table); a `verified` file
  without `upstream` gets the Binding and Unbound-number errors; chances are range-checked inside `all`/`any` and
  `stacks.gain_on`; the Fire/Charge-Rate rule rejects any `charge_rate` row (bound or not); the Tennokai rule requires
  the window the text names ("opportunity window to 4.0s"). Each with passing and failing cases (new fixture
  directories `rank_scaling_display`, `ranges_nested_chance`, `binding_no_upstream`, `tennokai_named_window`,
  `fire_charge_rate_const`; bundle cases in `validate::tests`).
- `rules/stat_lines.toml`: no `beam_range` rule (beam length is a 04 §5.1 damage-relevant row, 06 §8.4; Sinister Reach,
  Ruinous Extension, Sequence Burn are `unmodelled`); the "+1 'Truth'" line is `syndicate_piece`, UNVERIFIED, and
  makes the importer treat the item like a set member (Winds of Purity `unmodelled`).
- `priority.toml`: `parity` is the inspiration's `modsProps` list (`min.pretty.js@7bb6` L2-5442, 584 catalogue names);
  priority names the catalogue lacks are a `data.check.references` warning; `CoverageFile`, `PriorityFile` and
  `AllowUnmodelled` fields documented.
- `xtask effect-smoke` reworked to the testing.md §3 contract (Library contract above); `smoke_*` tests.
- Engine (edits of T06's files): `compile/lower.rs::ability_gated` drops `strip_ability_sf` of an ability-source buff
  against `ability_debuff_immune` (05 E-5.16), `compile/buffs.rs` doc, test
  `compile_buff_ability_gate_drops_shields_first_strip` in `compile/tests.rs`.

### Requests to the manager (review fixes)

| # | Point | State |
|---|---|---|
| T19-R8 | Non-catalogue curated files (`wfd:` buffs and custom stats, `set/` bonuses, `incarnon/` families) are loaded and validated but not placed in the bundle: that needs `JoinedItemSource` variants and derive support in T18's `join/` and `derive/` (the `CuratedItemFile.noncounting` doc already says "T18 fills `SetDef.noncounting`"). Neither T18's nor T19's Provides line names the placement | needs an explicit assignment (a T18 follow-up) before T23 (sets), T25 (buffs, custom stats) and T26-T28 (Incarnon) start; until then the build warns once per run, listing the files |
| T19-R9 | The consumers of `TargetTerms.strips`, `.shields_first` and `.shield_aura`: L3 fills them; no production code calls `ScaledEnemy::target_strips` or `layered_pools(_with_aura)` yet (the existing strip rows have no caller either) | the evaluator that builds the target state (T15a steady, T15b exact windows) passes them; please confirm the owner |
| T19-R10 | `data/curated/overrides/weapons/exalted/neutralizer.toml` (T29's directory) carries only the D-104 marker `cyte_strength = true`; `MultSlot` 48 → 64 (`N_STATS` 310 → 332) was not asked by the task section but every real-bundle scenario failed without it (57 groups in `rules/mult_groups.toml`) | approval of both, or a ruling to move the marker |

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo test -p wfd-datagen -- effects curated validate render` (51 tests after the review fixes),
`cargo run -p wfd-datagen -- check` (exit 0), `build --offline --out target/gen && diff -r target/gen data/generated`
(identical), `cargo xtask effect-smoke` (pass), `cargo xtask spec-sync --check`.

---

## 2026-12-02 · Manager · Rulings on T19 and SF18

Input: the T19 section above (T19-R1 … R10, "Review fixes") and the SF18 section (SF18-R1 … R4). New manager-added task:
T18b (bundle placement of non-catalogue curated files, high; work-breakdown.md).

1. **T19 provisional choices accepted**: R1 (`fire_mult` sums inside the factor, `sum→(1+x)`; Decision, UNVERIFIED), R2,
   R3, R4 (description order WFCD, Public Export, wiki), R5, R6 (a range column in the stat registry stays optional;
   T41 may add it), R7 (zero-damage attacks warn). The rule-invariant conflict with 07 E-7.0b is settled as T19 did:
   the spec wins and the named weapons are exempt.
2. **T19-R8 → T18b**: the placement of non-catalogue curated files in the bundle (`wfd:` buffs and custom stats, `set/`
   bonuses with `SetDef.noncounting`, `incarnon/` families): `JoinedItemSource` variants and derive support in T18's
   `join/` and `derive/`. T18b must be merged before T23 (sets), T25 (buffs, custom stats) and T26-T28 (Incarnon) can
   pass their effect-smoke acceptance; their authoring may start earlier. T18b also makes T18's `report::diff`
   snapshot test remove a named item instead of the last one (it broke with T13b's fixture pair, 8cb2a08).
3. **T19-R9**: the evaluators own the call sites of `ScaledEnemy::target_strips` and `layered_pools(_with_aura)`: T15a
   for the steady target state, T15b for the exact windows. T15b's Carried line names it (T15a was already running);
   whichever lands first wires its side.
4. **T19-R10 approved**: the D-104 marker file `data/curated/overrides/weapons/exalted/neutralizer.toml` stays in T29's
   directory (T29 owns it and adds content around the marker); `MultSlot` 48 → 64 (`N_STATS` 310 → 332).
5. **Left by T19, to the curation batches**: the WFCD-versus-wiki comparison of tier-1 values is done item by item by
   T20-T24 when they review tier-1 effects; effect-smoke covers arcanes, frame items and buffs once T23-T25 author them.
6. **SF18**: SF18-R1 and SF18-R2 are applied by the manager (engine.md §14, 04 row to TV-04-50; pipeline.md §5.3 CO
   row: the 04 §2.6 per-variant rule and the report tolerance 5e-5, half a unit in the fourth decimal of the §2.14
   ρ_co column; Decision); SF18-R3 (the doc comment of `CoFlags::FLAT_EXCLUDED`, T01a's `wfd-model/src/weapon.rs`) →
   T13c; SF18-R4 noted (row 36's flag has no numeric effect until T19's `co_flat_excluded` row reaches `c_x`; T19 has
   added the row and the L3 copy).

---

## 2026-12-02 · T13c · L2/L3 follow-ups

Implements work-breakdown.md T13c (CONTRACTS.md "2026-12-02 · Manager · Rulings on T14 and T13b", ruling 6) and the
code side of the spec round on this branch (130311f: 03 E-3.15, 04 §4.3 "User uptime outside `simulated`", 08
E-8.9 step 4c, E-8.18, 01 E-1.14): R-T14-3, R-T14-7, R-T13b-3, R-T13b-4, the T18 engine note (TV-04-15), the
orphan-condition pattern of `lower::finish`, SF18-R3, and the twins of TV-03-41, TV-04-51 and TV-08-33. Affected
tasks: T16 (detonation under external Heat; E_all of a live element state; switches in every mode), T15a (switch
gates on the composition rows in every mode), T32 (the same under `all_max` and `none`), T17 / T17v (probe paths of
the new external cases), T41 (docs listed below).

### Additions (backward compatible)

| Item | Where | Why |
|---|---|---|
| `status::heat::external_detonation_pulses(h, t_us) -> u32` | `status/heat.rs` (T14's) | 03 E-3.15: N_rem = floor((τ̂ + D̂_det − t̂_ign)/10^6) − floor((τ̂ − t̂_ign)/10^6), D̂_det the largest D̂_HEA of the own procs in the pool |
| `ResolvedAttack.e_all: f64` (`resolve/mod.rs`); `resolve::composition::elemental_mod_sum(el, active) -> f64` (`resolve/composition.rs`) | T13's files | R-T14-7: E_all of 04 E-4.13a, the mod-only elemental sum. **New field of a public `Copy` struct**: its one literal is in `resolve/point.rs`; T15a and T16 build test attacks by copying a resolved one (no literal). Since the review it is not a `ComposeInputs` field (first version), so `compose` stays one state's recomposition inputs under `elem_mixed` (ruling 5; T13b's `gated_element_under_mean_mixes_the_switch_at_u_e` asserts `mean.compose == off.compose`) |
| `compile::conditions::DecideIn.composition: bool` | `compile/conditions.rs` (T06's) | the target enters ST-2/ST-3 (01 E-1.14 `S`); the one literal is in `compile/lower.rs` |

### Breaking change

| Item | Where | Why |
|---|---|---|
| `compile::conditions::DecideIn.combining` removed (T13b's field, approved in "Rulings on T14 and T13b" ruling 1) | `compile/conditions.rs` (T06's) | review of T13c: `decide` no longer reads it (`nonlinear`, which `lower` sets to `nonlinear_target(..) \|\| combining_element_target(..)`, carries it); a public field without effect invites later tasks (T32, T15a) to gate on it. The one literal is in `compile/lower.rs`; no other crate or branch builds a `DecideIn` |

### Rules (documented in the code)

- **DoT detonation under T-43 external Heat** (`status::apply::detonate`, 03 E-3.15, OQ-337; replaces T14's
  provisional horizon count of R-T14-3): the own pool deals `N_rem · (Σ S_q·X_q + a·X_q₀) · M_tick` with the N_rem
  above (not capped at t̂_exp), every own proc leaves the pool, and t̂_exp, the pulse grid (t̂_ign = 0), the external
  first source and k_h = 4 stay; no `heat::end`, no down-step. An empty own pool deals nothing. Without T-43 E-3.14 is
  unchanged. The doc comments of `detonate`, `heat::external` and `heat::remaining_pulses` say so.
- **User uptime outside `simulated`** (`compile::conditions::decide`, 04 §4.3, EC-04-100; settles R-T13b-4): a
  `CondOverride::Uptime` on an effect whose uptime T-02 governs is read only under `simulated`; under `all_max` and
  `none` the override is ignored and the effect takes the ordinary T-02 path (on at its `all_max` value, off under
  `none`). "Governed" in the code: every conditional effect that is not a class (u) buff (derived class (a), (b) or
  (c): 04 §4.3 reads the user's u_e and m_e "only where the table above reads those inputs", and the class (a) and
  (b) columns read none under `all_max` and `none`, the class (c) column only under `simulated`); on a class (u) buff,
  a class (a) sub-condition the engine does not simulate (`Marked`, `Incapacitated`, `Debuffed`) and, since the
  review, "while aiming" and "while invisible" (08 E-8.9 step 4c names them without restriction). Such a buff
  sub-condition follows T-02 on the ordinary path too: "while aiming" / "while invisible" on a class (u) buff is now
  off under `none` (before: on, T06's design; no catalogue or fixture buff has one; "while firing" keeps T06's rule).
  A class (u) buff's own uptime is read in every mode. `Force` and `Stacks` stay point masses in every mode. An
  unconditional non-buff effect with an override keeps the override in every mode (as before).
- **Partial uptime in a nonlinear use** (`decide`, 04 §4.3, 01 E-1.14, 08 E-8.9 step 4c; R-T13b-3 and item (c)):
  0 < u_e < 1 is a `Switch` (never the point value u_e·v·m_e) on a combining element, a `dot = "twice"` group
  (Mecha, Vauban; R-T13b-3, the T13b restriction to combining elements is gone) and every composition contribution
  (`phys.*`, `phoenix_talons`, element targets incl. non-combining ones: `lower::composition_target`): a class (u)
  buff's own uptime (its default uptime under an external trigger, or the user's override) in every T-02 mode, a
  class (c) uptime (default or user's) under `simulated` only. Linear buckets keep `u_e·v·m_e`. The cycle of a user
  uptime is 08 E-8.18's (T13b's rule, now the spec's Decision): default period with on-time u·period, else stack
  duration D and period D/u, else (u, 1 s).
- **E_all of 04 E-4.13a** (`elemental_mod_sum`, read by `status::extra_hit::elemental_bonus_total`; R-T14-7): Σ of
  the positioned entries of `ElemOutcome.entries` at 01 §4.10.1 positions 0-8 (`OrderKey.class_rank` <
  `POS_ARCANE_PERK`: main slots and exilus, where only mods and rivens sit) plus the active gated entries there. L3
  fills `ResolvedAttack.e_all` per element state (`resolve_point`, also per joint switch state of the mixture).
  Under `GateSet.elem_mixed` (a `Mean` resolution) it holds the mean Σ_σ P(σ)·E_all(σ) like the other composition
  outputs (review of T13c: E_all is linear in the gate states and no stage recomposes from it), while `compose` holds
  the most probable state's inputs (ruling 5). Limits (documented): an outcome
  without `entries` (`combine`, the optimizer's `ElementSolver`) gives 0 (E_all is MC-only, 04 §6.2), and a
  non-combining element of a mod (none in the catalogue or the generated data) is not counted.
- **Primary Compression radius of a direct impact** (`compile/build.rs` `resolved_stat`, 04 §3.1, TV-04-15; the T18
  engine note): `ResolvedStat::Radius` of an attack without a radius is the modded radius of its first radial child
  (`Attack.parent`) that has one: the child's radius × (1 + ΣRadius of the child), as 04 §3.1 defines R_mod (the
  attack's modded radius; the page's radius is the explosion's), so a radius effect filtered to AoE attacks reaches
  it; a child that is not a build attack falls back to the parent's ΣRadius (before: `None`, so the Primary
  Compression term failed L2 with `UnsupportedMechanic`).
- **No orphan conditions** (`compile::lower::finish`, T13b's note): a coefficient or static term adds its condition
  ids to `SparseContrib.conditions` only once every variable resolved, as the gated elements already did.

### Edits in other owners' files (ruling 6 and the manager's T13c note)

- T06's `compile/{conditions,lower,build,tests}.rs`; T13's `resolve/{composition,point,tests_l3}.rs`; T14's
  `status/{apply,heat,extra_hit}.rs`; T09's twins `tests/spec_vectors/{03,04,08}.toml`.
- T01a's `crates/wfd-model/src/weapon.rs`: the doc comment of `CoFlags::FLAT_EXCLUDED` only, with SF18-R3's proposed
  text (no field, value or serialised form changes; the text is in no generated TypeScript or schema file). SF18-R3
  is assigned to T13c by CONTRACTS.md "Rulings on T19 and SF18" item 6 (052e8c4 on the dev branch); SF18 is merged
  (8af62b8) and left the comment as "Documentation of E-4.3.", so the edit adds no merge dependency.
- T14's `status/{apply,heat}.rs` (E-3.15, R-T14-3): the spec round's commit 130311f on this branch says "code and
  twins follow on this branch", but work-breakdown.md T13c and ruling 6 list only `status/extra_hit.rs`; request
  R-T13c-4 below.
- `docs/mechanics/` untouched on top of the spec round (130311f). Merge note: 130311f and SF18 (1f3a58c on the dev
  branch) both edit `docs/mechanics/04-conditional-bonuses-and-buffs.md`; `git merge-tree` reports a content conflict
  there (both append review notes), and both add a vector at the end of `04.toml` (TV-04-50 there, TV-04-51 here).

### Vectors (T09's twins)

- **TV-03-41** (8 cases): `external`, run by `status::apply::tests::tv_03_41_harmony_detonation_with_external_heat`
  (every pulse, N_rem, detonation value, k_h and window total).
- **TV-04-51** (6 cases): (a) `all_max` and `none`: `external`, `resolve::tests_l3::uptime_override_outside_simulated_is_no_gate`
  (rewritten to the 04 values: active 761.0625 / SC 0.42, off 563.0625 / SC 0.28, no gate or condition; the L3 Mean
  mixture under `simulated` 662.0625, E[SC] 0.35); (a) `simulated` EV: **pending T17v** (the evaluators' mean through
  the probe; the TV-01-28 (c) precedent); (b) (`G`, `dot_factor` in three modes): **pending T17v** since the review
  (no engine function on this branch computes the factors; the EV kernel of T15a does, through T17's probe);
  `resolve::tests_l3::tv_04_51_dot_twice_user_uptime_in_three_modes` checks the compiled `mecha` row and switch per
  mode and re-derives the factors in the test (`twice_factors`).
- **TV-08-33** (10 cases): (a)-(d): `external`, `resolve::tests_l3::tv_08_33_on_off_cycles_of_partial_uptimes`
  (the compiled `CondKind::Switch` cycles and grid values, no switch or condition where no process exists); (e) (the
  per-run phase and P(on) of the MC process): **pending T16** (mc/sim.rs); (f) (Vauban `G`, `dot_factor`): **pending
  T17v** since the review, as TV-04-51 (b) (the test checks the compiled row, the switch under `simulated` and no
  process under `all_max` and `none`).
- **TV-04-15** (3 cases): `pending = "T17v"` → `external`, `resolve::tests_l3::tv_04_15_compression_radius_of_a_direct_impact_from_its_radial_child`
  (since the review: the `multiplies` form on the unmodified Rocket Impact with the `primary_compression` group of
  `data/curated/rules/mult_groups.toml` added to the fixture rules: the compiled G_F factor 1 + bonus 4.2 and 5.608,
  also with the radius effect on the AoE child only, and 4.2 with it on the impact only; Y 431.15 and 134.35 through
  `resolve` (A 1.65, G_F, B_co of the compiled build; C = 1.6 the stage input; ρ_co 26/35 as the vector states, the
  fixture rounds it to 0.7429)).
- `cargo xtask spec-vectors --check`: pending T16 19 (+1), T17v 305 (+4: −2 TV-04-15, +6 TV-04-51 (b) and TV-08-33 (f)).

### Tests

`status::apply::tests::{tv_03_41_harmony_detonation_with_external_heat, external_heat_keeps_its_episode_and_detonates_finitely
(6 pulses, not 17)}`; `resolve::tests_l3::{uptime_override_outside_simulated_is_no_gate, tv_04_51_dot_twice_user_uptime_in_three_modes,
tv_08_33_on_off_cycles_of_partial_uptimes, tv_04_15_compression_radius_of_a_direct_impact_from_its_radial_child}`;
`compile::tests::{compile_partial_uptime_on_composition_rows_is_a_switch, compile_finish_leaves_no_orphan_condition,
compile_user_uptime_on_a_buffs_aiming_condition_follows_t02}`;
`status::extra_hit::tests::elemental_bonus_total_sums_the_mod_bonuses_only`.

### Notes and requests to the manager (work-breakdown.md §2.4)

- **R-T13c-1 (T32, T15a, T16: switches in every mode).** A class (u) buff with 0 < u_e < 1 on a composition row now
  compiles to a `Switch` under `all_max` and `none` too (01 E-1.14's revised `state` line). The T13b statement to T32
  ("under `all_max` and `none` … there are none") still holds for gated combining entries, but not for row switches:
  T32's `BuildSum`/kernel must accept `StateVar::Switch` coefficients on `phys.*`, `elem_nc.*` and `phoenix_talons`
  in every mode (T15a's `ev::gates` splits them like any row gate; MC draws their process, 08 E-8.18).
- **R-T13c-2 (T04, `wfd-data` resolve).** `GameData::resolve` drops an override whose key names an effect by its
  default id (`effect_exists` compares `EffectDef.id`, empty for an effect without a curated id), while the engine
  keys such an effect `<unique>#e<i>` (`lower::effect_id`): a user cannot override, e.g., the fixture's Mecha
  Empowered (`wfd:buff/mecha_empowered#e0`). The T13c tests insert the override after `resolve`. Proposed: T04 accepts
  `e<i>` for an effect without an id (or the pipeline gives every effect an id).
- **R-T13c-3 (T16, E_all of a live state).** MC recombines `ElemOutcome.gated` from the live condition states; it
  takes E_all of that state from `elemental_mod_sum(el, active)` with the same gate factors (`ra.e_all` is the mean
  over the gate states under `elem_mixed`, not one state's).
- **R-T13c-4 (manager: approval of T14-file edits).** This branch changes T14's `status/apply.rs` (`detonate` under
  T-43 external Heat, E-3.15, R-T14-3; its tests `tv_03_41_harmony_detonation_with_external_heat` and
  `external_heat_keeps_its_episode_and_detonates_finitely`) and `status/heat.rs` (`external_detonation_pulses`, doc
  comments), which T13c's Owns line and ruling 6 do not list (the spec round 130311f put R-T14-3's code here). Asked:
  record them as approved, T14 keeping ownership; the T13c acceptance line does not run them (`status::apply`,
  `status::heat` are added to the checks below).
- **Docs for T41**: engine.md §4 (`ResolvedAttack.e_all`), §7.4 (row switches in every mode for class (u)),
  domain-model.md §12.2 (the `CondOverride` row: outside `simulated` a governed uptime is not read).
- **Spec check**: the code shows no spec error. 08 A-14 / G-19 (no DoT detonation in EV) need nothing in compile/,
  resolve/ or status/.

### Review fixes

Applied: TV-04-15 tested on the `multiplies` form (G_F factor) with Y through `resolve`; R_mod from the child's own
ΣRadius (role-filtered radius test); "while aiming" / "while invisible" governed on class (u) buffs (and off under
`none`); `DecideIn.combining` removed; E_all moved to `ResolvedAttack.e_all`, the mean under `elem_mixed`; the `G` /
`dot_factor` cases of TV-04-51 (b) and TV-08-33 (f) pending T17v; the E-3.15 tests named in the checks; R-T13c-4.
Not applied: the `weapon.rs` hunk stays (SF18-R3 is T13c's by the SF18 ruling, see above); `governed` keeps classes
(a) and (b) of non-buff effects (04 §4.3 reads a user's u_e and m_e "only where the table above reads those inputs",
and those columns read none under `all_max` and `none`).

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask spec-sync --check`, `cargo xtask spec-vectors --check`; acceptance `cargo test -p wfd-engine -- compile
resolve status::extra_hit` and `cargo test -p wfd-engine --test spec_vectors --test spec_conformance`, plus `cargo test
-p wfd-engine --lib -- status::apply status::heat` for the E-3.15 tests (R-T13c-4).

---

## 2026-12-02 · Manager · Rulings on T13c

T13c merged (2911c11) together with the spec round on R-T14-3, R-T13b-1 and R-T13b-4 (docs/mechanics 01, 03, 04, 08;
TV-03-41, TV-04-51, TV-08-33). Approved after the fact: R-T13c-4 (T13c's edits of T14's `status/apply.rs` and
`status/heat.rs`, E-3.15), the breaking removal of `compile::conditions::DecideIn.combining` (one literal), the new
field `ResolvedAttack.e_all` (T15a and T16 build test attacks by copying; their branches adopt it at their merge), and
the T-02 governance of `while_aiming` and `while_invisible` on class (u) buffs (04 §4.3, first item). Follow-ups for
the running engine tasks, from the spec round (open-items.md §13): T15a, `ev/gates.rs` splits or folds class (u)
switch gates in every T-02 mode, not only under `simulated` (engine.md §7.4); T16, M_tick(τ) in `mc/sim.rs` (the Mecha
and Vauban second dips on every tick group, Heat pulse, Blast host hit and detonation, never on the Magnetic-break
proc; each predicate from the pin, else the T-02 point mass, else the E-8.18 process at τ), the on/off process only
for the uptimes E-8.18 allows, its state at t = 0 on iff (−φ̂) mod T̂_period < T̂_on, and the MC cases of TV-08-33.

---

## 2026-12-02 · T18b · Bundle placement of curated buffs, custom stats, sets and Incarnon families

T18b implements T19-R8 (ruling 2 of "Rulings on T19 and SF18"): the non-catalogue curated files reach the bundle. No
frozen signature changed (`join`, `attach_effects`, `merge_curated`, `apply_file`, `derive_bundle`, `build`); no
`wfd-model` type changed (the bundle already had `ItemKind::{Buff, CustomStat, IncarnonPerk}`, `SetDef.{bonus,
noncounting, member_scale}`, `Weapon.{family, incarnon}`), so `BUNDLE_SCHEMA_VERSION`, the TypeScript types and the
JSON schema are unchanged.

### Additions (T18's files, `wfd-datagen`)

| Addition | File | What |
|---|---|---|
| `JoinedItemSource::{Buff, CustomStat, IncarnonPerk}`, `JoinedItem.placed: Option<PlacedItem>` (`file`, `kind`, `family`, `max_rank`, `params`), `JoinedSet.{curated, bonus, status, noncounting, member_scale, sources}`, `Joined.incarnon: Vec<JoinedIncarnon>` | `join/mod.rs` | the placed records; `JoinedSet` literals take `..JoinedSet::default()` |
| `join::placed::{place_noncatalogue, placed_kind, set_current_text, UNNUMBERED_FAMILY}` | `join/placed.rs` (new) | `buff/**` and `custom/**` files with a `wfd:` id become items with their kind fields (a buff's `group` from the file, else from its `buff/<group>/` directory; both and different is an error; a custom stat needs `inspiration_key`); a `set/` file fills its `JoinedSet` (the bonus is kept only when the merged status is in the optimizer pool, I-6; its fingerprint is checked against the set's own wiki `Description` or PE `stats`); an `incarnon/` file becomes a `JoinedIncarnon` and one item per perk. Each record is merged like a catalogue item (ids, item scope, stale detection and auto-patching, the R-2 `draft` cap). Errors: duplicate ids, a second file for a set or a family, a perk tier outside 1..=5, two perks at one (tier, index), perk indices that are not 0..n |
| `derive::placed::{family_ids, number_family, place_families, set_fields}` | `derive/placed.rs` (new) | `FamilyId`s in family-slug order; `ItemKind::IncarnonPerk.family`; `Weapon.family` and `Weapon.incarnon` (`IncarnonDef`: the variant column, `native`, perks per evolution by index) on each variant weapon (a variant that is not a bundle weapon, or a weapon named by two families, is an error); `SetDef.bonus`, `noncounting` as item ids (a non-member is an error), `member_scale` (longer than the members is an error) |
| `items::kind_of` / `derive_item` read `PlacedItem` (kind, `max_rank`, `params`; no slot) | `derive/items.rs` | buffs, custom stats and perks land in `items/{buff,custom,incarnon}.json` with stable keys and English names |
| `emit::bundle_files(bundle, weapon_files, enemy_files)` | `emit/mod.rs` | the `data/generated/` layout of a bundle, factored out of `emit` (used by the build and by `tests/placement.rs`) |
| Mod-set identity from the members' PE `modSet` | `join/mod.rs` | pipeline.md §5.1 puts mod-set identity on PE: the wiki's `Gladiator Set` carries the Augur Set's `InternalName` (`Module:Mods/data` rev 2822705), so both `SetDef`s shared `/Lotus/Upgrades/Mods/Sets/Augur/AugurSetMod` (one stable key, one English name, and a `set/` file could not name Gladiator). When every member with a PE record names one `ExportModSet` path different from the wiki's, that path is the uniqueName (one `data.correction` line); a uniqueName still shared by two wiki records is a warning. `full_cache` asserts distinct set uniqueNames and Gladiator's PE path |

### Edits in other owners' files

- `crates/wfd-datagen/src/curated/merge.rs` (T19's loader): `merge_curated` applies files to catalogue items as before
  and then calls `join::placed::place_noncatalogue` instead of warning that non-catalogue files are not placed;
  `apply_file` is now a wrapper of `apply_parts(it, &CuratedParts, current, report)` (`CuratedParts` from a
  `CuratedItemFile` or a `CuratedPerk`; `current` is the upstream-text reader, `effects::current_text` for catalogue
  items); `bare_item` sets `placed: None`. Behaviour on catalogue items is unchanged (T19's merge tests pass unchanged).
- `crates/wfd-datagen/src/validate/checks.rs` (T19): the References kind check accepts a placed buff or custom stat for
  its own file (match arms for the new sources).
- `crates/wfd-datagen/src/curated/cli.rs` (T19): `todo_kind` maps the new sources to `buff`, `custom`, `incarnon`.
- `xtask/src/effect_smoke.rs` (T19): evaluates buffs (scenario `buffs`, parameter defaults, default caster), custom
  stats (scenario `custom`, the `value` default or 1), Incarnon perks of evolutions II-V (`Build.incarnon` on the
  weapons whose line holds them, Genesis installed in both builds; evolution I is "not probed") and set bonuses (the
  counting members equipped in both builds, the bundle with and without the bonus) with the same in/out-of-scope
  probes as weapon mods; set bonuses join the mechanic-id distinctness check and the `N_MECH` pool;
  `Outcome.evaluated_by_kind`. Tests `smoke_evaluates_a_placed_item_of_each_kind`,
  `smoke_reports_a_placed_buff_that_does_nothing`. Weapon-mod results on the committed data are unchanged (382 items,
  470 effects, 1,118 ids).
- `crates/wfd-datagen/src/report/diff.rs` and its snapshot (T18's; ruling 2): the snapshot test renames Serration
  (a named item of the base fixture) instead of popping the last item, so a new fixture extension file cannot change
  it; no other record's index moves.

### Tests

`tests/placement.rs` with the fixture tree `tests/fixtures/placed/curated/` (one file per kind; README.md there): the
merge, the curated-file validators, derive with the committed rules and spec tables, the `data/generated/` files
loaded by `wfd-data` (reference validator, JSON round trip), one test per kind (`placed_buff_reaches_the_bundle`,
`placed_custom_stat_reaches_the_bundle`, `placed_set_bonus_reaches_the_bundle`,
`placed_incarnon_family_reaches_the_bundle`) and a build without report errors. Unit tests `join::placed::tests`
(group from the directory, kind-field errors, catalogue ids are not placed, set fields and stale detection, I-6 for
an unmodelled set, perks, perk errors) and `derive::placed::tests` (set member checks, families onto weapons).

### Regenerated

`data/generated/`: with no buff, custom, set or Incarnon file in `data/curated/`, the only change is the Gladiator Set
fix: `sets.json` (Gladiator Set has `/Lotus/Upgrades/Mods/Sets/Gladiator/GladiatorSetMod`; the sets are numbered in
uniqueName order, so the ids of the sets between the Augur and Gladiator paths change, and with them the `set` field of
their members in `items/{weapon_mod,frame_mod}.json`), `names/en.json` (the Augur Set is named "Augur Set" again), one new stable key,
one correction in `REPORT.md`/`report.json`. Licence: AD-11 interim rule unchanged.

### Review fixes

An independent review of 6486adc raised nine points; all were verified against the code, the task section and 09.

- **Unknown `wfd:` ids of catalogue kinds** (`join/placed.rs`): a `weapon_mod`, `frame_mod`, `aura`, `stance`,
  arcane or `shard` file whose `wfd:` id has no catalogue record (a misspelled `wfd:shard/…`) is a `data.check.references`
  error of the placement. The References check of `validate` accepts every `wfd:` id, and T18b had removed the
  merge's "not placed" warning that used to list such files, so they were dropped silently. Test
  `placed_only_noncatalogue_buffs_and_custom_stats` now expects the error (and a misspelled shard id).
- **09 E-9.60 T(W)** (spec conflict, the spec wins; work-breakdown.md §2.4): T19's `check_incarnon` asked for perks at
  tiers 2..=5 for every family, so a correctly authored Genesis family (domain-model.md §16.10 Furis: tiers 2-4)
  failed `check`, while an evolution-V perk on a Genesis line was placed and then rejected by `wfd-data`'s legality
  (`rules.rs`, `catalog.rs`: 4 tiers when not native). Now `join::placed::evolutions(native)` is T(W) (5 native, 4
  Genesis); placement rejects a perk above T(W); `check_incarnon` (T19's `validate/checks.rs`) asks for 2..=T(W);
  derive (`derive::placed::place_families`) reports a perk outside 1..=T(W) instead of indexing out of range; the smoke
  probes only tiers 2..=T(W) and no longer indexes `Build.incarnon` unchecked. The placement fixture family is
  `native = true` (it keeps an evolution-V perk). T19's own fixture `tests/fixtures/curated/incarnon/pass.toml`
  (Braton, not native, with a tier-5 perk) still passes `check_incarnon`, which tests completeness only; placed, its
  tier-5 perk would be an error (left unchanged: T19's completeness fixture). Tests
  `placed_genesis_family_is_complete_without_evolution_five`, `placed_family_errors` (Genesis tier 5),
  `validate::tests::validate_incarnon_completeness_per_line`, `derive::placed::tests::placed_families_reject_tiers_outside_the_line`.
- **Set-bonus status** (`report/mod.rs`, `emit::merge_report`): `Report.set_bonuses` (set uniqueName → effect status,
  `#[serde(default, skip_serializing_if = "BTreeMap::is_empty")]`, so `report.json` without set files is unchanged)
  and a "Set bonuses" table in `REPORT.md`; `SetDef` itself has no status (request T18b-R3).
- **Perk `upstream`**: placement warns (`data.check.fingerprint`, one line per family file) when perks carry an
  `upstream` text: no upstream record carries perk text, so it is neither fingerprint-checked, auto-patched nor bound
  (T18b-R1 stays open).
- **effect-smoke**: `--dir <d>` (repeatable; relative to `data/curated/` or a path): the ids of the item and set files
  (files with `kind`) and of the perks under `d` join the slug list; an id the bundle lacks is a problem; a directory
  without item files (`overrides/…`) evaluates nothing. This is the batch acceptance of T20-T29 and closes T20-R2.
  `--data <dir>` reads another generated directory. The whole chain (curated files → datagen build → generated files
  → `wfd-data` → smoke) is tested by `effect_smoke::tests::smoke_evaluates_placed_files_of_a_datagen_build`
  (`#[ignore = "full_cache: …"]`, like the datagen full-cache tests; it passes here): the committed `data/curated/`
  plus one buff, one custom stat, an Aero Set bonus and a Genesis family on the Braton Prime, built from the source
  cache; each kind is evaluated (6 subjects, evolution I not probed). `curated_ids_of_a_directory` tests `--dir`.
  `xtask/Cargo.toml` (T01c's) gains the dev-dependency `wfd-datagen` for that test.
- **Docs**: the seven fields of `curated::merge::CuratedParts`.
- **Duplicate set uniqueName**: the warning for a uniqueName shared by two wiki set records uses
  `data.check.references` instead of `data.correction` (no correction was made).

Unchanged: `data/generated/` (the build is identical), the weapon-mod smoke results (382 items, 470 effects, 1,118
ids).

### Requests to the manager (work-breakdown.md §2.4)

| # | Point | State |
|---|---|---|
| T18b-R1 | The validators of pipeline.md §7 run per curated item file (`validate::check_item`); Incarnon perks get only `check_incarnon` (tiers 2..=T(W) present, variant weapons exist) and the placement's structure checks (tiers, indices, ids), not the schema, class, element-order, binding, unbound-number or range checks of an item; and a perk's `upstream` (domain-model.md §16.10 `wiki.Genesis`) is stored but never fingerprint-checked or auto-patched, because no upstream record carries perk text (`effects::current_text` returns `None`). Buffs and custom stats get `check_item` (binding against the stored text) but the same stale-detection gap: no upstream record carries ability text | provisional: placement warns per family file whose perks carry `upstream` (review fix). Running `check_item`'s per-effect checks on perks and reading Incarnon Genesis text (a wiki page reader, `DS:wiki` wikitext) are T19 validator / T05 fetch follow-ups. Proposed before T26 (first Incarnon batch) |
| T18b-R2 | `IncarnonDef.tiers[0]` (evolution I, the form) has no `Build.incarnon` slot | its perks are placed (tier 1) and counted as "not probed" by the smoke; how the engine applies an evolution-I perk is the engine's (09 §13) |
| T18b-R3 | domain-model.md §15.3 marks `draft` entries in results and gives `stale` entries an "auto-updated, not reviewed" badge; `SetDef` (T01a's `wfd-model`) has no status, so a draft or stale set bonus looks verified to the UI, the optimizer and `CalcReport` | provisional: the status is in `Report.set_bonuses` and `REPORT.md` only. Request: a `SetDef.status: EffectStatus` field (`#[serde(default)]` = `verified`; a `wfd-model` change with `BUNDLE_SCHEMA_VERSION`, TS types and JSON schema) for T01a's owner, read by the engine's result marks and the UI badges |
| T18b-R4 | The Gladiator/Augur mod-set identity fix (`join/mod.rs`, PE `modSet` of the members over the wiki's `InternalName`; pipeline.md §5.1 "identity PE first") is outside T18b's Provides and renumbers the `SetId`s between the Augur and Gladiator paths in `data/generated/` (`sets.json`, the `set` field of member items), which T20 and T22 also regenerate | kept: without it no `set/` file can name the Gladiator Set (both records had one uniqueName). Asks the manager to approve it as part of T18b; the merges of T20/T22 resolve `data/generated/` by regenerating |

---

## 2026-12-02 · T20 · Curation batch: primary weapon mods and primary hand tables

T20 writes data only: `data/curated/weapon_mod/{rifle,shotgun,sniper,bow,primary}/` (64 files; `launcher/` has no
item: no primary mod has the wiki Type `Launcher`), `data/curated/overrides/weapons/primary/` (32 files),
`data/validation/coverage/T20.toml` (`min_modelled.weapon_mod = 46`) and the regenerated `data/generated/`. No frozen
interface changed; no code changed.

### What the data hold

- Weapon mods (each file cites its wiki page, the 04 row and WFCD; notes give the decisions): 37 `verified` (the
  Galvanized mods Aptitude, Savvy, Chamber, Hell, Scope; the aiming family Argon Scope, Laser Sight, Bladed Rounds,
  Shrapnel Shot, Catalyzer Link, Nano-Applicator, Spring-Loaded Chamber, Repeater Clip; Primed and Charged Chamber
  (`mult = "chamber"`, first shot); Hunter Munitions, Internal Bleeding, Magnetic Welt (`proc_on_event`); Spectral
  Serration, Proton Jet, Split Flights, Photon Overcharge, Metamorphic Magazine, Dreadful Killshot,
  Necrophagic Vigor, Clip Delegation, Gorgon Frenzy, Kill Switch, Emergent Aftermath, Lie In Wait, Soaring Strike, Aero
  Periphery, Vigilante Offense, Vigilante Supplies; re-curated tier-1 items Semi-Rifle Cannonade,
  Semi-Shotgun Cannonade, Measured Burst), 3 `draft` (Final Tap, Triple Tap, Sudden Justice: `count_within`, R-2),
  6 `no_damage_effect`, 18 `unmodelled` with the reason in `notes` (Aero Agility and Biotic Rounds among them: their
  conditional lines have no 04 §5.3 row, so its data-build rule excludes them; T20-R11, T20-R13). Harkonar Scope is a
  wiki weapon augment (`IsWeaponAugment = true`, no `augment_of` because it names no single weapon; `curate scaffold`
  puts it in `weapon_mod/augment/`): T29's item, not this batch's.
- Primary hand tables of 06 §4.3: Cedo and Cedo Prime `return_time = 5.0` (T18-R16); spool cadences (06 §7.3) of
  Gorgon, Gorgon Wraith, Prisma Gorgon, Soma, Soma Prime, Supra, Supra Vandal, Tenora, Tenora Prime; Kohm and Kuva
  Kohm (`kohm` + `spool`, 06 E-6.18); beam ramp starts of Convectrix (0.6 / 0.8) and Phage (0.7) (Phantasma and
  Phantasma Prime keep the 06 §7.1 default 0.2, T20-R5); Phantasma `charge_fixed`; per-shell reload splits of Strun, Mk1-Strun, Strun Prime, Strun Wraith,
  Corinth, Felarx, Zarr, Kuva Zarr (weapon pages); Komorex `semi_cap = 8`; Tenet Tetra "Grenade Impact"
  `whole_magazine`; gauges of Trumna, Trumna Prime, Battacor (3), Higasa; Miter form magazine 20; Paracyst "Infested
  Harpoon" trigger CHARGE (06 §4.2).
- Tier-1 review (ruling 5 on T19): all 202 non-augment tier-1 primary mods compared with the pinned wiki descriptions:
  numbers identical for all 202; wording differs for 7, of which 3 change the effect (below, fixed by curated files).

### Requests and findings for the manager (provisional choices in the files; nothing edited outside T20's directories)

| # | Point | State |
|---|---|---|
| T20-R1 | The tier-1 importer reads WFCD `levelStats` first (T19-R4); WFCD drops the first line of three wiki descriptions: Semi-Rifle and Semi-Shotgun Cannonade lose "Fire Rate cannot be modified." (the lock), Measured Burst loses "When Aiming:" (applied unconditionally) | fixed for these three by curated files with `upstream.field = "wiki.Description"`; proposal for T18b or T19's owner: when the wiki description has a line WFCD lacks, report it (or prefer the wiki text) so other kinds (T21, T22) are caught too |
| T20-R2 | `cargo xtask effect-smoke --dir <dir>` (the batch acceptance) does not exist: `effect-smoke` takes item slugs only (`xtask/src/effect_smoke.rs`, T19) | ran `cargo xtask effect-smoke <all 64 T20 slugs>` (37 evaluated, all ok) and the full run; the `--dir` option needs T19's file; manager ruling needed: accept the per-slug run as the equivalent, or add `--dir` before acceptance |
| T20-R3 | `wfd-datagen report --coverage <file>` (the batch acceptance) does not exist ("unexpected argument"); `check` enforces the coverage minimums (`data.check.coverage` error below `min_modelled`, verified with 49) | `check` used as the gate; the flag needs T18/T19's CLI; manager ruling needed: accept `check` as the equivalent, or add `--coverage` before acceptance |
| T20-R4 | `derive::weapons::CEDO_GLAIVE_RETURN` can go now that both Cedo files author `return_time` (ruling 5 on T18) | not removed: T18b is changing `wfd-datagen` in parallel and T20's scope is data; the authored value already wins |
| T20-R5 | 06 §7.1 lists the ramp starts of Convectrix, Phage and Embolist (U22.14) but not Phantasma / Phantasma Prime, whose pages give 15 % (`W:Phantasma` L31, `W:Phantasma_Prime` L29) | not authored: the spec value 0.2 applies until 06 §7.1 is amended (review fix; the pages' 15 % is in `phantasma.toml` notes); request: 06 §7.1 adds both with 0.15, then T20 authors `ramp_start = 0.15` |
| T20-R6 | 06 §6.7 says the Battacor charge multiplier ("3 charges does 3x damage", `W:Battacor` L38) is a 04 passive; 04 has no row and `rules/mult_groups.toml` no group | not authored; needs a 04 row and a group (T03b's file) |
| T20-R7 | Motus Setup (04 §5.3, class (c) "after a double / bullet jump landing") has no trigger id; Galvanized Acceleration and Sinister Reach need a beam-length registry row (06 §8.4) | `unmodelled` (allow-listed in T20.toml); requests: trigger `on_landing`, registry row `beam_range` |
| T20-R8 | Volatile Variant: 04 §5.3 puts its +50 % status chance on direct barb hits; `W:Volatile_Variant` §Notes says it "only applies to the explosion" | `unmodelled` pending a ruling (spec round) |
| T20-R9 | Triple Tap duration: description (WFCD, Module:Mods/data, 04 §5.3) 0.2 s at rank 3; the `W:Triple_Tap` stats table 0.5 s | description followed (draft, UNVERIFIED) |
| T20-R10 | Dreadful Killshot: 04 §5.3 reads maximum health (Decision, UNVERIFIED); `W:Dreadful_Killshot` §Notes says current health | encoded as a user count (health_level, default the cap), which covers both; 04 §5.3 may cite the page |
| T20-R11 | Aero Agility "while Aim Gliding" (+100 % reload speed): no 04 §5.3 row (its data-build rule excludes uncatalogued conditional lines) and no aim-glide condition | `unmodelled` (review fix); request: a 04 §5.3 row; provisional encoding in the notes (`while_airborne`, class (c), timing stat, or an aim-glide trigger). Aero Periphery's line has no damage effect (display only, T20-R12) |
| T20-R12 | Set members whose own lines have no damage effect (Vigilante Offense, Vigilante Supplies, Aero Periphery) carry `display.*` effects and `verified`, so they stay in the optimizer pool for their set bonus (T23); `no_damage_effect` would drop them (domain-model.md §15.3) | provisional; the optimizer may want a set-member rule instead |
| T20-R13 | Biotic Rounds "On Weak Point Kill: +150 % Viral and Magnetic Damage and Status Chance for 15s": 04 places only the elements (§5.1, non-combining E[t]; 01 EC-01-53); no 04 §5.3 row gives the trigger, the 15 s or the status-chance part | `unmodelled` (review fix); request: a 04 §5.3 row; provisional encoding in the notes |
| T20-R14 | Kohm, Kuva Kohm: 06 §7.4 says the data attack "Single Pellet" only feeds E-6.18 and is not evaluated on its own; no `AttackRole` or `AttackFireOverride` field marks such a feeder attack, so it stays an ordinary firing attack in the bundle | gap noted in both files; request (T18 / T19 owner): a role or override field for it, then T20 sets it |
| T20-R15 | Dreadful Killshot, Necrophagic Vigor at ranks 2 and 3: "Capped at 360%" with steps 14 % / 16 % either clamps the sum (reaches 3.60) or counts whole steps only (3.50 / 3.52) | encoded as whole steps (no value cap in the stack model), both readings in the notes (UNVERIFIED); request: a capped-sum construct if (a) is wanted |
| T20-R16 | 09 X-RANK lists Gorgon Frenzy's duration as the table 0.75, 2, 2, 3 s; W:Gorgon_Frenzy's stats table gives the proportional 0.75 / 1.5 / 2.25 / 3 s; Kill Switch and Emergent Aftermath have the identical PE series but no X-RANK row (proportional by default) | followed 09 (review fix): Gorgon Frenzy `duration_rank = { table = [0.75, 2.0, 2.0, 3.0] }`, the other two `linear`; request: 09 X-RANK settles the three together |
| T20-R17 | The rank-scaling validator (T19) does not compare durations with the PE rank texts, so a missing `duration_rank` passes `check` (the aiming family had none: 9 s at every rank) | aiming family fixed (`duration_rank = "linear"`, 9·(r + 1)/6 s, review fix); request to T19's owner: extend the check to durations, so T21's Hydraulic Crosshairs, Sharpened Bullets, Embedded Catalyzer, Pressurized Magazine are caught |

### Acceptance

`cargo run -p wfd-datagen -- check` (exit 0, 320 warnings: the added ones are unbound numbers of the 18 `unmodelled`
files); `build --offline --out target/gen1`, `--out target/gen2`, `diff -r` with each other and with `data/generated`
(identical); coverage minimum enforced by `check` (T20-R3); `cargo xtask effect-smoke` over every T20 item and the full
run (418 items, 1,220 mechanic ids distinct, at most 3 `mech.<n>` signatures) (T20-R2). After the review fixes: `check` exit
0 (320 warnings), `build --offline` identical to `data/generated`, `effect-smoke <all 64 T20 slugs>` 37 items evaluated,
49 effects probed, 6 not probed (weapon-panel stat), at most 3 `mech.<n>` signatures; the literal `report --coverage`
and `effect-smoke --dir` still fail (T20-R2, T20-R3).

---

## 2026-12-02 · T22 · Curation batch: melee mods, stances, exalted-weapon mods

T22 writes `data/curated/weapon_mod/melee/` (68 files), `data/curated/weapon_mod/exalted/` (2), `data/curated/stance/`
(95) and `data/validation/coverage/T22.toml`, regenerates `data/generated/`, and fixes Quassus Prime's heavy daggers
(carried from T18) in T03c's 9-C table. Order of work: `data/curated/priority.toml` (parity set first). No interface
changed.

### Items and statuses

| Directory | verified | draft | no_damage_effect | unmodelled (reason in `notes`) |
|---|---|---|---|---|
| `weapon_mod/melee/` (every melee-family weapon mod tier 1 left `unmodelled`) | 28 | 1 (Strain Infection) | 17 | 22 |
| `weapon_mod/exalted/` | 0 | 2 (Chromatic Blade, T22-R3; Reactive Storm, T22-R13) | 0 | 0 |
| `stance/` (all 95 stance items) | 63 | 0 | 26 | 6 |

- Verified melee mods: Condition Overload, Galvanized Elementalist / Steel / Reflex, Blood Rush, Weeping Wounds, Proton
  Snap, Berserker Fury and its Flawed form (stack timer left at the model default: a timing stat with an external
  trigger enters as u_e × max value, 04 §4.3), Quickening, Killing Blow, Enduring Affliction, Enduring Strike, Relentless
  Combination, Power Throw and its Flawed form, Volatile Rebound, Volatile Quick Return, Combo Killer, Shattering
  Impact, Sentient Incision, and the seven Tennokai mods (Mentor's Legacy, Master's Edge, Condition's Perfection,
  Dreamer's Wrath, Opportunity's Reach, Discipline's Merit, Truth's Flame). Every Tennokai mod carries its window entry
  (07 E-7.17, the T19 rule); Opportunity's Reach (2.8 / 3.2 / 3.6 / 4.0 s), Discipline's Merit (7 / 6 / 5 / 4),
  Truth's Flame (30 / 40 / 60 / 120 %), Chromatic Blade and Reactive Storm use rank tables (WFCD levelStats, wiki stats
  tables), the rest the linear curve; every rank passes the Rank-scaling check.
- `no_damage_effect`: the seven Conclave-exclusive mods (Module:Mods/data `Conclave = true`), utility (Guardian Derision,
  Healing Return, Life Strike, Parry, Flawed Parry, Dispatch Overdrive, Motus Impact, Spring-Loaded Blade, Tek Gravity),
  Astral Autopsy (archmelee scan); 21 Conclave-only stances and the 5 fixed exalted / pseudo-exalted stances without a
  D:Stances table (Razorwing, Landslide, Shattered Lash, Whipclaw, Blade Storm; 07 E-7.0b).
- `unmodelled`: 16 companion mods (beast claws, Helminth Charger; 00 §1.3, T18-R7), Combo Fury and Mark of the Beast
  (buff the secondary weapon: cross-weapon), Energy Channel (out of scope, 04 §5.3),
  the melee and zaw riven placeholders (rivens are user input), Maiming Strike (T22-R6, `allow_unmodelled`), and the 6
  beast-claw postures in `stance/`.
- Stances with a combo table are `verified` with no effects: a stance mod has no stat line (W:Stance L9); its damage
  effect is its tier-2 combo table (07 E-7.0, E-7.0b) and its 9-D CO ratios. `no_damage_effect` would drop them from
  the optimizer pool (`EffectStatus::in_optimizer_pool`), `unmodelled` would badge them as not modelled (I-6).
- Tier 1 (103 `auto` / `no_damage_effect` melee-family items, 18 of them archmelee): WFCD max-rank text and wiki
  `Description` compared item by item; the numbers are identical for all of them (ruling 5 on T19). They stay tier 1.
- `draft`: Strain Infection from the 04 §9 Strain row (UNVERIFIED there): `cd_rel` 0.40 `per = ["set_piece"]` (+0.20 per
  Cyst, 2 Cysts per piece), Cysts always grown (no companion-state trigger for the class (c) condition), and only the
  warframe and melee pieces are countable (companion builds are outside the bundle, 00 §1.3).
- Coverage: `data/validation/coverage/T22.toml` `weapon_mod = 48`, `stance = 89` (checked: 49 fails `check`).

### Edits of other owners' files (CONTRACTS.md edit, carried item from the T18 rulings)

- `data/curated/rules/melee/attack_triggers.toml` (T03c): both Quassus heavy rows (9-C, "First / Second Heavy Attack -
  Ethereal Daggers") also list `/Lotus/Weapons/Tenno/Melee/Warfan/TnBrokenFrameWarfan/TnBrokenFramePrimeWarfanWeapon`,
  the wiki InternalName of Quassus Prime (`Module:Weapons/data/melee` rev 2820919 L13494) that the bundle keeps as its
  uniqueName because the Public Export carries `/PrimeQuassus/PrimeQuassusWeapon` instead (T18 review fixes, T18-R8).
  The PE path stays listed, so the row also resolves once the join maps the record to the PE path. Effect: Quassus
  Prime's `HeavyDef` now spawns its daggers (`data/generated/weapons/melee.json`); two report warnings fewer.
- `crates/wfd-model/tests/melee_tables.rs` (T03c): `QUASSUS` lists the same third path, so
  `attack_triggers_are_exactly_the_9c_map` keeps checking the table exactly.

### Requests and findings (work-breakdown.md §2.4; files of other owners, not changed)

| # | Point | Evidence | Proposal |
|---|---|---|---|
| T22-R1 | Melee Duplicate and Melee Animosity (named in the T22 row) are weapon arcanes, not mods | catalogue source Arcane, uniqueNames `/Lotus/Upgrades/CosmeticEnhancers/Offensive/ReplayLightCritHits`, `…/HeavyCritOnRegularMelee`; `validate::checks::check_references` accepts only `weapon_arcane`/`frame_arcane` files for an Arcane source, and the loader requires the kind of the directory, so a `weapon_mod/melee/` file cannot carry them | T23 authors them in `weapon_arcane/melee/` (encodings: domain-model.md §16.13, fixture `data/fixtures/mini/items/weapon_arcane.json`) |
| T22-R2 | Chromatic Blade and Reactive Storm are `frame_mod` items in the bundle | authored as `kind = "weapon_mod"` in `weapon_mod/exalted/` (accepted for a Mod source); the T22 coverage file counts them as `weapon_mod` (directory kind) while `REPORT.md` counts them as `frame_mod`; no validator rejects a second curated file with the same `id` | manager: rule on the kind of exalted-weapon augments (curated directory vs bundle kind) so the coverage count and the report agree; T19: a duplicate-`id` guard across curated files. Until then T24 must not add `frame_mod/` files for them (duplicate id). Further exalted-weapon augments with damage effects not authored here, to assign: Enraged, Primal Rage (04 §5.6), Concentrated Arrow, Accumulating Whipclaw, Blending Talons, Rubble Heap, Aegis Gale |
| T22-R3 | Curated item parameters never reach the bundle | `crates/wfd-datagen/src/derive/items.rs` L416 `params: Vec::new()`; `wfd-engine/src/compile/lower.rs` (≈L1520) then records "conversion parameter missing" for Chromatic Blade's `to = { param = "element" }` | T18b (or T18) copies `CuratedItemFile.params` into `Item.params`; Chromatic Blade stays `draft` until then |
| T22-R4 | `cargo xtask effect-smoke` cannot pass for 4 correctly encoded items (34 problems, all theirs) | (a) `Per::ComboTierAboveOne` lowers to `coef·M − coef` (lower.rs `Per::ComboTierAboveOne`), and `effect_smoke::delta` sums coefficients per slot ignoring their variables, so Blood Rush and Weeping Wounds read as "no change"; (b) `counter_bonus` under `all_max` lowers to a constant on `params.stat` (lower.rs `Mechanic::CounterBonus`), but `probe_of` probes a mechanic target only on the mechanic set and the `mech.`/`xh.` slots, so Power Throw and Flawed Power Throw read as "no change". The encodings are those of domain-model.md §16.13 and the mini fixture | T19 (owner of `xtask/src/effect_smoke.rs`): compare coefficient sets by (slot, variables), and probe `counter_bonus` on `params.stat`. Left failing (not worked around in the data) |
| T22-R5 | Acceptance commands not implemented | `cargo xtask effect-smoke --dir <dir>`: no `--dir` option (run with the batch's slugs instead); `wfd-datagen report --coverage <file>`: no `--coverage` option (`check` and `report` enforce every coverage file) | T19 adds both options, or the acceptance text changes |
| T22-R6 | Maiming Strike (parity set) cannot be encoded | slide strikes are Normal Attack instances that the schedule flags SLIDE (`schedule/melee.rs`, 07 §7.5); no bundle attack has the role `slide` and `HitFilter.flags` knows `tennokai` only, so `scope = { attacks = { any_of = ["slide"] } }` matches nothing | engine: an instance flag `slide` (like `tennokai`, DC-6); then `stat = "cc_rel"`, 1.50, bind `n1%`. Listed in `allow_unmodelled` |
| T22-R7 | Truth's Flame: 04 §5.3 has the +1.20 as a plain Tennokai gate | `W:Truth%27s_Flame` L27 "The damage bonus is only active following the first kill"; stats table "Chained Tennokai Damage"; a Tennokai kill also grants an additional 4 s Tennokai opportunity (a window extension) | encoded as the spec's plain gate (`base_dmg` 1.20, scope `tennokai`, no trigger; the spec wins, §2.4); spec owner: 04 §5.3 should state the condition (class (c) after a Tennokai kill), then the file gains the `when` |
| T22-R8 | Sentient Incision is equippable on every melee weapon | `Module:Mods/data` L23920: `Type = "Venato"`, no `CompatibilityTags`, no `IsWeaponAugment`; bundle `compat.categories` empty | the effects are scoped to Venato / Venato Prime; legality (T04/T18) should restrict the item to them |
| T22-R9 | Glaive heavy detonations carry no `heavy` role | `data/generated/weapons/melee.json` Glaive `throw_recall_explosion` roles `radial, explosion`; 07 §9.4 calls it "explosion, heavy" (heavy-only bonuses and crit doubling) | T18 (`rules/attack_roles.toml`) adds `heavy` to the recall explosions; Killing Blow and the ×2 heavy crit of Galvanized Steel / True Steel do not reach them now |
| T22-R10 | Flawed Sure Shot (a pistol mod) scaffolds into `weapon_mod/melee/` | wiki `Type = "{Pistol}"` (data typo) falls to the default branch of `curated::cli::scaffold_path` | left tier 1 (`auto`); `scaffold_path` could strip braces |
| T22-R11 | `overrides/weapons/melee/` stays empty | no melee hand table of 06 §4.3 / 07 §4.4 is assigned there (the 9-A … 9-E tables are T03c's `rules/melee/`) | none |
| T22-R12 | The Condition Overload and Blood Rush examples scope to `slots = ["melee"]` | domain-model.md §16.3, §16.11; every exalted melee weapon has bundle slot `exalted` (`data/generated/weapons/exalted.json`, class `exalted_melee`, category Melee) and `scope.rs` `weapon_ok` rejects a slot outside the list, so the examples would drop Exalted Blade, Desert Wind, Valkyr Talons …; 04 §5.3 rows carry no slot restriction | architecture owner: the examples list `["melee", "exalted"]` (or drop the slot scope). T22's Condition Overload, Blood Rush and Weeping Wounds use `["melee", "exalted"]` |
| T22-R13 | `cargo xtask effect-smoke` cannot equip a frame-slot augment on its exalted weapon | `effect-smoke --verbose reactive_storm` → "0 items evaluated … not probed: 2 (item kind the smoke cannot equip yet)" (both bundle records are `frame_mod`, T22-R2) | T19: an equip path for frame mods whose effects name an exalted weapon (Desert Wind, Exalted Blade). Reactive Storm stays `draft` until it shows both effects reaching Desert Wind |

Remaining in the batch's scope: none of the melee-family weapon mods is left without a status; the unmodelled ones are
listed above with their reason. Warning `data.check.upgrade_types` on Power Throw and Flawed Power Throw is expected
(`WEAPON_DAMAGE_AMOUNT` maps to A_w, 04 §3.4).

### Checks

`wfd-datagen check` (exit 0, 291 warnings), `build --offline --out target/gen && diff -r target/gen data/generated`
(identical), coverage minimum enforced, `cargo test -p wfd-model --features curated --test melee_tables`,
`cargo test -p wfd-datagen` and `-- --ignored full_cache`, `cargo xtask effect-smoke <the 70 slugs>` (24 items pass,
Blood Rush, Weeping Wounds, Power Throw, Flawed Power Throw fail by T22-R4), DoD list of work-breakdown.md §2.3.

### Review fixes

- Condition Overload, Blood Rush, Weeping Wounds: weapon scope `slots = ["melee", "exalted"]` (was `["melee"]`, which
  excluded every exalted melee weapon; T22-R12).
- Truth's Flame: the spec's plain Tennokai gate (T22-R7 rewritten); the 4 s opportunity and the "+1 'Truth'" line
  (Syndicate radial effect, not a mod set) are ignored numbers with their reasons.
- Strain Infection: `draft` from the 04 §9 row (was `unmodelled` with the wrong claim that 04 has no row).
- Reactive Storm: `draft` (no smoke proof, T22-R13).
- Berserker Fury, Flawed Berserker Fury: the UNVERIFIED stack timer is gone; 04 §4.3 (timing stats with external
  triggers enter as u_e × max value) is cited for why the timer does not enter.
- Acceptance after the fixes: `check` exit 0 (291 warnings), `build --offline` identical to `data/generated/`, coverage
  enforced through `check` (49 fails); `cargo xtask effect-smoke <the 70 weapon-mod slugs>`: 29 items evaluated,
  25 pass, 34 problems, all Blood Rush (13), Weeping Wounds (13), Power Throw (4), Flawed Power Throw (4) by T22-R4
  (left failing, the four stay `verified`: their encodings are those of domain-model.md §16.11 / §16.13 and the
  defect is the tool's; the manager accepts the red item or T19 fixes the tool). `report --coverage` and
  `effect-smoke --dir` still do not exist (T22-R5).

---

## 2026-12-02 · Manager · Rulings on T18b, T20 and T22

T18b merged (26487ee); T20 and T22 merged (2b79cc1). New manager-added task: T19b (curation tools follow-up, high;
work-breakdown.md).

1. **Approved**: T18b-R4 (mod-set identity from the members' Public Export `modSet`, the Gladiator/Augur fix); T18b's
   edits of T19's `check_incarnon` (09 E-9.60 T(W), the spec wins) and of `xtask/Cargo.toml` (dev-dependency); the
   Quassus Prime 9-C alias in T03c's files (T22).
2. **Known red acceptance**: `cargo xtask effect-smoke` reports 34 problems on the dev branch since the T22 merge. They
   come from T19's tool (T22-R4: dynamic coefficients compared by slot only, `counter_bonus` not probed on
   `params.stat`), not from the data. `effect-smoke` is a batch acceptance, not part of the §2.3 Definition of done;
   T19b makes it green. Until then a curation batch reports only the problems its own items add.
3. **To T19b**: T22-R4 (smoke comparison), T22-R13 (equip a frame-slot augment on its exalted weapon), T20-R3 and T22-R5
   (`wfd-datagen report --coverage`), T22-R2 (a validator against two curated files with one id; the exalted augments
   stay `kind = "weapon_mod"` in `weapon_mod/exalted/`, and the coverage counts follow the directory kind), T20-R17
   (rank-scaling check of durations), T18b-R1 (per-effect validators for Incarnon perks; stale detection for Incarnon,
   buff and custom-stat text where an upstream reader exists), T18b-R3 (`SetDef.status`), T19's
   `incarnon/pass.toml` fixture (09 E-9.60), T20-R4 (remove `CEDO_GLAIVE_RETURN`), T20-R14 (a role or override field
   for the Kohm feeder attack), T22-R3 (curated item parameters reach the bundle: `derive/items.rs` writes
   `params: Vec::new()`, so Chromatic Blade's conversion parameter is missing at L1), T22-R9 (the Glaive detonations'
   `heavy` role, 07 §9.4, in T18's attack-role rules), T22-R10 (`scaffold_path` strips the braces of a wiki `Type`).
4. **Applied by the manager**: testing.md §3's effect-smoke synopsis names `--dir` and `--data` (T18b); domain-model.md
   §16.3 and §16.11 examples scope Condition Overload and Blood Rush to `slots = ["melee", "exalted"]` (T22-R12; 04 §5.3
   has no slot restriction).
5. **Collected for one triage after T21, T24 and T29** (spec rows, constructs, legality): T20-R1, R5, R6, R7, R8, R9,
   R10, R11, R12, R13, R15, R16; T22-R1, R6, R7, R8, R11. Until then each stays as the batch encoded it (unmodelled,
   draft or the spec's reading), as recorded in its row.
6. **Frontend**: two `LoadoutPane.test.tsx` tests timed out at 5 s once under load at the T20/T22 merge and passed on
   rerun; T38 (end-to-end completion) makes them robust (open-items.md §14).

---

## 2026-12-02 · T15a · EV kernel and steady metrics

T15a implements the EV kernel of 08 E-8.9 (engine.md §7.1), the live-count law of E-8.3, the sequential-pellet CO
count of E-8.10, the proc event of E-8.2 with the RAG mixing of E-8.27, DoT registrations with the two-time
expectations of E-8.9 step 4b and the cap survival of E-8.11, gate splitting (engine.md §7.4), the steady fixed point
and metrics of E-8.13/E-8.14 (Little's law, E-8.6 at the arrival, E-8.7), the steady condition forms of 04 E-4.9 /
08 E-8.15b, the hit metrics of 08 §10 and the `Score` constructors. `instance.rs` (T14) is not changed: the kernel
builds `InstanceOutcome` as engine.md §2.1 (R-T14-8) states. Affected tasks: T15b (`Engine::ev`, the window walk reads
`ev::kernel::event` per shot, `EvState`, `DotTerm::tick`/`survival`, `ev::steady::strip_counter`), T15c (`Kernel::score`
on `ev::steady`, bounds), T16 (EV vs MC), T17 (probes of these quantities).

### Additions (all new public items of T15a's files; nothing frozen changes)

| Item | File | What |
|---|---|---|
| `point(cx, ra, inst, st, view) -> PointOut` | `ev/kernel.rs` | the frozen point form, now implemented: pellet `st.pellet` with the earlier pellets of the same attack as siblings; Heat split from the marginals (`HeatDist::from_marginals`); no mechanics (it has none) |
| `EvState { point, live: [LiveCount; N_ST], heat: HeatDist }`, `EvState::{of, fresh, fresh_in, presence}`, `fresh_point`, `switch_uptimes` | `ev/kernel.rs` | the consumer state the kernel reads: E-8.3 inputs per status under the view's caps (`caps_og` on the overguard view), the Heat live/dead split of E-8.6. `PointState` lacks the split and the siblings; T15b/T15c use `EvState` and `event` |
| `InstanceSpec`, `InstanceEv`, `instance(cx, mechs, ra, shot, spec, es, sib, view, rag)` | `ev/kernel.rs` | one instance in one RAG branch: E-8.9 steps 1-6 (`GroupModel`: E[Y·c·Deb·Arm] as a sum of products over the groups PUN, COL, VIR/MAG, ARM and the sibling-extended CO indicators), own procs (E-2.12-E-2.14 with the Tau law, beams E-2.3, nullified procs), the mechanics through `mechanic_impl` (`ev_instance`, `ev_procs`, `ev_tier_factor`), derived hits on the enemy side, DoT registrations |
| `EventEv`, `InstanceSummary`, `event(cx, mechs, ra, shot, es, view)`, `shot_instances` | `ev/kernel.rs` | one proc event (E-8.2): pellets with weights (frac(MS), T-41, shot weight), Melee Duplicate copies as later instances (08 §4.2), η, π (forward pass), c, m, v, the DoTs with the event's later procs (`DotTerm::later`), RAG branches mixed per event (TV-08-30) |
| `CoTerm`, `TickSide`, `tick_side`, `tick_type`, `view_layer`, `ragdoll_rho` (E-8.27), `child_instances` (06 E-6.24 in the evaluators) | `ev/kernel.rs` | |
| `LiveCount` (`poisson`, `of_events`, `for_each`, `expect`, `pmf`, `mean`, `presence`, `p_zero`, `p_cap`, `lambda0`, `max_n`), `zt_lambda`, `poisson_binomial`; `capped_poisson_mean` implemented | `ev/poisson.rs` | E-8.3 in log space (no underflow at large μ) |
| `CritModel`, `CritDeltas`, `TierMarginal` (`three()` for `TierOutcome::Expected`), `ArmModel`, `HeatDist`, `arm_expect`, `expect_with_distinct_pred` (E-8.9 step 4a) | `ev/joint.rs` | |
| `Siblings`, `SiblingPass`, `group_of`, `group_presence`, `indicator`, `expected_n`, `distinct_law`, `own_procs` | `ev/distinct.rs` | E-8.10 (KND and LIF one group) |
| `ProcCount`, `surviving`, `DotTerm` (`tick`, `survival`, `scaled`), `stream_survival` | `ev/dot.rs` | E-8.11 |
| `refresh_single`, `independent`, `shared_lose_one`, `shared_lose_all`, `no_refresh_single`, `consume_single`, `steady_stacks`, `SteadyStacks`, `plain_hit`, `reset_cycle_mean` | `ev/cond_stacks.rs` | 04 E-4.9, 08 E-8.15b |
| `GateCase`, `gate_prob`, `split`, `resolutions` | `ev/gates.rs` | engine.md §7.4 with T13b's priority (the order of `GateSet.ids`); `linearized` or `elem_approx` → `ev.approx.gate_split_limit` (R-T13b-2) |
| `Slot`, `Period` (`one`, `of_ranged`, `of_melee`, `count`), `EventCounts`, `durations_us`, `strip_counter` (E-8.6), `steady_strip` (E-8.7), `Arrival`, `SteadyIn`, `SteadyView`, `SteadyOut`, `steady_view`, `steady_of`, `steady_ranged`, `steady_melee`, `sniper_pmf`, `SniperShot` | `ev/steady.rs` | E-8.13, E-8.14; 06 E-6.16a |
| `HitOut`, `hit_infight`, `hit_fresh`, `ammo_window`, `first_shot`, `fresh_event` | `ev/hit.rs` | 08 §10 |
| `Score::{of_value, ttk_killed, ttk_extrapolated, ttk_never, as_bound}` | `ev/score.rs` | E-8.26 constructors |

### Stage-registry entries (`stage_registry.rs`, T09's file, the C-21 rule)

`heat_strip_counter` (steady `{ lambda, d, h_up, h_dn }` → E-8.7; window `{ d, h_up, h_dn, events: [[t, η]], tau }` →
E-8.6; one entry, P3-5: the window function exists because the steady arrival state needs E-8.6 on the periodic list,
so T15b has nothing left to extend), `live_count` (E-8.3), `dot_survival` (E-8.11, Little's law), `cond_steady` (04
E-4.9, 08 E-8.15b), `sniper_combo` (06 E-6.16a on the shots of T08a's `schedule` adapter), `steady_period` (E-8.14 on
a melee period of E-7.37). Inputs and outputs are in each adapter's doc.

### Edits in other owners' files

- `stage_registry.rs` (T09): the six entries above and two sentences of the module doc.
- `spec_constants.rs` (T13): section `08 EV kernel and steady metrics (T15a)` with `EV_LAMBDA0_REL_TOL` (E-8.3),
  `EV_POINT_MASS_EPS` (E-8.3), `EV_TAIL_EPS` (E-8.3), `EV_STEADY_TOL`, `EV_STEADY_MAX_ITER`, `EV_STEADY_DAMP_FROM`
  (E-8.13), `EV_CHAIN_REPEAT_TOL`, `EV_RENEWAL_MASS_EPS` (E-8.15b).
- `crates/wfd-engine/Cargo.toml` (T17): dev-dependency `criterion = { workspace = true }` and `[[bench]] name =
  "steady"` (no new workspace dependency).
- New test files beside T15a's: `ev/kernel_tests.rs` and `ev/steady_tests.rs`, the `#[cfg(test)]` modules of
  `kernel.rs` and `steady.rs` (`#[path]`; `kernel::tests` is `pub(crate)` for the fixture helpers the other `ev` tests
  share); T15a's files by extension of its Owns line.
- `crates/wfd-engine/benches/steady.rs` (T15c's Owns line): created for T15a's acceptance line (the Braton steady
  evaluation and one kernel event); T15c extends it.
- Twins (T09's, R-T09-6): every `pending = "T15a"` line is gone (35): stage cases of the adapters above (TV-02-13,
  TV-04-14, TV-04-47, TV-06-08(b), (c), TV-07-28's two dps_burst cases, TV-08-04, -08, -10, -24, -26, -29) and
  `external` cases naming the T15a unit test that checks every expected value (TV-00-01 steps 5, 8 (both), 9, 10 state
  A; TV-04-08, TV-04-28 (4); TV-06-27 Kuva Bramma per shot, Zymos [body], [head]; TV-08-09, -11, -17, -19, -25 (a),
  (b), -28 (2), -30, -31, -32 (3)). No case was re-pointed to T17v. Cases of other tasks that T15a's code makes pass
  (the rule of this task): TV-08-07 (4 window cases, `heat_strip_counter`), TV-08-21 (both cases; the second external
  on `ev::joint::tests::tv_08_21_corrosive_and_heat`) and TV-00-01 step 10 state B (external on
  `ev::kernel::tests::tv_00_01_step_10_state_b`) were pending on T15b; their markers are removed.

### Choices where the spec leaves room or the implementation approximates (documented in the code)

Revised by the review fixes below: what the first version listed as items 5, 7 and 10 is now implemented as the spec
states; the remaining departures are requests (next section), not choices.

1. `TierMarginal::three`: when Puncture moves CC across an integer the marginal tier law spans more than the three
   tiers of `TierDist`; the tiers above base + 2 fold into base + 2 with their crit mass (E[c] unchanged).
2. Mechanic procs (`ev_procs`) join the instance's presence as independent of its own procs; the Encumber coupling of
   02 E-2.17/E-2.18 (y0, y1 of the forward pass) is not modelled (the T14 approximation of open-items.md §11).
3. Derived hits: `weight·E[c]·Σ w_t·u_t·E[Deb]·E[A]` with the parent's E[Y] in `w`; the CO correlation of an extra hit
   with the debuff groups is not expanded.
4. ELE/GAS "+1" per tick group: shared by the group's events in proportion to their presence π (Decision of E-8.11);
   the group is formed from the periodic occurrences whose ticks land on the same grid time.
5. Hit metrics: one parent hit is one shot record (slot) of the period; `hit_infight` adds the period's Little's-law
   DoT per slot.
6. Every class (c)/(u) switch a term of the build reads is evaluated on and off (E-8.9 step 4c; a `Switch` condition
   exists only for a nonlinear use, `compile::conditions`), together with L3's gates, up to `MAX_SPLIT_GATES` (4);
   beyond, switches stay at u_e and `ev.approx.gate_split_limit` is warned (engine.md §7.4).

### Requests to the manager (work-breakdown.md §2.4)

- **R-T15a-1 (spec conflict).** 06 E-6.24 puts the Zymos stun gate on the headshot-only children ("and, for Zymos,
  the target can be stunned"), so the explosion itself would vanish on an overguarded target; TV-06-27 gives 1
  explosion and 0 spores there. Provisional: the vector (`child_instances` gates the descendants of the stun-gated
  attack, not the attack itself). Proposed: 06 E-6.24 "… and, for the children of a stun-gated attack (Zymos spores),
  the target can be stunned".
- **R-T15a-2 (performance; acceptance item not met).** `cargo bench -p wfd-engine --bench steady -- --quick` on this
  machine (4 cores shared with other agents' builds while measuring): `steady_ranged` (burst + sustained, armor view,
  Braton) 37.5 µs [36.0, 37.9], one kernel event of 2 pellets 2.57 µs [2.55, 2.65] after the review fixes (the first
  version measured 24.5 µs and 1.9 µs on a quieter machine); engine.md §13's `Steady` target is ≤ 1 µs (CI within
  2×). The acceptance line is not met and stays visibly failing. The cost is the exact
  enumerations of E-8.9 (PUN × COL, COR × Heat per instance), the per-tick states of Little's law and the per-view
  fixed point. The review fixes removed the per-iteration window counting (`Windows`, computed once per period) and
  the heap allocation of the Heat event lists; the remaining `Vec`s (`SteadyView.events`, `arrivals`, the window
  table) are per call, not per iteration. Proposed: the 1 µs `Steady` target applies to T15c's optimizer kernel
  (`Kernel::score` with tables precomputed per scenario, engine.md §7.9), and T15a's acceptance measures the reference
  evaluator against a target the manager sets (or is ruled informational until T15c).
- **R-T15a-3.** E-8.6 lives in `ev/steady.rs` (`strip_counter`), not in T15b's `ev/heat.rs`: the steady arrival state
  needs it; T15b's window walk calls it (or moves it with a re-export).
- **R-T15a-4 (frozen signature).** The frozen `point(cx, ra, inst, st, view)` carries no mechanics (`EvalCtx` holds
  the attack's dynamic terms, not its `MechSet`), while engine.md §7.1 says it calls them. Done: `point_with(cx, mechs,
  ra, inst, st, view)` (a new function, the smallest backward-compatible change) calls them and applies the enemy side
  to their derived hits; `point` is `point_with` with none. Proposed engine.md §7.1: "`point_with(cx, mechs, …)` …
  calls the attack's mechanics …; `point` is the form without mechanics; the evaluators use `event_unit` (one proc
  event with its zero-delay children)". The point forms cannot be exact for the Heat live/dead correlation (the
  marginals of `PointState`); the evaluators use `EvState`.
- **R-T15a-5.** `Engine::ev` (`lib.rs`, T17's file) still reads `todo!("T15a")`, while work-breakdown.md gives
  `Engine::ev` to T15b (its Provides line); T15a leaves it to T15b, whose window walk produces `EvOut`
  (`dps_window`, series, pending DoT). The label is not edited here (T17's file).
- **R-T15a-6 (departure: stack gates).** A split class (b) gate (L3's `GateSet`) is a binary state on with probability
  `E[stacks]/m` at its full count (mean-preserving, exact for a single stack); 01 E-1.14 / 08 E-8.15 ask for the state
  distribution P(stacks = k), k = 0..m, with a resolution per k. Provisional: the binary split. Affected: multi-stack
  gated element and set-override rows (no vector yet). Proposed: keep it (bounded cost) or extend `ev::gates` with
  per-k resolutions for m ≤ 4.
- **R-T15a-7 (departure: DoT seeds).** The DoT seed of an instance takes `E[Y·c·N] = E[Y·c]·E[N]`: the Tau indicator of
  the CO count and the Tau-dependent proc count are not expanded jointly (E-8.11 wants the pairs of S_ι with m_{s,ι}
  expanded); `co_dot_mode = per_tick` reads the seed-time count. Affected: Tau builds with CO (no vector). Proposed:
  accept as a documented approximation (gap class G-2) or expand the Tau group in the seed (cost ×|Tau support|).
- **R-T15a-8 (data: forced ragdoll).** E-8.27's r_f has a forced part (`CrowdControl::Ragdoll` of weapon or stance
  data, 02 E-2.13); the bundle carries no forced crowd control yet (R-T14-4, T16's note "none in the bundle yet"), so
  the steady r_f is the Lifted part `π_LIF,f·P_LIF(t_f)` only. When the data arrives, `EventEv` needs the forced part
  per instance (`ShotRec.melee` or `ResolvedAttack`).
- **R-T15a-9 (Decision: s_flat window mean).** E-8.13's ARM factor of permanent flat strips is the mean over the shots
  of [0, t_win] of the uninterrupted (burst) or real (sustained) schedule. Provisional: the steady period repeated from
  t = 0 (the uninterrupted schedule of a constant-rate attack), stretched by 1/ρ for `dps_sustained` instead of the
  real schedule with its reloads; qualifying hits are the direct (non-radial) instances with their weights (as the
  simulator counts them, 05 §9.4 not refined); a DoT tick uses its seed shot's s_flat. Affected: Shattering Impact and
  Metal Auger steady metrics.
- **R-T15a-10 (T13's struct).** `CritModel` detects a crit-chance set-override by comparing `CritResolved.cc` with the
  formula recomputed from the same rows (`resolve::crit::crit_chance`): a CC_set equal to the formula value would be
  misread (Puncture added on top, 02 E-2.4). Proposed: T13 adds `CritResolved.cc_set: Option<f64>` (or a flag) through a
  CONTRACTS entry, which `CritModel::of` reads; the heuristic stays until then.
- **R-T15a-11 (ownership).** Files outside T15a's Owns line: `crates/wfd-engine/src/ev/{kernel_tests,steady_tests}.rs`
  (the `#[path]` test modules of `kernel.rs` and `steady.rs`) and `crates/wfd-engine/benches/steady.rs` (T15c's, created
  for T15a's acceptance line). Proposed §8 amendment: "T15a: `ev/{…}.rs` and their `#[path]` test files; T15a creates
  `benches/steady.rs`, T15c extends it".
- **R-T15a-12 (departures of the steady evaluator).** (a) Dynamic terms on schedule rows (06 timing other than L3's
  timing buffs, 07 melee timing) are not applied: the period is the static resolution's (a stack-dependent fire rate
  would make T_per part of the fixed point). (b) Delayed children (`ChildLink.delay > 0`) are not in the steady events
  (only zero-delay children, `event_unit`); a child unit with delayed instances is T15b's group walk. (c) `ExtraPellet`
  terms on rows other than L3's G members, and evaluator-row terms whose variables differ per pellet, are taken at
  pellet 0. (d) On the evaluator's re-resolved rows a hit-outcome gate is weighed by the slot's first instance of the
  previous iteration and a distinct predicate by its probability (the exact forms are on the kernel rows). (e) In step
  6 (minimum of 1, attenuation) a step-4a predicate is taken at its probability. (f) Trigger rates beyond 04 E-4.9:
  `count_within` with a Poisson count of `of` in the window, `next_shot_after(x)` = min(rate of x, shot rate),
  `combo(c)` the hits at M ≥ c, `on_melee_input` the input starts; other triggers (user-driven, kills, throws) 0.
  (g) Kohm family: L3 does not split the listed SC from its additions, so the kernel divides the whole SC by n_k/P_max
  (02 E-6.18 division; flat SC additions on a Kohm are divided too). Proposed: accept as documented approximations, each
  with its gap class, or assign them.

### Tests (acceptance `cargo test -p wfd-engine -- ev::kernel ev::steady ev::hit`)

`ev::kernel::tests` (TV-00-01 steps 5, 8, 9, 10 states A and B; TV-08-09, -28, -30, -31; TV-04-28; TV-06-27; the point
form), `ev::steady::tests` (TV-08-11 with 00 §3.8 step 8 and 08 §13, TV-08-17, -32, -08, -07, TV-06-08(b), (c), a
class (b) condition in the fixed point, the melee light loop), `ev::hit::tests`, `ev::poisson::tests` (TV-08-04, -29,
TV-02-13), `ev::joint::tests` (TV-08-25 (a), (b), -21, -31), `ev::dot::tests` (TV-08-10, -19, -24),
`ev::cond_stacks::tests` (TV-04-14, -47, TV-08-26), `ev::distinct::tests` (TV-04-08), `ev::gates::tests`,
`ev::score::tests`. `cargo test -p wfd-engine --test spec_vectors -- --ignored --exact pending_t15a`: 0 pending.

### Review fixes (2026-12-02)

An independent review of the first version found 23 issues; each was checked against the code, this task's section of
work-breakdown.md and 08/06/04. Changes (all in T15a's files and the two twins; nothing frozen changes except the
additions below, which are backward compatible):

- **Dynamic terms on every row** (E-8.9 steps 2-4, 08 §5.10; `StatVec::to_f64` doc). The kernel applies its rows (A,
  F, CO, ΣCC, ΣCD; `ev::kernel::kernel_row`) per instance, now with the hit-outcome gates of engine.md §7.1 inside the
  crit sum (`D += P_S·(D_on|F − D_base|F)`, `OutcomeFilter` crit × status, domain-model.md §11.1) and the distinct-count
  predicates of step 4a exactly (`GroupModel::expect_masked`: presence cases of the groups each term reads, the
  Poisson-binomial law of the others; TV-08-25(b) through `instance`). Every other row the evaluators own (the `mult`
  groups, MS, SC, SD, status damage, vulnerabilities, strips, forced procs …; not L3's composition/set-override rows,
  `ExtraPellet` G members and timing buffs, and not schedule rows, R-T15a-12) is applied by re-resolving the attack
  with the expectations of its terms (`ev::steady::AttackSource::resolve`, `dyn_deltas`, `evaluator_term`; cached per
  branch, slot and mark case). Primed Chamber (a `FirstShot` term on `mult.chamber`) and a stack-gated multishot are
  tested (`ev::steady::tests::primed_chamber_first_shot_term_in_steady`, `stack_gated_multishot_in_the_fixed_point`).
  T15b's window walk re-resolves per shot the same way.
- **Gate splitting inside the fixed point** (engine.md §7.4, E-8.9 step 4c). `steady_build(cx, AttackSource, view, ws)`
  resolves the attack at its mean, splits L3's gates (`GateAssign::Fixed`) and every class (c)/(u) switch the build's
  terms read (on/off with u_e), up to 4, and mixes the branches' events per slot inside the fixed point
  (`ev::kernel::mix_events`); the branch weights come from `ev::gates::gate_prob` on the arrival state. `gate_prob` now
  takes `&EvState` and reads the kernel's laws: `Frozen` = P(n_COL = 10) on a freezable target, `StatusCountAtLeast`
  and `DistinctBelow` from the distinct law, `HasStatus` the presence (Heat episode for HEA), `Eximus` the scenario's
  switch, an explicit `switch_on` 0 is off; `Marked`, `Incapacitated` and `Debuffed` stay 1 (not simulated; their
  uptime is a switch of its own, domain-model.md §12.2, as `mc::sim::target_pred`). `split` and `resolutions` take
  `&EvState` too.
- **06 §10.4 steady means** (E-8.13, E-8.14): `ShotMeans` (beam ramp 1 or η_rmp; Kohm n_k = P_max or η_pel·P_max with
  the 02 E-6.18 SC division in the kernel; first/last-shot marks mixed with their fractions; Peacemaker at
  `max_bursts`, M_pm = 2.5; η_snp of 06 E-6.16a on the attack's window schedule, `sniper_mean`), from
  `steady_cycle(...).means`. The kernel's G now carries M_pm(b_pm) (06 E-6.19) on every ranged shot.
- **Arrival state** (E-8.13): ρ_RAG by E-8.27 over the periodic list (`EventCounts.rag_in` = π_LIF·P_LIF; 0 on
  `cc_immune` targets and the overguard view; the forced part is R-T15a-8); s_flat as the window mean of E-8.13
  (`s_flat_points`, R-T15a-9); the window counts of every slot and status computed once per period (`Windows`).
- **Two-time conditional** (E-8.9 step 4b): W_g(t_e) now leaves out the earlier instances of the seed's shot
  (`Siblings::count`, `DotTerm::sib`, `without_siblings`), and Heat is E-8.6 with π_f = 0 for the events of W_HEA
  (`HeatSkip`), not "no Heat".
- **Triggers** (04 E-4.9, 08 E-8.15): `on_plain_hit` (per instance P(k = 0)·P(no delivered proc | k = 0) with the
  mechanics' procs at tier 0; per shot the product inside each RAG branch, `EventEv.shot`), `on_tier1_crit`, shot
  units for the crit triggers (P(some instance …)), `on_any_status`, and the melee and composite triggers of
  R-T15a-12(f).
- **Zero-delay children** (08 §4.2, E-8.10, E-8.13): `event_unit(cx, mechs, ra, shot, es, view, &[ChildUnit])` puts them
  after the pellets in the forward pass, reports their damage in `EventEv.child` and their DoT with `DotTerm::owner`;
  `SteadyIn.children` and `SteadyView.children` give the child unit's steady DPS; `hit_fresh_unit` includes them.
- **ENG-4**: a stance strike whose `MeleeHit.s_phys` is not zero is recomposed (`resolve::compose`) for its q and w,
  unless `GateSet.elem_mixed` (R-T13b-2: the split resolves each element state).
- **Smaller fixes**: mechanic proc mass from per-tier calls (C1 for crit-only procs, E-8.2); a DoT registration's own
  count before the mechanics' procs join it; the Blast host hit `max(1, 0.3·H)` per tier; nullified procs never
  delivered (also for P(no proc)); permanent statuses (no duration) presence-only at their cap; per-component damping
  only where the update changes sign (a non-monotone coupling, E-8.13); `libm` for every transcendental of `ev/` (AD-19,
  engine.md §12); `SteadyView::h` with `with_heat` for T15b's H_burst/H_sust (E-8.14) and the Heat credit of
  `hit_infight`; `point_with` (R-T15a-4).

New or changed public items (T15a's files): `ev::kernel::{point_with, kernel_row, event_unit, ChildUnit, mix_events,
ShotTriggers, var_mean (crate)}`, `EventEv::{shot, lif, child}`, `InstanceEv::{p_tier1, p_plain, p_none}`,
`InstanceSummary::{p_tier1, p_plain, p_none}`; `ev::steady::{ShotMeans, AttackSource, steady_build, steady_of_means,
sniper_mean, dyn_deltas, evaluator_term}`, `SteadyIn::{means, src, children, new}`, `SteadyView::{h, with_heat,
lambda, children, t_per, rho}`, `EventCounts::rag_in`; `ev::dot::DotTerm::{sib, owner}`; `ev::distinct::{Siblings::{eta,
certain, count}, own_no_proc}`; `ev::gates::{gate_prob, split, resolutions}` take `&EvState`; `ev::hit::hit_fresh_unit`.

Twins: TV-08-25(b) is an `external` case on `ev::kernel::tests::tv_08_25b_spiteful_defilement_through_the_kernel`
(the engine path), TV-07-28's `dps_burst` an `external` case on
`ev::steady::tests::tv_07_28_dps_burst_of_a_heavy_plan_period` (T15a's melee period through `steady_view`: 170,488.8215);
the `[m7]` per-hit case stays on stage `steady_period`.

Rejected or partly rejected review points: `Marked`/`Incapacitated`/`Debuffed` gate probabilities stay 1 (see above);
the `Steady` benchmark target is not met (R-T15a-2); the ownership of the test files and the bench needs the manager
(R-T15a-11); `CritResolved.cc_set` is T13's struct (R-T15a-10).

---

## 2026-12-02 · T16 · Monte Carlo simulator

Implements work-breakdown.md T16 in `crates/wfd-engine/src/mc/**` and `benches/mc.rs`: Philox4x32-10 and the keyed
draws of 08 E-8.16/E-8.17 (`mc/rng.rs` with a hashed ordinal table replacing the linear `OrdinalTable` search,
`mc/keys.rs`, `mc/draw.rs`); the event loop of E-8.18 with the phases of 03 §7.1 (`mc/sim.rs`: P1 transitions, P2 tick
groups ordered by their oldest proc, P3 Heat end, P4 shots with steps a-d, σ_S = the live run state during P4a and the
shot's procs applied in P4b); pass V with its four views (main timeline health/armor/shield with `og_present` false,
a separate overguard timeline), pass L (ST-9 routing, shield gate, Magnetic break, the 05 §10.5 regeneration flag) and
pass L0 (parity and A0 > 0 only); the live resolution of dynamic coefficients and gated elements
(`mc/live.rs`, `ElemOutcome.gated` recombined from the live condition states); the run plan, the parallel runs reduced
in run order and the outputs (`mc/passes.rs`); summaries with the median CI99 ranks (E-8.19, `mc/summary.rs`), the TTK
distribution (E-8.20, `mc/ttk.rs`), the parity outputs (E-8.22, `mc/parity.rs`), the timeline with reload records and
Heat episode boundaries (08 §8.9, `mc/timeline.rs`), `oracle_compare` (E-8.25); `Engine::mc` and `Engine::timeline`
with `TimelineReq { seed, run, limit }`; the stage entries `parity_buckets` and `mc_stats`; the plumbing of rulings
R-T14-1, R-T14-2 and R-T14-4. Affected tasks: T17 (probe paths of the `external` cases below, E-8.24 EV vs MC;
`McOut` always holds the layered view), T15a (merge note below; the EV gaps of the review fixes), T14 (R-T16-2, a
`pending = "T14"` case), T07 (R-T16-1), T37 (bench baseline), the manager (R-T16-1 waiver, R-T16-3 owner, R-T16-4).

### Additions (backward compatible unless marked)

| Item | Where | Why |
|---|---|---|
| `McEventKind::Spawned { mech, tick }` | `mc/events.rs` (T16's) | R-T14-1: the later ticks of a lingering attack a mechanic spawned land at their own times (06 E-6.25); the simulator calls the spawning mechanic again with the parent's outcome. A new variant of the engine.md §2.1 enum: no `match` on it exists outside `mc/` |
| `McEventKind::Reload { firing, reload }` | `mc/events.rs` | 06 §5.9 / 04 E-4.8: class (b) conditions gained `on_reload` / `on_reload_from_empty` start at the reload start, at the reload anchor of E-8.16 (j = 0xFFFE); `reset_on` reload counters count it. Pushed only when the scenario has a class (b) condition |
| `MeleeHit.cc: CcMask`, `CcMask` (`NONE`, `of`, `has`, `to_list`) | `schedule/mod.rs` (T08a's) | R-T14-4: the strike's and heavy's crowd control on the record (a `Copy` bit mask, so `ShotRec` stays fixed-size); P4b calls `status::apply::crowd_control`. **New field of a public struct**: a `MeleeHit` literal needs `cc` (T08b's `schedule/melee.rs` and T14's `counter_bonus.rs` test updated; see the merge note) |
| `MechanicInst.rank`, `RawMech.rank`, `MechInst.rank: Option<(u8, u8)>` | `stats.rs`, `compile/lower.rs` (T06's), `mechanics/mod.rs` (T14's) | R-T14-2: the pick's rank r and the item's max rank R, filled at L1; `counter_bonus` reads `max_rank` and `reset_after_rank` at it (`counter_bonus::ranked`). **New fields of public structs** (every literal in the tree updated) |
| `mc::{evaluate, timeline_of}`; `mc::sim::{Prepared, Pass, PassKind, PassOut, Diag, AttackPrep, FiringPrep, LinkPrep, IdSet, attack_prep}`; `mc::passes::{Plan, RunOut, Scratch, run_one, run_all, reduce}`; `mc::live::{LiveAttack, LiveCache, Res, ResRef, VarCtx}` | `mc/` | the simulator's API; `Engine::mc` / `Engine::timeline` (T17's `lib.rs`) call `evaluate` / `timeline_of`. A non-combined unit with several members sums its members per run on every view, the layered one included, with no TTK and no parity rows (E-8.23); `Engine::timeline` replays it member by member (review fix 11) |
| `McRng::peek_first(anchor, mech)` | `mc/rng.rs` | the ordinal-0 draw of a mechanic at an anchor without taking it: a grandchild's headshot gate reads its parent child instance's `hit_frac` draw before that instance is processed (06 E-6.24) |
| `VarCtx.layer`, `LiveAttack.reads_layers` | `mc/live.rs` | `StateVar::Layers` read at the layer the instance is evaluated on (review fix 7) |
| `Prepared.{parity_attack, breakdown}`, `Plan.group_sum` | `mc/sim.rs`, `mc/passes.rs` | parity rows per attack (the unit's first attack) for integer t_win only; `McRequest.breakdown`; T-22-off sums (review fixes 13, 19) |
| `counter_bonus::schedule_count(p, rank, shot)` | `mechanics/counter_bonus.rs` (T14's) | **signature change of a public function** (one more argument): the rank is applied inside, so the EV-facing helper caps at the pick's rank too (review fix 16). No caller outside the file (T15a's branch has none) |
| Stage `parity_buckets` `{ t_win, hits }` → `{ buckets, median }`; stage `mc_stats` `{ x, p }` → `{ se, qnt }`, `{ x }` → `{ p_kill, mean_killed }`, `{ r }` → `{ median_ci99_rank }` | `stage_registry.rs` (T09's), adapters in `mc/parity.rs`, `mc/summary.rs` | engine.md §14, R-T09-5; TV-08-14 (exact buckets), TV-08-15 |
| Spec constants | `spec_constants.rs`, section `// ---- 08 Monte Carlo: statistics, oracle comparison, parity (T16) ----` | `MC_CI95_Z`, `MC_CI99_Z`, `MC_MEDIAN_CI99_K`, `MC_Q05/Q10/Q25/Q75/Q90/Q95`, `OC2_WIDEN` (08 E-8.19, E-8.25), `MC_SHIELD_GATE_FACTOR` (05 E-5.25), `MC_SHIELD_REGEN_GAP_S` (05 §10.5) |
| `[[bench]] mc`, dev-dependency `criterion` | `crates/wfd-engine/Cargo.toml` (T17's), `Cargo.lock` | `benches/mc.rs` (engine.md §13) |

### Edits in other owners' files (to confirm)

- `lib.rs` (T17's): the bodies of `Engine::mc` and `Engine::timeline` call `mc::evaluate` and `mc::timeline_of` (the
  `todo!("T16")` stubs); signatures unchanged.
- `stage_registry.rs` (T09's): the two entries above.
- `schedule/mod.rs` (T08a's) and `schedule/melee.rs` (T08b's): `MeleeHit.cc` and `CcMask`; the strike's and heavy's
  `cc` written at the two places the records take the strike's and the heavy's forced procs.
- `stats.rs`, `compile/lower.rs` (T06's): `MechanicInst.rank`, `RawMech.rank` filled from the pick.
- `mechanics/mod.rs`, `mechanics/counter_bonus.rs`, `mechanics/stack_present_statuses.rs`,
  `mechanics/spawn_attack.rs` (T14's): `MechInst.rank` copied from `MechanicInst`; `counter_bonus::ranked` evaluates
  `max_rank` / `reset_after_rank` at the pick's rank: `mc_instance` and `mc_before` read it, and
  `schedule_count(p, rank, shot)`, the helper both evaluators read the input and throw counters through, applies it
  (test `per_rank_rules_at_the_picks_rank`); spawned ticks m ≥ 1 at `t̂ + grid(m/FR_child)` (08 E-8.0a);
  `forced_ragdoll` reads `MeleeHit.cc` (the weapon data's forced crowd control has no bundle field, so a ranged record
  carries none); `spawn_attack`'s MC side emits tick 0 with the parent and one `Spawned` event per later tick (06
  E-6.25), and on a `Spawned` event emits that tick without a new spawn draw (test
  `mc::tests::spawned_lingering_ticks_land_at_their_own_times`). T14's `tests/mechanics.rs`
  `spawn_attack_in_ev_and_mc` asserted the former six hits at the parent's time; it now checks the R-T14-1 form: one
  hit with the parent, five `Spawned` events at 1 … 5 s naming the mechanic, one hit per event without a new spawn,
  six 150-Heat hits and Heat procs in all (the EV part unchanged).
- `spec_constants.rs` (shared): the T16 section appended.
- Twins (T09's) `tests/spec_vectors/08.toml` and `02.toml`: no `pending = "T16"` remains (`cargo xtask spec-vectors
  --check` lists no T16 line):
  - 08: the vector-level `pending = "T16"` of TV-08-01, -02, -14, -15, -16 removed (their stage cases run in
    `non_pending_vectors_pass`). TV-08-03's two MC cases, TV-08-13's MC cases, TV-08-17, TV-08-18's MC case and the four
    TV-08-23 cases became `kind = "external"` with an `executor` naming the T16 unit test that checks every expected
    value (`mc::tests::tv_08_03_crit_only_mc_reference`, `tv_08_13_ttk_with_the_shield_gate`,
    `tv_08_17_long_uninterrupted_run`, `tv_08_18_tick_at_the_expiry_time`,
    `tv_08_23_status_draws_and_encumber_keying`; the probe path is T17's). TV-08-13 "weak-point head" and "typical head
    (P_part 3)" mixed an MC key and an EV key: each split into ", MC" (external) and ", EV" (the vector's `pending =
    "T15c"`), with a note.
  - 02: TV-02-22's cases became external (`mc::tests::tv_02_22_mc_first_bullet`, `…_first_bullet_ragdolled`,
    `…_beam_case`, `…_correlation_case`), except the Seeking Talons values (x_st, cx_st, and any[SLA], e_n[SLA], which
    include its procs), split into two cases that stay `pending = "T16"` (visibly failing) until request R-T16-3 is
    ruled; TV-02-25's MC case is external (`mc::tests::tv_02_25_mc_ragdoll_mixture`); TV-02-26's MC case is
    `pending = "T14"`, a defect of T14's `mechanics::call_order` (R-T16-2) with the computed value in its note
    (E[x_IB] 0.0349 against 0.0525), and its unit test `mc::tests::tv_02_26_mc_random_type_and_chance_procs` is
    `#[ignore]` with that reason. (The first version re-pointed both to T17v, which cannot fix either.)
  - TV-06-27's Zymos rows (T15a's cases) are checked in MC through the simulator by
    `mc::tests::tv_06_27_zymos_outcomes_in_the_simulator` (child links, gates and counts of a hand-made Zymos family:
    head 1/6/6, overguard 1/0/0, body 0/0/0) and on the gate function by `mc::tests::tv_06_27_zymos_child_gates`.
  - TV-08-03 "analytic per-run sd": the test checks the closed form (spec arithmetic) and then the simulator's sample
    sd and mean of 1000 runs against it within 3 standard errors.

### Choices where the spec leaves room (documented in the code)

- **Child stun gate (spec conflict, recorded):** 06 E-6.24's wording puts the stun gate on Zymos' "Headshot
  Explosion", but TV-06-27 gives 1 explosion and 0 spores on an overguarded target (and `W:Zymos` L33: "spores will
  never spawn"). The simulator follows the vector, as T15a's `ev::kernel::child_instances` does: the gate removes the
  descendants of the stun-gated attack, not the attack itself (`mc::sim::child_gate`). 06 E-6.24's text should say so.
- **Parity buckets:** E-8.22's overlaps are taken in units of 1/N, where every bound is an integer, so the buckets are
  exact (TV-08-14 compares them exactly; the inspiration's float bounds give 239.99999999999994 for 240).
- **Reload-triggered conditions:** a gain filter (`Cond::All` with event filters) is evaluated on the reloading
  schedule's last shot before the reload; `reset_on` events of an instance are applied in P4b before the shot's gains;
  `consume_on = next_shot / next_shots(k)` counts every parent shot (a delayed child event is not a use) in P4b before
  the shot's own gains, `next_heavy` heavy shots only (test `mc::sim::cond_event_tests`).
- **Layer-scoped terms** (review fix 7): `StateVar::Layers` is read at the layer the instance is applied to
  (`VarCtx.layer`, the variable's definition in domain-model.md §12.2). An attack with such a term is resolved again for
  the shield and overguard layers: their weapon side (CDM, Y, composition, M_OG of that resolution, the rolled tier)
  goes to the shield and overguard views and to the SH and OG routing of the layered passes. The tier and the procs
  are drawn once per instance on the health resolution (one set of keyed draws per instance, 08 E-8.16), so a
  layer-scoped crit or status *chance* term does not change them; DoT seeds take the health resolution. No catalogue
  row uses a non-vulnerability layer scope today; request R-T16-4 asks the manager whether the spec should define the
  per-layer rolls.
- **Parity rows** (review fix 13): per attack (08 §8.8): a unit reports the rows of its first attack (the firing attack
  of a combined family); a T-22-off group reports none (each member's rows come from its own unit); no rows when t_win
  is not an integer.
- **Pending in pass L:** only status damage of procs applied at or before t_win counts as the layered view's
  `pending_dot` (08 §4.6; a DoT group or Heat pulse by its procs' shares); direct damage after t_win does not.
- **TTK breakdown:** damage dealt up to the kill on every layer, by source.
- Melee combo and sniper combo advance lazily to each hit (exact for every read); the heavy's B' with an Incarnon flat
  is applied as the scalar factor `(H·(B' − X) + X)/B'` of 07 E-7.20b.

### Known gaps (to be closed by the named request or a later task; updated by the review fixes below)

1. **R-T16-1 (benchmark, to T07 and the manager):** `cargo bench -p wfd-engine --bench mc -- --quick` gives
   about 1.5 M events/s on one view (`bench_mc_braton_one_view`, the engine.md §13 configuration) and 1.2-1.35 M
   events/s for passes V (health, armor) + L (`bench_mc_braton_v_and_l`), on this container's 2.1 GHz Xeon; the target is 5 M (2.5 M within 2×),
   so the acceptance line fails. Callgrind: `enemy::layers::instance_on_layer_types_with` (T07's) is ~30 % of the
   instructions (≈ 1,650 instructions per call: every one of the 18 types, `powi` per type, zero weights included);
   the rest is the instance evaluation, the uptime integrals and the RNG. Request: T07 skips zero-weight types and
   hoists the innate-DR powers out of the type loop; a further 2× needs profiling of the instance path (T37). The
   interactive target (1,000 runs of passes V and L ≤ 300 ms on 2 threads) is met: 390-440 µs per run
   single-threaded (two passes, two views).
2. **R-T16-2 (to T14):** 02 E-2.20 makes a `proc_on_event`'s added proc a forced proc of the instance for E-2.15 (an
   added IMP sets I) and E-2.17 (π_any), but `mechanics::call_order` runs `proc_on_event` on `hit` after Internal
   Bleeding and Encumber. TV-02-26's MC case waits (T17v) and its unit test is ignored.
3. **R-T16-3 (to the owner of the mechanic kinds, domain-model.md §11.2):** no mechanic kind models Seeking Talons
   (02 E-2.16's `"st"`), so TV-02-22's Seeking Talons values cannot be simulated.
4. Not yet simulated in MC: `StateVar::HitKinds` terms of DoT ticks (ticks take their seeds, no live resolution);
   condition triggers that are not instance or reload events (`on_fire`, `on_miss`, `on_melee_hit_count`,
   `next_shot_after`, kill triggers; class (c) external triggers enter as switches). Shields-first ability strips
   (Pillage) have no compiled value in the engine; MC passes 0 to `target_strips` and `layered_pools`, as the other
   callers do. The Kohm spool's per-pellet status SC0_k = SC0(single)/n_k (06 E-6.18, "division owned by `02`") is not
   in the resolved attack (`StatusResolved.sc` has no n_k), so both evaluators use the resolved SC; the pellets are
   simulated (review fix 8). The review fixes closed the other items of this list (Kohm pellets, strike
   recomposition, `combo_rc`, Xata's detonation extra hit, headshot-only grandchildren of a missed child).

### Merge note

T15a's branch has a `MeleeHit` literal in `ev/kernel_tests.rs` (`melee_hit()`); after merging both, it needs
`cc: crate::schedule::CcMask::NONE`. Both branches append to `spec_constants.rs`, `stage_registry.rs`, `08.toml`,
`02.toml` and `Cargo.lock` (criterion as a dev-dependency of wfd-engine on both sides): keep both sides.

### Acceptance

`cargo test -p wfd-engine mc`: TV-08-01, -02, -14, -15, -16, -23 (unit and stage cases); the MC parts of TV-08-03,
-13, -18 and TV-08-17; TV-02-22, TV-02-25 (TV-02-26 ignored, R-T16-2); TV-06-27's Zymos gates; thread determinism 1
vs 8 (`results_do_not_depend_on_the_thread_count`, the `McOut` JSON identical); L0 TTK on the armored Gorgon fixture
(`l0_ttk_on_an_armored_fixture`, per run L0 ≤ L); parity outputs on fixtures (`parity_outputs_on_fixtures`, Braton and
the overguarded Rubico); the 00 §3.8 worked example's first hits (195.387510 / 859.915037); a melee fixture. Bench: see
R-T16-1 (fails).

### Review fixes (2026-12-02, T16 fix round)

An independent review reported 19 issues; each was checked against the code, work-breakdown.md T16 and the spec. All
but one are fixed (the bench line still fails, item 5).

1. **Sniper combo order (06 E-6.16).** The T-41 `hit_frac` draws of a shot come first (keyed per pellet anchor, so no
   draw changes), then the counter takes p_i, then every instance of the shot (pellets, inline and delayed children,
   DoT seeds) uses M_snp of the count after the shot (`ShotCtx.sniper_m`; a delayed child event carries its shot's
   value). The check found a second defect: M_snp, a member of G (overview `mult_other`), was not applied to the
   weapon side at all (only `Per::SniperCombo` terms read it); `weapon_side` now multiplies G by it, as T15a's kernel
   does. Test `sniper_combo_counts_the_shot_before_its_instances` (Rubico, C_min = 1: the first shot takes 1.5).
2. **Slam parts (07 §7.1, OQ-710).** A `MeleeKind::SlamPart` record (schedule weight 0) keeps its slot and does
   nothing: no draw, damage, proc or gain. Test `slam_parts_deal_nothing`.
3. **Volatile explosions (07 E-7.36).** A record of weight p_vol < 1 exists with Bernoulli(p_vol), `glaive_volatile`,
   at the anchor of its throw hit (the Thrown record before it at the same time). Test
   `volatile_explosions_are_drawn_at_the_throw`.
4. **T-41 and children (06 E-6.24, 08 E-8.17).** Counts are not thinned by the parent's fraction: a per-projectile
   link hangs off every projectile (p_i), a per-shot link off the shot; only headshot-only links are limited to parent
   instances that hit (the projectiles that hit; for a grandchild, the parent child instances whose own `hit_frac`
   draw hits, read with `McRng::peek_first`). A grandchild's p is its parent's instance index. Tests
   `children_hang_off_every_projectile_and_land_at_their_delay`, `headshot_only_children_exist_for_hits_only`,
   `tv_06_27_zymos_outcomes_in_the_simulator`, `lingering_ticks_draw_at_their_own_anchors`.
5. **Bench (R-T16-1), not met.** `cargo bench -p wfd-engine --bench mc -- --quick` after the fixes (σ_S of a shot is
   now read once per event, `Pass::sigma`): 1.32-1.37 M events/s for `bench_mc_braton_one_view` (pass V only, the
   engine.md §13 configuration; `Plan::new` adds pass L, which the bench switches off for it) and 1.0-1.1 M for
   passes V + L (this container, load 2-5), against 5 M (2.5 M within 2×).
   Callgrind of the one-view bench (926 M instructions, 106 k events, 97.6 k instances): T07's
   `instance_on_layer_types_with` 24 % with `__powidf2` (1,646 instructions per call, 137 k calls), the instance path
   17 % self, the uptime integrals 10 %, `land_now` 8 %, the RNG 8 %, copies 4 %. Even with T07's request done and the
   simulator's own part halved the line stays below 2.5 M. Request to the manager: a waiver of this line for T16 (or a
   T37 performance task with T07's request), with these numbers as the baseline.
6. **Timeline tick values (08 §8.9).** Recorded from each applied proc's own snapshot (own procs, then the procs the
   mechanics added): K·(1 + E^dot)·(1 + F)·(1 + A_sd + A_sd,s)·V_sd with the seed and the "+1"
   (`HitLog.tick_values`). Test `timeline_tick_values_are_the_procs_ticks` (6 ticks land exactly 6 × the value).
7. **Layer-scoped terms.** Resolved per layer (Choices above; R-T16-4). Test
   `layer_scoped_terms_apply_on_their_layer_only`.
8. **E-8.18 items.** Kohm pellets (`ShotRec.pellets`: the pellet draw is floor + Bernoulli of MS·n_k, as T15a's
   `shot_instances`); per-strike recomposition when `MeleeHit.s_phys` ≠ 0 (`resolve::composition::compose`, main and
   overguard rows, the strike's proc weights); `combo_rc` (07 E-7.13b: at the application of a Slash proc of a melee
   instance and at each of its ticks, a point with p_RC, then x_cb and the curse; heavies at the same time stay P4
   events); Xata's Whisper's detonation extra hit after every Blast host hit (expiry in P2, detonation and SD ≤ −1 in
   P4b; `mechanics::extra_hit::on_blast_hit` with the `"xd/"` ids at the stack's anchor and that instance's SC). Tests
   `kohm_spool_pellets_scale_the_pellet_draw`, `strikes_recompose_with_their_stance_physical_bonus`,
   `relentless_combination_events_follow_the_slash_proc_and_its_ticks`,
   `xata_detonation_extra_hit_follows_the_blast_host_hit`. EV note for T15a: its kernel neither recomposes strikes
   with `s_phys` nor resolves `StateVar::Layers` per layer; E-8.24 will flag both where they matter.
9. **Child tests.** The tests of items 4 and 8 build hand-made families (`mc::tests::family`) and run the simulator.
10. **Re-pointed vectors.** See the 02 bullet above.
11. **Timeline of a T-22-off unit.** Each member replayed on its own timeline as `evaluate` sums them, hit logs merged
   by time; its layered timeline is `EngineError::MissingData` (no group TTK). Test
   `timeline_of_a_t22_off_unit_replays_each_member`.
12. **Magnetic break order (03 §7.1 P4b).** A layer broken in P4a gets its break proc right after the procs of the
   instance that broke it (`ShotCtx.breaks`); a break proc created in step b lands its m = 0 tick in step c; in P2 and
   step c it lands at once. Test `break_procs_follow_the_breaking_instance`.
13. **Parity rows.** Per attack and integer t_win only (Choices above). Test
   `pass_l_always_and_parity_for_integer_windows_only`.
14. **Anchor ranges (08 E-8.0, E-8.16).** A pellet or child index j ≥ 0xFF00, an instance i ≥ 0xFFFFF, a lingering
   tick m ≥ 256 or p·K_c + q ≥ 255 are `EngineError::RngIndexRange` (no saturation). Test
   `pellet_index_out_of_range_is_an_error`.
15. **Stale DoT ticks.** A `DotTick` event lands only the DoT whose creation number is its sub-key; a cancelled DoT
   frees its slab slot at its pending tick (or in step c for a zero-delay one). Test
   `stale_dot_tick_events_do_not_land`.
16. **`schedule_count` at the rank** (Additions above).
17. **TV-08-03 analytic sd** (02/08 bullets above).
18. **Spawned ticks.** The stored outcome is the one tick 0 was computed from (the mechanic reads `out.w` before the
   simulator scales it by `g_mult`, and `spawn_attack` takes no G of the parent), so no tick lost a G factor; the later
   calls now also get the `g_mult` the spawning mechanic saw for tick 0, so every call has the same inputs. Their
   times are `t̂ + grid(m/FR)` (08 E-8.0a), not `grid(t + m/FR)`.
19. **Contract items.** Pass L always runs and the layered view (with its TTK) is always reported (engine.md §8.3);
   a T-22-off group reports its layered view without TTK and no parity rows (documented on `evaluate`); pending in pass
   L counts status damage only (Choices above); `McRequest.breakdown` false leaves the breakdowns empty; `runs` = 0 is
   `EngineError::MissingData`.

New requests: **R-T16-4 (to the manager, spec):** whether a layer-scoped crit or status chance term (`Scope.layers` on a
non-vulnerability target) should change the rolls per layer (per-layer draws would need keys of their own); the
simulator draws once on the health resolution. The bench waiver of item 5 extends R-T16-1.

---

## 2026-12-02 · T21 · Curation batch: secondary weapon mods, secondary and modular hand tables

T21 writes data only: `data/curated/weapon_mod/pistol/` (16 files), `data/curated/weapon_mod/secondary/` (17 files,
added in review round 1), `data/curated/overrides/weapons/secondary/` (15 files; `overrides/weapons/modular/` has none,
see below), `data/validation/coverage/T21.toml` (`min_modelled.weapon_mod = 25`; 26 fails `check`) and the regenerated
`data/generated/`. Order of work: `data/curated/priority.toml` (the 10 parity items first). No frozen
interface changed; no code changed.

### What the data hold

- Weapon mods (each file cites its wiki page, the 04 row and WFCD; notes give the decisions): 11 `verified`
  (Galvanized Shot, Galvanized Diffusion, Galvanized Crosshairs; the aiming family Hydraulic Crosshairs, Sharpened
  Bullets, Embedded Catalyzer, Pressurized Magazine with `duration_rank = "linear"` (T20-R17); Hemorrhage
  (`proc_on_event`, forced-Slash group); Synth Charge (`mult = "synth_charge"`, last shot, base magazine ≥ 6, the scope
  of domain-model.md §16.13); Secondary Wind (T21-R3); Semi-Pistol Cannonade re-curated from tier 1 for its fire-rate
  lock, the T20-R1 case), 1 `no_damage_effect` (the veiled Pistol Riven Mod, as T20's Shotgun Riven Mod), 4
  `unmodelled` (Ruinous Extension: no beam-length registry row, T20-R7, `allow_unmodelled`; Impaler, Meteor and Razor
  Munitions: Conclave-only physical conversion, 00 §1.3, 01 §4.4, as T20's Comet Rounds; T21-R3).
- `weapon_mod/secondary/` (review round 1; the first round wrongly said it had no item). `curate scaffold` puts a mod
  there when its wiki Type is not a slot name (a weapon name: "Ocucor", "Catabolyst", "Zylok", "Vesper 77", "EFV-8
  Mars", "Velox", "Despair"; or "Thrown", "Tome", "Pistol (No AoE)") and its Public Export type is SECONDARY
  (`curated/cli.rs` `scaffold_path`). None has the wiki flag `IsWeaponAugment`, so they are T21's (augments are T29's
  `weapon_mod/augment/`; T20 curated its unflagged weapon-specific mods in `weapon_mod/primary/` the same way). 5
  `verified` from their 04 §5.3 rows: Sentient Surge (CC_rel, SC_rel +0.60 per tendril, `on_kill` user count, max 4
  from `W:Ocucor` L9), Critical Mutation (CC_rel, CD_rel +0.30 per kill stack, cap 300 % at every rank: stack cap
  60/30/20/15/12/10), Eximus Advantage (A +6.00, `on_headshot` on an Eximus target, 10 s), Leaded Gas (GAS
  non-combining and SC_rel +3.00, `on_weak_point_hit`, 1-6 s), Prototype Shock Coils (ELE +0.90 and a fixed 0.20
  ELE proc per instance, `proc_on_event` `on = "hit"`, 02 E-2.20); 8 `no_damage_effect` (Energizing Shot, Velox
  Conclusion, Fass and Khra Canticle, Netra, Ris, Vome and Xata Invocation: energy, ability or defensive stats); 4
  `unmodelled` (Concealed Explosives, Jahu Canticle, Lohk Canticle: T21-R8; Draining Gloom: Conclave, T21-R3).
  Remaining: every secondary mod the tier-1 import left `unmodelled` that is not a weapon augment now has a file;
  `curate todo --kind weapon_mod` no longer lists Sentient Surge, Critical Mutation, Eximus Advantage or Leaded Gas.
- Tier-1 review (ruling 5 on T19): the 103 tier-1 secondary mods that are not augments compared with the pinned wiki
  descriptions: max-rank numbers identical for all 103; wording differs for 5, of which only Semi-Pistol Cannonade
  changes the effect (fixed above). Flawed Sure Shot (wiki Type `{Pistol}`, wiki-only, T22-R10) stays tier 1.
- Secondary hand tables of 06 §4.3: spool cadences of Aksomati, Cestra (attack trigger override to SPOOL, D-609) and
  Secura Dual Cestra; Kohmak and Twin Kohmak (`kohm` + `spool`, 06 E-6.18, the page steps 0.32 and 0.08); Embolist ramp
  start 0.3 (T21-R6); Epitaph, Epitaph Prime `reload = "none"`; Tenet Plinx "Alt-Fire" `whole_magazine`; Sepulcrum
  "Lock-On Mode" gauge (D-611); Stug "Incarnon Form Blob Embed" form magazine 120; Catabolyst and Coda Catabolyst: the
  reload-triggered roles restated and the role `normal` on the data attack "Primary", without which the engine
  (`resolve/firing.rs` `reload_triggered`, keyed on the NORMAL primary) never schedules the reload grenade (T21-R5).
  Athodai and Athodai Prime have a file without an override (T21-R2). Not authored: Aksomati Prime (T21-R4); Arca
  Scisco and Knell (the data already give SniperComboReset without SniperComboMin: no multiplier); Zymos
  `radial_parent_part` (T18's `overrides/attacks/zymos.toml`).
- Modular (`overrides/weapons/modular/`): no 06 §4.3 row names a kitgun chamber or zaw part (06 §11.1 assembles from
  `Module:Modular/data`; D-604 and OQ-617 are open questions, not table rows). The Catabolyst family of the task row is
  two standalone secondaries (`weapons/secondary.json`), not kitgun chambers; their rows are above.

### Requests and findings for the manager (provisional choices in the files; nothing edited outside T21's directories)

| # | Point | State |
|---|---|---|
| T21-R1 | "Secondary Enervate" (task row) is a weapon arcane (`Module:Arcane_data` rev 2825196 L2282), not a mod; like T22-R1 a `weapon_mod/` file cannot carry it | T23's `weapon_arcane/` |
| T21-R2 | 06 §4.2: Athodai, Athodai Prime "Alt-Fire" is MAG_BURST with BD0 = 1/FR0. `AttackFireOverride` has `trigger` but no burst-delay field; a MAG_BURST trigger without data `BurstDelay` gets BD0 = 0 (`wfd-engine/src/resolve/firing.rs` `bd0` from `FireSpec.burst`, else 0), i.e. the whole magazine in one instant. The data reading (BURST, BC = 1 at FR0 12) gives the 06 shot times unmodded but differs from the row in two cases (corrected in review round 1): under negative ΣFR (E-6.5 leaves BD0 unscaled, 1/FR slows) and under any static multiplicative fire-rate factor ΠM_fr ≠ 1 (E-6.2 puts ΠM_fr into FR; E-6.5 divides BD0 by (1 + max(0, ΣFR)) only). The 06 §4.2 / §4.3 row is therefore not delivered | open, a blocker of the row: not authored (file with notes only); request T01a/T18: an `AttackFireOverride.burst_delay` (or burst) field read by `derive::weapons`, then T21 sets `trigger = "mag_burst"` and 1/12 s |
| T21-R3 | Conclave-exclusive mods in PvE builds: `W:Secondary_Wind` L3, `W:Kill_Switch` L3 say "Conclave-exclusive" (`Module:Mods/data` `Conclave = true`), 00 §1.3 puts Conclave out of scope, yet 04 §5.3 catalogues Secondary Wind, Kill Switch and Emergent Aftermath. T20 `verified` Kill Switch and Emergent Aftermath ("usable in PvE", which the pages contradict); T22 set its Conclave mods `no_damage_effect`. T21 itself uses two treatments, which this request covers (extended in review round 1): Secondary Wind `verified` from its 04 row; Impaler, Meteor and Razor Munitions and Draining Gloom (`W:Draining_Gloom` L1-3, {{PvPItem}}: -60 % magazine, a damage effect in PvE) `unmodelled` with a Conclave note | Secondary Wind encoded from the 04 row (`verified`), like T20's two; the four others `unmodelled`. Ruling needed: either legality (09, T04/T18) excludes `Conclave = true` items from PvE builds, or the batches mark them `no_damage_effect` uniformly, or 04 catalogues those usable in PvE; T21 then applies the ruled status to all five of its Conclave mods |
| T21-R4 | 06 §7.3 row Aksomati Prime: data Spool 11, start fraction "–", step "fallback", "no page values"; `Spool.start_frac` is required, so no file can be written; the bundle schedules it as AUTO at the full rate (T18-R13) | not authored; request: 06 §7.3 states s_sp (e.g. Aksomati's 0.25 with the fallback step) or confirms the full-rate reading |
| T21-R5 | Catabolyst, Coda Catabolyst: (a) the reload-triggered attacks inherit the weapon's Held trigger, so `derive::weapons` gives them the role `beam` and a `Held` ramp (`crates/wfd-datagen/src/derive/weapons.rs`, `if held { roles \|= AttackRoles::BEAM }`, before the override is applied); 06 §7.1 says they "are not HELD and get no ramp", and Synth Charge's `none_of = ["beam"]` scope drops them although `W:Synth_Charge` L35 and 04 §3.2 say the grenade benefits; a trigger override cannot clear the role or the ramp. (b) The NORMAL role comes only from the name rule `^Normal (Attack\|Shot)$` (`rules/attack_roles.toml`), so 36 of the 148 secondaries had no NORMAL attack (34 after this batch) (Catabolyst "Primary", Kohmak "Fully Spooled", Sepulcrum "Primary-Fire" …); the engine reads NORMAL only for the reload-triggered wiring, so (b) matters for the Catabolyst family only, which T21's files fix | (a) open, a blocker for T18: a `reload_triggered` attack gets no `beam` role and no `held` spec (or the override's trigger clears them); until then Catabolyst or Coda Catabolyst with Synth Charge is a known wrong result (the grenade gets no Synth Charge bonus, 04 §5.3, EC-04-75, 06 E-6.13 / §9.5) and the grenade gets a Held ramp (06 §7.1 excludes it). Request to T18 (or T17v for the spec-vector twins): a pending test (`pending = "T18"`) for Catabolyst + Synth Charge, so the gap is tracked by a test; T21 owns no test location (review round 1); (b) informational |
| T21-R6 | Embolist ramp start: 06 §7.1 0.3 (U22.14, `W:Continuous_Weapon` L129-130); the current `W:Embolist` L11 says "ramps up from 45%", without a later patch note | 0.3 authored (the spec wins, work-breakdown.md §2.4); request: 06 §7.1 confirms 0.3 or adopts 0.45 |
| T21-R8 | (review round 1) Concealed Explosives (80 % chance per projectile of a 250 Blast explosion in 10 m, faction-scaled only, no crit or status, none on a direct enemy hit: `W:Concealed_Explosives` L32-40, L54), Jahu Canticle (each kill reduces the armor and shields of other enemies in affinity range by 5 %) and Lohk Canticle (on kill, allies in affinity range +30 % fire rate for 15 s) have damage effects but no 04 §5.3 row, so the data-build rule excludes their lines | `unmodelled` with notes; request: 04 §5.3 rows (or 00 §1.3 entries) for the three, stating for Lohk whether the wielder counts as an ally and which weapons the fire rate reaches, and for Jahu the stacking form |
| T21-R9 | (review round 1) Eximus Advantage: `W:Eximus_Advantage` L32 says weak-point hits on Eximus also trigger it; 04 §5.3 says `on_headshot`. Leaded Gas: `W:Leaded_Gas` L34 says the triggering weak-point hit already rolls the buff's Gas status; 04's default reads the value before the instance (E-4.8, CD-04). Prototype Shock Coils: `W:Prototype_Shock_Coils` L29 says the extra proc chance scales with status-chance bonuses; 02 OQ-234 keeps 0.20 fixed | the spec followed in each file (work-breakdown.md §2.4); request: 04 §5.3 / 02 OQ-234 confirm or adopt the page readings |
| T21-R10 | (review round 1) `cargo xtask effect-smoke` (T19): (a) its scenario is never Eximus (`effect_smoke.rs` `scenario`, `eximus: false`) and `CondOverride::Force` does not lift a gate (correctly, 04 §4.3), so Eximus Advantage reports "no change of its target" on every attack; (b) `--dir overrides/…` evaluates nothing (item ids only), so no hand table is exercised by any acceptance; (c) `--dir` of a missing directory (`overrides/weapons/modular`, which has no file) is an error | (a) and (b) leave `effect-smoke --dir weapon_mod/secondary` failing with 2 problems (both Eximus Advantage) and the override directories unchecked; an ad-hoc engine run over the regenerated bundle (not committed: T21 owns no test location) confirmed: Eximus Advantage on Zylok gives A 0 → 6.00 against an Eximus Lancer and 0 against a plain one; Catabolyst and Coda Catabolyst schedule `reload_from_empty_impact` at each of the 4 reloads of a 30 s window; Kohmak's first gaps are 1.0, 0.385, 0.238, then 0.2 s (s_sp 0.20, Δ 0.32), Cestra 0.200 → 0.120 s over 6 shots, Secura Dual Cestra 0.133 → 0.080 s, Twin Kohmak over 11 shots. Request T19's owner: run gated-target items also against an Eximus scenario; for `overrides/weapons/<slot>/` compile each named weapon and check the overridden fields (trigger, spool, kohm, roles, reload) reach the bundle and the schedule |
| T21-R7 | 06 §6.4: "The data build MUST report every attack with cost0 ≥ Mag0 > 1 that is not in the [whole-magazine] list" and Azima "Turret Expiry" (cost 75 = Mag) is "not scheduled, flagged unsupported"; `REPORT.md` has neither line and the attack is an ordinary firing attack in `weapons/secondary.json`; no override field marks an attack unsupported | request T18: the report line and an unsupported/not-scheduled marker (also wanted for Kohm-family feeder attacks, T20-R14: Kohmak and Twin Kohmak "Single Pellet") |

The known tool gaps of T19b apply: `wfd-datagen report --coverage` does not exist (`check` enforces the minimum).

### Acceptance

State after review round 1. `cargo run -p wfd-datagen -- check`: exit 0, 331 warnings (the 4 unmodelled pistol files
and the 4 unmodelled secondary files leave unbound numbers); `build --offline` into `data/generated` and `--out
target/gen`, `diff -r` identical; coverage minimum 25 enforced by `check` (26 fails). Failing or not runnable, as the
batch acceptance is written: `wfd-datagen report --coverage …` (no such option, T19b gap: exit 2); `cargo xtask
effect-smoke --dir weapon_mod/secondary`: 17 ids, 5 items evaluated, 2 problems, both Eximus Advantage (T21-R10 (a));
`--dir overrides/weapons/modular`: "not a directory" (exit 1; the directory has no file, see above); `--dir
overrides/weapons/secondary`: 0 items evaluated (T21-R10 (b)). `--dir weapon_mod/pistol`: 16 ids, 11 items evaluated,
no problem. The full `cargo xtask effect-smoke` reports the same two Eximus Advantage problems and nothing else.

---

## 2026-12-02 · T24 · Curation batch: Archon shards, auras, warframe mods

T24 writes data only: `data/curated/shard/<colour>/` (27 files, every bonus of 09 E-9.31), `data/curated/aura/` (36,
every aura), `data/curated/frame_mod/` (379: the 166 warframe mods under `/Lotus/Upgrades/` and all 213 warframe
augments under `/Lotus/Powersuits/` in the bundle's `frame_mod` kind; the review fixes added 201 of them),
`data/validation/coverage/T24.toml` (`shard = 26`, `aura = 36`, `frame_mod = 329`) and the regenerated
`data/generated/`. Order of work: `data/curated/priority.toml` (parity set first). No interface or code changed.
Every number cites a wiki page (cached raw pages, `research/external/cache/wiki/`), WFCD `levelStats`, the Public
Export or a spec row; the notes give each decision.

### Items and statuses

| Directory | verified | draft | no_damage_effect | unmodelled (reason in `notes`, `allow_unmodelled`) |
|---|---|---|---|---|
| `shard/` (27) | 0 | 9 | 17 | 1 (Crimson Ability Duration, T24-R2) |
| `aura/` (36) | 0 | 17 | 19 | 0 |
| `frame_mod/` (379) | 11 (set members without effects) | 30 | 288 | 50 (38 augments, T24-R18, T24-R19) |

After the review fixes every item with effects is `draft`, not `verified`: effect-smoke evaluates none of them
(T24-R13; the T22-R13 precedent). The table counts the state after the review fixes; the bullets below describe the
encodings.

- Shards (09 §9, 04 §5.9, `W:Archon_Shard` L181, L253-406): Crimson melee critical damage (`cd_rel`, category
  `Melee`: melee and exalted melee), primary status chance (`sc_rel`, category `Primary`), secondary critical chance
  (`cc_rel`, category `Pistol`), Ability Strength (`strength`); Emerald Toxin status damage (`status_dmg_type.TOX`) and
  Corrosion stack cap (`stack_cap.COR`, `tauforged_values = [3]`); Topaz secondary critical chance per Heat kill (0.01
  per `on_kill` stack, 50 stacks, no timer); Violet primary Electricity (E-4.12, domain-model.md §16.9: `Linear` with
  `shard_count`, `order = "innate"`) and melee critical damage (0.25 plus a second 0.25 under `energy_level`, the
  "> 500 maximum Energy" doubling). The three ability-damage bonuses are `no_damage_effect` (abilities only, never
  exalted weapons, D-068); Amber and Azure have no weapon effect (Azure and Crimson still count in N_cav, which reads
  the colour). Tauforged values come from `tauforged_factor = 1.5` (engine `compile/lower.rs`).
- Auras (04 §5.8 and the aura pages): Steel Charge, Rifle / Pistol / Shotgun Amp, Dead Eye (A by weapon category),
  Holster Amp (A on non-melee classes under `on_holster`, `base_dmg_universal` on melee for the A_w bucket of melee
  projectiles, 04 §3.4), Worthy Comradery (`cc_rel` on weak-point hits), Corrosive Projection (`strip_aura`), Shield
  Disruption (`shield_strip_aura`), Growing Power (`strength` under `on_any_status`, 6 s), Power Donation (`strength`
  −0.30), Empowered Blades (heavy-attack `sc_rel` and `status_dmg`), Mecha Empowered (domain-model.md §16.13 encoding:
  `mult = "mecha"`, marked, set-piece uptime), Swift Momentum (`wind_up`, `combo_dur_flat`), Ready Steel
  (`initial_combo`), Melee Guidance (own `combo_dur_flat` −6 s; no 04 row; `W:Melee_Guidance` L4-24), Summoner's Wrath (F +0.75 on companion weapons, 04 §5.13; review fix 1). Squadmates' copies of
  auras are T25 buffs, or the T-23 options for Corrosive Projection and Shield Disruption (M-19).
- Warframe mods: 10 Strength sources (Intensify, Flawed Intensify, Blind Rage, Transient Fortitude, Overextended,
  Power Drift, Augur Secrets, Amar's Hatred, Umbral Intensify, Archon Intensify with its conditional line in
  `excluded_lines`), Vigorous Swap (as Holster Amp), Tek Collateral (`cd_rel` 1.00 `in_zone`), Archon Continuity and
  Archon Vitality (02 E-2.17a: `proc_on_event` on exalted-weapon instances only), and 11 members of damage sets
  without an own damage line (Gladiator ×3, Nira's ×2, Vigilante ×2, Mecha Pulse, Strain Consume, Umbral Fiber, Umbral
  Vitality) as `verified` with no effects, so they stay counting pieces in the optimizer pool (T22's stance
  precedent; T20-R12). Conclave mods (wiki `Conclave = true`), Peculiar mods, survivability, mobility, energy, range,
  efficiency and casting-speed mods are `no_damage_effect` (04 §4.4 reads Strength and Duration only).
- Parity augments (frame_mod files written by hand: `curate scaffold` would put a `/Lotus/Powersuits/` augment under
  `weapon_mod/`, T24-R14): Fireball Frenzy, Freeze Force, Shock Trooper, Smite Infusion, Venom Dose (non-combining
  element × Strength under `on_ability_cast`, not exalted, 04 §5.6, 01 Table 4.10-B), Enraged (A and CC_rel 3.50 on the
  Valkyr Talons), Primal Rage (the 1.50 cap under `on_kill` on the Iron Staff), Merulina Guardian (secondary fire rate
  and reload, timing stats), Champion's Blessing (CC_rel 3.50 primary and secondary), Smoke Shadow (CC_rel 1.50
  `while_invisible`); `draft`: Thermal Transfer (T22-R3, T24-R11), Biting Frost (T24-R12). Chromatic Blade and
  Reactive Storm stay T22's `weapon_mod/exalted/` files (T22-R2).
- Tier-1 review: frame items have no tier 1 (T19 library contract); every verified file's rank values were checked
  by `check` against WFCD `levelStats` (the Rank-scaling validator), and the wiki stats tables were read for each
  damage item (rank tables of the augments, Dead Eye's rounded display, Growing Power's 1-6 s).

### Remaining (not curated by this batch)

None: after the review fixes every warframe augment of the bundle has a file (see "Review fixes" below).

### Requests and findings for the manager (provisional choices in the files; nothing edited outside T24's directories)

| # | Point | State |
|---|---|---|
| T24-R1 | Shards have no upstream record (T18-R10: `wfd:shard/…` items): their `upstream` is a hand transcription of the `W:Archon_Shard` Shard Buffs row (normal value), `field = "W:Archon_Shard"`, which no reader resolves, so it binds the numbers but is never fingerprint-checked or auto-patched | provisional; a wiki page-text reader (T05/T19) would close it |
| T24-R2 | Ability Duration has no stat-registry row: Dur_e is the manual T-33 input (04 §4.4, E-4.10; 00 §6.1 T-33), while 04 §5.9 gives the Crimson Duration bonus the bucket "duration" | Crimson Ability Duration and the 7 Duration-only mods are `unmodelled` (allow-listed); the Duration lines of Transient Fortitude, Archon Continuity and Nira's Hatred are ignored numbers. Proposal: T-33 `derive` also for Duration with a `duration` source row |
| T24-R3 | Scopes of the primary/secondary shard bonuses: the wiki names primary / secondary weapons and states exalted weapons of the class for Crimson (`W:Archon_Shard` L257-267); U32.1.4 restricted Crimson to its slot (`W:Crimson_Archon_Shard` L54-57); the inspiration also tags arch-guns (`primary-archgun`, min.pretty.js@7bb6 L5266-5409); domain-model.md §16.9 scopes the Violet Electricity example to the primary and arch-gun slots | categories `Primary` / `Pistol` / `Melee` (exalted weapons of the class included, arch-guns excluded); Violet Electricity on exalted primaries is UNVERIFIED. Requests: the architecture owner aligns §16.9; the spec owner records the inspiration difference in 04 §13 (CLAUDE.md) Review fix: companion robotic weapons carry the same categories (`Primary`/`Rifle`/`Sniper`/`Shotgun`, `Pistol`, `Melee`), and the engine treats shards and auras as legal on every weapon (`compile/sources.rs` `item_legal`), so every category-scoped shard and aura bonus (and the melee-projectile lines of Holster Amp and Vigorous Swap) now also lists `slots` (`primary`/`secondary`/`melee` with `exalted`; Steel Charge adds `arch_melee`), which leaves out slot `companion`: no wiki page or spec row puts these bonuses on robotic weapons (Decision, UNVERIFIED). Provisional choices awaiting a ruling, kept `draft`: Shotgun Amp leaves out shotgun sidearms (`W:Shotgun_Amp` L3, L33 names shotguns); Rifle Amp and Violet Electricity include the exalted primaries (Artemis Bow, Exalted Sniper, Exalted Guitar; no source confirms or excludes); Violet Electricity leaves out arch-guns (domain-model.md §16.9 example lists `arch_gun`). |
| T24-R4 | Coaction Drift (04 E-4.11: own aura ×1.15², enemy-debuff auras ×1.15) has no construct: no registry row or factor scales the effects of the build's aura slot | `unmodelled`; the own auras enter ×1. Proposal: an `aura_strength` row read when lowering aura-slot effects |
| T24-R5 | Mecha Empowered does not count towards the Mecha set (04 §9, OQ-439; `W:Mecha_Empowered` L42); its uptime table is indexed by `set_piece` | T23's Mecha set file must list it in `noncounting`, else the aura alone counts as one piece (uptime 3 s / 60 s without any companion piece) |
| T24-R6 | Engine: Growing Power is a conditional (class (b)) `strength` term; with a Strength-reading effect in the build under T-33 = derive, L2 rejects the build (`compile/build.rs` `finalize_pending`: a dynamic `strength` coefficient with a `Per::Strength` reader is `UnsupportedMechanic`) | encoded per 04 §5.8; owner of `compile/build.rs` (T06/T13) to decide (expected Strength, or a switch) |
| T24-R7 | Umbral set: "enhances" Umbral Intensify's Strength by 25 % / 75 % with 2 / 3 pieces (`W:Umbral_Intensify` L45); Umbral Fiber and Vitality have no damage line | T23: `member_scale = [1.0, 1.25, 1.75]` in the Umbral set file encodes exactly this; Fiber and Vitality are counting members (`verified`, no effects) |
| T24-R8 | Precision Intensify (+90 % Strength for the fourth ability only): Strength is one build-wide source | `unmodelled`; needs a per-ability Strength scope |
| T24-R9 | Provoked (+1.10 during bleedout): 04 §5.11 lists it as A, class (u); a frame mod's activation is the build's bleedout state, which has no trigger id | Provoked and Flawed Provoked `unmodelled`; ruling: a `while_downed` trigger, or a T25 buff only |
| T24-R10 | Augments that buff the squad (Fireball Frenzy, Freeze Force, Shock Trooper, Smite Infusion, Venom Dose, Thermal Transfer, Smoke Shadow; also Champion's Blessing, Merulina Guardian) are catalogued in 04 §5.6 as class (u) buffs; as frame mods of the build they are the build's own cast | encoded on the frame mod as class (c) `on_ability_cast` with the build's Strength (Per::Strength); a T25 buff of the same name would count a self-cast twice. Proposal: as M-19, T25's buffs for these are squadmates' casts only (default caster `ally`), and a validator flags a scenario with both for one caster |
| T24-R11 | Thermal Transfer with both fields: Heat and Cold become Blast with the sum (`W:Thermal_Transfer` L25-27): no construct (an element that replaces two buffs when both are up) | one field by the item parameter `element`; `draft` also because item parameters do not reach the bundle (T22-R3) |
| T24-R12 | Biting Frost critical damage: `W:Biting_Frost` stats table and 04 §5.11 (UNVERIFIED) +200 % at max rank (+130 / 150 / 175 / 200), WFCD `levelStats` +100 % (+29 / 50 / 75 / 100) | encoded with the wiki and spec value, `draft` (the critical-damage effect is left unbound so the WFCD rank check does not run on it); spec owner to settle |
| T24-R13 | `cargo xtask effect-smoke --dir shard|aura|frame_mod` evaluates nothing ("item kind the smoke cannot equip yet"; after the review fixes: 0 evaluated, 10 / 20 / 34 not probed). T19b's in-flight `Equip::Frame` (its worktree) covers only exalted-weapon augments (T22-R13) and still counts other warframe mods, auras and shards as not probed | the acceptance line "every item of the batch reaches its declared stats in scope" is **not met**. Review fix: every T24 item with effects is `draft` (49 demoted from `verified`, as Reactive Storm under T22-R13); the earlier local, uncommitted smoke change is withdrawn as evidence (not reproducible). Request: the manager assigns an equip path for a warframe mod in `frame.gen[0]`, an aura in `frame.auras[0]` and a shard in `frame.shards[0]` (T19b or a follow-up; T19's ruling 5 expected effect-smoke to cover frame items), then T24's items go back to `verified` after a green run |
| T24-R14 | Tooling: `curate::cli::todo_kind` classifies a `/Lotus/Powersuits/` augment (no wiki mod record) as `weapon_mod`, so `curate todo --kind frame_mod` omits all 215 augments and `scaffold_path` would write them under `weapon_mod/melee/` | owner T19: classify by the PE type (`WARFRAME`) or the bundle kind |
| T24-R15 | Aero (Hawk) set: its bonus is an aim-glide damage pulse and sleep (PE `ExportModSet` HawkSetMod), not weapon damage, and 04 §9 does not list the set; T20 kept Aero Periphery `verified` as a set member (T20-R12) | Aero Vantage is `no_damage_effect` here; T20/T23 to align |
| T24-R16 | The branch head e106828 carried a `data/generated/REPORT.md` and `report.json` that did not match a build of its own sources (T20/T22 counts missing) | regenerated; a second build reproduces it |
| T24-R17 | Inspiration differences to record in 04 §13 (spec owner, CLAUDE.md): arch-guns on the Crimson, Topaz and Violet bonuses; the Violet ability-damage bonus on exalted weapons; Holster Amp and Vigorous Swap on guns only (04 §3.4 keeps them off normal melee and puts them in A_w of melee projectiles); Enraged at the pre-U39 +2.00; Violet melee critical damage always doubled | the wiki and the spec are followed in the files; each file's notes cite the inspiration lines |
| T24-R18 | Augments whose weapon-damage effect has a 04 row but no construct on a frame mod: target debuffs of the build's own abilities (armor strips Fracturing Crush, Seeking Shuriken, Temporal Erosion, Abating Link, Wrecking Wall; vulnerabilities Savage Silence, Radiant Finish, Beguiling Lantern, Prey of Dynar, Untime Rift), buffing fields (Conductive Sphere, Assimilate), item-parameter counts or elements (Valence Formation, Rift Torrent, Gastroparesis; T22-R3), target-state conditions (Shadow Haze, Spectral Spirit), Ballistic Bullseye's charged shot, Empowered Quiver (self-application unstated), Rousing Plunder (augmented Plunder cap) | `unmodelled`, each file names its reason; listed in `allow_unmodelled`. Ruling needed: as T24-R10 for buffs, whether the build's own augment debuffs are frame-mod effects (with `ability_source`) or T25 debuff entries only |
| T24-R19 | Augments with a weapon-damage line and no 04 §5 row (04 §5.3 excludes uncatalogued conditional lines): Furious Javelin, Surging Dash, Razorwing Blitz, Blood Forge, Tharros Lethality, Teeming Virulence, Elusive Retribution, Piercing Navigator, Thrall Pact, Airburst Rounds, Critical Surge, Peaceful Provocation; the exalted-weapon augments Rubble Heap, Blending Talons, Aegis Gale, Accumulating Whipclaw, Concentrated Arrow; Kumihimo Loading (die results not catalogued, UNVERIFIED) | `unmodelled`; spec owner: 04 §5.6 rows for them (values from their wiki pages) |
| T24-R20 | Tooling: `Module:Mods/data` holds two records for `/Lotus/Powersuits/Pirate/LiquifyAugmentCard`, `Ninja/TeleportToAugmentCard` and `Pirate/CannonBarrageAugmentCard` (the retired Curative Undertow, Fatal Teleport, Corroding Barrage and the current Rousing Plunder, Teleport Rush, Viral Tempest); the catalogue keeps the old name, so the reference check demands it | the three files carry the catalogue name in `name` and the current name in `notes` (their `upstream` text is the current mod's, WFCD and PE agree). Owner T18/T19: prefer the record whose description matches the PE `levelStats` |
| T24-R21 | T22-R2 left the further exalted-weapon augments "to assign" and ruling 3 ("Rulings on T18b, T20 and T22") keeps Chromatic Blade and Reactive Storm as `weapon_mod` in `weapon_mod/exalted/` | Enraged and Primal Rage stay T24's `frame_mod/` files (draft); Rubble Heap, Blending Talons, Aegis Gale, Accumulating Whipclaw and Concentrated Arrow are `unmodelled` `frame_mod/` files. If the manager assigns them to `weapon_mod/exalted/`, these files move there (T19b's duplicate-id guard would reject both) |

### Review fixes (2026-12-02)

1. **Summoner's Wrath** (was `no_damage_effect` with a wrong scope claim): 00 §1.2 puts companion robotic weapons in
   scope and 04 §5.13 catalogues the aura; now `faction = "any"` +0.75 (F, additive to faction bonuses,
   `W:Summoner%27s_Wrath` L29), scope slot `companion`, `draft` (01 OQ-114 open).
2. **Companion weapons excluded** from every category-scoped shard and aura bonus and from the melee-projectile lines of
   Holster Amp and Vigorous Swap (`slots` added; T24-R3 extended).
3. **Smoke proof**: every T24 item with effects is `draft` (T24-R13 rewritten; the acceptance line stays unmet).
4. **All 201 remaining warframe augments curated**: 159 `no_damage_effect` (ability-only, survivability, utility,
   summons; each note names the reason), 4 encoded `draft` (Warrior's Rest, Controlled Slide, Anchored Glide: Strength
   +0.15; Rising Storm: `combo_dur_flat` +10 s, from their wiki pages), 38 `unmodelled` with reasons (T24-R18, T24-R19)
   and `allow_unmodelled` rows. Coverage `frame_mod = 329`.
5. **Melee Guidance**: `W:Melee_Guidance` read and cited (stats table L4-24 agrees with WFCD); `draft` with the others.
6. **UNVERIFIED scope choices** (Shotgun Amp sidearms, Rifle Amp and Violet Electricity on exalted primaries, Violet
   arch-guns) stay `draft` and are listed as provisional choices in T24-R3.
7. **Citations**: Pistol Amp, Shotgun Amp, Tek Collateral, Archon Continuity, Archon Vitality, Archon Intensify,
   Transient Fortitude, Gladiator Aegis and every other T24 wiki citation now give line ranges of the cached pages;
   Archon Continuity and Archon Vitality take their mechanic text from the wiki (L50-52, L72; L37-39, L63).
8. **`report --coverage`**: still missing (exit 2, "unexpected argument"); `check` enforces the coverage file. Manager
   ruling needed: accept `check` as the equivalent until T19b adds the flag (T20-R3, T22-R5).
9. Pages fetched for this round (not in the cached set): `W:Melee_Guidance`, `W:Empowered_Quiver`,
   `W:Controlled_Slide`, `W:Anchored_Glide`, `W:Warrior%27s_Rest`, `W:Rising_Storm` (raw wikitext, 2026-12-02).

### Acceptance (after the review fixes)

`cargo run -p wfd-datagen -- check`: exit 0, 322 warnings (unchanged: the review fixes add none). `build --offline`
into `data/generated/` and `build --offline --out target/gen`, `diff -r`: identical. `report --coverage`: does not
exist (exit 2; item 8). `cargo xtask effect-smoke --dir shard`, `--dir aura`, `--dir frame_mod`: exit 0 with
0 items evaluated (10, 20 and 34 not probed): **not met** (T24-R13). DoD list of work-breakdown.md §2.3: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace` and `cargo xtask spec-sync --check` pass. Coverage: `frame_mod = 330` fails `check` with
`data.check.coverage`.

---

## 2026-12-02 · Manager · Rulings on T15a and T16

Input: the T15a and T16 sections above (R-T15a-1 … R-T15a-12, R-T16-1 … R-T16-4) and a read-only triage of them
against the merged code (`docs/project/inputs/engine-triage-T15a-T16.json`; every claim verified). New manager-added
task: T16b (Monte Carlo follow-ups, high; work-breakdown.md).

1. **Benchmarks (R-T15a-2, R-T16-1).** The bench lines of T15a and T16 are informational; the baselines measured under
   load (load average 6-10) are recorded: Steady 51.5 µs per `steady_ranged`, 3.9 µs per kernel event; MC 1.33 M
   events/s on one view, 0.95-1.1 M on V + L (the interactive target, about 555 µs per run, is met). The gap is
   structural (exact enumeration and the period walk on every call), not a tuning matter. The Steady target of
   engine.md §13 (≤ 1 µs) moves to T15c's `Kernel::score` with per-scenario precomputed tables (the period from
   `steady_cycle`, the enemy per-type factors, the fresh `EvState`; engine.md §7.9); T15b's WindowExact line (≤ 0.2 µs
   per event) is informational too, with its measured baseline. T37 owns measurement and residual tuning, including the
   edit of T07's `enemy/layers.rs` (skip zero-weight types, hoist the innate-DR `powi` out of the type loop, cache the
   per-type factors per view between state changes), which helps both evaluators.
2. **M_tick carrier (architecture; the triage's follow-up item 2).** The Mecha Empowered and Vauban passive second dip
   of 03 §9.4 is missing in L3, EV and MC (under `all_max` Vauban DoT is short by 1/1.25, Mecha N = 2 by 1/2.5). The
   carrier is a Copy, heap-free field of `ResolvedAttack` (at most two `dot = "twice"` groups, each with its value and
   its gating condition: switch, target predicate or pin), filled by L3 from the build's `dot = "twice"` groups
   (engine.md §4 amended). Both evaluators multiply each DoT tick group, Heat pulse, Blast host hit and detonation by
   M_tick(τ), never the Magnetic-break proc; the predicate comes from the pin, else the T-02 point mass, else the
   E-8.18 process at τ (MC) or the step-4c on/off branch shared by seed and ticks (EV, A-12). T15b adds the carrier and
   the EV side; T16b the MC side.
3. **To T15b**: R-T15a-3 (E-8.6 stays in `ev/steady.rs`; T15b calls or re-exports it), R-T15a-5 (the `Engine::ev` body
   in T17's `lib.rs` through its CONTRACTS.md entry, the T16 precedent), R-T15a-8 (forced Ragdoll from `MeleeHit.cc`
   in the ragdoll entry probability, E-8.27; the ranged part waits for a weapon-level field), R-T15a-9 (sustained
   `s_flat_points` from the real schedule), R-T15a-10 (additive `CritResolved.cc_set` in T13's resolve; the heuristic
   goes), R-T15a-12 (b) (delayed children in the steady evaluation of a unit, as events at the parent's rate with
   their own stationary arrival state; common builds: launchers, bows, AoE weapons) and (g) (L3 exposes the listed SC0
   separately from the additions; both evaluators divide only the listed part for Kohm), R-T16-2 (in T14's
   `mechanics::call_order` a hit `proc_on_event` ranks before Internal Bleeding and Encumber, 02 §4.8 steps 8-9;
   un-ignore TV-02-26's MC test), the M_tick carrier and its EV side (ruling 2), the outcome of the spec round on the
   E-4.9 trigger rates and the class (b) gate split, and an EV test that splits a class (u) switch under `all_max` and
   `none` (follow-up item 1 is done in code but untested).
4. **To T16b** (after T15b): the MC side of M_tick (ruling 2); R-T16-3 (a `proc_on_event` parameter such as
   `unless_status = "SLA"` in T14's mechanics, with TV-02-22; T25 authors Garuda's Seeking Talons buff with it later);
   TV-08-33's MC cases and an MC test that the E-8.18 process exists only for the uptimes it allows and starts in the
   right state (follow-ups 3-5 are done in code but untested); the Kohm SC division of ruling 3 (g) on the MC side.
5. **To the spec round** (xhigh, approved): R-T15a-1 (06 E-6.24 Zymos stun gate wording), R-T15a-6 (01 E-1.14 class
   (b) gate split), R-T15a-7 and R-T15a-12 (a), (c), (d), (e) (08 §12 gap classes), R-T15a-12 (f) (04 E-4.9 rates of
   the class (b) triggers it does not list), R-T16-4 (02: layer-scoped crit or status chance).
6. **Accepted**: R-T15a-4 (engine.md §7.1: `point_with` calls the mechanics; `point` is the form without them),
   R-T15a-11 (work-breakdown.md §8: T15a owns `ev/{…}.rs` and their `#[path]` test files; T15a creates
   `benches/steady.rs`, T15c extends it). The integration constant `EV_BRANCH_WEIGHT_EPS` (c027c1b) stays in T15a's
   section of `spec_constants.rs`.
7. **Noted**: T16's CONTRACTS note that T15a does not recompose strikes with s_phys is stale (T15a's review fixes added
   it, ENG-4).

---

## 2026-12-02 · T19b · Curation tools follow-up

T19b implements ruling 3 of "Rulings on T18b, T20 and T22": the tool fixes the curation batches depend on. No frozen
signature changed (`attach_effects`, `validate`, `check_item`, `merge_curated`, `apply_parts`, `derive_bundle`, `build`,
`curate` CLI); `validate::coverage::counts` keeps its signature. `cargo xtask effect-smoke` reports **0 problems** on
the committed data (447 items evaluated: 445 weapon mods and the 2 exalted-weapon augments; 560 effects probed in and
out of scope; 1,310 mechanic ids distinct; at most 6 `mech.<n>` signatures), down from 34.

### Interface additions (work-breakdown.md §2.1)

| Addition | File (owner) | Why |
|---|---|---|
| `SetDef.status: EffectStatus` (`#[serde(default)]` = `verified` for documents without it); `BUNDLE_SCHEMA_VERSION` 1 → 2 | `wfd-model/src/item.rs`, `bundle.rs` (T01a) | T18b-R3: draft and stale set bonuses are marked like items (domain-model.md §15.3). The pipeline writes the status of the set's curated file and `unmodelled` for a set without one (`derive_bundle`). The engine's result marks read it (T17); nothing reads it yet. `SetDef` is a bundle type with no TypeScript or schema export, and the set DTOs (`SetSummary`, `SetView`) carry no status, so the UI cannot badge it until they do (manager request 2 under "Review fixes" below) |
| `AttackRoles::FEEDER = 1 << 30` (`feeder`) | `wfd-model/src/enums.rs` (T01a) | T20-R14: a data attack that only feeds another attack's fields and is not evaluated on its own (06 §7.4 E-6.18: Kohm, Kuva Kohm, Kohmak, Twin Kohmak "Single Pellet"). Set by a name rule of `rules/attack_roles.toml`. **Engine follow-up (T15a/T16/T17 owners)**: the attack lists of the calculator and the objective should skip `feeder` attacks; today they are still evaluated like any firing attack. The precedent is T08a's `RELOAD_FROM_EMPTY` |
| `wfd-datagen report --coverage <FILE>` | `crates/wfd-datagen/src/main.rs` (T18) | T20-R3, T22-R5: the batch acceptance. Runs the pipeline as `check` does (a validation error fails it, the committed coverage files included), prints each key of the given file (`kind count minimum ok/FAILS`) and exits 1 with a `data.check.coverage` error when a minimum fails; writes nothing (a candidate file outside `data/validation/coverage/` can be tried) |
| `validate::{coverage_rows, CoverageRow, exalted_counts}`, `validate::coverage::counts_in` | `validate/{coverage,bundle,mod}.rs` (T19) | the library side of `report --coverage` (`exalted` counted on the run's bundle as in the Exalted gate) |
| `validate::checks::{check_duplicate_ids, check_perks, perk_file}` | `validate/checks.rs` (T19) | T22-R2 and T18b-R1, run by `validate` |
| `effects::field::PE_ABILITY_DESCRIPTION` (`"pe.ability.description"`), `effects::{ability_texts, placed_current_text}` | `effects/mod.rs` (T19) | T18b-R1: the upstream reader of ability buffs (below) |

`frontend/src/api/generated/{AttackDetail,VisibilitySchema}.ts` and `data/curated/schema.json` regenerated (`cargo
xtask gen-ts`, `gen-schema`; the role list gains `feeder`). `data/fixtures/mini/manifest.json` (T03's) takes
`schema_version: 2` (the fixture is loaded by tests that compare it with `BUNDLE_SCHEMA_VERSION`; its `sets.json` has no
`status` and reads `verified`).

### What changed (each with a test)

- **effect-smoke (T22-R4)** (`xtask/src/effect_smoke.rs`): dynamic coefficients are compared term by term, keyed by
  (slot, state variables), so `Per::ComboTierAboveOne` (`coef·M − coef`, sum 0 on the slot) is a change; the direction
  of a dynamic change is read at a probe state (indicators 1, counts and multipliers such as M(c̄) at 2). A
  `counter_bonus` is probed on its `params.stat` (a constant under `all_max`, lower.rs) or on the mechanics, inside its
  `applies_to`. A `convert_damage` is probed on the mechanics or the element outcome (a conversion to an element
  combines, 01 E-1.13; Chromatic Blade). Nothing was relaxed: a target moving outside its scope or against its
  direction, an undeclared slot, and a scope that matches no attack still fail. Tests
  `smoke_dynamic_terms_and_counters_pass` (Blood Rush, Weeping Wounds, Power Throw, Flawed Power Throw on the
  committed data), `smoke_direction_reads_dynamic_terms_at_the_probe_state` (a reversed `M − 1` fails its direction),
  `smoke_reports_a_misscoped_counter` (Power Throw scoped to primaries), the existing
  `smoke_reports_a_scope_that_matches_nothing`.
- **effect-smoke (T22-R13)**: a warframe mod whose effects all name exalted weapons (Chromatic Blade, Reactive Storm;
  bundle kind `frame_mod`) is equipped in `Build.frame.gen[0]` and tried on those weapons. Test
  `smoke_equips_an_exalted_augment` (both pass; Reactive Storm's status scoped to throws fails). Both files can leave
  `draft` once T22 reviews them (their notes name T22-R3 and T22-R13 as the reason).
- **Curated item parameters (T22-R3)** (`derive/mod.rs`): `derive_bundle` copies a catalogue item's curated
  `[[param]]` list into `Item.params` (placed items already carried theirs); Chromatic Blade's `element` reaches L1.
  Test `generated_fields::curated_item_parameters_reach_the_bundle`.
- **Duplicate ids (T22-R2)** (`validate/checks.rs`): two item files, or an item file and a perk, with one id are a
  `data.check.references` error naming both files. Fixture `tests/fixtures/curated/duplicate_ids/`, test
  `validate_duplicate_ids`.
- **Rank scaling of durations (T20-R17)**: the Rank-scaling check also compares a bound `stacks.duration` with each
  rank text (`duration_rank`, `None` = the same at every rank, within one display unit). Fixture
  `rank_scaling_duration/` (Argon Scope 2/3/5/6/8/9 s), test `validate_rank_scaling_duration`. The committed data
  passes (`check` exit 0).
- **Incarnon perks (T18b-R1)**: `check_perks` runs `check_item` on every perk (as a weapon-slot item: schema,
  references, class, element order, binding against the perk's stored `upstream`, unbound numbers, ranges, Tennokai,
  Fire/Charge Rate; no rank scaling: perks have no ranks). Fixture `incarnon_perks/`, test
  `validate_perks_get_the_item_checks`. Stale detection: an ability buff whose `upstream.field` is
  `pe.ability.description` is fingerprint-checked (and auto-patched) against the Public Export description of the
  ability with its English name (frames' `abilities` and `ExportAbilities`; a name with two texts has none). **Limit**:
  PE ability descriptions are short prose without numbers (Roar: "Grants all nearby Warframes increased damage for a
  short duration."), so the field is a fingerprint only: a buff that binds numbers (`bind = "nK"`) cannot use it (its
  bindings fail the Binding check), and stale detection of bound buff values stays open (T18b-R1 partly open: it needs
  a source that carries the numbers, e.g. the wiki ability data, which no reader parses yet). No upstream
  record carries Incarnon perk or custom-stat text, so those stay unchecked; placement says so per file (a warning for
  a buff or custom stat whose field has no reader; the perk warning now says bindings are checked). Test
  `effects_placed_buff_reads_the_pe_ability_text`.
- **`SetDef.status` (T18b-R3)**: above. Test `generated_fields::sets_carry_a_status`.
- **Incarnon fixture (09 E-9.60)**: `tests/fixtures/curated/incarnon/{pass,fail}.toml` (Braton, a Genesis line) no
  longer carry an evolution-V perk; `check_incarnon` now also rejects a perk above T(W) (a placement error before).
  Test `validate_incarnon_rejects_a_perk_above_the_line`.
- **`CEDO_GLAIVE_RETURN` removed (T20-R4)** (`derive/weapons.rs`): T_ret comes from `return_time` only; a returning
  attack that is not a speargun throw and has none is a `data.correction` warning (none on the committed data). Both
  Cedo glaives keep 5 s; their provenance loses the derived `attacks.alt_fire_glaive.reload_override` entry. Test
  `generated_fields::cedo_glaive_return_comes_from_the_override`.
- **Kohm feeder (T20-R14)**: `rules/attack_roles.toml` rule `^Single Pellet$` → `feeder`. Test
  `generated_fields::kohm_single_pellet_is_a_feeder`. T20 and T21 need not author anything.
- **Glaive heavy detonations (T22-R9)**: `rules/attack_roles.toml` rule `Throw Recall Explosion$` → `heavy` (07 §9.4;
  the engine's glaive schedule already looks for an `explosion` with `heavy`, `schedule/melee.rs`). Test
  `generated_fields::glaive_recall_explosions_are_heavy`.
- **`scaffold_path` (T22-R10)** (`curated/cli.rs`): a wiki `Type` in braces (Flawed Sure Shot `{Pistol}`) is stripped.
  Test `scaffold_path_strips_the_braces_of_a_type`.

### Edits in other owners' files

- `crates/wfd-datagen/src/main.rs`, `tests/cli.rs` (T18, shared): the `report --coverage` option; tests
  `report_takes_a_coverage_file`, `report_coverage_full_cache` (`#[ignore = "full_cache: …"]`, passes here).
- `crates/wfd-datagen/src/derive/{mod,weapons}.rs` (T18): the params copy, `SetDef.status`, the `CEDO_GLAIVE_RETURN`
  removal (all named by the task section).
- `crates/wfd-datagen/src/join/placed.rs` (T18b/T18): buffs and custom stats read their upstream text through
  `effects::placed_current_text` (the ability reader) and warn when their field has no reader; the perk warning text;
  its test expectation (`placed_genesis_family_is_complete_without_evolution_five`).
- `data/curated/rules/attack_roles.toml` (T18): two rules (`heavy`, `feeder`).
- `crates/wfd-model/src/{item,bundle,enums,sets}.rs`, `crates/wfd-model/tests/documents.rs` (T01a): `SetDef.status`,
  the version bump, `FEEDER`; the two `SetDef` literals.
- `data/fixtures/mini/manifest.json` (T03): `schema_version: 2`.
- `crates/wfd-datagen/tests/generated_fields.rs` (new, T19b): the generated fields above.

### Regenerated

`data/generated/`: `items/frame_mod.json` (Chromatic Blade's `params`), `sets.json` (`status` on every set: all
`unmodelled`, no set file exists yet), `weapons/{primary,secondary}.json` (`feeder` on the four "Single Pellet" attacks;
the Cedo provenance), `weapons/melee.json` (`heavy` on the recall explosions of every glaive), `manifest.json`
(`schema_version` 2, curated revision, data version), `REPORT.md` (data version). Warnings unchanged (321). A second
build reproduces it. Licence: AD-11 interim rule unchanged.

### Notes for the batches and the manager

- T21 and T24 run the new tools on their directories: `effect-smoke --dir`, `report --coverage`; a T21 secondary mod
  whose duration scales with rank now needs `duration_rank` (T20-R17 names Hydraulic Crosshairs, Sharpened Bullets,
  Embedded Catalyzer, Pressurized Magazine; they are not curated yet, so nothing fails today). A second curated file
  for an id (T24 and the exalted augments, T22-R2) now fails `check`.
- Warframe mods other than exalted-weapon augments, auras, shards and arcanes are still "not probed" by the smoke
  (T24, T23 add their equip paths when they author such items, or a later T19 follow-up).
- The `feeder` role is data only until the engine skips such attacks (above).

### Checks

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo test -p wfd-datagen -- --ignored full_cache`, `cargo xtask spec-sync --check`, `cargo xtask effect-smoke`
(0 problems), `cargo run -p wfd-datagen -- report --coverage data/validation/coverage/T20.toml` and `T22.toml`
(exit 0), `build --offline --out target/gen && diff -r target/gen data/generated` (identical), `check` (exit 0, 321
warnings).

### Review fixes (independent review of 2e1eccb)

- **`curate rebind` on ability buffs** (`curated/cli.rs`): `rebind_file` read `effects::current_text`, which has no
  reader for `pe.ability.description`, and wrote `text = ""` (and the empty string's SHA), so the next build marked the
  buff `stale`. It now reads `effects::placed_current_text` (the reader placement uses; a buff file without `upstream`
  defaults to `pe.ability.description` when its name has an ability text) and refuses, leaving the file unchanged, when
  the field yields no text. Test `rebind_reads_the_pe_ability_text_of_a_buff`; checked by hand on a scratch copy of
  `data/curated/` with the locked cache (Roar's PE text and its SHA are stored).
- **Tests**: `tests/derive_status.rs` (new, T19b): `set_status_reaches_the_set_def` (`JoinedSet.status` `draft` /
  `stale` / none → `SetDef.status` `draft` / `stale` / `unmodelled`; placement's own tests cover file → `JoinedSet`),
  `returning_attack_without_t_ret_is_reported` (Cedo with the committed overrides: T_ret 5 s, no warning; without its
  weapon override: the `data.correction` "has no T_ret" warning and no `reload_override`).
- **effect-smoke**: an exalted-weapon augment is probed with the weapon's own frame equipped in both builds
  (`own_frame`: the base frame whose uniqueName shares the weapon's Public Export directory, `Powersuits/Excalibur/`,
  `Powersuits/Pacifist/`); the distinct-status predicates are read at the probe's own count n = 2 (`DistinctAtLeast(k)`
  = 1{2 ≥ k}, `DistinctBelow(k)` = 1{2 < k}). Still 0 problems on the committed data (447 items, 560 effects).
  Tests in `smoke_equips_an_exalted_augment`, `smoke_direction_reads_dynamic_terms_at_the_probe_state`.
- **`report_coverage_full_cache`** (`tests/cli.rs`): asserts that neither run changes a file under `data/generated/`
  (length and modification time). The `full_cache` tests need `ROOT/.cache` (a fresh worktree has none: `wfd-datagen
  fetch --from-lock`, or a link to a checkout's cache); with it all four pass.
- Three comments that still said "`SetDef` has no status" (`join/placed.rs`, `report/mod.rs`) now name `SetDef.status`.

### Requests to the manager

1. **Edits outside the Owns line** (accept under ruling 3, or have them moved): `join/placed.rs` (T18b/T18: buffs and
   custom stats read through the ability reader; comments), `main.rs` and `tests/cli.rs` (T18: `report --coverage`;
   `main.rs` is not among the T18 shared files of §2.2), `data/fixtures/mini/manifest.json` (T03: `schema_version: 2`,
   needed because tests compare the fixture with `BUNDLE_SCHEMA_VERSION`; §2.2 prefers `extra/<task>.json`, which
   cannot change the manifest), and `wfd-model` beyond one field (`AttackRoles::FEEDER` for T20-R14, the
   `BUNDLE_SCHEMA_VERSION` bump, the `SetDef` literals in `sets.rs` and `tests/documents.rs`).
2. **Set status in the API DTOs** (T01a's `wfd-model/src/api/catalog.rs`, T04's `wfd-data/src/catalog.rs`, then
   T31/T35): `SetSummary` and `SetView` have no `status`, so the UI cannot badge a `draft` or `stale` set bonus.
   Proposed (backward-compatible): `status: EffectStatus` on both, filled from `SetDef.status`, TypeScript regenerated
   (`frontend/src/mocks/fixtures.ts` builds `SetView` from the digest and needs the field). Not done here: the files
   belong to T01a/T04 and the frontend mocks to T30/T31.
3. **Documentation updates** (CLAUDE.md: docs are the source of truth): domain-model.md §§3, 15 (the `SetDef` block
   L432 gains `status: EffectStatus`; the `AttackRoles` list L124 gains `FEEDER`); pipeline.md §7 (the validator table
   gains a duplicate-id row, "two curated files with one id: error", and the Incarnon perk checks, "`check_item` on
   every perk, no rank scaling", and the Rank-scaling row names `stacks.duration`); pipeline.md §1 (the Public Export
   row's "Not used for: effects (display text only)" should say that the ability `description` is the upstream
   fingerprint field `pe.ability.description` of ability buffs: stale detection only, never a value).
4. **Stale citations in curated files** (not edited: T18's and T20's files; an edit changes the curated revision):
   `overrides/attacks/cedo{,_prime}.toml` `sources` still say the value "is the pipeline constant CEDO_GLAIVE_RETURN of
   derive::weapons"; it is now `return_time` in `overrides/weapons/primary/cedo{,_prime}.toml`.
5. **T18b-R1 stays partly open**: bound buff values have no upstream reader (above); a later T19 follow-up or T25 may
   add a wiki ability-data reader.

---

## 2026-12-02 · Manager · Rulings on T19b

T19b merged (ae478f6, e133723): effect-smoke reports 2 problems on the committed data, both T21's Eximus Advantage
(the smoke scenario is never Eximus, T21-R10a). New manager-added task: T19c (effect-smoke coverage, high;
work-breakdown.md).

1. **Request 1 approved**: T19b's edits outside its Owns line (`join/placed.rs`, `main.rs`, `tests/cli.rs`,
   `data/fixtures/mini/manifest.json`, the `wfd-model` fields beyond `SetDef.status`). Owners keep their ownership.
2. **Request 2 → T34**: `SetSummary.status` and `SetView.status` (T01a's `api/catalog.rs`, filled in T04's
   `wfd-data/src/catalog.rs`, with `gen-ts`/`gen-schema`), so the UI can mark draft and stale set bonuses (T35 shows
   the badge; the T30/T31 mocks follow).
3. **Request 3 applied by the manager**: domain-model.md `SetDef.status` and `AttackRoles::FEEDER`; pipeline.md §7 rows
   (duplicate curated ids, Incarnon perk checks, durations in the rank-scaling check) and §11 (the Public Export
   ability description is a fingerprint-only upstream field).
4. **Request 4 → T19c**: the sources of `data/curated/overrides/attacks/cedo{,_prime}.toml` still cite the removed
   `CEDO_GLAIVE_RETURN`; T19c corrects them to T20's `overrides/weapons/primary/cedo*.toml` and regenerates.
5. **To T19c** (effect-smoke coverage): T24-R13 (equip frame mods, auras and shards; their 49 effect-bearing items are
   draft until the smoke proves them), the same for arcanes, buffs, custom stats and set bonuses (T23, T25), T21-R10a
   (gated-target items run against a matching target, e.g. an Eximus scenario for Eximus Advantage), T21-R10b/c (the
   override directories get a schedule-level check: each override changes the schedule or attack field it names).
   Once the smoke covers a kind, the batch that owns its items raises them from draft (curation triage).
6. T18b-R1 stays partly open: buff values bound to numbers need an upstream reader with numbers (the wiki ability data
   is not parsed); no owner until a curation batch needs it.

---

## 2026-12-02 · T23 · Curation batch: weapon and warframe arcanes, set bonuses

T23 writes data only: `data/curated/weapon_arcane/<class>/` (62 files, every catalogue weapon arcane; `<class>` is the
bundle `ArcaneClass`: primary, secondary, melee, bow, shotgun, kitgun, zaw), `data/curated/frame_arcane/` (64 files,
every warframe arcane), `data/curated/set/` (19 files, every mod set), `data/validation/coverage/T23.toml`
(`weapon_arcane = 57`, `frame_arcane = 58`, `set = 19`) and the regenerated `data/generated/`. Order of work:
`data/curated/priority.toml` (the parity arcanes first), then the rest of each kind. No interface or code changed.
Secondary Cryogenic is `unmodelled` for T23-R2 and T23-R7. Every number cites a wiki page (cached raw pages, `research/external/cache/wiki/`, 26 pages fetched on 2026-12-02 with
`?action=raw`), WFCD `levelStats`, `Module:Arcane/data`, the Public Export `ExportModSet` or a spec row; every file's
`notes` gives its decisions. The arcane files bind the wiki `Description` (max-rank text); the set files bind the PE
`stats` (`pe.levelStats`, every piece count). Checked as if `verified` (a copy of the tree with every `draft` flipped):
no binding, unbound-number or rank-scaling error.

### Items and statuses

| Directory | verified | draft | no_damage_effect | unmodelled (reason in `notes`, `allow_unmodelled`) |
|---|---|---|---|---|
| `weapon_arcane/` (62) | 0 | 39 | 18 | 5 (Primary Compression, Secondary Cryogenic, Exodia Contagion, Exodia Epidemic, Exodia Force) |
| `frame_arcane/` (64) | 0 | 24 | 34 | 6 (Theorem Demulcent, Theorem Contagion, Theorem Infection, Arcane Truculence, Arcane Concentration, Molt Efficiency) |
| `set/` (19) | 3 (Vigilante, Gladiator, Nira) | 2 (Sacrificial, Umbral) | 14 | 0 |

- Weapon arcanes (04 §5.4): Merciless, Dexterity, Deadhead (A per stack, `shared_lose_one` per 04 §4.2; the rank-5
  reload and headshot lines as rank tables), Frostbite and Blight (`on_status`, 40 stacks, `shared_lose_all`),
  Conjunction Voltage, Primary Crux (`shared_lose_all` sourced by `W:Primary_Crux` §Notes), Bulwark (A per armor point,
  `armor_level` user count 500), Overcharge (the cap under `energy_level`), Plated Round (domain-model.md §16.13), Debilitate
  (`proc_after_ticks`), Fractalized Reset, Longbow Sharpshot (G_F group, bows, `consume_on = next_shot`), Shotgun
  Vendetta (shotguns), Secondary Surge (G group, 0.005 per energy point with the summed energy left as the user count,
  TV-04-24), Outburst (per consumed combo on `on_holster`), Kinship (`ally_buffs`, unbounded), Enervate (`counter_bonus`,
  E-4.21), Encumber (`proc_on_event`), Shiver (`co_per_cold_stack`); Cryogenic (`proc_on_event`) encoded but commented out and `unmodelled` (T23-R2, T23-R7), Fortifier (group `fortifier`), Cascadia
  Flare / Accuracy / Overcharge / Empowered (`flat_damage_on_proc`), Melee Animosity and Melee Duplicate (T22-R1: weapon
  arcanes, encodings of domain-model.md §16.13), Doughty (`doughty_rank`), Assimilation (heavies), Careen (group
  `careen`), Exposure (non-combining Corrosive, 01 EC-01-29), Retaliation (`shield_level` steps), Afflictions
  (`stack_present_statuses`), Crescendo (initial combo, unbounded user count, 07 E-7.15), Exodia Triumph and Valor
  (`combo_acc`, 07 E-7.13). Weapon arcanes carry no slot scope (the arcane slot, 09 E-9.30, limits them; exalted weapons
  and arch-guns carry them), except where 04 or the text names a type (Longbow Sharpshot: Bow; Shotgun Vendetta: Shotgun).
- Warframe arcanes (04 §5.5): the chance-on-event buffs (Avenger, Fury, Strike, Blade and Primary Charger, Rage, Rise,
  Awakening, Precision, Velocity, Tempo, Momentum, Acceleration, Pistoleer) scoped by category and slot as T24 did
  (companion weapons excluded, T24-R3), Arachne (guns plus `base_dmg_universal` for melee projectiles, 04 §3.4), Hot
  Shot, Crepuscular (CD_abs by rank 1/1/2/2/3/3, Strength), and the Strength sources Molt Augmented, Molt Vigor,
  Bellicose, Power Ramp, Impetus, Ice Storm, Camisado.
- Sets (04 §9, 09 §11): Vigilante `tier_raise` and Gladiator `cc_rel` (domain-model.md §16.13), Nira's `mult = "slam"`
  1.50 per piece on slams (U39, PE; the wiki set record still says +100 %); Sacrificial `member_scale = [1.0, 1.25]`,
  Umbral `[1.0, 1.25, 1.75]` (T24-R7); Mecha `noncounting = [Mecha Empowered]` (09 E-9.40, T24-R5). The other sets have
  no weapon-damage bonus (04 §9).
- `draft` for every arcane with effects: the committed effect-smoke cannot equip arcanes (T24-R13 precedent, T23-R1).

### Requests and findings for the manager (provisional choices in the files; nothing edited outside T23's directories)

| # | Point | State |
|---|---|---|
| T23-R1 | `cargo xtask effect-smoke` (T19/T19b's `xtask/src/effect_smoke.rs`) cannot equip arcanes ("item kind the smoke cannot equip yet": 50 weapon-arcane and 26 warframe-arcane effects not probed) | every arcane with effects is `draft`. A local, uncommitted equip path (weapon arcane in `Build.arcanes[0]`, `[1]` for kitgun and zaw arcanes; warframe arcane in `frame.arcanes[0]`; reference weapons of the class) evaluated 64 items: every effect reached its stat in scope and nothing outside it, except (a) Melee Animosity and Secondary Enervate (`counter_bonus`, the T22-R4 probe defect; Animosity moved `cc_rel` by +4.20 on heavies only), (b) Exodia Triumph and Valor ("L0: missing data: variant.zaw": the smoke has no assembled zaw), (c) Primary Compression, Theorem Demulcent and Theorem Contagion, which L2 rejected (now `unmodelled`, T23-R6, T23-R10). Request T19b (or a follow-up): an arcane equip path, then T23's items go to `verified` after a green run |
| T23-R2 | With every encoded weapon arcane, every `effect-smoke` run reported 35 problems "17 mechanic signatures (N_MECH 16)" (all 35 exalted weapons), and the smoke unit tests on the committed data (`smoke_serration_passes_and_conditions_are_forced`, `smoke_probes_banes_on_their_faction`, `smoke_evaluates_a_placed_item_of_each_kind`) failed | Secondary Cryogenic (a parity item, `priority.toml`) set to `unmodelled` with its encoding commented out (it is also wrong below rank 5, T23-R7), which brings the superset to 16 and the tests back to green. Cause: the smoke puts every weapon arcane into the pool of every weapon ("any") and gives exalted weapons the union of all mod slots; with the arcane families of 09 E-9.30 (an exalted weapon takes the arcanes of its slot class) Valkyr Talons' pool is 12 (5 of the 8 weapon-arcane mechanic signatures are primary or secondary). **T19b did not lift it** (its Provides line does not name E-9.30): rerun after the merge with T19b's smoke, the Cryogenic encoding uncommented and `draft`, `effect-smoke --data <that build>` still reports "at most 17 mech.<n> signatures (Valkyr Talons)" and the same line for all 35 exalted weapons (Valkyr and Valkyr Prime Talons, Landslide Fists and Fists Prime, Exalted Blade, …). T19c's Provides line (effect-smoke equips arcanes) does not name it either, so no task brings Cryogenic back. **Request to the manager**: a named follow-up, either T19c keys weapon arcanes by `ArcaneClass` in the smoke's superset pool (09 E-9.30; T19c already changes `xtask/src/effect_smoke.rs`) or the `N_MECH` accounting changes (engine owner); after it, Cryogenic returns as `draft` together with T23-R7's per-rank count 1 / 1 / 2 / 2 / 3 / 3 (WFCD `levelStats` v1.1276.51). Any further weapon-arcane mechanic will hit the same limit |
| T23-R3 | Devouring Attrition and Overwhelming Attrition (named in the T23 row) are Incarnon perks of Phenmor and Laetum (04 §3.2, §5.12; domain-model.md §16.13), not arcanes: no catalogue arcane exists | not authored (no file in T23's directories can carry them); for T26 (`incarnon/primary/phenmor`) and T27 (`incarnon/secondary/laetum`) with the domain-model.md §16.13 encodings |
| T23-R4 | Primary Frostbite, Conjunction Voltage, Cascadia Flare: procs from any source stack them (04 §5.4: external Cold procs "enter as a class (c) proc-rate input") | encoded on the weapon's own `on_status` procs only; request a construct for an external proc rate (or a T-06-like input) |
| T23-R5 | Primary Overcharge below its cap (0.35·E_max) and Arcane Bellicose's rounding (TV-04-23: 2,480 health → +0.60) need the Warframe's maximum energy and health | open. Overcharge encodes the cap (UNVERIFIED below 1,000 energy); Bellicose counts whole 250-health steps and **deviates from 04 §5.5 and TV-04-23** (+0.54 at 2,480 health, the spec +0.60): the spec wins, the encoding is the provisional choice of §2.4 and its file says so, with the hand count that matches the spec (m_e = round((r + 1)·MaxHealth/250)/(r + 1)); request frame-stat inputs |
| T23-R6 | Primary Compression: the domain-model.md §16.13 encoding (`mult = "primary_compression"` with `Per::Resolved` on `radius` and `Per::CompressionEff`) makes L2 reject the build (`UnsupportedMechanic`); the ammo-efficiency line and the ×0.2 radius have no construct | `unmodelled`, encoding kept commented out in the file; request the engine owner (L2 finalizer for this term) |
| T23-R7 | Per-rank rules missing: `Cond::Trigger.chance` (Arcane Pistoleer 10 … 60 %) and `proc_on_event.count` (Secondary Cryogenic 1/1/2/2/3/3) | encoded at rank 5; lower ranks overstate (notes); request rank curves for both fields |
| T23-R8 | Exodia Contagion and Exodia Epidemic add 07 attacks (04 §2.14 row 155, §3.4 M3) that no bundle zaw carries; 04 §5.4 also groups Epidemic with utility arcanes (both recorded) | `unmodelled`; request the 07 attack data for zaws (and a zaw reference build for the smoke) |
| T23-R9 | Arcane Truculence (max Viral stacks on enemies) and Theorem Infection (companion damage) have damage effects but no 04 §5.5 row (04 §5.3 excludes uncatalogued lines) | `unmodelled`; request 04 rows |
| T23-R10 | Theorem Demulcent (four element parameters) and Theorem Contagion (`vuln_add` typed by a parameter) need item parameters in the bundle (T22-R3, T19b) and R-T13-6 | `unmodelled` (L2 rejects them today), encodings kept commented out |
| T23-R11 | No trigger ids for "operator ability", "status from an ability", "enemy frozen", "summon attack"; no "next ability cast" consume | `on_ability_cast` stands for them in Molt Vigor, Arcane Hot Shot, Impetus, Ice Storm, Camisado (class (c) either way; Decision, UNVERIFIED). Molt Vigor ("+45 % Strength on next Warframe Ability Cast", WFCD) and Camisado ("on the next Ability Cast") carry no consume: 04 §4.2 names "Molt Vigor next cast" under `consume_on`, but its value list (`none`, `next_shot`, `next_heavy`, `next_shots(k)`) and `ConsumeOn` (domain-model.md §11) have no ability-cast value, so both are lasting class (c) Strength buffs (full under `all_max`) and overstate every cast after the first (spec gap; both files say so, UNVERIFIED). Request trigger ids, a `next_cast` consume value (04 §4.2, `ConsumeOn`), or a ruling |
| T23-R12 | T20-R12 / T24-R15: the Aero set has no weapon-damage bonus (04 §9; PE: an aim-glide pulse and sleep), so Aero Periphery's `display.zoom` keeps it in the pool for nothing; the Vigilante members' display effects are right (Vigilante has a damage bonus) | request T20's owner: Aero Periphery `no_damage_effect`. Sacrificial: `member_scale` scales the members' "x1.32 Damage to Sentients" bonus part (×1.40), the game shows ×1.65 (`W:Sacrificial_Steel` L40; OQ-415): a gap of the member items |
| T23-R13 | Spec and architecture differences followed per work-breakdown.md §2.4 | Deadhead timer: 04 §4.2 `shared_lose_one` over domain-model.md §16.4 `shared_lose_all` (UNVERIFIED there); Secondary Shiver: no `slots = ["secondary"]` scope (domain-model.md §16.13), so exalted secondaries keep it (the T22-R12 reasoning); Primary Crux `shared_lose_all` from `W:Primary_Crux` §Notes (04 §4.2 marks it UNVERIFIED) |
| T23-R14 | Effect-smoke (local run of T23-R1) shows Secondary Enervate under `all_max` as a constant +0.10 CC_abs (one count); 04 §4.3 / E-4.21 say `all_max` is the same as `simulated` for it | engine owner to check the `counter_bonus` lowering under `all_max` |
| T23-R15 | After the merge with T19b, the full `cargo xtask effect-smoke` (no `--dir`) reports 22 problems: T21's 2 Eximus Advantage lines (T21-R10a) and 20 lines on set **members** (T20's Vigilante Armaments and Fervor: `tier_raise` +0.05; T22's Gladiator Might, Rush and Vice: `cc_rel` +0.1; T22's Nira's Contempt: `mult.19` ×1.5), "changes … which no effect in scope declares". A member probed alone is one set piece, so T23's set bonus (now in the bundle with its status, T19b) is active in the member's build; the game does that too. The smoke attributes the change to the member, whose own effects do not declare the set stat. `--dir set` passes (the set bonuses themselves are probed and reach their stats) | request T19c (owner of `xtask/src/effect_smoke.rs` now): when probing a set member, count the set bonus's effects as declared by the member (or probe members with the set bonus held fixed). Nothing in T23's files can remove these lines without dropping the set bonuses |
| T23-R16 | Hunter Set (`W:Hunter_Set` L17-35: "Companions gain X% additional damage to targets affected by a Slash status effect", 25 % per piece): whether companion weapons (the bundle's `companion` weapons, T29) take it, or only a beast's own attacks, is not sourced; 04 §5.11 and §9 class it "companion only (out of scope)" from before companion weapons were in scope | `no_damage_effect` kept, the beast-only reading marked UNVERIFIED in the file; request a spec ruling (04 §9) on companion weapons |
| T23-R17 | T19b's test `sets_carry_a_status` (`crates/wfd-datagen/tests/generated_fields.rs` L120-134, on the committed `data/generated/`) asserts that a set with an empty `bonus` is `unmodelled` or `no_damage_effect`. Sacrificial and Umbral carry their damage effect as `member_scale` with no `bonus` (domain-model.md §6 `SetDef.member_scale` "Sacrificial", §16.13; T24-R7) and are `draft`, so the test fails after the merge: `"/Lotus/Upgrades/Mods/Sets/Sacrifice/SacrificeSetMod": draft` | left failing (not T23's file; changing the sets' status to fit the test would hide their effect). Request T19c (or the manager): guard the assertion with `member_scale` absent too (`bonus` empty and no `member_scale`) |

Remaining in the batch's scope: none without a file; the 11 `unmodelled` items above, each with its reason.

### Acceptance (after merging main with T19b, on the regenerated tree)

`cargo run -p wfd-datagen -- check`: exit 0, 333 warnings (none from T23's files). `build --offline` into
`data/generated/` (T19b's datagen: `SetDef.status`, schema version 2) and `--out target/gen`, `diff -r`: identical.
`report --coverage data/validation/coverage/T23.toml`: exit 0 (`weapon_arcane` 57, `frame_arcane` 58, `set` 19, every
minimum holds). `cargo xtask effect-smoke --dir set`: exit 0, 3 set bonuses evaluated (Vigilante, Gladiator, Nira; with T19b's
smoke Gladiator's `combo_tier_above_one` probe no longer reports "no change"), so the three `verified` sets are proven by the smoke; `--dir
weapon_arcane` and `--dir frame_arcane`: exit 0, 0 evaluated (49 and 26 not probed: "item kind the smoke cannot equip
yet", T23-R1, now T19c); at most 16 `mech.<n>` signatures (T23-R2). The full `cargo xtask effect-smoke`: exit 1, 22
problems (T23-R15; 2 of them T21's). Licence: AD-11 interim rule unchanged.

Definition of done: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo xtask
spec-sync --check` pass; `cargo test --workspace --no-fail-fast`: every test passes except T19b's
`generated_fields::sets_carry_a_status` (**not met**, T23-R17).

Before the merge (the branch at ceaa21f with T19's tools): `report --coverage` did not exist (exit 2) and `--dir set`
reported Gladiator's 13 "no change" lines (T22-R4 defect), with Gladiator already `verified`; both hold now.

### Review fixes (independent review of ceaa21f)

- Merged main (T19b and its rulings); `data/generated/` regenerated with T19b's datagen (the conflicts in `REPORT.md`,
  `manifest.json`, `report.json`, `sets.json` resolved by the rebuild; `items/*_arcane.json` rebuilt too).
- Secondary Cryogenic: rerun with T19b's smoke, still 17 signatures for the 35 exalted weapons; the file's notes, its
  `allow_unmodelled` reason and T23-R2 say so and ask for a named follow-up.
- Molt Vigor and Arcane Camisado: the notes claimed a one-use `consume_on`; no such value exists for an ability cast,
  so the notes now say the bonus lasts and overstates (UNVERIFIED), and T23-R11 records the 04 §4.2 gap.
- Arcane Bellicose: the file says it deviates from TV-04-23 and gives the hand count that matches the spec; T23-R5 open.
- Primary Bulwark: the notes record that WFCD shows +1 % at every rank (UI rounding, `W:Primary_Bulwark` §Bugs) and
  that the rank-scaling check passes both readings within its one-display-unit tolerance (09 §5.3).
- Hunter Set: `W:Hunter_Set` cited, the beast-only reading UNVERIFIED, T23-R16.
- "the 10 `unmodelled` items" → 11.

---

## 2026-12-02 · T29 · Curation batch: enemy overrides, progenitor, arch-gun, companion and augment mods, hand tables

T29 writes data only: `data/curated/overrides/enemies/` (45 files, 91 enemy records), `overrides/progenitor.toml`,
`aliases/enemies.toml` (header, no row), `weapon_mod/archgun/` (6), `weapon_mod/augment/` (53), `weapon_mod/companion/`
(3), `overrides/weapons/exalted/` (35, `neutralizer.toml` keeps the D-104 marker), `overrides/weapons/archgun/` (14),
`overrides/weapons/companion/` (1), `data/validation/coverage/T29.toml` (`weapon_mod = 45`, `exalted = 27`; 46 and 28
fail `check`), the `[enemies]` table of T10's `aliases/inspiration.toml` (carried item T10-2, below) and the regenerated
`data/generated/`. Order of work: `data/curated/priority.toml` (parity items first). No interface or code changed.

### What the data hold

- **Enemy parts** (05 §4.3, §4.5; T18-R2: the `W:Enemy_Body_Parts` table, rule T, is not parsed by the pipeline). Each
  file transcribes table rows (cached page of 2026-11-24, line cited per row, the column semantics of L259-266) and the
  hand rows H of 05 §4.3: Juggernauts (Body h = 2, `status_ok = false`; Maw and Belly 10x, h = 4, Other column, D-509),
  Demolisher Juggernaut, Ropalolyst (Head h = 0.2, a non-weak-point head), Hemocyte, Lephantis, Jordas Golem, Eidolons
  (body 2x, head 3x, EC-05-49), Isolator / Denial / Drover Bursa (Front 0.4 as body part), H-09 Efervon Tank (Techrot)
  (proboscis, growths), Scaldra Dedicant and Screamer (`part_dr` 0.30, crit promotion), Scaldra TI-92 turret; the
  footnote rows 05 names (Nox helmet, Leaping Thrasher back skull, Ghoul Expired bombs, Aerolyst canisters, Symbilyst
  shield, Rogue Culverin canisters, Archon shards, Rogue and Demolisher Necramechs, Severed Warden, Lumbering Fragment,
  Amalgam Heqet, Scaldra Harbinger, Jaeger, Barbican, H-09 Efervon Tank, Deimos Charger, Bailiff family); and the rows
  that fix a wrong body part (the Multis of 61 records carry no 1x general part, so 05 §4.3's "first part in table
  order" made a 3x head, fanny pack or console the body part of every MOA, Bailiff, Ancient …): MOA family (L514),
  Narmer Disc MOA, Terra Anti MOA (Legs only), Ambulas, Ancients, Deimos Therid, Undying Flyers, Mutalist MOAs, Gokstad
  Crewships, Techrot Skuzzi, Condrix, Demolisher Devourer. Variants without an own row take the base row by L268
  ("Stats apply to all variants"); each such use is named in the file.
- **Progenitor** (09 E-9.70, 01 E-1.2): elements IMP, HEA, COL, ELE, TOX, MAG, RAD, 0.25-0.60, default 0.60, for the 53
  adversary weapons (Kuva arch-guns included; `W:Kuva_Weapons` L41, L47, L96); a row keeps Kuva Ghoulsaw (EC-09-51).
- **Exalted weapons** (01 Table 4.3-A; 06 §11.3): the model and per-rank values of all 35 records (27 counted; the 8
  pseudo-exalted ones also carry their row), `exalted_s` of Noctua's active attack, Glory's alternate fire and Balefire's
  charged shot; infinite ammo for Regulators, Balefire Charger, Glory, Noctua, Lizzie, Artemis Bow (with `bow = true`);
  Dex Pixia (Prime) battery 60 / 0.25 s / 50 per s from the data fields the derive did not turn into a battery;
  Ironbride and Arquebex `out_of_scope`. Every value passes T19's exalted gate.
- **Arch-gun and companion hand tables** (06 §4.2, §4.3): spool cadences of Grattler, Imperator Vandal, Phaedra (06 §7.3);
  gauges of the Mausolon, Morgha and Cortege alt-fires (06 §5.6, §6.7); the Arbucep volley (06 §6.8); each also on its
  Atmosphere record (06 §11.2; Decision); Vulcax "Impact" CHARGE with CT0 1.0. `overrides/weapons/archmelee/` has no
  override file, only a README (archmelee out of scope: 07 L944, overview 1.3, 07 OQ-737; no 06 §4.3 row names an
  arch-melee weapon), so the directory exists for its effect-smoke acceptance command.
- **Mods**: arch-gun 4 verified (Deadly Efficiency, Primed Deadly Efficiency, Critical Focus, Marked Target), 1 draft
  (Archgun Ace), 2 no_damage_effect (Ballista Measure, the veiled Archgun Riven Mod as T20/T21's riven placeholders);
  companion Mecha Recharge, Tek Enhance and Tek Assault verified without effects (counting set pieces, T20-R12
  precedent), Hunter Recovery, Hunter Command, Synth Deconstruct and Synth Fiber no_damage_effect (04 §9: Hunter has no
  weapon-damage set effect, Synth's bonus is reload while holstered; Hunter Command's companion attack is AI damage,
  00 §1.3); augments (every `IsWeaponAugment` mod the tier-1 import left unmodelled, plus Amanata Pressure and Higasa
  Serration): 11 verified (Harkonar Scope, Meticulous Aim, Exposing Harpoon, Unseen Dread, Dizzying Rounds, Bhisaj-Bal,
  Double Tap, four Amalgam augments with their cross-weapon lines ignored), 12 draft, 13 no_damage_effect (utility, Syndicate
  counters, explode-on-death mods out of the single-target metric, 04 §5.3, CD-11), 17 unmodelled with the reason in
  `notes` and `allow_unmodelled`.
- Tier-1 review (ruling 5 on T19): the 25 tier-1 arch-gun mods and 20 tier-1 augments compared with the wiki
  Description: numbers identical for all; Amanata Pressure and Higasa Serration lose the wiki's random-proc line in WFCD
  (the T20-R1 case) and are curated from the wiki text (02 E-2.20).
- `[enemies]` of `aliases/inspiration.toml` (T10's file; carried T10-2): 20 site names that the English-name lookup
  misses and that name exactly one wiki record (the Executioners and Grustrag Three members, "(Enemy)" pages, Lt Lech
  Kril, Feral Kavat / Kubrow, Fire Prosecutor, Infested Chroma, Raptors). The rest of the 83 unmatched site names name
  groups or variant families (Basilisk, Cutter, Comba …) or no wiki record; they stay unmapped (listed in the file).
  `aliases/enemies.toml` has no row: no enemy key has been retired since the keys were assigned.

### Requests and findings for the manager (provisional choices in the files; nothing edited outside T29's files)

| # | Point | State |
|---|---|---|
| T29-R1 | 05 §4.3 rule M with no 1x general part: "else the first part in table order" makes a weak point the body part (body hits and every radial instance at 3x with weak-point flags). Fixed by table rows for 53 records; left: Auditor, Tarask Bursa, Ancient Protector, Corrupted Ancient, Desert Skate, Amethyst / Scarlet / Viridian Nexifera (no table row) | spec owner: rule M adds `{Body, 1x, general}` when the Multis have no P = 1 general part (as rule F does), or T18 parses rule T (OQ-530) |
| T29-R2 | Rule T is not a pipeline source (T18-R2): T29 transcribed about 45 of the table's 227 rows (those 05 names and those that fix a body part); the other rows (mostly headcrit `*` and `†` flags and extra parts on records whose Multis give the same multipliers) are not transcribed | remaining work: a T18 reader for the table, or a later transcription batch |
| T29-R3 | Demolisher Juggernaut: `W:Juggernaut` L39 says its boils "allow players to apply status effects", implying the other parts do not; 05 §4.3 H states `status_ok = false` only for the 90 % group | spec followed (body `status_ok` true); 05 should decide |
| T29-R4 | Scaldra Screamer: 05 §4.5 gives Backpack and Abdominal Flask `part_dr` 0.30 (footnote 4), but table row L921 marks them with footnote 1 only | spec followed; 05 should cite or drop the Screamer part |
| T29-R5 | Hemocyte and Lephantis weak spots: 05 states `is_weak_point` only; whether they are headshots is not sourced | `is_head = false` (Decision, UNVERIFIED) |
| T29-R6 | Archgun Ace "On Headshot Kill": 04 §4.1 has no headshot-kill trigger id | `on_weak_point_kill` written (class (c), names the event only), `draft` |
| T29-R7 | Rank-dependent gate: Spring-Loaded Broadhead's distance (45, 39, 33, 27, 21, 15 m) changes with rank and a scope distance (`scope.hit.min_distance`) has no rank curve (its +40 % is the same at every rank: `rank = "fixed"`). The rank-dependent stack caps are encoded with `StackModel.max_rank` tables (09 E-9.13): Double Tap 81, 41, 27, 21 (+ `duration_rank = "linear"`, now `verified`); Critical Precision, whose cap is +500 % at every rank while the per-stack value goes 2.5 … 10 %, 200, 125, 91, 71, 59, 50 (rounded stack counts: ranks 2-4 reach 500.5 / 497 / 501.5 %; a value cap on a stacked sum does not exist in the DSL) | Spring-Loaded Broadhead: max-rank distance, `draft`; spec/architecture owner: a rank curve on the scope distance, or a value cap on stacks |
| T29-R8 | Flux Overdrive: 04 gives +2.50 under all_max and the average +2.00 under simulated; one effect value cannot carry both | +2.50, `draft` |
| T29-R9 | Damage lines without a 04 row: Brain Storm and Skull Shots (40 % infinite ammo on headshot, 2 s), Zazvat-Kar (ammo efficiency while airborne), Lasting Purity (+60 % damage when aiming); the unconditional "+N Final Status Chance" of Entropy Burst and Napalm Grenades has no §5.1 bucket (encoded as `sc_abs`, the CC_abs analogue, `draft`), and 04 §5.3's Napalm Grenades row omits that line | the four `unmodelled`; spec owner: 04 rows |
| T29-R10 | Cross-weapon lines: Amalgam Argonak Metal Auger (armor strip by the melee daggers), Amalgam Ripkas True Steel (shotgun reload), Amalgam Furax Body Count (secondary fire rate), Amalgam Javlok Magazine Warp (melee combo count while blocking) | ignored with reasons (Metal Auger `unmodelled`: its only damage line is cross-weapon), as T22's Combo Fury |
| T29-R11 | Constructs missing for 04 §5.3 rows: Burning Hate (a vulnerability that persists after the Heat-gated hit), Deadly Maneuvers (`next_shots(2)` with a headshot gate; OQ-438), Hunter's Bonesaw (prone target state), Hata-Satya (unbounded per-hit counter with a reload reset) | `unmodelled`, allow-listed |
| T29-R12 | Tool (T19's `check_fire_charge_rate`): it splits the upstream text on real newlines, but WFCD texts carry a literal backslash-n, so every number of an Archgun Ace WFCD text counts as part of the "Fire/Charge Rate" line | Archgun Ace bound to `wiki.Description`; T19b: split on both |
| T29-R13 | Tool (effect-smoke): it probes a slot's reference weapons, not an augment's own weapon (Wild Frenzy's Grakata alt-fire, Critical Precision's Tiberon burst, Higasa Serration's alt-fire), sets no T-27 distance (Range Advantage, Spring-Loaded Broadhead) and cannot evaluate `Cond::Attack` (Pain Points, Precision Strike; T06 request 3) | these 7 items `draft`; `effect-smoke --dir weapon_mod/augment` reports these 7 problems and nothing else |
| T29-R14 | Wiki data error: `Module:Weapons/data/secondary` rev 2820918 L1803 puts `Trigger = "Burst"` on Balefire Charger Prime's "Uncharged Shot" (the base record L1755 has it on "Alt Fire Shot"), so the bundle scheduled the Prime's uncharged shot as a burst and its alt fire as a charge | trigger overrides in `balefire_charger_prime.toml`; worth reporting upstream |
| T29-R15 | `wfd-datagen report --coverage` still does not exist | `check` used as the gate (T20-R3) |
| T29-R17 | 05 §4.3 hand row H adds the Front part (P = 0.4, general) as the default part for the Isolator Bursa only (and `W:Enemy_Body_Parts` L500 links only the Isolator Bursa); `overrides/enemies/denial_drover_bursa.toml` extends it to `corpus:Denial Bursa` and `corpus:Drover Bursa`, which carry the same Multis (Console 3x, Front 0.4x, Gun 0.5x, Shield 0x) and are "Bursa units" (L41). Their body and radial hits therefore take 0.4x. Without the file, rule M makes the 3x Console their body part (T29-R1) | provisional (Decision, UNVERIFIED); spec owner: extend hand row H to the Denial and Drover Bursa, or name the part for them |
| T29-R16 | Test `validate::tests::validate_exalted_gate` (T19's `crates/wfd-datagen/src/validate/tests.rs` L582-622) builds on the committed `data/generated/` and asserts the `data.check.coverage` warning "missing entries are counted"; T29 gives every exalted weapon its `exalted` entry, so the warning (emitted only while one is missing) no longer exists and the test fails | left failing (not T29's file; T19b, merged on the manager's branch, still has the same assertion at its L630-633); needs the manager's ruling before T29 is merged: T19's owner asserts the count on a bundle with one entry removed, or accepts the warning's absence when none is missing. Do not merge with this test red |

### Remaining (not done by this batch)

17 augments `unmodelled` (Amalgam Argonak Metal Auger, Avenging Truth, Brain Storm, Burning Hate, Bursting Mass, Deadly
Maneuvers, Entropy Spike, Hata-Satya, Hunter's Bonesaw, Lasting Purity, Nightwatch Napalm, Sequence Burn, Skull Shots,
Spontaneous Singularity, Static Discharge, Vile Discharge, Zazvat-Kar; reasons in the files); about 180 table rows of
`W:Enemy_Body_Parts` (T29-R2) and the 8 records of T29-R1; 62 site enemy names without an alias.

### Acceptance (after the review fixes; real exit codes)

| Command | Exit | Result |
|---|---|---|
| `cargo run -p wfd-datagen -- check` | 0 | 330 warnings (the Spring-Loaded Broadhead `rank_scaling` warning is gone); `weapon_mod = 51` or `exalted = 28` in T29.toml fail with `data.check.coverage` |
| `build --offline` into `data/generated/`, then `--out target/gen` and `diff -r target/gen data/generated` | 0 | identical; regenerated and committed |
| `wfd-datagen report --coverage data/validation/coverage/T29.toml` | 2 | the subcommand does not exist on this base (T29-R15; T19b adds it, merged on the manager's branch after T29's base); `check` is the gate |
| `cargo xtask effect-smoke --dir weapon_mod/archgun` | 0 | 5 items evaluated, 0 problems |
| `… --dir weapon_mod/augment` | 1 | 23 evaluated, 7 problems, all T29-R13 tool gaps on `draft` items (Pain Points, Spring-Loaded Broadhead, Wild Frenzy, Precision Strike, Range Advantage, Critical Precision, Higasa Serration#e1); needs the manager's acceptance of T29-R13 |
| `… --dir weapon_mod/companion` | 0 | 0 evaluated (no effects) |
| `… --dir overrides/weapons/archgun`, `archmelee`, `companion`, `exalted`, `overrides/enemies` | 0 each | nothing evaluated (no item files; T21-R10 (b)); `archmelee` holds the README only |

DoD (work-breakdown.md §2.3): `cargo fmt --all --check` 0, `cargo clippy --workspace --all-targets -- -D warnings` 0,
`cargo xtask spec-sync --check` 0; `cargo test --workspace --no-fail-fast` FAILS (exit 101): every test passes except
`wfd-datagen` `validate::tests::validate_exalted_gate` (172 passed, 1 failed, 3 ignored in the wfd-datagen lib; T29-R16).
The DoD is not met until the manager rules on T29-R16; T29 must not be merged with this test red.

### Review fixes (2026-12-02)

- Spring-Loaded Broadhead: `rank = "fixed"` on the +40 % (the default linear curve gave 6.7 % at rank 0; WFCD
  levelStats +40 % at every rank).
- Companion mods without a file: Tek Assault `verified` without effects (Tek counting piece, as Tek Enhance); Hunter
  Command, Synth Deconstruct, Synth Fiber `no_damage_effect`; the veiled Archgun Riven Mod `no_damage_effect` (riven
  placeholder, as T20/T21). `weapon_mod` minimum 45 -> 50; every item of T29's mod directories now has a tier.
- Rank-dependent stack caps encoded with `StackModel.max_rank` (the earlier T29-R7 wrongly said `stacks.max` has no
  rank curve): Critical Precision 200 … 50 (500 % cap at every rank), Double Tap 81 … 21 with `duration_rank =
  "linear"` (now `verified`); T29-R7 narrowed to Spring-Loaded Broadhead's distance.
- `overrides/weapons/archmelee/README.md` so the owned directory exists (T29.toml keeps it in `dirs`).
- T29-R17 added (Denial and Drover Bursa Front part); T29-R16 restated as a merge blocker.

---

## 2026-12-02 · T25 · Curation batch: buffs and custom stats

T25 writes data only: `data/curated/buff/<group>/` (152 files: `ability` 62, `debuff` 54, `squad` 15, `focus` 10,
`environment` 7, `companion` 4), `data/curated/custom/` (27 files), `data/validation/coverage/T25.toml`
(`buff = 145`, `custom = 27`; 146 fails `check` with `data.check.coverage`) and the regenerated `data/generated/`.
No interface or code changed. Catalogue followed: 04 §5.6 (ability buffs, Helminth values, augments), §5.7
(vulnerabilities, debuff abilities, armor strips), §5.8 (squadmates' auras), §5.10 (focus), §5.11 (companion, squad,
environment), §5.13 (Polarize, Sharpened Claws), §3.1-§3.2 (G_F and G members that are buffs), §6.1 (extra hits),
T-13 … T-19 first (the inspiration's options `o.r`, `o.z`, `o.x`, `o.l`, `o.n`, `o.j`, `o.g`: the parity items; the
`priority.toml` lists name no buff), then the nine Helminth host abilities of `rules/helminth.toml`, then the rest of
the catalogue; 00 §6.3 and 04 §10 for the custom stats. Every number cites a wiki page (cached pages, plus pages
fetched with `?action=raw` on 2026-12-02 and kept under the gitignored `research/external/cache/wiki-t25/`) or a spec
row; anything unsourced is marked UNVERIFIED in the file's notes.

### Items and statuses

| Directory | verified | draft | unmodelled (reason in `notes`, `allow_unmodelled`) |
|---|---|---|---|
| `buff/ability/` (62) | 33 | 28 | 1 (Resupply, T25-R4) |
| `buff/debuff/` (54) | 39 | 9 | 6 (Smite, Eroding Rapids, Contamination Wave, Jade's Judgement, Atomi-Barrage, Sling Stun: no sourced value or meaning, 04 §5.7 OQ-415/OQ-417) |
| `buff/squad/` (15) | 10 | 5 | 0 |
| `buff/focus/` (10) | 9 | 1 | 0 |
| `buff/environment/` (7) | 3 | 4 | 0 |
| `buff/companion/` (4) | 4 | 0 | 0 |
| `custom/` (27) | 27 | 0 | 0 |

- `verified` means: the value and bucket follow the cited 04 row and the wiki text, every constant is bound to an
  `upstream` transcription of the cited wiki line (`field = "W:<page>"`, the T24 shard precedent: no reader resolves the
  field, so it is never fingerprint-checked; T18b-R1), and `cargo xtask effect-smoke --dir buff --dir custom` evaluated
  the effect in and out of its scope (145 buffs and 26 custom stats with effects evaluated, 211 effects probed, 0
  problems; 4 effects not probed because their scope is a T-03 body-part gate). The manager note that effect-smoke
  cannot equip buffs or custom stats is stale: T18b added both (scenario `buffs`, parameter defaults, default caster;
  custom stat `value` or 1).
- T-13 … T-17 enter final values (04 §4.4): `value = { param = "value" }` with the 00 §6.1 defaults, no Strength
  factor, `helper.rank_values` from the ability pages; Roar `default_caster = "ally"` (T-37), Eclipse, Xata's Whisper,
  Toxic Lash self. T-18 is the flat mode only (T25-R3). T-19 is `focus/phoenix_talons.toml`.
- Strength-scaled buffs carry `per = ["strength"]` and `strength_scaled = true` (the engine reads only `per`; the flag is
  the UI's); Duration-scaled values `per = ["ability_duration"]` (Prismatic Gem). Abilities with a user-dependent
  value (Vex Armor's Fury, Amp's sound level, Warcry's subsumed value, Wrathful Advance, Ripper's Wail Backbeats,
  Metamorphosis' decay) take the value before Strength as the parameter `value` (default the 04 maximum, class (u)
  default max) and multiply by Strength.
- `subsumable = true` only where the ability page's infobox says so (Roar, Eclipse, Xata's Whisper, Nourish, Warcry,
  Elemental Ward, Shooting Gallery, Wrathful Advance, Silken Stride, Demonium, Terrify, Pillage, Rest & Rage, Sentient
  Wrath, Webbed Embrace). One item serves the native and the subsumed ability; the subsumed value is entered in `value`
  (T25-R1).
- `ability_source = true` on Warframe abilities and augments (04 §4.2, §5.7 "Source kind"); false on passives, focus,
  companions, operator arcanes (Magus Accelerant, Magus Destruct), weapon fields, the Necramech's Firing Line and the
  custom stats.
- Helminth hosts: `vex_armor`, `resupply`, `eclipse`, `amp`, `silken_stride`, `roar`, `rippers_wail`, `demonium`,
  `xatas_whisper` exist under the ids of `rules/helminth.toml`; the nine `data.check.references` warnings of REPORT.md
  are gone and nine frames carry `helminth_host` (T18 carried item).
- Squadmates' auras (`buff/squad/`, named "… (squadmate)"): the T24 aura scopes, the value as parameter `value` (Coaction
  Drift ×1.15 entered by the user, 04 E-4.11) and the number of squadmates wearing it as a stack count (1-3, default 1).
  No buff encodes a squadmate's Corrosive Projection or Shield Disruption (T-23 options, M-19; the validator stays
  quiet).
- Augments: buffs exist only for augments whose effect reaches squadmates (Fireball Frenzy, Shock Trooper, Freeze Force,
  Venom Dose, Smite Infusion, Thermal Transfer, Smoke Shadow, Shadow Haze, Empowered Quiver, Rift Torrent and the
  debuff augments), each named "… (squadmate)" with `default_caster = "ally"`, so the build's own augment stays T24's
  frame mod (T24-R10 applied; T25-R2).
- Custom stats: the 26 inspiration keys plus `heatInheritFaction`, `inspiration_key` = the stat id that
  `ScenarioDoc.custom` and `wfd-buildcode`'s `CUSTOM_KEYS` use (`base`, `crit_chance`, …), the encodings of 04 §10 and the
  mini fixture (`custom_vuln`, `custom_sc_vuln` groups; `dot_vuln` for V_sd; `speed` as fire rate on guns and attack speed
  on melee and arch-melee); `abilityCombo` has no effect (the T-11 alias, M-18). Units (00 §6.3 "Percent inputs are
  fractions in the engine"): 22 stats are `percent` parameters (fraction in the model, ×100 in the UI, bounds −9.99 …
  9.99 = ±999 %, the inspiration's form max 999 % and negatives honoured as D-405 does for `base`): every stat the
  inspiration's form marks `data-d="1"`, plus `heatInheritFaction` (a fraction), `absolute_status_chance` (the
  inspiration types it in percent points, its weapons' unit, so the typed number is the same) and `multishot` (the
  inspiration types the raw fraction; the game shows a percentage). 5 are `number`s: `flat_change_dmg` (damage points,
  ±9999), `crit_mult_add` and `crit_mult_mult` (multiplier points and the x of (1 + x), ±999), `initialCombo` (hits,
  0 … 999, step 1) and `abilityCombo` (0 … 12).
- `draft` items name their gap in `notes`: UNVERIFIED buckets or forms in 04 (Shooting Gallery, Metamorphosis and Absorb
  in bucket W, Splinter Storm on weapon damage, Magnetize's Strength scaling, Strangledome's 1.00 vs 2.00, Grave Spirit
  OQ-440, Temporal Shot's bucket, Mandonel's Radiation form, Shattering Frost OQ-402, Ripper's Wail DoT scaling), parts
  without a 04 row (Elemental Ward's reload speed, Demonium's rune fire rate: T25-R5), sub-conditions without a
  construct (Silken Stride's wall-latch doubling, Crystallize's hitscan crit damage, Electric Shield's melee projectiles,
  Navigator's taken-over projectiles), user counts without a sourced default (Styanax shields, Rakhali's Cavalry,
  Temporal Erosion, Bastille, Ophanim Eyes, Fire Blast, Thermal Sunder, Crucible Overflow's element), and Seeking Talons
  (TV-02-22) until T16b's `unless_status` (R-T16-3): it uses the exclusive group `forced_slash` meanwhile.

### Not authored (spec rows outside this batch's items)

Self-only augments are T24's frame mods (Valence Formation, Gastroparesis, Champion's Blessing, Merulina Guardian,
Biting Frost, Enraged, Primal Rage, Ballistic Bullseye, Furious Javelin); Peacemaker, Neutralizer and Lizzie are
exalted weapons (T29); Theorem Contagion is a frame arcane of the catalogue (T23) and Hunter Synergy a companion set mod
(T29; 04 §5.11: companion damage only); Tenacious Bond and Reinforced Bond are companion mods (T29), Vigorous Swap and
Tek Collateral frame mods (T24); Provoked waits for the ruling on T24-R9; Duality and Hall of Mirrors change specter or
clone damage (out of scope, 00 §1.3); the Hunter set bonus is companion-only (T23); Ash, Lavos and Saryn passives are
`rules/frames.toml` rows (T03b); the Hydroid passive is the T-23 flag `armor_hydroid`; the other Duviri decrees and the
Iceblade of Narin blessing are out of scope (04 §5.11); Reconifex Active Reload is a weapon passive. Remaining in the
batch's own items: the 7 `unmodelled` files above.

### Requests and findings for the manager (work-breakdown.md §2.4; nothing edited outside T25's files)

| # | Point | State |
|---|---|---|
| T25-R1 | A subsumable ability has one buff item for the native and the Helminth cast (09 E-9.32 needs one id), but its value differs when subsumed (Roar 0.50 → 0.30, Eclipse 2.00 → 0.30, Nourish 0.75 → 0.45, Warcry 0.50 → 0.30, Wrathful Advance 2.00 → 1.00); the DSL cannot switch a value on a choice parameter | provisional: the value is the parameter `value` and the notes give the subsumed value; proposal: `ParamHelper.subsumed_rank_values` (UI) or a value form keyed by a choice parameter |
| T25-R2 | T24-R10's proposal (T25 buffs are squadmates' casts) is applied: augment buffs are named "(squadmate)" and default to an ally caster; self-only augments get no buff | ruling requested (it settles T24-R10 from the buff side) |
| T25-R3 | T-18 mode `covenant` (00 §6.1: min(v, 0.50) off weak points, min(4v, 2.00) on them) has no encoding on the one-parameter T-18 buff; no engine code reads a T-18 mode | the T-18 buff is the flat mode; `ability/covenant.toml` (draft) takes the capped values as parameters `body` (every hit) and `weak_point_extra` (added on weak-point hits: min(4v, 2.00) − min(v, 0.50)), because the engine's `body` and `weak_point` hit gates overlap on a non-head weak-point part (`compile/scope.rs` `part_of`) and neither matches an unknown `HitLocation::Part`; proposal: drop the mode from T-18 in favour of the Covenant buff, or a `min` value form and a non-weak-point gate |
| T25-R4 | `ExtraHitParams.element` is a fixed damage type; Resupply's extra-hit element is the gear-wheel choice | Resupply `unmodelled` (its file exists for the Helminth host rule); proposal: `element` accepts `{ param = "element" }` as `ElemSel` does (the Chromatic Blade form) |
| T25-R5 | Values and lines the wiki gives and 04 does not: Demonium vulnerability 0.50 × Str and its rune's +30 % × Str fire rate (`W:Demonium` L9, L28), Prey of Dynar 1.50 × Str (L20), Savage Silence and Radiant Finish 3.00 × Str (FIN), Lull 1.00, Beguiling Lantern 1.00 × Str (04 §5.7: "value not researched"), Elemental Ward Toxin reload speed +35 % (`W:Elemental_Ward` L22); Smite's strip value is missing from 04 and the cached pages | the researched values are the defaults of a user parameter `value` (04 §5.7 "user value"; with `per = ["strength"]` and the rank helper where the page scales them), never constants; the fire rate and reload lines are not encoded (`draft`); spec owner: record the defaults in 04 §5.6-§5.7 (and Smite's value) |
| T25-R6 | Class (c) states inside class (u) buffs (Elemental Ward's 3 s after holster, Zephyr airborne, Yareli moving, Cat's Eye 10 s / 20 s, Seeking Shuriken's 8 s): 04 §4.1 lists only class (a) sub-conditions and gates inside a class (u) effect | encoded as the buff's own uptime (class (u) uptime input, default 1), never as a T-02-switched trigger; confirm |
| T25-R7 | 04 §5.7 lists Theorem Contagion as a user-enabled debuff, but the bundle carries it as a frame arcane (T23's item); a parameter-typed vulnerability (R-T13-6) is needed either way | no buff authored; ruling on where it lives |
| T25-R8 | Mini fixture vs real data: the fixture's `wfd:buff/ally_roar` (an ally Roar with Strength) and `wfd:buff/piercing_navigator` have no real counterpart (a pick of `roar` with an ally caster, and T24's Piercing Navigator frame mod); the fixture's `mecha_empowered` is group `companion`, the real one `squad` | informational (fixture data is T03's) |
| T25-R9 | `draft` buffs without an `upstream` text add two `data.check.binding`/`unbound_numbers` warnings each (pipeline.md §7: warning for draft) | accepted noise; they go when the drafts are verified |
| T25-R10 | A source in bucket W that also applies to normal melee hits (Shooting Gallery, 04 §3.4, §5.6) needs `base_dmg` on standard melee attacks and `base_dmg_universal` (not `base_dmg`) on `two_bucket` / `universal_only` melee projectiles; the scope DSL has no `mproj_mode` selector | `ability/shooting_gallery.toml` stays one `base_dmg` effect (A_m on melee projectiles, exact on `single_bucket`), `draft`; proposal: a `HitFilter`/`RoleFilter` selector on `mproj_mode` |
| T25-R11 | `wfd-buildcode`'s import copies `p.l` (`absolute_status_chance`) unchanged (`inspiration/import.rs` `custom`: "already in model units in the link"), but the inspiration stores it in percent points (its form `data-d="0"` over a status chance kept in percent, min.pretty.js@7bb6 L9920-9945; option values such as `absolute_status_chance: 50`, L691), so an imported +50 % becomes 50 = +5000 % in the engine (a fraction, 00 §6.3); the export would need the inverse | finding for the owner of `wfd-buildcode` (not T25's file) |

### Acceptance

`cargo run -p wfd-datagen -- check`: exit 0 (376 warnings). `build --offline` into `data/generated/` (twice: the first
build adds the 179 stable keys), then `build --offline --out target/gen` and `--out target/gen2`: `diff -r` identical
with each other and with `data/generated/`. Coverage: `check` enforces `T25.toml` (`buff = 146` fails with
`data.check.coverage`); `wfd-datagen report --coverage` does not exist yet (T19b; `check` stands in, as for T20-T24).
`cargo xtask effect-smoke --dir buff --dir custom`: 171 items evaluated (145 buff, 26 custom_stat), 211 effects probed,
0 problems (after the review round below; 210 before). The full `cargo xtask effect-smoke` reports the 36 problems the base commit already has (Blood Rush, Weeping
Wounds, Power Throw, Flawed Power Throw: T22-R4; Eximus Advantage: T21's `weapon_mod/secondary/` file), none from T25's
items. DoD list of work-breakdown.md §2.3 run before the commit. Licence: AD-11 interim rule unchanged.

Review round (fix commit): the custom stats take `percent` or `number` parameters by unit (above; they were all
`number` with bounds −100 … 1000, so the UI showed fractions and a typed 50 meant +5000 %); Lull, Savage Silence,
Radiant Finish, Beguiling Lantern and Prey of Dynar take their 04 §5.7 user value as the parameter `value` (default the
page's value, its other numbers in `ignore_numbers`) instead of a bound constant (T25-R5); Covenant no longer stacks both
values on a non-head weak point (T25-R3); `speed` reaches arch-melee weapons; Shadow Haze's `reap` key and Shooting
Gallery's single `base_dmg` are explained in their notes (T25-R10); T25-R11 reports the `p.l` import unit. `check`:
exit 0, 376 warnings; `build --offline` regenerated `data/generated/` and a second build into `target/gen` is
identical.

---

## 2026-12-02 · T26 · Curation batch: Incarnon families of primary weapons

T26 writes data only: `data/curated/incarnon/primary/` (17 family files, 161 perks), `data/validation/coverage/T26.toml`
(`min_modelled.incarnon = 140`) and the regenerated `data/generated/`. No frozen interface, no code and no other
owner's file changed. Every number cites a wiki page (raw wikitext under `research/external/cache/wiki/`: the Genesis
pages of Boar, Braton, Dread, Miter, Strun, Torid and the weapon pages Felarx, Phenmor fetched 2026-11-23, pinned in
`research/tools/wiki-pins.tsv`; Boltor, Burston, Dera, Gorgon, Latron, Paris, Soma, Sybaris, Vectis Genesis pages fetched
2026-12-02 with `?action=raw`, not pinned yet: their revision ids are in the family headers and sources, T26-R17) and a
spec row; the inspiration was not read for values (it is cited once, for the attack filter of convention 8).

### Families and statuses

Every primary Incarnon line of `W:Incarnon` L38-55 and the two native primaries of 09 E-9.60: no primary family
remains. Order of work: `data/curated/priority.toml` names no Incarnon perk (its parity set is the inspiration's
`modsProps`; the inspiration keeps Incarnon data in per-weapon files), so the families were done alphabetically.

| Family | Variants (columns) | Perks | verified | draft | no_damage_effect | unmodelled |
|---|---|---|---|---|---|---|
| boar | boar, boar_prime | 9 | 6 | 0 | 2 | 1 |
| boltor | boltor, telos_boltor, boltor_prime | 9 | 9 | 0 | 0 | 0 |
| braton | braton, mk1_braton, braton_vandal, braton_prime | 9 | 6 | 0 | 3 | 0 |
| burston | burston, burston_prime | 9 | 5 | 1 | 1 | 2 |
| dera | dera, dera_vandal | 9 | 7 | 0 | 1 | 1 |
| dread | dread | 9 | 6 | 1 | 2 | 0 |
| felarx (native) | felarx | 13 | 1 | 4 | 4 | 4 |
| gorgon | gorgon, gorgon_wraith, prisma_gorgon | 9 | 7 | 0 | 1 | 1 |
| latron | latron, latron_wraith, latron_prime | 9 | 6 | 0 | 2 | 1 |
| miter | miter | 9 | 5 | 1 | 1 | 2 |
| paris | paris, mk1_paris, paris_prime | 9 | 6 | 0 | 1 | 2 |
| phenmor (native) | phenmor | 13 | 8 | 1 | 2 | 2 |
| soma | soma, soma_prime | 9 | 7 | 0 | 2 | 0 |
| strun | strun, mk1_strun, strun_wraith, strun_prime | 9 | 8 | 0 | 0 | 1 |
| sybaris | sybaris, dex_sybaris, sybaris_prime | 9 | 4 | 2 | 1 | 2 |
| torid | torid | 9 | 6 | 2 | 0 | 1 |
| vectis | vectis, vectis_prime | 9 | 6 | 0 | 2 | 1 |
| **total** | 38 weapons | **161** | **103** | **12** | **25** | **21** |

The 103 verified perks include the 17 evolution-I forms (no effects). Each `draft` and `unmodelled` perk states its
reason in `notes` (and the unmodelled ones in T26.toml's `allow_unmodelled`).

### Conventions for T27 and T28 (secondary and melee Incarnon)

1. **File and family**: `incarnon/<slot>/<family>.toml`; `family` = the slug of the base weapon's English name
   (lowercase, words joined by `_`, apostrophes and other punctuation dropped: `dual_toxocyst`, `ack_brunt`).
2. **Genesis vs native**: `native = true` only for the 09 E-9.60 list (Felarx, Innodem, Laetum, Phenmor, Praedos, Onos,
   Ruvox, Thalys): 5 evolutions; a Genesis line is `native = false` and has no tier-5 perk (T18b enforces T(W)).
3. **Variants**: every weapon the Genesis page's evolution table has a column for (the sub-types of `W:Incarnon`
   L38-94; never Akimbo or Dual variants, 09 E-9.60). Column key = slug of the variant's English name (`mk1_braton`,
   `braton_vandal`, `telos_boltor`, `prisma_gorgon`); value = its bundle uniqueName, taken from
   `data/generated/weapons/<slot>.json` (wiki and bundle paths differ: Dera is `/Lotus/Weapons/ClanTech/Energy/
   EnergyRifle`). A `{ variants = … }` value lists every column (the engine rejects a missing column); a column whose
   page value is 0 gets 0.0 (see T26-R1).
4. **Perk ids and names**: `id = "wfd:perk/<family>/<slug of the perk name>"` (`survivors_edge`, `voids_guidance`);
   `name` = the page's row name (an obvious page typo is corrected and the note says so: Paris "Markman's Focus").
   Evolution I is `wfd:perk/<family>/incarnon_form`, name "Incarnon Form", `tier = 1`, `index = 0`, status `verified`,
   no effects (the form's attacks are weapon data; 09 E-9.60, T18b-R2).
5. **Tier and index**: `tier` = the page's EVO number (1..=5); `index` = the 0-based row order inside that evolution on
   the page (the default of `aliases/inspiration.toml` `[[incarnon]]`, which lists only exceptions).
6. **Citations**: each perk's first source is `W:<Page> L<a>-<b>` (its rows in the cached raw wikitext); the family's
   first source is the whole evolution table, then `W:Incarnon L<n> (variants)`, `09 E-9.60`, the 04 rows used. The
   cited page must be pinned (revision id and sha1) in `research/tools/wiki-pins.tsv`; a page fetched by hand and not
   pinned yet carries its revision in the family header (`# Revision <revid> (<timestamp>), sha1 <sha1>`) and in the
   first source (`W:<Page> L<a>-<b> (rev <revid>)`), and the batch asks the kit's owner to pin it (T26-R17). Check a
   cached page with `sha1sum`: it equals the API's revision sha1.
7. **Upstream**: `upstream = { field = "wiki.Genesis", text = … }` for Genesis pages, `field = "wiki.Evolutions"` for
   native weapon pages; `text` = the perk's description bullets as the page writes them (markup stripped, one line per
   bullet, the `X`/`Y` placeholders kept); no `sha256` (no reader yet, T18b-R1: one fingerprint warning per family
   file). The per-variant values are in `notes`.
8. **Line → effect** (04 §5.12, §5.13; 01 §4.6; 02):

   | Page line | Effect |
   |---|---|
   | Increase Base Damage by +X | `incarnon_flat`, per variant, every attack (the form included) unless the page or 04 restricts it (Dread: `attacks.any_of = ["charged"]`, 04 §5.12). On a weapon with an `uncharged` attack (bows, Miter) no page says whether the uncharged shot gets the flat: unscoped as on every other attack (the inspiration's `addDmgToBase`, `min.pretty.js@7bb6` L13206-13218, 04 §2.14 notes), cited as a source and marked UNVERIFIED in the perk's notes, status unchanged (T26-R18) |
   | conditional flat: "With Overshields", "On Shield Break … for Ns", "On Reload From Empty", "On Hit … Stacks up to n" | `incarnon_flat` with `when` (`while_overshields`, `on_shield_break`, `on_reload_from_empty`, `on_hit`) and `stacks` (04 §5.13 row "Conditional Incarnon flat perks"; `duration = 0.0` for "lasts indefinitely") |
   | Increase Base Critical Chance / Critical Damage Multiplier / Status Chance | `cc_base_add` / `cd_base_add` / `sc_base_add` (status "per projectile" is per pellet; a "for Incarnon Form" line is a second effect with `scope = { form = "incarnon" }` and the first gets `form = "normal"`) |
   | "+X% Critical/Status Chance … added after mods as a flat value" (native pages) | `cc_abs` / `sc_abs` |
   | "+X% Direct Damage per Status Type" | `co_per_status` (04 §2.1, §5.12) |
   | magazine capacity | `magazine_flat` (or `magazine` for a percentage) with `scope = { form = "normal" }` (the form's magazine is not modded) |
   | reload speed, projectile speed, fire rate, headshot damage | `reload_speed`, `projectile_speed`, `fire_rate`, `hs_mult` |
   | Prelude of Might | `cd_base_cond` + `cd_base_cond_thr` (θ_P from the page) |
   | "Multishot consumes ammo …" | `multishot_ammo = 1.0`, plus the 04 §3.2 G group where 04 has one (Braton, Torid); a damage part 04 has no row for (Miter's flat +20 on multishot-generated projectiles) leaves the perk `draft` with a request (T26-R15), never in `excluded_lines` |
   | Devouring Attrition and its namesakes | `mechanic = "random_multiplier"`, 0.5, `factor = 21.0`, `on = { crit_tier_eq = 0 }` |
   | accuracy, recoil, zoom, noise, ammo reserve, gauge charge, holster reload | perk `no_damage_effect`, with a `display.*` effect wherever a display key of the same form exists: `display.accuracy`, `display.recoil` (negative for "-N% Recoil" and "+N% less Recoil"), `display.zoom`, `display.noise`; "while/when Aiming" adds `when = { trigger = "while_aiming" }` (Laser Sight precedent). No effect, the value in `notes`, when the key's form does not fit: "Increase Base Ammo Capacity to N" sets the base, while `display.ammo_max` is a summed percentage ("+N% Ammo Maximum"), so a converted value would misreport the panel with ammo-maximum mods; gauge charge and holster reload have no key |

9. **Exclusions**: a conditional line with no 04 §5.3 / §5.12 / §5.13 row (channeled ability, sprint speed, on-kill ammo
   efficiency, on-status fire rate …) goes to `excluded_lines` with its reason (04 §5.3); a perk whose every line is
   excluded or has no construct is `unmodelled` (the T20 Aero Agility precedent). `excluded_lines` holds conditional
   lines only (domain-model.md §15.1, 04 §5.3); an unconditional line without a construct is not excluded: the perk
   is `draft` (its other lines encoded) or `unmodelled` (none), with a request. `draft` when the encoding needs an R-2
   construct, rests on a spec Decision marked UNVERIFIED, reads the page in an UNVERIFIED way, leaves an unconditional
   line unmodelled, or relies on a CO-family (or other spec-row) membership the spec does not list. Never `draft` only
   because a tool (effect-smoke) cannot show a correct encoding: keep it `verified` and file the tool request.

### Requests and findings for the manager (provisional choices in the files; nothing edited outside T26's directories)

| # | Point | State |
|---|---|---|
| T26-R1 | effect-smoke reads a per-variant value of 0 as "no change": Boltor Crimson Overture has X = 0 for Telos Boltor and Boltor Prime (`W:Boltor_Incarnon_Genesis` L58-64), and the smoke probes Telos Boltor (2 problems) | perk `verified` (the encoding matches the page; review fix: it was `draft` only to give the smoke failure a status), the 2 problems left visible, so the effect-smoke acceptance item stays failing until T19b fixes `xtask/src/effect_smoke.rs`: probe a variant with a non-zero value (or skip a variant whose value is 0); then re-run `cargo xtask effect-smoke --dir incarnon/primary` |
| T26-R2 | Tools: `curate render` (and the item-file paths of `curate`) cannot read a family file ("unknown field `family`"); the per-effect validators (binding, unbound numbers, ranges, class) do not run on perks (T18b-R1) | values checked by hand against the cached pages; T19b's T18b-R1 work should cover family files and the `wiki.Genesis` / `wiki.Evolutions` upstream convention of item 7 |
| T26-R3 | Channeled ability and sprint speed have no trigger or gate: the most valuable excluded lines are Braton Daring Reverie's "+Y base damage" (Y = 30 / 22 / 34 / 38) and Paris Deadly Pace's +80 % fire rate | excluded; request: triggers `while_channeling` and a Warframe sprint-speed gate, and 04 §5.13 rows |
| T26-R4 | Dera High Ground (CC0+ = 25 % of the resolved status chance, max 0.35) and Vectis Survivor's Edge (SC0+ = 30 % of the resolved critical chance, max 0.40): a capped `Per::Resolved` curve (R-2) without a 04 row | `unmodelled`; request: 04 §5.12 rows and a capped linear `ResolvedCurve` |
| T26-R5 | Latron Swift Punishment: 04 §2.1 lists 0.30·n without the page's condition "With Sprint Speed 1.2 or Higher" (in fact 1.1, `W:Latron_Incarnon_Genesis` L64-73) | the spec followed (unconditional, `verified`); spec owner: record the condition or add the gate (with T26-R3) |
| T26-R6 | Latron Flensing Spikes (20 % armor removed per Puncture stack): 03 EC-03-72 leaves `decr_armor_by_punc` "not modelled; add only with a game source"; `W:Latron_Incarnon_Genesis` L99-105 is that source | `unmodelled`; spec round: a 05 strip source and its construct |
| T26-R7 | Miter Sawblade Storm: a 1400 Blast, 5 m explosion per bounce of a charged shot held 1 s (`W:Miter_Incarnon_Genesis` L90-102), no data attack | `unmodelled`; request: an attack record (T18's `overrides/attacks/`) gated on the perk |
| T26-R8 | Paris Vicious Promise ("+40 % CC0, +2x CDM0 on undamaged enemies"): no target predicate for an undamaged target | `unmodelled`; request: a `TargetPred` and a 04 row |
| T26-R9 | Conditional lines whose construct exists but which have no 04 row: Sybaris Blazing Barrel (ΣMS +0.05 per shot, 10 stacks, reset on reload), Latron Riddled Target (+25 % MS on Puncture proc, 8 s, ×4), Dera Paragon Essence (+5 % FR on status, 5 s, ×6), Felarx Mounting Momentum (+10 % FR per reloaded shell), Ready Retaliation (+60/100 % reload speed after a reload from empty), Vectis Lone Enforcer (+25 % MS with no enemy within 5 m: also needs a gate), Burston Forceful Finality (+5 MS0 on the last burst: also needs a burst position) | excluded (or `unmodelled` when it is the perk's only line); request: 04 §5.12 rows in the spec round, then the batch encodes them |
| T26-R10 | Torid Plentiful Mayhem in the Incarnon form: ΣMS' = 1.6·ΣMS (02 E-2.1, Decision, OQ-230) has no stat-registry row | normal-form G factor encoded, perk `draft`; request: a registry row (multiplier on ΣMS) or an engine rule keyed on the perk |
| T26-R11 | Felarx Devastating Attrition is Devouring Attrition by another name (`W:Felarx` L146-151), but 04 §3.2 and §5.12 name Phenmor and Laetum only | encoded as `random_multiplier`, `draft`; spec owner: add Felarx to the rows |
| T26-R12 | Felarx status-chance perks: "Status Chance bonus is divided by the base multishot of 4" (`W:Felarx` L125, L140); the page says nothing of the form (base multishot 1) | normal form 0.025 / 0.05 per pellet, form 0.10 / 0.20 (UNVERIFIED), both perks `draft` |
| T26-R13 | Burston and Sybaris Reaver's Rapture ("On Full Burst Hit: +20 % Damage", 5 / 4 stacks, reset on reload): no trigger for a full-burst hit | `unmodelled`; request: a trigger id and a 04 row |
| T26-R14 | Full `cargo xtask effect-smoke` on the base branch (before T26) already reports 2 problems besides T22's 34: Eximus Advantage on Furis (T21's item) | not T26's; noted for T19b / T21 |
| T26-R15 | Miter Plentiful Mayhem: the line "Multishot consumes ammo … and increases Damage by +20" is unconditional, and its damage part is "a flat +20 to both charged and uncharged shots, not affected by base damage mods" that "only applies to projectiles generated by multishot" (`W:Miter_Incarnon_Genesis` L62-63). No construct puts a flat on the extra pellets only, outside the base-damage bucket (`incarnon_flat` is inside it and reaches every pellet), and 04 has no row (§3.2 has Torid's G factor only) | perk `draft` (X = 57 and `multishot_ammo` encoded; the line is no longer in `excluded_lines`, review fix); Miter damage with the perk is too low by that flat. Request (spec round, then T19/T01a): a 04 §3.2 / §5.12 row and a construct "flat on multishot-generated pellets, outside the base-damage bucket, scaled by physical/elemental mods and crits" |
| T26-R16 | Burston Fatal Affliction ("+40% Direct Damage per Status Type affecting the target", `W:Burston_Incarnon_Genesis` L105-109) is word for word the Fatal Affliction of 04 §2.1's row "Angstrum / Despair / Zylok / Soma", but neither that row nor `W:Condition_Overload_(Mechanic)` L32-36 lists the Burston Genesis | encoded `co_per_status` 0.40, perk `draft` (review fix; same footing as T26-R11). Spec owner: add Burston to the 04 §2.1 row (and §5.12), or a source that it is not a CO-family term; then the perk goes `verified` |
| T26-R17 | The nine Genesis pages fetched by hand on 2026-12-02 (Boltor, Burston, Dera, Gorgon, Latron, Paris, Soma, Sybaris, Vectis) are not in `research/tools/wiki-pins.tsv` or `manifest.tsv`, so a container rebuilt with the kit lacks them and the families' `W:<Page> L<a>-<b>` citations cannot be re-checked. `citations.js` scans `docs/` and `research/` only, not `data/curated/` (04 L78 cites `W:Burston_Incarnon_Genesis`; `node pin-wiki.js --check` lists it, and Zylok's, as not pinned). Every revision below predates the kit's cut-off 2026-11-24T23:59:59Z, so `pin-wiki.js` picks the same one; each cached file's `sha1sum` equals the API's revision sha1 (checked 2026-12-02) | revision ids recorded in the nine family headers and first sources (review fix). Request to the kit's owner (`research/tools/`): add the rows below to `wiki-pins.tsv` (kind `page`, file `cache/wiki/<Page>.wiki`, status `ok`) and `manifest.tsv`, and let `citations.js` scan `data/curated/**/*.toml`. Boltor 2820962 2026-10-22T19:31:22Z sha1 6474bd5f6b759332767cb9d353da154a2184ceb8 size 8220 sha256 75baa8623e3371d28f5d7048a3a392cb3f046fb1c4931a208a4b873fdd672c26; Burston 2817705 2026-10-11T22:49:40Z 47be83fd2c6576ea9aafd99e48ee21ca15ca57c1 8101 f5819b9b0681e981a4d016d9d04a55644f6eb997b8f5943741c251fc0fbc850c; Dera 2820961 2026-10-22T19:29:06Z e29c117177d61906d0894ceb6e9e0032b4c00365 8790 60bbed4043431d6dcb09503b8e556e8a8b6052f05b18b43daca3a20b9957c79b; Gorgon 2814446 2026-09-29T21:45:42Z 8072928ade1c5bc3bfa08224ba6ecba6db08ee33 8240 7f19739efa094bc097c70ad4f56f3f98604571c56a11e840eb0e789d7f87fead; Latron 2815036 2026-10-01T17:34:23Z 1ae76239a2eb83046d5ec43c7212844de18139d4 9185 df217456a5cfe74b0adbb9d2b1bc952635b90158f8974198603a81e08da28240; Paris 2814449 2026-09-29T21:46:58Z 8a1359ed9ef9114e0dc3b0bcfc77fb6459eb3194 9435 abf9d4b3021de5a4549f924c1c3bb6acb3fc20f5ffb320018fbd3fbb37608dad; Soma 2821148 2026-10-23T14:44:34Z 19b56a0ebaaeab3e05a468ac5820c43350e0a672 8647 97f6f035cd77d9fe3719e406f93ae436ef5cea08e10e1f81a99ba73acea49daa; Sybaris 2814452 2026-09-29T21:48:04Z bb324fe914622daf142cffa7976c80a9105620c7 8319 65b1182bb640fe2e0a28d48ccfc9791dff18fea54a89deee99f23f436eebd386; Vectis 2820319 2026-10-19T22:10:21Z 9798672b7a2fc987173a5b29093306c08f1cc6da 9533 dd7ac4e146c60c859c87e0e9dbcf4e5f61819bed6d7111bc5f5c692a3651d3b4 (each `<Page>` = `<Name>_Incarnon_Genesis`; order revid, timestamp, sha1, size, sha256) |
| T26-R18 | 01 §4.6 makes the per-perk attack filter of an Incarnon flat perk data owned by 04; 04 §5.12 gives one (Dread Hitman's Opportunity: charged shot and form), but for the other flat perks of weapons with an `uncharged` attack (Dread Stalker's Resentment; Paris Deadly Pace, Guardian's Might, Striking Succession; Miter Swift Sawblades, Plentiful Mayhem) no page or 04 row says whether the uncharged shot gets the flat | encoded on every attack, as the inspiration's `addDmgToBase` does (`min.pretty.js@7bb6` L13206-13218, cited in each perk's sources); the uncharged-shot part marked UNVERIFIED in each perk's notes; statuses unchanged (the charged-shot and form parts are page-sourced). Spec owner: a 04 §5.13 statement of the filter for uncharged shots (a game test: an uncharged Paris shot with and without Deadly Pace) |

### Acceptance

Status per acceptance item (after the review fixes): `cargo run -p wfd-datagen -- check`: **passed**, exit 0 (386
warnings; T26 adds 36 `conditional_line_excluded` lines and 17 `fingerprint` lines, one per family, T18b-R1).
`build --offline` into `data/generated/` and `--out target/gen`, `diff -r`: **passed**, identical.
`cargo run -p wfd-datagen -- report --coverage data/validation/coverage/T26.toml`: **blocked by T19b, not passed**
(exit 2, "unexpected argument '--coverage'"; T19b provides the flag, T20-R3 / T22-R5); meanwhile `check` enforces
`T26.toml` (`incarnon = 141` fails with `data.check.coverage`, 140 passes); re-run the command once T19b lands.
`cargo xtask effect-smoke --dir incarnon/primary`: **failing, blocked by T19b** (T26-R1): 161 ids, 98 perks evaluated
(every perk with damage effects), 138 effects probed in and out of scope, 2 problems, both Crimson Overture on Telos
Boltor (X = 0), exit 1; re-run once T19b's effect-smoke fix lands (the full run before the review fixes: 38 problems =
T22's 34, T26-R14's 2, T26-R1's 2). T26 stays open on these two items until then. DoD list of work-breakdown.md §2.3: `cargo fmt --all
--check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (42 test binaries ok) and
`cargo xtask spec-sync --check` pass. One run of `wfd-server`'s `refresh_inputs::tests::curated_tree_is_embedded`
failed (embedded file count differed from `data/curated/` right after the 17 new files appeared; a rebuild passes it, and
so did the full rerun): a stale embedded tree, likely the compile cache; noted for T11's owner, no change made.
Licence: AD-11 interim rule (wiki values, CC BY-NC-SA, as for every curated file).

---

## 2026-12-02 · Manager · Rulings on the curation batches T20-T25 and T29

Input: the requests of T20, T21, T22, T23, T24, T25 and T29 (sections above) and a read-only triage of them against the
merged data and code (`docs/project/inputs/curation-triage-T20-T29.json`, run wf_a14a59d0-2fe; 92 requests, 84 claims
verified, the evidence per request there). T26-T28's requests are ruled after their merge. New manager-added tasks:
T13d, T18c, T19d, T29b (work-breakdown.md).

1. **Accepted, no work** (resolved by later merges or correct as encoded): T20-R2, T21-R1, T22-R1, R8, R11, T23-R17,
   T24-R1, R5, R7, R16, R21, T25-R2, R8, R9, T29-R10, R14, R15, R16. **Rejected**: T20-R9 (Triple Tap is
   Conclave-exclusive: ruling 2 decides whether it exists), T23-R14 (the engine already treats Secondary Enervate as
   `simulated` under `all_max`, 04 E-4.21).
2. **To the next spec round** (after T15b merges, with `docs/project/open-items.md` §17; input: the triage's 27
   `spec_questions`): T20-R5, R6, R7, R8, R10 (04 reads current health, W:Dreadful_Killshot L29), R11, R13, R15;
   T21-R3, R4, R6, R8, R9; T22-R7; T23-R5, R9, R11, R12 (the Sacrificial `member_scale`), R16; T24-R2, R3, R6, R8, R9,
   R12, R17 (04 §13 D-rows for the four inspiration differences), R18, R19 (the 16 frame augments without a row);
   T25-R3, R5, R6, R7; T29-R1, R3, R4, R5, R6, R9 and R11 (the rows not encodable now), R17. Two of them change common
   builds. T21-R3: 00 §1.3 keeps Conclave out of scope, so the round writes a 09 legality row: a mod the wiki marks
   Conclave-exclusive (the page marker, not `Conclave = true` in Module:Mods/data, which Double Tap also carries) is not
   legal in a build unless a source shows it can be equipped outside Conclave; otherwise the optimizer picks Conclave
   fire-rate and reload mods under `all_max`. T20-R6: 04 §5.12 gets the Battacor passive (alt-fire damage × charges,
   W:Battacor L38) that 06 E-6.14a delegates to it; today every full-gauge alt-fire deals a third of its damage.
3. **To T19d** (after the T26b, T19c, T27, T28 merge): T23-R15, T29-R13, T19c-R1 (every kind with effect-bearing items
   shows a non-zero count), the `N_MECH` superset from `allocation_pool` (T23-R2, T27-R7, T28-R10) if the merge leaves
   it, T20-R1, the layer-scope validator (open-items §17), T29-R12, T24-R14, T24-R20.
4. **To T18c**: T21-R2 (`AttackFireOverride.burst_delay`, a T01a field), T21-R5, T21-R7 (an `unsupported` role; T17
   skips feeder and unsupported attacks in its attack lists, carried to T17), T25-R11 (the inspiration's `p.l` is in
   percent points: import ÷100, export ×100; confirmed: a link with `l = 50` gives `sc_abs = 50`), T24-R10 (augment
   buffs are squadmates' casts; a scenario warning for the double count).
5. **To T13d**: T23-R6 (Primary Compression at L2; common builds: a standard arcane for AoE primaries, never in the
   pool today), T22-R6, T24-R4, T23-R7, T29-R7, T25-R4, T25-R10, T23-R10 (R-T13-6), T25-R1, and the domain-model.md
   §16.10 and §16.13 examples with their tests (T27-R8, T23-R13). T23-R4 (an external proc-rate input) and T29-R8 (a
   value keyed by T-02 mode) wait for the spec round.
6. **To T29b** (after T13d, T18c, T19d and the spec round): the data fixes of the triage (Aero Periphery, Lasting
   Purity, Hata-Satya, Deadly Maneuvers, Furious Javelin, Piercing Navigator, the Gorgon Frenzy note, Chromatic Blade and
   Reactive Storm, Thermal Transfer as a parameter choice, Athodai, Secondary Cryogenic), the encodings T13d enables, the
   items of open-items §17 and the spec round's curated changes.
7. **Applied by the manager**: domain-model.md §10 (members of a set with effects stay as counting pieces, T20-R12) and
   §16.4 (Deadhead `shared_lose_one`, 04 §4.2, T23-R13).
8. **Later**: T29-R2 (a reader for the W:Enemy_Body_Parts tables) and T23-R8 (Exodia Contagion and Epidemic attacks on
   assembled zaws) wait for a later data batch; T23-R3 (Laetum's Attrition encodings) is checked at T27's merge.

---

## 2026-12-02 · T26b · Incarnon perk bindings

Manager-assigned fix (no work-breakdown.md section). T26's perks were written before T19b ran the per-effect item checks
on Incarnon perks (T18b-R1); on the merged tree (54575a6) `wfd-datagen check` stopped with 75
`data.check.unbound_numbers` errors on `verified` perks, so `build --offline` failed and `data/generated/` was still
T25's build. T26b changes data only: `data/curated/incarnon/primary/` (all 17 family files: 16 with errors, felarx with warnings only),
`data/validation/coverage/T26.toml` (notes only) and the regenerated `data/generated/` (now with T26's 161 perks). No
code, no frozen interface, no other batch's file.

**Form of a bound perk value** (an addition to T26's conventions, the form T27 uses): a number the page states once for
every column (a `colspan` row, or a single-variant family) is written `value = { max = v, rank = "fixed", bind = "nK" }`
(`nK%` for a percentage, `nK` for a bare number or a "+0.5x" CDM addition); a perk has no rank, `fixed` gives `max` at
any rank. Per-column `X`/`Y` values keep `{ variants = … }` (convention 3); the page text keeps the placeholder, so they
have no token. A stack count or duration in the text binds through `stacks.bind_max` / `stacks.bind_duration`. Every
other number goes to `ignore_numbers` with its reason (a trigger or condition parameter, a mechanic parameter such as
`factor`, the form's own attack data, an unmodelled part with its T26-R request, a stat with no damage effect).

| File | errors cleared (verified) | perks changed (verified) | numbers bound | numbers in `ignore_numbers` |
|---|---|---|---|---|
| boar | 10 | 7 (5) | 11 | 1 |
| boltor | 3 | 3 (3) | 3 | 0 |
| braton | 2 | 4 (2) | 4 | 2 |
| burston | 4 | 6 (4) | 6 | 0 |
| dera | 2 | 4 (2) | 2 | 3 |
| dread | 6 | 8 (5) | 10 | 1 |
| felarx | 0 | 9 (0) | 8 | 5 |
| gorgon | 2 | 3 (2) | 3 | 0 |
| latron | 4 | 6 (3) | 5 | 2 |
| miter | 5 | 7 (4) | 6 | 3 |
| paris | 5 | 4 (3) | 6 | 0 |
| phenmor | 11 | 10 (7) | 13 | 5 |
| soma | 7 | 8 (6) | 9 | 0 |
| strun | 4 | 3 (3) | 4 | 0 |
| sybaris | 1 | 3 (1) | 3 | 1 |
| torid | 6 | 7 (5) | 10 | 0 |
| vectis | 3 | 6 (3) | 5 | 2 |
| **total** | **75** | **98 (58)** | **108** | **25** |

("numbers bound" counts `bind` fields: Dread Hitman's Opportunity binds n2 twice, normal-form and form C.) Besides the 75
errors on the 58 verified perks, the same check gave 57 warnings on 40 `draft`, `no_damage_effect` and `unmodelled`
perks; they are bound or ignored the same way, so no primary perk carries an unbound-number or binding warning now
(`REPORT.md` keeps the 17 `fingerprint` lines of T18b-R1 and the 36 `conditional_line_excluded` lines).

- **Values corrected**: none. Every bound value equals its token after conversion (the Binding check), and every failing
  perk's text was re-read against its cited lines of the cached page (`research/external/cache/wiki/`): all equal.
- **Status changes**: none; no perk moved to `draft`. `T26.toml` keeps `min_modelled.incarnon = 140` (its notes updated).
- **Ignored numbers of verified perks** (the rest are on non-verified perks): Latron Swift Punishment n1 (the sprint-speed
  threshold 1.2 of the unencoded condition, T26-R5), Phenmor Devouring Attrition n2 (+2000 % = `params.factor` 21),
  Phenmor Spiteful Defilement n1 (`distinct_below = 3`), Sybaris Incarnon Form n1 (the form's 4-round burst, weapon data).
- Felarx Brutal Edge and Racking Wrath bind their status-chance number to the form's undivided value; the normal form's
  value (÷ 4, `W:Felarx` L125, L140) stays a constant (T26-R12). Miter Plentiful Mayhem's flat +20 (n2) is ignored with
  T26-R15 as its reason: the perk is `draft` for exactly that.

### Acceptance

`cargo run -p wfd-datagen -- check`: exit 0 (522 warnings; 579 before the 57 perk warnings were cleared).
`report --coverage data/validation/coverage/T26.toml`: exit 0 (incarnon 140 modelled, minimum 140).
`build --offline` into `data/generated/` and `--out target/gen`, `diff -r`: identical.
`cargo xtask effect-smoke --dir incarnon/primary`: exit 1, 161 ids, 98 perks evaluated, 138 effects probed in and out of
scope, 0 not probed, 38 problems, all known tool gaps: 2 Crimson Overture on Telos Boltor (X = 0, T26-R1, not fixed by
T19b) and 36 "17 mechanic signatures (N_MECH 16)" lines (Higasa, Arquebex, Ironbride and the exalted weapons, none of
which takes a primary Incarnon perk: the smoke's pool, T26b-R1 on top of T23-R2). DoD: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets
-- -D warnings` and `cargo xtask spec-sync --check` pass; `cargo test --workspace --no-fail-fast` passes except 5 xtask
tests on the committed data (`smoke_serration_passes_and_conditions_are_forced`, `smoke_dynamic_terms_and_counters_pass`,
`smoke_equips_an_exalted_augment`, `smoke_evaluates_a_placed_item_of_each_kind`, `smoke_probes_banes_on_their_faction`),
which fail on the same 36 N_MECH lines (T26b-R1). Licence: AD-11 interim rule (wiki values, CC BY-NC-SA).

| # | Point | State |
|---|---|---|
| T26b-R1 | The 36 "17 mechanic signatures (N_MECH 16)" lines and the 5 xtask smoke tests above appear with the regenerated `data/generated/`: before T26b it held no perk (`items/incarnon.json` was `[]`, the T25 build), now it holds T26's 161 perks, and the smoke's superset pool (`xtask/src/effect_smoke.rs` step 3, also in T19c's worktree) puts every item that is neither a weapon mod nor a frame item, Incarnon perks included, into the `"any"` pool of every weapon. Devouring Attrition (Phenmor) and Devastating Attrition (Felarx) add the `random_multiplier` signature to Valkyr Talons, Higasa and the other weapons already at 16 (T23-R2), although only Phenmor and Felarx can take those perks (09 E-9.60: a weapon's Incarnon perks are its own line's) | left failing (not T26b's file; the perks' encoding is the spec's, 04 §3.2, §5.12). Request T19c (owner of `effect_smoke.rs`) or the manager: key an Incarnon perk's signatures by its family's variant weapons (`WeaponDef.incarnon`), not `"any"`; then rerun the smoke tests and `effect-smoke --dir incarnon/primary` (expected: the 2 T26-R1 lines only). Confirmed by the review (`cargo test --workspace --no-fail-fast`: 5 failed in `-p xtask --bin xtask`; T19c's worktree still pools them as `"any"`, its `effect_smoke.rs` L1770). **Merge order**: do not merge T26b alone onto the dev branch, which would turn its `cargo test` red; merge it together with, or after, the `effect_smoke.rs` step 3 fix (added to T19c or a small fix task) |
| T26b-R2 | Encoded damage numbers with no binding: a mechanic parameter or a condition/trigger parameter has no binding field (domain-model.md §15.2 binds only `value`, `stacks.max`, `stacks.duration` and the trigger chance), so these go to `ignore_numbers` and the Binding check does not verify them: Phenmor Devouring Attrition n2% (`params.factor` 21, verified), Phenmor Spiteful Defilement n1 (`when.target.distinct_below` 3, verified), Felarx Devastating Attrition n2% (`params.factor` 21, draft), Phenmor Lingering Judgement n1, n2 (`count_within` n 2, window 2 s, draft). The auto-patch (pipeline.md §7, `curated/merge.rs` `auto_patch_values`) rewrites bound fields only: if one of these numbers drifts, the perk becomes `stale` with `auto_patched` and the bound chance updated, but the factor or threshold keeps its old value, labelled "auto-updated" (T18b-R1: no fingerprint check runs on perk text yet, so nothing patches perks today). T27's `laetum.toml` uses the same workaround | open; request to the datagen/model owner (T19b's `validate/`, `curated/merge.rs`; T01a's `wfd-model` for a field): either binding fields for mechanic and condition parameters (e.g. `params.bind_factor`, `bind` inside `when.target`, `count_within.bind_n`/`bind_window`), or make `auto_patch` refuse (stale without patching) when a token listed in `ignore_numbers` changes value |
| T26b-R3 | Felarx Brutal Edge and Racking Wrath: the normal form's status chance is the page number ÷ 4 (`W:Felarx` L125, L140; 0.025 = n2%/4, 0.05 = n1%/4), a constant, because a binding must equal its token; the token binds the form's undivided value (UNVERIFIED, T26-R12). An auto-patch of n1/n2 would rewrite the form's value and leave the normal form's constant, the documented one, inconsistent | open, low impact (both perks `draft`); a comment beside each constant in `felarx.toml` says to re-curate it with the token. Remove the constant once a binding can carry a scale factor (a request on the same owner as T26b-R2, e.g. `bind = "n2%"` with `bind_scale = 0.25`) |

---

## 2026-12-02 · T19c · Effect-smoke coverage

T19c implements rulings 4 and 5 of "Rulings on T19b" (T24-R13, T21-R10a/b/c, T19b request 4) in
`xtask/src/effect_smoke.rs` (T19's file) and corrects the sources of T18's two Cedo attack overrides. No frozen
interface changed; no dependency added; `xtask/src/main.rs` and `xtask/Cargo.toml` are untouched. New public items of
the module: `check_overrides`, `OverrideOutcome`, `resolve_dir`, `Outcome.with_effects_by_kind`.

### What changed (each with a test)

- **Every item kind has an equip path** (T24-R13; the "item kind the smoke cannot equip yet" branch is gone, the match
  over `ItemKind` is exhaustive): a warframe mod in `frame.gen[0]` (exalted-weapon augments as before), an aura in
  `frame.auras[0]`, an Archon shard in `frame.shards[0]`, evaluated twice (normal, and Tauforged as the kind
  `shard (tauforged)`), a warframe arcane in `frame.arcanes[0]`; these four are tried like a buff (the weapons their
  scopes name, then every reference weapon, rifle first), and an exalted weapon is probed with its own frame
  equipped. A weapon arcane sits in `arcane0` on the reference weapons of its `ArcaneClass` (Primary → rifle,
  Akimbo → dual pistols, Kitgun/Zaw → the assembled kitgun/zaw reference, Frame → like a buff); the neutral build of a
  kitgun or zaw now takes its first grip and loader/link, so assembled weapons compile. A stance with effects is
  equipped in both builds on the melee weapons of its class, "without" being the bundle without the stance item's
  effects (no committed stance carries effects). The same in-scope, out-of-scope, direction and undeclared-slot checks
  apply unchanged. Tests `smoke_equips_frame_mods_auras_and_shards` (Intensify, Tek Collateral, Rifle Amp, Corrosive
  Projection, a Crimson shard), `smoke_reports_misscoped_frame_side_items` (a warframe mod, an aura and a shard, normal
  and Tauforged, scoped to nothing fail), `smoke_equips_arcanes_and_stances` (a test weapon arcane, warframe arcane and
  Tranquil Cleave with an effect pass; mis-scoped copies fail), `smoke_builds_assembled_reference_weapons`,
  `smoke_full_run_evaluates_every_kind`.
- **Target gates** (T21-R10a): an effect whose `when` or `stacks.gain_on` holds `target = eximus` (top level or in
  an `all`) is also run against the Eximus Lancer (`eximus_scenario`: the Lancer when its record allows an Eximus,
  else the first enemy that does, with its first kind), right after each plain run, and is in scope there only;
  against the plain Lancer it must not move (out of scope). Banes keep their faction run. Eximus is the only static
  target gate of the DSL (`TargetPred` doc; the other target predicates are assumed under `all_max`). Test
  `smoke_runs_eximus_gated_items_against_an_eximus` (Eximus Advantage passes; with no Eximus-capable enemy it "matches
  no attack"; a mis-scoped copy fails).
- **Override directories** (T21-R10b, `check_overrides`): `--dir` collects every `*.toml` under the directories; a
  file with `id` and no `kind` is a weapon override (`overrides/weapons/<slot>/`), one with `weapon` an attack override
  (`overrides/attacks/`), anything else (rule tables, the Primary Compression rows) is counted, not checked. Each
  named attack must exist (by its English name), each named field must hold the override's value in the bundle, and a
  field the schedule reads must reach it: the schedules (neutral build, Lancer, `try_schedule` over 10 s, compared as
  their full `Debug` text; an error counts as a schedule) of the field's attack, its parents and its children (every
  attack for a weapon-level field) differ from those of a copy of the weapon with the field at its neutral value.
  Neutral values: absent (spool, Kohm, semi cap, gauge, sniper combo, parent links, the schedule roles
  `reload_triggered`, `reload_from_empty`, `whole_magazine`, `returning`, `gauge_gated`, `speargun_throw`); absent
  then twice the value (charge time, Incarnon magazine, return time); 06 §7.1's ramp start 0.2 then half the value;
  another trigger, reload, magazine size or flag. A semi-auto cap is compared with the attack firing at four times the
  cap (06 §5.2: it binds only above it). Fields that act through scopes, effects or mods (other roles, `charge_fixed`,
  passives, `exalted`, `exalted_s`, `bow`, `cyte_strength`, volleys, groups, headshot fields, forced procs, zoom
  level) are checked in the bundle only. A field the schedule reads only through its second neutral value is a note
  (Miter's Incarnon magazine 20 equals its weapon magazine). Tests `overrides_reach_the_bundle_and_the_schedule`
  (Kohmak, Cestra, Embolist, Catabolyst, Epitaph, Athodai, Cedo: 11 fields, 10 reach the schedule),
  `overrides_report_missing_wrong_and_inert_fields` (a missing attack, a value the bundle does not hold, Komorex's cap
  on an attack made automatic).
- **Missing batch directory** (T21-R10c, `resolve_dir`): a `--dir` that does not exist while its parent does
  (`overrides/weapons/modular`) prints "no curated file yet" and evaluates nothing; a path whose parent is missing too
  is still an error (a typo). Test `missing_batch_directory_is_empty_not_an_error`.
- **Output**: one line per item kind (all twelve, with zeros), with the number of pool items of that kind that carry
  effects.

### Edits in other owners' files

- `data/curated/overrides/attacks/cedo.toml`, `cedo_prime.toml` (T18; ruling 4 on T19b): the `sources` line cites
  `return_time` of T20's `overrides/weapons/primary/cedo{,_prime}.toml` instead of the removed `CEDO_GLAIVE_RETURN`.
  Values and roles unchanged.
- `data/generated/` regenerated (`build --offline`): the curated revision and data version in `manifest.json` and
  `REPORT.md` (the Cedo files changed); a second build reproduces it. Licence: AD-11 interim rule unchanged.

### Results on the committed data

`cargo xtask effect-smoke`: 0 problems; 527 items evaluated (460 weapon mods, 32 warframe mods, 17 auras, 9 shards and
their 9 Tauforged runs; no arcane, stance, buff, custom stat, Incarnon perk or set bonus carries effects yet), 656
effects probed in and out of scope; not probed: 24 archmelee or unslotted, 3 body-part scopes (T-03), 29 weapon-panel
stats. All 49 effect-bearing T24 items pass, and Eximus Advantage (T21) now passes. `--dir shard --dir aura --dir
frame_mod --dir overrides/weapons/secondary`: 65 items evaluated (30 warframe mods: Chromatic Blade and Reactive
Storm live under T22's `weapon_mod/exalted/`), 15 override files (2 name no field: Athodai, Athodai Prime, T21-R2), 20
fields in the bundle, 18 of them reach the schedule, 0 problems (38 s in a debug build). `--dir overrides` (all 69 override files of one weapon):
83 fields in the bundle, 76 reach the schedule, 0 problems, one note (Miter). No data error was found in other
batches' files.

### Notes for the batches and the manager

- T24 (and T21 for Eximus Advantage) can raise their `draft` items now that the smoke proves them (ruling 5). T23
  (arcanes, sets) and T25 (buffs, custom stats) run `effect-smoke --dir <their dirs>` as their acceptance.
- `--dir` on override directories is slow in a debug build: `try_schedule`'s steady cycle (06 §10) of some attacks
  (Sepulcrum, Stug, Tenet Plinx) takes about a second per call, independent of the horizon; `--dir overrides`
  takes about 5 minutes, `--dir overrides/weapons/secondary` about 40 s. The plain `cargo xtask effect-smoke` does
  not run the override check (it stays a few seconds). An engine owner may look at the steady-cycle cost.
- testing.md §3 still describes the smoke without the override check, the Eximus run and the frame-side kinds; a doc
  line for the manager (not edited: T19c owns no doc).

### Review fixes (T19c review round)

- **`--dir` typos fail again** (`resolve_dir`, new public `BATCH_DIRS`): a missing directory is accepted as empty only
  when it is one of the directories T20-T29 own (work-breakdown.md; `overrides/weapons/<slot>` for the slots of
  pipeline.md §8.1). Any other missing path fails as before T21-R10c, whether its parent exists or not (`shrad`,
  `weapon_mod/pistl`, `overrides/weapons/secondray`). A new batch directory goes into `BATCH_DIRS`. Test
  `missing_batch_directory_is_empty_not_an_error`.
- **Kitgun and Zaw arcanes sit in `arcane1`** (09 E-9.30 `slots(W)`, `weapon_arcane_slot`); every other weapon arcane
  stays in `arcane0`. Test `smoke_equips_kitgun_and_zaw_arcanes_in_arcane1` (on the assembled kitgun and zaw
  references; mis-scoped copies fail).
- **Mis-scoped custom stats and set bonuses fail** (test `smoke_reports_misscoped_custom_stats_and_set_bonuses`).
- **Tauforged values are checked** (09 §9, `tauforged_problems`, new `Outcome.tauforged_compared`): on the first
  weapon where an effect's slot moves, the Tauforged change of each slot is the normal change × `tauforged_factor`,
  or × `tauforged_values[0] / value` (Emerald's Corrosion cap 2 → 3). A shard whose only target is an element or a
  mechanic (Violet's Primary Electricity) is not comparable and is listed under "not probed". On the committed data 8
  of 9 shards are compared. Tests `tauforged_comparison_needs_the_tauforged_ratio` (an ignored factor fails),
  `smoke_equips_frame_mods_auras_and_shards`.
- **Set bonuses follow `SetDef.status`**: only a bonus whose status is in the optimizer pool is counted and evaluated,
  as for items.
- **`[[passive]]` overrides are checked by value**: each authored effect (weapon or attack level) must be in the
  bundle's passives, not just as many of them. Test `overrides_check_passives_by_value`.
- **Item files under `--dir`** (those with `kind`, and Incarnon family files) are skipped by the override check and
  not counted as "other files". Test `override_check_skips_item_files`.
- `smoke_full_run_evaluates_every_kind` now checks that, kind by kind, every effect-bearing pool item is evaluated.
  The only exclusions are the ones the rules make: an item with no probe-able effect, an archmelee or unslotted
  weapon mod, and Incarnon evolution I. The old "cannot equip" assertion was vacuous and is gone.
- `check_overrides` doc: the schedules run over `SCHEDULE_HORIZON` (10 s), not 30 s.

**Request T19c-R1 (manager ruling)**: the acceptance line "`cargo xtask effect-smoke` … every item kind is
evaluated". On the committed data no stance, weapon arcane, warframe arcane, Incarnon perk, buff, custom stat or set
bonus carries effects, so the CLI evaluates 0 of each. It prints "none yet: equip path covered by the unit tests"
for these kinds. Their equip paths, and the mis-scoped failure of each, are proven only by the unit tests on placed
test items. Proposal: count the line as met through those tests. T23 (arcanes, sets), T25 (buffs, custom stats),
T22 (stances with effects, if any) and T26-T28 (Incarnon perks) then show a non-zero `evaluated` count for their
kinds in their own `effect-smoke --dir` acceptance.

---

## 2026-12-02 · T27 · Curation batch: Incarnon families of secondary weapons

T27 writes data only: `data/curated/incarnon/secondary/` (18 family files, 170 perks), `data/validation/coverage/T27.toml`
(`min_modelled.incarnon = 145`) and the regenerated `data/generated/`. No frozen interface, no code and no other owner's
file changed. It follows the conventions of the T26 section (on T26's branch, not merged yet when T27 ran) and adds the
binding convention below, which T19b's perk checks require. Every number cites a wiki page: the raw wikitext under
`research/external/cache/wiki/` (Furis, Kunai, Lex, Stug, Laetum, Onos pinned in `research/tools/wiki-pins.tsv`; the
twelve Genesis pages of Angstrum, Atomos, Ballistica, Bronco, Cestra, Despair, Dual Toxocyst, Gammacor, Lato, Sicarus,
Vasto, Zylok fetched with `index.php?oldid=<rev>&action=raw` at the latest revision before the kit's cut-off
2026-11-24T23:59:59Z, none newer exists; their revision ids are in the family headers and first sources, T27-R1) and a
spec row. The inspiration was not read.

### Families and statuses

Every secondary Incarnon line of `W:Incarnon` L57-74 and the two native secondaries of 09 E-9.60 (Laetum, Onos): no
secondary family remains. `data/curated/priority.toml` names no Incarnon perk, so the families were done alphabetically.

| Family | Variants (columns) | Perks | verified | draft | no_damage_effect | unmodelled |
|---|---|---|---|---|---|---|
| angstrum | angstrum, prisma_angstrum | 9 | 8 | 0 | 1 | 0 |
| atomos | atomos | 9 | 6 | 0 | 1 | 2 |
| ballistica | ballistica, rakta_ballistica, ballistica_prime | 9 | 8 | 0 | 1 | 0 |
| bronco | bronco, bronco_prime | 9 | 6 | 0 | 2 | 1 |
| cestra | cestra | 9 | 7 | 0 | 1 | 1 |
| despair | despair | 9 | 6 | 2 | 1 | 0 |
| dual_toxocyst | dual_toxocyst | 9 | 4 | 0 | 3 | 2 |
| furis | furis, mk1_furis | 9 | 6 | 0 | 1 | 2 |
| gammacor | gammacor, synoid_gammacor | 9 | 7 | 0 | 1 | 1 |
| kunai | kunai, mk1_kunai | 9 | 7 | 0 | 0 | 2 |
| laetum (native) | laetum | 13 | 6 | 0 | 4 | 3 |
| lato | lato, lato_vandal, lato_prime | 9 | 5 | 0 | 1 | 3 |
| lex | lex, lex_prime | 9 | 6 | 0 | 1 | 2 |
| onos (native) | onos | 13 | 6 | 0 | 4 | 3 |
| sicarus | sicarus, sicarus_prime | 9 | 5 | 2 | 1 | 1 |
| stug | stug | 9 | 8 | 0 | 0 | 1 |
| vasto | vasto, vasto_prime | 9 | 6 | 0 | 2 | 1 |
| zylok | zylok, zylok_prime | 9 | 8 | 0 | 1 | 0 |
| **total** | 31 weapons | **170** | **115** | **4** | **26** | **25** |

The 115 verified perks include the 18 evolution-I forms (no effects). Each `draft` and `unmodelled` perk states its
reason in `notes` (and the unmodelled ones in T27.toml's `allow_unmodelled`). Drafts: Despair Elemental Balance and
Survivor's Edge (the page omits "Base" on the chance lines; T26's Sybaris precedent), Sicarus Survivor's Edge ("Increase
Base Status Chance **to** Y%", convention 4) and King's Gambit (T27-R2).

### Conventions added for T28 (and for T26 on its merge)

1. **Binding** (T19b: `check_perks` runs `check_item`, so the Binding and Unbound-numbers checks apply to every perk,
   errors for `verified`): a constant value whose number the `upstream` text writes is
   `value = { max = v, rank = "fixed", bind = "nK" | "nK%" | "nKx" }` (perks have no ranks, so `rank = "fixed"`); a
   stack count and duration bind with `bind_max`, `bind_duration`. A per-variant value keeps the page's `X`/`Y`
   placeholder in the text (no number token) and the `{ variants = … }` table. A number of a line with no effect
   (accuracy on hit, ammo reserve, punch through, holster reload, a capped cross-stat curve, Devouring Attrition's
   "+2000 %" that is `params.factor` 21) goes to `ignore_numbers` with its reason; numbers inside an `excluded_lines`
   line are covered. T26's files, written before T19b, have unbound literal numbers ("+70", "+30%") in verified perks
   and fail `check` on T19b's base: `wfd-datagen --curated <copy of this tree plus T26's incarnon/primary/> check`
   reports 75 `data.check.unbound_numbers` errors (Boar Reified Bane "n1 = 10" …); they need the same binds before
   T26 merges (manager).
2. **Nested bullets**: a header bullet ("With Dread and Hate equipped:", "On equip from Primary:", "With No Primary
   Equipped:") and its sub-bullets are separate lines of `upstream.text`, each in `excluded_lines` when the header is a
   condition without a 04 row.
3. **Per-form status chance**: a page note that the status bonus "is divided by the innate multishot" / "divided among the
   N projectiles" in the Incarnon form (Kunai L115, Vasto L110) gives two `sc_base_add` effects, the page value with
   `form = "normal"` and value/N with `form = "incarnon"`; "Effect doubles in Incarnon Form" (Stug) likewise ×2.
4. **"Increase Damage by +X"** without "Base" is read as the Incarnon base flat when a 04 §2.14 catalogue row shows it
   entering the form's base (Despair row 112) or 04 §5.12 says so (Kunai). A chance line whose wording departs from
   "Increase Base Status / Critical Chance by +X%", without "Base" (T26 Sybaris, Despair) or with "to" for "by" (Sicarus
   Survivor's Edge, which could set the chance rather than add to it), is encoded as the base addition and stays
   `draft` until a second source settles it; no curator reading ("an obvious template slip") makes it `verified`.
5. **Beam range** ("+N Range" on beam weapons, Moonrise Velocity) is `unmodelled` like Ruinous Extension (no beam-length
   registry row, T20-R7).

### Requests and findings for the manager (provisional choices in the files; nothing edited outside T27's directories)

| # | Point | State |
|---|---|---|
| T27-R1 | The twelve Genesis pages fetched by hand (and Zylok, cited by 04 L79 and T26-R17) are not in `research/tools/wiki-pins.tsv` / `manifest.tsv`, so a container rebuilt with the kit lacks them and the families' `W:<Page> L<a>-<b> (rev …)` citations cannot be re-checked. Every revision predates the cut-off 2026-11-24T23:59:59Z and is the page's latest (checked 2026-12-02); each cached file's `sha1sum` equals the API's revision sha1 | revision ids in the family headers and first sources. Request to the kit's owner (`research/tools/`), with T26-R17: add rows (kind `page`, file `cache/wiki/<Name>_Incarnon_Genesis.wiki`, status `ok`); order revid, timestamp, sha1, size, sha256: Angstrum 2814454 2026-09-29T21:51:14Z d2657c5073badb8c28e6f2d56b6c5154ff972457 8619 569c20945d698eb4ff41829463cdd4a6feea0f9d145f2a534057ad20e29f3177; Atomos 2814455 2026-09-29T21:51:31Z c8d227da88b75ef6e0d090855b3719ccec6dce48 8092 10279447b2371c36c33ec6c88680537053513ede5389d6593d7ad79682680ed4; Ballistica 2814456 2026-09-29T21:51:46Z 6e192e2763155a514821f0e6e893f2c76dad43b5 7954 455980bf402f46485e9914b69769365d3b372b9252f98da26f297b39d8817d48; Bronco 2820960 2026-10-22T19:27:17Z dc7879fe6d20147482564daee5bbcb8219ca289b 8158 126155e538967619335ad0f18177ed379eb137920dd98efc96b94caef7cac698; Cestra 2814458 2026-09-29T21:52:21Z fa8db4edbecd562ba4e60fd0bc81a174f02c4f42 6613 fc619ffdac1c69aa72be655b9e71978c5e3e0f8c8e2c12d12b49281f367ee4f8; Despair 2814459 2026-09-29T21:52:36Z e9e34085d3351279bd462f1e91cf4c1e4a8e3b3b 7702 6358c65787f7919712e7bf52191028e8e8640892c4a4efca7caa4959fb13c54d; Dual_Toxocyst 2814460 2026-09-29T21:52:51Z c8780ccfaf08a1eccad9d5e98f5d8f52495876e6 9174 d3d3481d7779e5c186f2107b2e8bf15d2946fa159f37d7213d68a55f34aae9a6; Gammacor 2814462 2026-09-29T21:53:44Z cafa17a219c244de3d8ecb0870e88ad95d7b9475 8247 dc2a420778b0d3e37973899d2af581d74f51beb58171197fc7b4adf6a82d9cca; Lato 2814464 2026-09-29T21:54:20Z 39ab6cac28637976121ee38d4b2e792880590959 8353 4030cb705d13c401a390e8db69b983526c3fc653e7bf59a7e803429afdd9da4d; Sicarus 2822006 2026-10-27T12:52:27Z a3a12e87c47df68c1aa0a33b55bce5a8378a221b 9975 7f17ac7ebaab38a52a75fd930c0caf375caab2a165be1d58a3e078f9f91448fd; Vasto 2822051 2026-10-27T21:09:45Z 4f3b7abc4f2fc3e91edb06fd9a305737b2c7ac91 7831 707bd59531dffc6c17bc1952d2cd37f5589b4dd9c500d571234469226409b3a8; Zylok 2814468 2026-09-29T21:55:52Z 4250a91bba0cb46ab1602f9a3288d312e8f5eea3 8422 8d9684f32cd211b1bc17ddc389a8c82e1654d87b98aeed5d8be45d01bb2e8bb9. `W:Laetum` has a newer revision (2826140, 2026-11-29) that only adds a note ("May not trigger against Bosses") |
| T27-R2 | Sicarus King's Gambit: "x0 Critical Chance on Bodyshots, +150% Critical Chance on Weakpoint Hits" (`W:Sicarus_Incarnon_Genesis` L61-67). The weak-point part is ΣCC_WP (`cc_rel` on `weak_point` hits, 02's "Incarnon Critical Chance on Weakpoint Hits"); the bodyshot part has no 04 row, so it is encoded as `cc_final_mul` −1 (M_cc factor 0, the custom-stat p.d row) on `body` hits | perk `draft`. Spec owner: a 04 §5.12 row (bucket and hit-part rule: is a head a "bodyshot"? T-03's body / head / weak_point), then the perk goes `verified` |
| T27-R3 | Dual Toxocyst Carnage Reign: the page notes an "unlisted requirement of 'With Energy Max ≥ 200'" for the CO part (L58); 04 §2.1 lists 0.33·n unconditionally | the spec followed (unconditional, `verified`), as T26-R5 (Latron). Spec owner: record the condition, or a Warframe-energy gate (with T26-R3) |
| T27-R4 | Conditional lines whose construct exists (or nearly) but which have no 04 row, so they are excluded (extends T26-R9): Kunai Accelerating Volley (`on_fire` +20 % FR, 0.5 s, ×5), Zylok Mauler's Magazine (`on_reload_from_empty` CDM0+ +1, ×2), Sicarus Feigned Retreat (`base_dmg` +0.40 on targets below half health, excluding the perk's own flat), Vasto Reaper's Plenty (`infinite_ammo` 2 s on headshot), Laetum Lethal Rearmament (reload +30 % on headshot, ×3, `shared_lose_one`), Cestra Steadfast Grit (×3 critical damage for 6 s on the Warframe's shield/overguard break), Furis Stormburst (+0.4 MS on hits on Electricity-affected targets, 2 s, ×3), Dual Toxocyst Fevered Frenzy (+5 % MS per ability cast, ×20, mission-long), Stug Blazing Barrel (ΣMS +0.05 per shot, ×10, reset on reload), Onos Sequential Skullbuster / Impaler's Ferocity / Devastation Cascade; Angstrum and Atomos Paladin Virtue and Stug Overcharge Blast ("With Energy Max over 700": 04 §4.1 has the class (c) trigger `energy_level` but does not say whether it is the current or the maximum energy, and no row covers these lines), Cestra Fortress Salvo's "With Armor Over 450: +80% Multishot" (the trigger `armor_level` exists, as Primary Bulwark's, but no row). Encoded although uncatalogued: Lato Reified Bane's "+Y on Reload from Empty Magazine" (04 §4.1 class (b) `on_reload_from_empty`, one stack without expiry, as T26 Boar) under 04 §5.13's generic "conditional Incarnon flat perks" row, whose catalogued classes are only unconditional, `while_overshields`, `on_shield_break` and Dread | excluded (or `unmodelled` when the perk's only line); request: 04 §5.12 rows in the spec round, then the batch encodes them; and `on_reload_from_empty` (Lato and T26 Boar Reified Bane) added to the 04 §5.13 row's condition classes, or a ruling that the row's list is open |
| T27-R5 | 01 §4.6 cites the Lato Vandal Incarnon form, "76 × 2 = 152 reads 174", as evidence that X is per pellet; but `W:Lato_Incarnon_Genesis` L50-55 gives Haven Foray X = 22 for the Vandal, so per pellet the form reads 2 × (76 + 22) = 196, and 174 = 152 + 22 (`W:Condition_Overload_(Mechanic)` L463) is X once per shot (or 11 per pellet). The Bronco Prime and Vasto Prime examples agree with per pellet | X = 22 encoded per page (per pellet, the 01 rule); spec owner: re-check the Lato Vandal example (base per pellet, the perk value, or the catalogue figure) |
| T27-R6 | The Cestra Incarnon form's critical-chance ramp ("Shots gain an increasing Critical Chance bonus while the trigger is held, up to +200%", additive to Pistol Gambit; `W:Cestra_Incarnon_Genesis` L40-41) is a property of the form's attack, not a perk; the data's `incarnon_form` attack has CC 0.5 and no spool (`data/generated/weapons/secondary.json`) | not encoded (a weapon-data gap): owner of the weapon overrides (T21, `overrides/weapons/secondary/`) or a spool-like CC ramp construct (06/02 spec round) |
| T27-R7 | `cargo xtask effect-smoke` puts every Incarnon perk's mechanics into the "any" pool of every weapon (`xtask/src/effect_smoke.rs` step 3: only weapon mods are keyed by slot), so Laetum's Devouring Attrition (`random_multiplier`) raises the 35 pre-existing "N_MECH 16" problems of the exalted weapons (T23-R2: 17 signatures on the base) to 18; a perk can only sit on its own family's weapons (09 E-9.60) | not T27's file; for T19c (which changes `effect_smoke.rs`): key perks by their family's weapons in the superset pool (and arcanes by `ArcaneClass`, T23-R2). T26's Phenmor/Felarx `random_multiplier` and Phenmor's `count_within` will add to the same "any" pool. **T27 itself raises the count**: 17 signatures on the base (`effect-smoke --data <HEAD~1's data/generated>`, re-checked in the review round: 35 lines "17 mechanic signatures"), 18 with T27's data. Encoding Devouring Attrition otherwise would not help: without it the count is still 17 > 16, and `random_multiplier` is the 04 §5.12 encoding. **Merge blocker**: the batch acceptance `cargo xtask effect-smoke --dir incarnon/secondary` exits 1 and five `xtask` `effect_smoke::tests` fail; T27 must not merge until T19c lands the per-family keying, or the manager records a waiver of that acceptance line for T27 |
| T27-R8 | `docs/architecture/domain-model.md` §16.10 (the Furis example) scopes Haven Foray's `incarnon_flat` to `form = "normal"`; 01 §4.6 ("The catalogue row 'Furis 100 / 128' shows the Furis flat also applies to its Incarnon Form attack") and 04 §2.14 row 119 (Furis Incarnon Form base "100 or 128 (with Evolution II)") say the flat reaches the Incarnon form too. `furis.toml` follows the spec (no form scope), so the doc example and the data disagree; `crates/wfd-model/tests/domain_examples.rs` L252 asserts `FormSel::Normal` for the doc example | request to the domain-model.md owner: drop `scope = { form = "normal" }` from Haven Foray in §16.10 (keep it on Extended Volley, "does not apply to the Incarnon form") and change the `domain_examples.rs` assertion to `FormSel::Any` with it |
| T27-R9 | Stug Blazing Barrel (+175) and Overcharge Blast (+300): `W:Stug_Incarnon_Genesis` L55-57, L68-70 name "the embed DoT and explosion" of each form; the data's Incarnon form has a third attack, "Incarnon Form Bounce Explosion" (base 200, 1.5 m; 04 §2.14 row 139), which the unscoped flat also reaches. A scope cannot exclude it (same roles `incarnon_form`, `radial`, `child` as the blob explosion; `Scope` has no per-attack filter although 04 §5.13 names "a per-perk attack filter"). "Once regardless of stacks" holds only because the weapon data has one-stack bases and no blob-stack model | flat left on every attack, the bounce-explosion part marked UNVERIFIED in `stug.toml`'s notes (perks stay `verified` for the sourced attacks). Requests: a source (in-game test) for the bounce explosions; a per-attack scope filter (domain-model owner, 04 §5.13) if they must be excluded; whoever models Stug blob stacks keeps the flat out of the stack factor |

### Acceptance

`cargo run -p wfd-datagen -- check`: **passed**, exit 0 (401 warnings; T27 adds 18 `fingerprint` lines, one per family,
T18b-R1, and the `conditional_line_excluded` lines of its excluded lines). `build --offline` into `data/generated/` and
`--out target/gen`, `diff -r`: **passed**, identical (a second build into `data/generated/` reproduces it).
`cargo run -p wfd-datagen -- report --coverage data/validation/coverage/T27.toml`: **passed**, exit 0 (145 modelled,
minimum 145; 146 fails with exit 1). `cargo xtask effect-smoke --dir incarnon/secondary`: 170 ids, 101 perks evaluated
(every perk with damage effects), 135 effects probed in and out of scope, 2 not probed (King's Gambit, scope decided by
T-03), **0 problems from T27's perks**; **failed**: the command exits 1 on the 35 N_MECH problems of the exalted
weapons (T23-R2, T27-R7), 17 signatures on the base branch and 18 with T27 (a merge blocker, T27-R7). Licence: AD-11 interim rule (wiki
values, CC BY-NC-SA, as for every curated file).

DoD list of work-breakdown.md §2.3: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`
and `cargo xtask spec-sync --check` pass. `cargo test --workspace --no-fail-fast`: 42 test binaries ok, two fail on
the base branch already, unrelated to T27's data: (a) `wfd-engine` `spec_conformance::every_document_id_has_a_twin…`
and `xtask` `spec_vectors::tests::the_workspace_twins_are_in_sync` (TV-04-52, TV-04-53, TV-04-54 are defined in 04
with no twin in `crates/wfd-engine/tests/spec_vectors/04.toml`); (b) five `xtask` `effect_smoke::tests` on the
committed data (`smoke_serration_passes_and_conditions_are_forced`, `smoke_probes_banes_on_their_faction`,
`smoke_evaluates_a_placed_item_of_each_kind`, `smoke_dynamic_terms_and_counters_pass`,
`smoke_equips_an_exalted_augment`) fail on the N_MECH lines of the exalted weapons, 17 signatures with the base's
`data/generated/` (checked by stashing T27's regenerated files) and 18 with T27's (T23-R2, T27-R7). No test was changed.

### Review round (2026-12-02)

An independent review raised five issues; each was checked against the code, work-breakdown.md T20-T29 and
docs/mechanics. All five hold; four are fixed in T27's files, the first cannot be fixed inside T27's ownership.

1. **Batch effect-smoke acceptance fails** (35 N_MECH lines, five `effect_smoke::tests`). Confirmed: 17 signatures on
   the base (`effect-smoke --data` on HEAD~1's `data/generated/`), 18 with T27. The fix is in `xtask/src/effect_smoke.rs`
   (T19/T19c), not T27's; the line is left failing and T27-R7 now states that T27 raises the count and that the failure
   is a merge blocker until T19c or a manager waiver. No test or tool was changed.
2. **Stug flats reach the bounce explosions**: confirmed, and no `Scope` field can exclude that attack (same roles as
   the blob explosion, no per-attack filter). `stug.toml` notes mark that part UNVERIFIED and state the stack-model
   dependency of "once regardless of stacks"; requests in T27-R9.
3. **Furis vs domain-model.md §16.10**: request T27-R8 added (the data follows 01 §4.6 and 04 row 119).
4. **Citations**: the three "With Energy Max over 700" reasons (and Cestra's "With Armor Over 450", the same error with
   `armor_level`) no longer claim that 04 §4.1 has no trigger id; Lato Reified Bane cites 04 §4.1 class (b)
   `on_reload_from_empty` and the generic §5.13 row; both added to T27-R4.
5. **Sicarus Survivor's Edge** ("Status Chance **to** Y%") is now `draft`, and convention 4 states the rule (a chance
   line that departs from "Increase Base … by" stays `draft` until a second source). Counts: 115 verified, 4 draft;
   `min_modelled.incarnon` stays 145 (a draft is modelled).

Re-run: `check` exit 0 (401 warnings); `build --offline` regenerated `data/generated/` (the `incarnon.json` notes and
statuses, `REPORT.md`, `report.json`, `manifest.json`) and `--out target/gen` + `diff -r` identical; `report --coverage
data/validation/coverage/T27.toml` exit 0 (145 / 145); `effect-smoke --dir incarnon/secondary`: 101 perks evaluated,
135 effects probed, 0 problems of T27's perks, exit 1 on the 35 N_MECH lines (T27-R7).
DoD re-run: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo xtask spec-sync
--check` pass; `cargo test --workspace --no-fail-fast` exits 101 on the same failures as before: the base's spec-twin
tests (TV-04-52..54) and the five `effect_smoke::tests` on the N_MECH lines (T27-R7). No test was changed.

---


## 2026-12-02 · T28 · Curation batch: Incarnon families of melee weapons

T28 writes data only: `data/curated/incarnon/melee/` (18 family files, 178 perks), `data/validation/coverage/T28.toml`
(`min_modelled.incarnon = 151`, 27 `allow_unmodelled` entries) and the regenerated `data/generated/`. No frozen
interface, no code and no other owner's file changed. It applies T26's conventions, restated below as conventions 1-9
so that this section stands on its own whatever the merge order of T26 and T28, and adds the melee ones (10-14). Every number cites a wiki page: the 14 melee Genesis pages and
the native weapon pages Innodem, Praedos, Ruvox, Thalys, fetched 2026-12-02 at the latest revision at or before the
kit cut-off 2026-11-24T23:59:59Z (`index.php?oldid=<revid>&action=raw`; each cached file's `sha1sum` equals the API's
revision sha1), with the revision in each family header and first source (T26 convention 6), and `W:Incarnon` (pinned
rev 2824949) for the variants and the melee form (L186). The inspiration was not read.

### Families and statuses

Every melee Incarnon line of `W:Incarnon` L77-93 and the four native melee weapons of 09 E-9.60 (Onos is a secondary,
T27's): no melee family remains. Order of work: `data/curated/priority.toml` names no Incarnon perk, so the four the
task names (Skana, Ceramic Dagger, Furax, Dual Ichor) first, then alphabetically.

| Family | Variants (columns) | Perks | verified | draft | no_damage_effect | unmodelled |
|---|---|---|---|---|---|---|
| skana | skana, prisma_skana, skana_prime | 9 | 7 | 1 | 1 | 0 |
| ceramic_dagger | ceramic_dagger | 9 | 5 | 1 | 2 | 1 |
| furax | furax, mk1_furax, furax_wraith | 9 | 2 | 4 | 2 | 1 |
| dual_ichor | dual_ichor | 9 | 5 | 1 | 2 | 1 |
| ack_brunt | ack_brunt | 9 | 5 | 1 | 3 | 0 |
| anku | anku | 9 | 4 | 3 | 2 | 0 |
| bo | bo, mk1_bo, bo_prime | 9 | 4 | 3 | 2 | 0 |
| destreza | destreza, destreza_prime | 9 | 3 | 4 | 1 | 1 |
| hate | hate | 9 | 6 | 2 | 1 | 0 |
| magistar | magistar, sancti_magistar | 9 | 4 | 3 | 2 | 0 |
| nami_solo | nami_solo | 9 | 7 | 1 | 1 | 0 |
| obex | obex, prisma_obex | 9 | 3 | 3 | 3 | 0 |
| okina | okina, okina_prime | 9 | 3 | 3 | 3 | 0 |
| sibear | sibear | 9 | 5 | 1 | 1 | 2 |
| innodem (native) | innodem | 13 | 2 | 1 | 5 | 5 |
| praedos (native) | praedos | 13 | 3 | 1 | 6 | 3 |
| ruvox (native) | ruvox | 13 | 1 | 0 | 5 | 7 |
| thalys (native) | thalys | 13 | 2 | 1 | 4 | 6 |
| **total** | 28 weapons | **178** | **71** | **34** | **46** | **27** |

Each `draft` and `unmodelled` perk states its reason in `notes` or `excluded_lines` (the unmodelled ones also in
T28.toml's `allow_unmodelled`). No melee perk has a `count_within` ("n events within t s", Phenmor-style) line, so none
is draft for that reason. 17 of the 18 evolution-I forms are `draft` (T28-R1); Ruvox's is `unmodelled` (its attack-speed
curse has no construct, T28-R5). The other drafts: Overhand (Furax, Bo, Destreza), Flashing Bleed (Furax, Bo,
Magistar), Anku Guardian's Promise (T28-R6), Anku and Magistar Edge of Justice and Furax and Hate Swordsman's Flourish
("With Melee Weapon Equipped", T28-R4), Destreza Weighted Impetus and Piercing Stature, Obex Balanced Stagger and
Armored Finisher, Okina Seeing Red and Synergist Surety (T28-R7).

### Conventions

1-9 are T26's conventions for the Incarnon batches (CONTRACTS.md "2026-12-02 · T26", "Conventions for T27 and T28"),
restated here so that T28 does not depend on T26's section; where T28 departs from them it says so (4, 8).

1. **File and family**: `incarnon/<slot>/<family>.toml`; `family` = the slug of the base weapon's English name
   (lowercase, words joined by `_`, apostrophes and other punctuation dropped: `ack_brunt`, `dual_ichor`).
2. **Genesis vs native**: `native = true` only for the 09 E-9.60 list (Felarx, Innodem, Laetum, Phenmor, Praedos, Onos,
   Ruvox, Thalys): 5 evolutions; a Genesis line is `native = false` and has no tier-5 perk (T18b enforces T(W)).
3. **Variants**: every weapon the Genesis page's evolution table has a column for (the sub-types of `W:Incarnon`
   L38-94; never Akimbo or Dual variants, 09 E-9.60). Column key = slug of the variant's English name (`mk1_furax`,
   `furax_wraith`, `prisma_obex`); value = its bundle uniqueName, taken from `data/generated/weapons/melee.json` (wiki
   and bundle paths differ). A `{ variants = … }` value lists every column (the engine rejects a missing column); a
   column whose page value is 0 gets 0.0.
4. **Perk ids and names**: `id = "wfd:perk/<family>/<slug of the perk name>"`; `name` = the page's row name (an obvious
   page typo is corrected and the note says so). Evolution I is `wfd:perk/<family>/incarnon_form`, name "Incarnon
   Form", `tier = 1`, `index = 0`. T26 makes a gun's evolution I `verified` with no effects (its form attacks are weapon
   data); a melee form has stat lines instead, so T28 encodes them (convention 10).
5. **Tier and index**: `tier` = the page's EVO number (1..=5); `index` = the 0-based row order inside that evolution on
   the page (the default of `aliases/inspiration.toml` `[[incarnon]]`, which lists only exceptions).
6. **Citations**: each perk's first source is `W:<Page> L<a>-<b>` (its rows in the cached raw wikitext); the family's
   first source is the whole evolution table, then `W:Incarnon L<n> (variants)`, `09 E-9.60`, the 04 rows used. The
   cited page must be pinned (revision id and sha1) in `research/tools/wiki-pins.tsv`; a page fetched by hand and not
   pinned yet carries its revision in the family header (`# Revision <revid> (<timestamp>), sha1 <sha1>`) and in the
   first source (`W:<Page> L<a>-<b> (rev <revid>)`), and the batch asks the kit's owner to pin it (T28-R9). Check a
   cached page with `sha1sum`: it equals the API's revision sha1.
7. **Upstream**: `upstream = { field = "wiki.Genesis", text = … }` for Genesis pages, `field = "wiki.Evolutions"` for
   native weapon pages; `text` = the perk's description bullets as the page writes them (markup stripped, one line per
   bullet, the `X`/`Y` placeholders kept); no `sha256` (no reader yet, T18b-R1: one fingerprint warning per family
   file). The per-variant values are in `notes`.
8. **Line → effect** (04 §5.12, §5.13; 01 §4.6; 02), the lines melee pages use: "Increase Base Damage by +X" →
   `incarnon_flat`, per variant, every attack unless the page or 04 restricts it (convention 13); a conditional flat
   whose condition the 04 §5.13 row "Conditional Incarnon flat perks" names ("With Overshields", "On Shield Break …
   for Ns") → `incarnon_flat` with `when` (`while_overshields`, `on_shield_break`) and `stacks`; "Increase Base
   Critical Chance / Critical Damage Multiplier / Status Chance" → `cc_base_add` / `cd_base_add` / `sc_base_add`;
   native "+X% Critical/Status Chance … added after mods as a flat value" → `cc_abs` / `sc_abs`; "+X% Direct Damage per
   Status Type" → `co_per_status` (04 §2.1, §5.12). T26's gun-only rows (magazine, reload, multishot ammo, accuracy,
   recoil, zoom) do not occur on melee pages; the melee lines are convention 11.
9. **Exclusions**: a conditional line with no 04 §5.3 / §5.12 / §5.13 row goes to `excluded_lines` with its reason
   (04 §5.3); a perk whose every line is excluded or has no construct is `unmodelled` (the T20 Aero Agility
   precedent). `excluded_lines` holds conditional lines only (domain-model.md §15.1, 04 §5.3); an unconditional line
   without a construct is not excluded: the perk is `draft` (its other lines encoded) or `unmodelled` (none, or when
   encoding the others alone would overstate the perk: the Ruvox form), with a request. `draft` when the encoding
   needs an R-2 construct, rests on a spec Decision marked UNVERIFIED, reads the page in an UNVERIFIED way, leaves an
   unconditional line unmodelled, or relies on a CO-family (or other spec-row) membership the spec does not list.
   Never `draft` only because a tool (effect-smoke) cannot show a correct encoding: keep it `verified` and file the
   tool request.

Melee conventions:


10. **Evolution I of a melee family** is the form, a state entered by a heavy at 6x (5x Innodem, Praedos) that lasts
    180 s (90 s Obex and the natives) (`W:Incarnon` L186, 07 §9.10). Unlike a gun form it has no attacks of its own in
    the data but stat lines, which the perk carries as effects scoped `form = "incarnon"`: Genesis "+100% Melee Damage"
    → `base_dmg` 1.00 (A, 07 §9.10), native "+40% Attack Speed" → `attack_speed` 0.40 (07 §9.10, OQ-720) and "+3 Range" →
    `display.range`, plus the family's own lines (Furax's heavy-slam `heavy_eff` 0.90 scoped `heavy_slam`, 07 E-7.16;
    Bo's `heavy_eff` 0.50; Magistar's `initial_combo` 30 and `wind_up` 0.50; Sibear's `wind_up` 0.50). Status `draft`
    (07 §9.10 is a Decision, OQ-720; T28-R1). Sprint speed, parkour velocity and the activation combo tier are
    `ignore_numbers` with their reason. The Ruvox form is `unmodelled`, without effects: its "-35% Max Melee Attack
    Speed" multiplies every other attack-speed bonus and has no construct (T28-R5), and its other lines alone (Impact →
    Puncture `convert_damage`, +3 range) would evaluate the form without its main drawback; its notes give the encoding
    for when the curse has a construct. A "doubles in Incarnon Form" line of a later evolution (Obex Critical
    Coefficient) is excluded until the form has a state (T28-R1); the unconditional part is encoded.
11. **Melee lines** (stat_lines.toml forms): "+N Range" → perk `no_damage_effect` with `display.range` (04 §5.1);
    "+Ns Combo Duration" → `combo_dur_flat` (07 E-7.12); "+N% Heavy Attack Wind Up Speed" → `wind_up` (07 E-7.4);
    "+N Initial Combo" → `initial_combo` (07 E-7.15); "+N% Attack Speed" → `attack_speed` (07 E-7.2); "+N% Finisher
    Damage" → `mult = "finisher"` (Finishing Touch's tier-1 form); "+N% Status Duration" → `status_dur`; "Heavy Attack
    Efficiency set at N%" → `heavy_eff` N/100, `draft` (the weapon's own HAE is 0; "set at" read as an addition,
    UNVERIFIED); "+N% chance of Bleed on Impact Status Effect" → `proc_on_event` `{ on = "proc", on_status = "IMP",
    proc = "SLA" }` (the Internal Bleeding form without its fire-rate factor or exclusive group), `draft` (T28-R6);
    "With Overshields: +80% Heavy Attack Efficiency" → `heavy_eff` with `when = { trigger = "while_overshields" }` (07
    EC-07-17 names Skana's perk: `verified` there, `draft` on Anku). Combo-timer pause while holstered (07 EC-07-24),
    movement, slam radius, follow-through (07 EC-07-57), crowd control, healing and the "Reach 3x Combo" activation
    perks → `no_damage_effect`.
12. **Excluded melee conditions** (no trigger id or gate, no 04 row; 04 §5.3): "N additional Combo(s) on targets
    affected by <status>" / "on undamaged enemies", blocking, channeled abilities, other weapons equipped (Hate's Dread
    and Despair), "per enemy within N m", the final move of a combo, kills of a kind (airborne, slide, finisher, heavy
    attack), ammo pickups. A conditional line whose construct exists (`on_status`, `on_crit`, `on_kill` stacks,
    `armor_level`) is still excluded without a 04 row naming its condition (convention 9; T28-R4): every "With Armor
    over 450" line is excluded alike (Ack & Brunt Templar's Wrath, Bo Stalwart Oak, Obex Armored Finisher, Sibear
    Thane's Wrath, whose +40 flat is not encoded either: 04 §5.13's conditional-flat row names overshields and shield
    break, not armor; T28-R6). "With Melee Weapon Equipped" (the melee held, not quick melee) is excluded too, but 07
    does not model quick melee, so under the engine's model the line would always hold: whether it is a condition at
    all is a spec question (T28-R4), and until it is answered the perks whose damage-relevant line it is (Anku and
    Magistar Edge of Justice ΣAS +0.40, Furax and Hate Swordsman's Flourish p_acc +1.00) are `draft`, not `verified`.
    Bo's Swordsman's Flourish stays `verified`: its page's §Known Bugs L117 says the combo count is unaffected by the
    line, so the exclusion matches the game either way.
13. **Projectile filters**: where a page says the form's spectral projectiles ignore the evolution II flat and the
    form's +100 % (Ack & Brunt L40, Ceramic Dagger L40 and §Known Bugs L107-108, Hate L40, Okina L41), the flat and the
    form's `base_dmg` are one effect scoped `attacks.any_of = ["normal", "heavy", "slam", "heavy_slam"]`: on these
    weapons the data attacks are `normal_attack`, `heavy_attack`, `slam_attack`, `heavy_slam_attack` and the projectile
    (`melee_projectile`) with its explosion (`radial, child`), so the scope matches exactly the non-projectile attacks,
    whether or not the slams keep the `child` role they carry today (T28-R2). Ceramic Dagger's on-shield-break +80
    reaches the daggers (§Known Bugs L108) and is unscoped.
14. **Bindings**: T19b's `check_perks` runs `check_item` on perks, so every literal number of a `verified` perk's
    `upstream` text is bound (`value = { max = …, bind = "nK%" }`), ignored with a reason or inside an excluded line
    (an "unbound_numbers" error otherwise); variant values (`X`, `Y`) carry no number. `no_damage_effect` and
    `unmodelled` perks list their unencoded numbers in `ignore_numbers`.

### Requests and findings for the manager (provisional choices in the files; nothing edited outside T28's directories)

| # | Point | State |
|---|---|---|
| T28-R1 | The engine has no melee Incarnon form state: `compile/scope.rs` `applies_with` reads `FormSel::Incarnon` from the attack role `incarnon_form`, which no melee attack has, and 07 §9.10's "scenario state active for the whole window when the user selects it" has no toggle (00 §6.1 lists only T-39 for Incarnon). An effect scoped `form = "incarnon"` on a melee weapon matches nothing, so the form's +100 % melee damage (Genesis), +40 % attack speed (natives) and the other form lines are applied nowhere; evolution I has no `Build.incarnon` slot (T18b-R2) | 17 forms encoded with `form = "incarnon"` and `draft` (Ruvox's `unmodelled`, T28-R5); Obex Critical Coefficient's "Effect doubles in Incarnon Form" is an excluded line until the form has a state (its unconditional +0.6 is encoded, `verified`), so no T28 effect-smoke problem comes from a form-scoped effect of a perk slot. Request (spec 00 §6.1 / 07 §9.10, then engine): a melee form toggle under which `FormSel::Incarnon` matches every attack of a melee weapon with `line(W)` and evolution I available (and `Normal` none), and the evolution-I perk's effects apply in that state |
| T28-R2 | Form-only melee attacks carry no `incarnon_form` role: `data/generated/weapons/melee.json` Ack & Brunt `spectral_axe` / `spectral_axe_explosion`, Ceramic Dagger and Okina / Okina Prime `spectral_dagger` / `spectral_dagger_explosion`, Hate `spectral_blade` / `spectral_blade_explosion`, Innodem `dagger_projectile` (roles `melee_projectile` or `radial, child`), so they are evaluated as ordinary attacks with or without the Genesis and the form (09 E-9.60: form attacks only when evolution I is available). The slams of those five weapons also carry `child` | not edited (T18's `rules/attack_roles.toml`, T03c's 9-C table; 07 L1368 leaves the Incarnon rows' trigger column to the pipeline's curation). Request: the `incarnon_form` role (or a 9-C trigger) on these attacks; check why their slams are `child`. Convention 13's filter (`any_of = ["normal", "heavy", "slam", "heavy_slam"]`) is correct whether or not the slams keep `child` |
| T28-R3 | Form effects without a data attack: Furax heavy-slam Heat field (50/s, 7 s), Dual Ichor kill Toxin field (350, 440 with evolution II), Destreza's 5 spectral rapiers (04 §2.14 row 153 `no_data_attack`), Thalys' Void shards (75 % trigger damage, x2 eruption, 200 % detonation, crit weak spot: Explosive Growth, Chain Shatter, Void Splinters, Echoes of Rage), Ruvox impale | unmodelled (notes); request: attack records (T18's `overrides/attacks/`) gated on the form and the perks, with 04 rows |
| T28-R4 | Conditional lines whose construct exists but which have no 04 row: Destreza Piercing Stature (ΣSC_rel +0.20 on Puncture proc, 6 s × 5, independent timers), Okina Synergist Surety (`status_dmg` +8 % / +6 % on crit, 10 s × 5, `shared_lose_one`), Ruvox Lethal Impetus (ΣAS +0.15 on kill, 15 s × 3), Innodem Swooping Lunge (A +0.50 on airborne melee kill, 10 s × 3); a spec question: is "With Melee Weapon Equipped" (Anku and Magistar Edge of Justice ΣAS +0.40; Furax, Bo, Hate Swordsman's Flourish p_acc +1.00) a condition at all while 07 does not model quick melee? Under the engine's model the melee is always held, so the line would always hold; 04 §5.3's trigger wording does not list "With …". If it is not a condition, the batch encodes the lines unconditionally; if it is, it needs a gate "melee held, not quick melee" and a 04 row. Until then the lines are excluded and those perks `draft` (Bo's stays `verified`: §Known Bugs L117, the line has no effect in game); and lines that need a gate or predicate first: extra combo points on status-affected or undamaged targets (Dual Ichor, Okina, Sibear, Skana; no construct adds points per hit under a target condition), Ruvox's impaled-target perks | excluded (or `unmodelled` when it is the perk's only line); request: 04 §5.12 rows in the spec round (with T26-R9), then the batch encodes them |
| T28-R5 | Unconditional lines without a construct: Ruvox form "-35% Max Melee Attack Speed", multiplicative with every other attack-speed bonus (`W:Ruvox` L58; ΣAS is additive, 07 E-7.2); Furax Kinetic Killer (CDM0 set to 4x on slide attacks: no set-CDM0 construct, no slide flag, T22-R6); Destreza Decisive Stature (CC0+ = 25 % of the resolved SC, max 0.35: T26-R4's capped `Per::Resolved`); Praedos and Ruvox Shockwave Synergy (4 combo per enemy hit by a slam, against 07 E-7.13's g = 1); Thalys Nimble Scythe (5 combo per enemy hit by a slide attack) | unmodelled (the Ruvox form too: encoding its Impact → Puncture conversion and range without the curse would overstate the form, so it carries no effect until the curse has a construct; its notes give the encoding); request: registry rows / constructs and 04 / 07 rows |
| T28-R6 | Spec-row membership: Flashing Bleed (Furax, Bo 0.40; Magistar 0.50) is the Internal Bleeding mechanic, but 04 §5.3 lists Internal Bleeding, Hemorrhage, Magnetic Welt only; Anku Guardian's Promise is Skana's perk, but 07 EC-07-17 names Skana's only; Sibear Thane's Wrath is a conditional Incarnon flat with an armor condition (`armor_level`, class (c)), but 04 §5.13's row lists overshields and shield break | Flashing Bleed and Guardian's Promise encoded, `draft`; Thane's Wrath's "With Armor Over 450: +40" excluded like every armor-conditioned line of the batch (convention 12; the perk `verified` with its unconditional +20). Spec owner: list them (and `armor_level` in the §5.13 row); then the first go `verified` and the armor lines are encoded |
| T28-R7 | Pages whose notes say an evolution II flat does not work as written: Destreza Weighted Impetus and Piercing Stature ("Bonus base damage is not applied to the melee or the spectral rapiers", L71, L82; L143), Obex Balanced Stagger and Armored Finisher ("Bonus base damage does not function", L48, L57), Okina Seeing Red and Synergist Surety (§Bugs L123: the bonus reaches the spectral daggers, not Okina) | encoded as the line says (every attack), `draft`; request: a game test (an arsenal or Simulacrum hit with and without the perk), then the flat or the filter follows it |
| T28-R8 | Two spec conflicts from the Genesis pages: (a) Ack & Brunt §Known Bugs L112: "The +150 damage of both Evolution II perks is not affected by Stance multipliers", against 07's Decision that the light multiplier S_j multiplies X (E-7.20, OQ-725); (b) 04 §3.4 rule M3 gives Ceramic Dagger, Ack & Brunt and Hate projectiles `single_bucket` (A_m + A_w), but the pages say melee damage bonuses (Pressure Point, Arcane Fury, the form's +100 %) do not reach them, only universal ones (Ceramic Dagger L38-40, L107; Ack & Brunt L38-40, L110; Hate L38-40; Okina L41-44, multiplicative CO) | data follows the spec (the flat inside S_j) and the pages (the filters of convention 13); spec owner: OQ-725 evidence, and M3 / OQ-405 (the projectiles look `universal_only`) |
| T28-R9 | The 18 pages are not in `research/tools/wiki-pins.tsv` or `manifest.tsv` (as T26-R17) | revision ids in the family headers; request to the kit's owner: add these rows (kind `page`, file `cache/wiki/<Page>.wiki`, status `ok`; revid, timestamp, sha1, size, sha256): Ack_&_Brunt_Incarnon_Genesis 2787344 2026-06-20T14:23:35Z 9a1e0c3453c52a25074c36dd1ebd67db33148704 7303 1b0a0bdb19ba706615e62abb16ea6b496ee995cda416c97d10ccc786514d5caf (file `Ack_%26_Brunt_Incarnon_Genesis.wiki`); Anku_Incarnon_Genesis 2810581 2026-09-22T00:42:55Z 1d85104a6d00815da83a1bf8418b93dfacf18337 6776 12e8c273c3264dbf7562e4d370a776a918a15119493841b90e6d6306582f98c0; Bo_Incarnon_Genesis 2824151 2026-11-13T10:45:42Z 86d21986182f8f76f803218ea66e0f0bf51092c4 6932 f856bc97ac06e2e719d747a4fc49e69afff93ded14d1a9225c551680185577d3; Ceramic_Dagger_Incarnon_Genesis 2773637 2026-05-01T20:47:44Z 8ae1b2f9abd09f6a942f19f3aac0d9588da01e47 7887 dc8e69f9abb034a73d8d1b11853d540daacf087f5248b9fca2316f55bc64eb5f; Destreza_Incarnon_Genesis 2822192 2026-10-28T22:18:52Z afe5f0c752a026d63d7a8891ed1c93981252d1b1 13632 5bfb35aacd4a042f85751664966222924a133d788ee1d255d89ed49eda6e1920; Dual_Ichor_Incarnon_Genesis 2824772 2026-11-18T09:09:31Z 03a277d663349c14f0fbd92a8214e1ec6a034936 8764 97783c09525b736b34a0be821c848562b0d89d77a0d7ef04d6b05ca6127e31b9; Furax_Incarnon_Genesis 2815777 2026-10-04T15:58:48Z 8fb0def090fc0277a5decd98ae006cbc72a20364 7991 4d143898c025797eb2f9813ad05647fd396a6fc1fff45bf93adc3bfc79e8ba68; Hate_Incarnon_Genesis 2797300 2026-08-06T18:55:22Z 93f27a37c3d699e76690643ca5e7a43887bf9d8f 6527 29d8ca88cdf2be563e90c856744ae1bb74f1428e56422cde4edf4fb5c87127f4; Magistar_Incarnon_Genesis 2773442 2026-05-01T15:39:28Z dad6f00de5e886a2021410c670cd3d437d4d5749 8149 5f44b750357a6d770165367cf7a4bea0d7db53593ce50fca34b09f94dd6b8d55; Nami_Solo_Incarnon_Genesis 2822005 2026-10-27T12:37:05Z 0c050ffe42225efdc86ae42b4e58ef8b30cb8849 6586 3170c6eb482cc1820f04c21c512669872771c86c734509eb2fdce7b9c17cb721; Obex_Incarnon_Genesis 2822194 2026-10-28T22:27:13Z e4ed2cedcb347e32521eca0fa00b13a51f3bfe46 7244 19e5e42ce6c8d85042a7147a439ead74d71e401862391c4a070682f54244d95a; Okina_Incarnon_Genesis 2823917 2026-11-11T04:30:18Z a6472af8ae6dd29b4647bbadd49e1a413759ce54 7814 1370ccdb5f7c7be41bb0b1314cb95cdcae58a53c3bdb10a26d59dfbf33db3ce9; Sibear_Incarnon_Genesis 2773653 2026-05-01T23:27:13Z aad0a07a5a41e6267050dfb67326f3679a58b585 5939 09f9ccbbae570af39abbe015d1dc0474bb8c48a56282d6d27dc616896a07dc4e; Skana_Incarnon_Genesis 2817313 2026-10-09T10:07:46Z 824abfa7e997feece9081b0c9fee059763bea4f2 6733 e85f6b3fb6249d6574445ce78e3f7bbb4c190da31134b76c9ab181eded4f6f84; Innodem 2824288 2026-11-14T16:46:11Z 5b8a3f1c48adc49086d76f4be9fcc25bb1c5dd4d 13246 9b14b684ce779b6d67cc2657bab6b23b52724fbbee347468d4efa66dbeb44865; Praedos 2817314 2026-10-09T10:10:13Z 18b90d61744c922b5cf04bb8d9cabb4cdccc7b0e 11164 0a9cf926e135f25ecb0bad0ebd9761312f21db176de4b4424742d3eb772cf5e2; Ruvox 2825495 2026-11-24T23:49:16Z 301cb77dee14d5a31cd0194d1815032fcfe1fad8 9814 f8003820ac487312aabbd69830977cd1ec3329b4a89071b60b163ba9e388b9c5; Thalys 2817401 2026-10-10T05:13:56Z 0db10dba56c8ec5883b6fdfff0015a462697607a 12459 9adee083de029f29049370e8a92530f5584bf6c45bb0822387588434009b6a5c |
| T28-R10 | effect-smoke's N_MECH check (`xtask/src/effect_smoke.rs` step 3) puts every item without a compat slot, Incarnon perks included, into the "any" pool of every weapon, although a perk can only be chosen on its family's variants. The base branch already reports 35 problems (Valkyr Talons, Exalted Blade and 33 other melee or exalted weapons at 17 mechanic signatures, N_MECH 16; from the T23 / T29 merges); T28's first version added two signatures (Flashing Bleed's `proc_on_event`, Ruvox form's `convert_damage`) and put all 237 weapons over 16 (202 more problems). Since the review round the Ruvox form carries no effect, so T28 adds one signature: no weapon below the limit crosses it, and the problem count is the base's 35 (those 35 weapons are at 18 instead of 17) | not edited (T19c's file). **Merge blocker**: the acceptance `cargo xtask effect-smoke --dir incarnon/melee` fails with these 35 problems until T19c (or the integration) fixes the base's 35 (the dev line's 40836ff, "N_MECH pool honours weapon-named mods", may already do so) with enough margin for the one T28 signature; request either way: a perk joins only the pool of the weapons whose `incarnon` line holds it |
| T28-R11 | T26's family files were authored before T19b's `check_perks`; with it, a `verified` perk whose `upstream` text holds an unbound literal number (Phenmor Rapid Wrath "+20% Fire Rate", Swift Deliverance, Retribution's Vessel, Survivor's Edge, …) is a `data.check.unbound_numbers` error | checked: T26's `incarnon/primary/` added to a scratch copy of T28's curated tree, `wfd-datagen check --curated <copy>` reports 75 `data.check.unbound_numbers` errors (Boar Reified Bane, Boltor Swift Deliverance, Braton Munitions Grit, …), no other error. For the T26 merge: bind those values (convention 14). Review round: rechecked on the dev line at 54575a6 ("Merge T26", T26 with its review fixes): `wfd-datagen check` there fails with the same 75 `data.check.unbound_numbers` errors, all on T26's `incarnon/primary/` perks (Vectis Critical Parallel, …), with or without T28's files; T28's files add no error. So `build` fails on that line and T28's acceptance could not be re-run on it; whoever merges T28 onto it needs T26's bindings first |

### Acceptance

| Command | Exit | Result |
|---|---|---|
| `cargo run -p wfd-datagen -- check` | 0 | 392 warnings (62 new: 44 `conditional_line_excluded`, 18 `fingerprint`, one per family file, T18b-R1) |
| `build --offline` into `data/generated/` (twice: the report's "New items" compares with the previous output), then `--out target/gen`, `diff -r target/gen data/generated` | 0 | identical; regenerated and committed (`items/incarnon.json`, `weapons/melee.json` `incarnon` on 28 weapons, names, stable keys, report, manifest) |
| `cargo run -p wfd-datagen -- report --coverage data/validation/coverage/T28.toml` | 0 | `incarnon 151 modelled, minimum 151 ok` |
| `cargo xtask effect-smoke --dir incarnon/melee` | 1 | 178 ids, 88 perks evaluated (every perk of evolutions II-V with damage effects), 102 effects probed in and out of scope, all `ok`; 27 evolution-I effects of the 17 draft forms not probed (no perk slot, T18b-R2), so "every item reaches its declared stats in scope" is unproven for the forms (they are `draft` and match no attack until T28-R1). 35 problems, all N_MECH pool problems of the base's 35 weapons (T28-R10): **merge blocker**, not fixable in T28's files |

DoD (work-breakdown.md §2.3): `cargo fmt --all --check` 0, `cargo clippy --workspace --all-targets -- -D warnings` 0,
`cargo xtask spec-sync --check` 0. `cargo test --workspace --no-fail-fast` fails in 7 tests, all of which fail the same
way on the base branch without T28's files (checked with the T28 changes stashed): `wfd-engine --test spec_conformance`
`every_document_id_has_a_twin_and_every_twin_a_document_id` (TV-04-52, TV-04-53, TV-04-54 have no entry in
`04.toml`) and `xtask` `spec_vectors::tests::the_workspace_twins_are_in_sync` (the same twins), and five `xtask`
`effect_smoke::tests` (`smoke_serration_passes_and_conditions_are_forced`, `smoke_dynamic_terms_and_counters_pass`,
`smoke_equips_an_exalted_augment`, `smoke_evaluates_a_placed_item_of_each_kind`, `smoke_probes_banes_on_their_faction`)
that assert no problem on the committed data and meet the base's 35 N_MECH problems (rerun after the review round:
the same 7). With T28's data these five pass once the base's 35 are fixed with room for one more signature, or T28-R10
narrows the pool. Every other test passes. Licence: AD-11 interim rule (wiki values, CC BY-NC-SA, as for every
curated file).

### Review round (2026-12-02)

An independent review raised six issues; all were checked against the files, 04 §5.3 / §5.13, 07 and the engine's
`compile/scope.rs`, and all six hold (the first one in part):

1. Obex Critical Coefficient's form-scoped `cd_base_add` matched no attack (an effect-smoke problem of T28's own):
   "Effect doubles in Incarnon Form." is now an excluded line, the unconditional +0.6 stays, the perk is `verified`
   (T28-R1). The N_MECH pool problems cannot be fixed in T28's files (T19c's xtask): with the Ruvox form unmodelled
   (item 4) T28 adds one signature and the count is back to the base's 35; T28-R10 is restated as a merge blocker. The
   unprobed evolution-I effects need T18b-R2's slot; noted in the acceptance row.
2. Projectile filter: the two complementary effects (`none_of = ["melee_projectile", "child"]` + `any_of = ["slam",
   "heavy_slam"]`) are one effect scoped `any_of = ["normal", "heavy", "slam", "heavy_slam"]` on Ack & Brunt, Ceramic
   Dagger, Hate, Okina (7 effects removed); it no longer depends on the slams' `child` role (convention 13).
3. "With Melee Weapon Equipped": restated in T28-R4 as a spec question; Anku and Magistar Edge of Justice and Furax
   and Hate Swordsman's Flourish are `draft`. Bo's Swordsman's Flourish stays `verified`: its page's §Known Bugs L117
   says the line has no effect in game, so the exclusion is right either way (convention 12).
4. The Ruvox form is `unmodelled` without effects until its attack-speed curse has a construct (T28-R5); T28.toml's
   minimum goes from 152 to 151 with an `allow_unmodelled` entry (the batch is not merged, so no merged minimum drops).
5. Conventions 1-9 are restated in this section; the family headers cite this section only.
6. "With Armor over 450": one rule, excluded everywhere; Sibear Thane's Wrath's +40 flat is excluded like Ack & Brunt's,
   Bo's and Obex's lines, and the perk is `verified` with its unconditional +20 (convention 12, T28-R6).

Statuses after the round: 71 verified, 34 draft, 46 no_damage_effect, 27 unmodelled.

---

## 2026-12-02 · Integration · T26b, T19c, T27, T28

Merged in the order T26b, T19c, T27, T28 (merge brief of the manager). Conflicts: `CONTRACTS.md` (every section kept, in
merge order) and `data/generated/` (taken from one side and rebuilt once after the last merge: `wfd-datagen build
--offline`, 703 weapons, 2054 items, T26's 161, T27's 170 and T28's 178 perks; a second build into `target/gen` is
identical except the "New items" list of `REPORT.md` / `report.json`, which a build compares with the stable keys of
the tree it reads). `xtask/src/effect_smoke.rs` merged without a conflict and keeps 40836ff's weapon-named mods.
`wfd-datagen check` exits 0.

Changes to `xtask/src/effect_smoke.rs` (T19's file; T26b-R1, T27-R7, T28-R10, and two smoke problems the merged data
showed; no frozen interface, no test changed):

1. **N_MECH superset from the engine's allocation pool** (step 3; ruling "Rulings on the curation batches T20-T25 and
   T29" item 3, T23-R2). A weapon's pool is now `wfd_engine::compile::sources::allocation_pool(b, w, build(b, w))`
   (09 legality per item: weapon mods by slot, compatibility nodes, named weapons and tags, E-9.4, E-9.8; weapon
   arcanes by the arcane slots of the weapon's families, E-9.30; frame mods, auras, arcanes and shards) plus every
   evolution of the weapon's own Incarnon family (`WeaponDef.incarnon`, E-9.60; evolution I too, which the allocation
   leaves out) plus, on every weapon, buffs, custom stats and set bonuses. Before: an Incarnon perk or a weapon arcane
   joined the `"any"` pool of every weapon and an exalted weapon took the union of three slots. Result on the merged
   data: at most 11 signatures (Neutralizer), 0 N_MECH lines (237 before the change, all 35 exalted weapons at 18).
   Nothing is left for T19d on this point.
2. **Per-variant value 0** (T26-R1): an Incarnon perk is not tried on a carrier where one of its effects has a
   per-variant value of 0 (Crimson Overture on Telos Boltor and Boltor Prime, `W:Boltor_Incarnon_Genesis` L58-64),
   unless every carrier is such a variant. The 2 Crimson Overture lines are gone.
3. **Set members with the bonus held fixed** (T23-R15, option 2 of the request): a member of a set with a bonus is
   probed on the bundle without that bonus in both builds; the bonus is probed in the set run. The 20 Gladiator,
   Nira's and Vigilante member lines are gone.
4. **Augments on their own weapons** (part of T29-R13): a weapon mod that names weapons and no category node is also
   tried on those weapons, after the reference weapons (09 E-9.4). Critical Precision (Tiberon) now passes.

`cargo xtask effect-smoke` (full run) after the changes: 1077 items evaluated, 1347 effects probed, 91 not probed,
3042 mechanic ids distinct, at most 11 signatures; evaluated per kind: weapon_mod 486 (507 with effects), stance 0 (0),
weapon_arcane 39 (39), frame_mod 32 (32), aura 17 (17), frame_arcane 24 (24), shard 9 (9), shard (tauforged) 9 (8
compared), incarnon_perk 287 (304; the 27 evolution-I effects are not probed), buff 145 (145), custom_stat 26 (26),
set 3 (3). Every kind with effect-bearing pool items has a non-zero count (T19c-R1); stance has none yet.
6 problems remain, all T29-R13 tool gaps on `draft` T29 augments, which need more than a small fix and stay for T19d:

| Item | Problem | Why |
|---|---|---|
| Pain Points, Precision Strike | "no change of its target … (in scope)" | `Cond::Attack` is not evaluated (T06 request 3) |
| Range Advantage, Spring-Loaded Broadhead | "scope matches no attack" | the smoke sets no T-27 distance for a `scope.hit` distance |
| Wild Frenzy | "scope matches no attack" on Grakata and Prisma Grakata too | the Grakata has no `alt` attack in the bundle: the augment adds the secondary fire; no construct for an attack granted by a mod |
| Higasa Serration #e1 | "scope matches no attack" on Higasa too | the Higasa's attacks are `auto` and `charged_shot`, no `alt` role; a data question for T29b |

DoD on the merged tree: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo xtask
spec-sync --check` and the frontend lint, typecheck and tests pass; `report --coverage` exits 0 for T20-T29;
`effect-smoke --dir incarnon/primary|secondary|melee` exit 0 (98, 101 and 88 perks evaluated). `cargo test
--workspace` fails one test: T19c's `effect_smoke::tests::smoke_full_run_evaluates_every_kind`, which asserts no
problem on the committed data and meets the 6 lines above (T19c ran it on a base without T23, T25, T26 and T29). Left
failing, not weakened: it passes once T19d closes T29-R13 (or T29b changes the items).

---

## 2026-12-02 · Manager · Rulings on T19c, T26, T26b, T27 and T28

Input: the requests of T19c, T26, T26b, T27 and T28 (sections above) and a read-only triage against the merged dev
branch (`docs/project/inputs/curation-triage-T26-T28.json`, run wf_9c7b8d90-3c7; 42 requests, every claim verified).
T26b, T19c, T27 and T28 merged at 15072e6 with the integration fixes recorded in "2026-12-02 · Integration · T26b,
T19c, T27, T28".

1. **Accepted, resolved by the merges**: T19c-R1 (every item kind with effect-bearing items has a non-zero evaluated
   count; stances have none yet), T26-R1, T26-R14, T26b-R1, T27-R7, T28-R10, T28-R11. The stale notes they leave
   (`incarnon/primary/boltor.toml` Crimson Overture, `coverage/T26.toml`, `coverage/T27.toml`) go to T29b.
2. **To the next spec round** (with open-items §17 and §18; input: the triage's 14 `spec_questions`): T26-R3 … R9,
   R11 … R13, R15, R16, R18; T27-R2 … R6, R9; T28-R1, R3 … R8. **Critical, common builds: T28-R1.** 07 §9.10 calls the
   melee Incarnon form "a scenario state active for the whole window when the user selects it", but no toggle selects
   it and no melee attack carries the form role, so every melee Genesis +100 % melee damage and native +40 % attack
   speed applies nowhere. The round adds the toggle (00 §6.1) and the form rule (07); the derive side (the
   `incarnon_form` role on form-only melee attacks, T28-R2) and the data follow. Major, common builds of the named
   weapons: the missing 04 §5.12 rows for conditional Incarnon lines with an existing construct (T26-R9, T27-R4,
   T28-R6) and "With Melee Weapon Equipped" (T28-R4).
3. **Tools** (T19d is running; whatever it does not cover goes to the next tools follow-up): T26-R2 (`curate render`
   and `rebind` accept an Incarnon family file), T26b-R2 (the auto-patch refuses to patch when an `ignore_numbers`
   token outside an excluded line changes value; binding fields for mechanic and condition parameters later), T26b-R3
   (`bind_scale`, optional).
4. **Derive**: T28-R2 (the `incarnon_form` role on the form-only melee projectiles) after the spec round's T28-R1
   answer, with T18c's role work or its follow-up.
5. **Effect constructs**: T26-R10 (the Torid Incarnon form's ΣMS multiplier, which the spec already decides) needs a
   registry row: T13d if it has room, else the next constructs follow-up. T27-R8 is T13d's (already ruled).
6. **To T29b**: the stale notes of item 1; the 39 unpinned wiki pages (T26-R17, T27-R1, T28-R9) with the pins of
   open-items §17; the encodings the spec round enables.
7. **Applied by the manager**: work-breakdown.md's T23 row no longer calls Devouring and Overwhelming Attrition
   arcanes (follow-up (b): they are Laetum's Incarnon perks, encoded in T27's `laetum.toml`).

---

## 2026-12-02 · T15b · EV window walk

T15b implements the window walk of 08 E-8.12 (`ev::window_exact`), Heat in the window (E-8.5, E-8.6 through prefix
products, the pool of E-8.8 and the T-43 external episode; `ev::heat`), the evaluation units of 08 §9 and `Engine::ev`
(`ev::group`), the bins and curves of 08 §8.1-§8.4 (`ev::series`), the window chain of a class (b) condition (E-8.15,
`ev::window_exact::CondWalk`), and the outcome of the spec round on the T15a/T16 requests on the EV side (docs a4468f5).
Affected tasks: T15c (`Kernel::score` and TTK on the walk: `UnitPrep`, `window_exact`), T16b (the MC side of the per-unit
trigger forms, M_tick and Encumber on derived instances), T17 (probes and `CalcReport` read `EvOut`; the deviation
flag's G-20 to G-25).

### Additions (T15b's files; nothing frozen changes)

| Item | File | What |
|---|---|---|
| `WindowReq`, `WindowOut` (`landed`, `dps_window`, `pending`, `direct`, `dot`, `heat`, `per_type`, `per_source`, `per_attack`, `bins`, `series`, `uptime`, `crit_tiers`, `tier_w`, `events`, `add`), `EventRec`, `window_exact` | `ev/window_exact.rs` | E-8.12 on a prepared unit, one view: the state before each proc event from the earlier events (E-8.4 by a backward scan bounded by the longest duration; E-8.27 with the forced ragdoll of melee strikes per instance part; E-8.5/E-8.6, T-43 external Heat live at k_h = 4; the E-8.15 chains; the `counter_bonus` counters; s_flat; the shot's sniper multiplier and reloaded fraction), the event by the kernel with L3's gates and the build's switches split and the evaluator's dynamic terms re-resolved (engine.md §7.4, 08 §5.10), every DoT registration tick by tick at its landing point (E-8.11: survival, two-time conditional, ELE/GAS "+1" once per landing point and processing step, P2 or the P4c of one event, X̄ η-weighted, presence with R̄), the Heat pool, the pending DoT (08 §4.6) and the curves |
| `event_units`, `InputAcc`, `shot_miss`, `inst_p`, `xh_p`, `p_miss`, `count_within_p`, `count_within_period`, `EnervateUnit`, `enervate_forward`, `CondWalk`, `CounterWalk` (private), `forced_ragdoll`, `ragdoll_entry`, `external_heat_x`, `steady_heat`, `fresh_heat`, `fresh_heat_event` | `ev/window_exact.rs` | the per-unit trigger forms of 04 E-4.9 / 08 E-8.15 as revised (one function the window chain and `ev::steady` share; the shot unit from the kernel's per-branch products, an input unit over all its strikes), the E-8.15 chain over (k, t_l, c, r) with the per-shot miss step and uses weighted by the shot's hit probability, the counters of 04 E-4.21 / 07 §7.5 along the walk, 04 E-4.21's forward pass, E-8.27's r_f, the T-43 inherit factor of an own Heat proc (03 §6.3, §10.3), E-8.14's Heat window means (delayed children's events included, s_flat per pulse) and the Heat credit of `hit_fresh` |
| `HeatTrack` (`push`, `presence`, `omega`, `iota`, `k0_law`, `strip`, `strip_without`), `HeatEvent`, `HeatParams`, `pool_pulses`, `external_pulses`; re-exports `strip_counter`, `steady_strip` (R-T15a-3) | `ev/heat.rs` | E-8.5, E-8.6, E-8.8 (TV-08-06 (a), (b) exact; a brute-force enumeration test) |
| `UnitAttack`, `FiringPlan`, `UnitPrep` (`new`, `assemble`, `cx`, `links`, `child_n`, `events`, `zero_delay_links`, `child_times_at`, `child_slots`, `source`), `EventKind`, `WalkEvent`, `timelines`, `evaluate`, `SteadyMetrics`, `steady_metrics`, `hit_fresh_unit` | `ev/group.rs` | 08 §4.1-§4.3, §9 (T-22 combined units on one timeline, T-22 off member by member, a child member on its parent's schedule with only its own instances: window, steady metrics and `hit_fresh`); `Engine::ev` (`hit_fresh` summed over a T-22-off group's units, E-8.23; Kohm `dmg_per_mag` from `dmg_per_shot_η`, 08 §8.5) |
| `Bins`, `crit_tiers` | `ev/series.rs` | 08 §8.1 bins on the grid (TV-08-27), the bin averages of §8.3, §8.4 |
| `benches/window.rs` | (T15c's file, created for T15b's acceptance like T15a's `steady.rs`) | `window_exact` and `Engine::ev` on the 00 §3.8 scenario |
| section `08 EV window walk (T15b)` | `spec_constants.rs` (T13's) | `EV_HEAT_PULSE_STEP_US` (03 E-3.7, 08 E-8.8), `EV_HEAT_IGNITION_EPS` (08 E-8.8), `ENCUMBER_TYPES` (02 E-2.17) |

### Edits in other owners' files (each with a test)

- `lib.rs` (T17): the body of `Engine::ev` is `ev::group::evaluate` (R-T15a-5; the label `T15a` of its doc changed).
- `ev/kernel.rs` (T15a): `EventEv.{heat_xeta, tiers, tier_w, child_units, units, child_per_type}`,
  `InstanceEv.{heat_xeta, unit}`, `InstanceSummary.unit`, `UnitTrig`, `XhUnit`, `MAX_XH_UNITS` (the trigger-unit view
  of an instance: its own A_s, P(no proc), P(plain) without its extra hits' procs, which are units of their own, and
  its extra hits); `UnitZ`, `EventUnits`, `branch_units` (the no-success products of the shot unit and of the event's
  part of an input unit, formed inside each RAG branch and mixed after, as `mix_events` mixes the gate branches: 08
  E-8.15, EC-08-61; test `ev::window_exact::tests::shot_unit_products_inside_each_branch`); `child_event` (a
  delayed child's own proc event, R-T15a-12 (b) in the window walk); `mix_list` (the instance mixing of `mix_events`
  for both lists); M_tick applied to every DoT registration, Heat value and Blast host hit of an instance (ruling 2);
  the `child_instances` doc after 06 E-6.24's revision.
- `ev/steady.rs` (T15a): `strip_counter` counts an ignition at the consumer's own time that precedes it as a young
  episode (E-8.6 "each ignition event e < τ" in the order of 4.3; it was put at k_h = 4: a bug for DUPLEX and
  instant bursts; test `ev::heat::tests::a_same_time_ignition_is_a_young_episode`); the trigger rates rewritten on the
  per-unit forms (`period_units`, `trigger_per_period` with `count_within` exact over the period's units, `next_shot_after`
  as its inner trigger's units, the first/last-shot marks from the 06 §10.4 fractions, `combo`/`while_*` no events);
  `cond_states` takes the per-use product for a single refresh stack consumed by the next shot or heavy (TV-04-54) and
  the per-shot renewal for `reset_on = (on_miss, count)` (TV-08-34 (b)); `EventCounts::of` adds the forced ragdoll of
  the strike (R-T15a-8); `s_flat_points` takes the real schedule for `dps_sustained` (R-T15a-9).
- `ev/steady.rs` (T15a), also: R-T15a-12 (b) in full: `DelayedChild`, `UnitKids`, `SteadyIn.{delayed, root_member}`,
  `SteadyView.{delayed, child_events, child_arrivals, slots}`, `SteadyOut.kohm_eta`, `steady_build_unit` (ranged and
  melee; `steady_build_children` is its zero-delay form): the period extended by the delayed children's events at
  each parent slot's offset plus the delay (each with its own arrival state in the periodic list, its procs in the
  status timeline, its damage and DoT in `SteadyView::delayed`), a child-only unit (T-22 off) on its root's period
  without the root's instances; the trigger units of the child events (`period_units`, units of their own) and an
  input unit over its strikes; the `counter_bonus` counters in the arrival state (`steady_counters`: E-4.21's renewal
  mean for Enervate-type counters, the magazine mean for `reset_on = reload`, input and throw counters per slot from
  `schedule_count`); the per-use product with uses that consume only when the shot hits, the miss renewal with the
  `shared_lose_all` expiry and the ordinary form at P(miss) = 0; the Kohm burst view at η_pel·P_max (08 §8.5).
  Tests `ev::group::tests::{delayed_children_in_the_steady_metrics, child_only_unit_has_its_own_steady_metrics,
  steady_with_zero_delay_children, tv_00_01_step_10_state_b}`.
- `ev/cond_stacks.rs` (T15a): `consume_units` (E-8.15b's per-use product; `p_miss`: a use consumes only when its
  shot hits, 04 §5.12), `reset_shot_cycle_mean` (`expire`, `None` when no shot misses, `RESET_CYCLE_CAP`, the
  quasi-stationary close of a long cycle).
- `ev/hit.rs` (T15a): `hit_fresh_event` (`hit_fresh_unit` on a given event: a child-only unit's first child event).
- `ev/distinct.rs` (T15a): `EncInstance`, `encumber_pass` (02 E-2.17 over extra hits and Melee Duplicate copies, TV-02-12's
  new rows), `PassStep`, `encumber_presence_pass` (08 E-8.2's (z°, z¹) pass, TV-08-35).
- `ev/gates.rs` (T15a): the binary form's doc (01 E-1.14 `binary`, gap G-25); the code already did it.
- `ev/joint.rs` (T15a): `CritModel::of` reads `CritResolved.cc_set` (R-T15a-10); the comparison heuristic is gone.
- `resolve/mod.rs`, `resolve/point.rs` (T13): `CritResolved.cc_set: Option<f64>` (R-T15a-10); `StatusResolved.sc_listed`
  (the listed SC0's share of SC, which alone the Kohm family divides, ruling 3 (g); the kernel uses it, the MC side is
  T16b's); `ResolvedAttack.twice: TwiceTicks` with `m_tick()` (the `dot = "twice"` groups' factors of the resolution:
  the M_tick carrier of ruling 2, engine.md §4; L3 fills it from the groups' `mult.<n>` rows, so a pin or a T-02 point
  mass is in it and a gating switch is the evaluator's branch). Test `ev::group::tests::m_tick_and_a_class_u_switch_in_every_mode`
  (also the EV test of ruling 3 that splits a class (u) switch under `all_max` and `none`: 1.45 and the seed × tick
  mixture 2.575, not 1.45², in every mode; Vauban under `all_max` 1.25 and 1.5625).
- `mechanics/mod.rs` (T14): `call_order` ranks a `proc_on_event` on `hit` before Internal Bleeding, Hunter Munitions and
  Encumber (R-T16-2, 02 §4.8 steps 8-9). `mechanics/proc_on_event.rs` (T14): the MC triggers of E-2.15 and E-2.17 count
  the procs those members added (`McSink.forced`, `mc/events.rs`, T16's: a new field with its default). `mc/tests.rs`
  (T16): `tv_02_26_mc_random_type_and_chance_procs` un-ignored; it read the Encumber member's diagnostics at index 2,
  which is 1 (the test never ran). The TV-02-26 MC case is `external` on it.
- `mechanics/conditions.rs` (T14): `count_within` keeps its window after firing (04 E-4.9, OQ-443: every k-th or later
  success within Δt fires; its test extended).
- `mc/sim.rs` (T16) `child_gate` and `wfd-model` `AttackRoles::STUN_GATED` (T01a): doc comments after 06 E-6.24's
  revision (the stun gate is on the children of the stun-gated attack).
- `crates/wfd-engine/Cargo.toml` (T17): `[[bench]] name = "window"`.
- Twins (T09's): the 7 `pending = "T15b"` vectors are `external` cases on T15b's tests (TV-08-03 EV, -05 EV, -06 (a),
  (b), -12 (a), (b), -18 EV, -20 EV, -27); TV-08-12's compat case is `pending = "T17"` (the D-086 credited accounting
  is T17's compatibility profile). New twins: TV-02-12's three rows of extra hits and copies and TV-08-35's two EV
  cases `pending = "T16b"` (the E-2.17 helpers' unit tests in `ev::distinct` check the values, but the evaluator does
  not call them, R-T15b-1), their MC rows pending T16b; TV-04-52 to TV-04-56 (external), TV-08-34 (a) and (b)
  (external) with the MC case pending T16b. `pending_t15b`: 0 cases. Stage registry: `heat_strip_counter` already
  takes the window inputs (T15a), so T15b adds no entry (P3-5).

### Choices where the spec leaves room or the implementation approximates (documented in the code)

1. The walk runs once per view (the overguard view has its own caps and no ragdoll; the other views share the status
   timeline but are walked separately, the cost ×views).
2. A delayed child's event uses the child attack's mean resolution (no gate split, no dynamic deltas); the zero-delay
   children of a root that is not a member (a child-only unit) are events of their own at the root's hit time, one per
   child link.
3. Heat: v^ign and v^live (E-8.8: the seeds' Heat indicator fixed at 0 and 1) scale the event's v by the plain event at
   the state with the episode dead and live, when the attack has a CO term; the pulses' enemy factor is that of the
   member whose Heat source sets D (08 §5.4) and the pulses are credited to it; under T-43 external Heat every own
   proc's v and X̄ take the external source's E^dot_HEA = v and F_tick = F_inh (03 §6.3, §10.3; compat D-028) as the
   ratio of their X to the own one (`external_heat_x`; T-26 heat inherit outside T-43 is not in the kernel's v, a T15a
   item); pending pulses are bounded by the horizon.
4. E-8.15 chains: independent timers that also carry `consume_on` or `reset_on` walk a single t_l with
   `shared_lose_all` expiry (every stack expires D after the last gain); the refresh form is used when one gain fills
   the cap, except under `shared_lose_one` with m ≥ 2; value decay is not applied in the window chain; a `consume_on`
   use consumes with the probability that its shot hits (04 §5.12 Sagek Prime; open-items.md §17 Gotva/Sagek).
   `counter_bonus` counters (they were 0 in EV before): the window walk sets `PointState.counters` before every event
   of their attack (`CounterWalk`): input and throw counters from the schedule record (`schedule_count`), hit
   counters (Secondary Enervate, Hata-Satya) by E-8.15's forward chain over (h, b) along their hit units, P(k ≥ K | h)
   from the kernel's value at h̄ shifted linearly by the counter's crit-chance step (exact in the linear range of
   02 E-2.7 without Puncture), the event evaluated at E[h] (exact for E[c] without Vigilante); every instance of one
   event reads h before the event, an extra hit raises h and never b, an input counts at its first strike, a
   zero-delay child reads its root's counters (open item 04 E-4.21 for the per-unit rules). The steady view: E-4.21's
   renewal mean (`enervate_mean`, one pellet per unit), `reset_on = reload` the magazine mean, another hit counter its
   cap (0 when unbounded); input and throw counters per slot. Tests
   `ev::window_exact::tests::{enervate_counter_along_the_walk, input_and_throw_counters_come_from_the_schedule,
   the_walk_sets_the_counters_of_its_attack}`.
5. Trigger units: the shot unit's probabilities are products over its pellets formed inside each RAG and gate branch
   and mixed after (`EventEv::units`); its `on_status(s)` is the π' of the kernel's E-8.2 pass, which takes the
   Encumber proc per instance as independent (T14's approximation, open-items.md §11) and lands none on extra hits, so
   the exact E-2.17 coupling (`encumber_pass`, `encumber_presence_pass`, unit-tested on TV-02-12's rows and TV-08-35)
   is not in the evaluator: those twin cases are `pending = "T16b"` (R-T15b-1). An input unit (`hit_unit = input`)
   spans the proc events of one melee input, finished at its last strike when the next input starts (`InputAcc`); a
   delayed child's event adds nothing to an input unit.
6. `Engine::ev`: `WindowFast` falls back to `WindowExact` (T15c); the layered view walks the armor view's quantities and
   has no `ttk` (T15c); `form_duration_s` is absent (not computed); the steady metrics of a T-22-off unit with several
   members are the sum of each member's unit (a child member on its root's period with its own instances only, 08
   E-8.14 child unit), a combined unit's include all its member children (zero-delay and delayed); `hit_fresh` sums
   the units of a T-22-off group; the per-attack shares of 08 E-8.23 are `WindowOut::per_attack` (the frozen `ViewEv`
   has no field for them, R-T15b-5); delayed children's damage is `child.<slug>` in the breakdown and their final
   types are in `per_type` with the zero-delay children's.

### Requests to the manager (work-breakdown.md §2.4)

- **R-T15b-1 (open items of open-items.md §17, applied as the manager note says; twins re-pointed after review).** 02
  E-2.17 `w_i'` (open item 6): `encumber_pass` takes the conditional existence of the proposed fix (1 for the parent chain and the parent's extra
  hits before i), which coincides with the text on TV-02-12's rows. 04 E-4.9 / 08 E-8.15 `on_plain_hit` of a Xata's
  Whisper extra hit under Encumber (open items 4 and 5): `xh_p` returns 1, the text as written, since the kernel lands
  no Encumber proc on extra hits (marked in the code). 04 E-4.21 / 08 E-8.15 Enervate per-unit rules (open items 1, 2):
  `enervate_forward` follows the text (extra-hit units raise h, never b; TV-04-56 (d)); the child-unit, once-per-grid-
  time and per-position steady rules of the proposed fix are not implemented, because the kernel's Enervate counter is
  T14's homogeneous renewal. 03 §9.8 (open item 3): no seed is formed for an Encumber proc on an extra hit (the kernel
  lands none). Proposed: wire Encumber on derived instances into the kernel's event pass (the `encumber_pass` /
  `encumber_presence_pass` functions) after the next spec round settles items 1-3, together with T16b's MC side. Until
  then the EV rows of TV-02-12 (extra hits, copies) and TV-08-35's two EV cases are `pending = "T16b"` with that note
  (they were `external` on the helpers' unit tests, which the evaluator does not call); the manager may re-point them
  to the task that wires the kernel.
- **R-T15b-2 (done after review: R-T15a-12 (b) in the steady evaluation).** Delayed children are events of their own in
  the window walk (`child_event`) and in the steady period (`ev::steady::steady_build_unit`: each at its parent slot's
  offset plus its delay, at the parent's rate, with its own arrival state), and a child-only unit (T-22 off) has its
  own steady metrics on its root's period. T15c's `Kernel::score` of units reads the same `steady_build_unit` (its
  section: "as T15b does in `Engine::ev`").
- **R-T15b-4 (ownership, as R-T15a-11).** `crates/wfd-engine/benches/window.rs` is T15c's file (work-breakdown.md §8);
  T15b created it for its own acceptance line. Proposed §8 amendment: "T15b creates `benches/window.rs`, T15c extends
  it".
- **R-T15b-5 (frozen DTO).** 08 E-8.23's per-attack outputs (the members' shares of a combined unit's landed damage)
  are `ev::window_exact::WindowOut::per_attack`; `wfd_model::api::ViewEv` has no field for them. Proposed: T17 (the
  report) adds the field through §2.1 or reads `WindowOut` directly.
- **R-T15b-3 (performance, informational).** `cargo bench -p wfd-engine --bench window -- --quick` (load of the shared
  machine): `window_exact` on the 00 §3.8 scenario (225 events and their Slash ticks, armor view) 3.95 ms [3.79, 3.99],
  about 17.6 µs per event against engine.md §13's 0.2 µs; `Engine::ev` with two views 10.0 ms. Most of the time is the
  kernel event (≈3 µs) and the tick states (a live count per tick); T37's tuning and T15c's `WindowFast`. After the
  review fixes (load average ≈ 4): `window_exact` 3.93 ms [3.79, 3.96] (17.5 µs per event), `Engine::ev` 8.18 ms
  [8.18, 8.20]. The walk's live counts are a backward scan per consumer bounded by the longest duration, not a
  two-pointer cursor (module doc corrected); the conditional Heat strip of a two-time seed group is rebuilt over E-8.6's
  span (D + 4·(h_up + h_dn) before the consumer), no longer over every earlier event.

### Acceptance

`cargo test -p wfd-engine -- ev::window ev::heat ev::group` (TV-08-03 EV, -05, -06 (a) through the walk and E-8.8 (a),
(b), -07, -12, -18, -20 (EV, 1e-9), -21 through the walk's Heat track (`ev::heat::tests::tv_08_21_corrosive_and_heat_
through_the_track`; T15a's `ev::joint` test is the twin's executor), -27 through the walk's landing accounting
(`ev::window_exact::tests::tv_08_27_series_through_the_walk_accounting`; `ev::series` holds the twin's executor); 00
§3.8 step 10 state B in `ev::group::tests::tv_00_01_step_10_state_b` through the prepared unit's steady metrics and
window walk, the state held by T-43 external stacks at the caps (and T15a's kernel test); TV-08-11 through
`Engine::ev`), the new twins' tests in `ev::window_exact`, `ev::cond_stacks`, `ev::distinct`, `cargo bench -p
wfd-engine --bench window -- --quick` (baseline above), `cargo xtask spec-vectors --check` (no T15b line), `cargo
test -p wfd-engine --test spec_conformance`.

---

## 2026-12-02 · Manager · Rulings on T15b

T15b merged (74a77c9; the docs of the spec round on the T15a/T16 requests came with it). Its review fixed 17 of 20
issues; the rest are the requests below.

1. **R-T15b-1** (the event's Secondary Encumber proc on extra hits and Melee Duplicate copies is not in the EV kernel;
   T15b applied open items 4-6 of open-items §17 as the manager note said): accepted. The EV wiring (`encumber_pass`,
   `encumber_presence_pass`, T14's mechanic) joins T16b's MC side, after spec round B settles open items 1-3 (03 §9.8,
   04 E-4.21, 08 E-8.15). The 8 cases pending on T16b stay there.
2. **R-T15b-2** (delayed children and child-only units in the steady evaluation): done; T15c's `Kernel::score` reads
   `steady_build_unit`.
3. **R-T15b-3** (performance): informational, baseline recorded (`window_exact` 17.5 µs per event, `Engine::ev` 8.2 ms
   with two views); T15c's `WindowFast` and T37 own the rest.
4. **R-T15b-4**: accepted; work-breakdown.md §8: T15b creates `benches/window.rs`, T15c extends it.
5. **R-T15b-5** (per-attack shares, 08 E-8.23): to T17, which carries them into `CalcReport` under §2.1.
6. **Left undone, assigned**: the T-26 Heat inherit outside T-43 in the kernel's Heat value v and a Kohm-family fixture
   for the per-magazine η path → T15c; the three simplifications T15b lists (π-shared "+1" presence in the steady
   evaluator, a zero-delay child reading its root's counters, a delayed child adding nothing to an input unit) → T40
   measures them against MC and names a gap class if one matters.

---

## 2026-12-02 · T19d · Curation tools follow-up 2

T19d implements ruling 3 of "Rulings on the curation batches T20-T25 and T29" (T23-R15, T29-R13, T19c-R1, T23-R2 /
T27-R7 / T28-R10, T20-R1, the layer-scope validator of open-items §17, T29-R12, T24-R14, T24-R20) in T19's
`xtask/src/effect_smoke.rs` and `crates/wfd-datagen/src/{validate,curated,join}/**`. No frozen interface changed: no
`wfd-model` type, no message key (the new warning reuses `data.check.cross_source`, whose template "{weapon}: sources
disagree on {field}." reads as a sentence with the item in `weapon`; the new error reuses `data.check.schema`,
"{file}: {detail}"), no dependency; `xtask/src/main.rs` and `xtask/Cargo.toml` are untouched. New public items:
`validate::checks::{check_layer_scope, enters_draw, check_tier1_text_loss, wfcd_text_loss, carries_rule, line_spans}`,
`join::preferred_mod_records`.

### What changed (each with a passing and a failing case)

- **Effect smoke, `when` role filters** (T29-R13): an effect's scope is intersected with the `Cond::Attack(Roles)`
  filters of its `when` (top level or inside an `all`; L0 reads them as a static gate per attack that `Force` does not
  lift, `compile/conditions.rs` `roles_match`). Pain Points (primary fire only) and Precision Strike (non-radial hits)
  pass; before, the Furis's Incarnon form and the Braton Prime's radial Incarnon child counted as in scope. The step-4
  list now names only `Cond::Attack` on a resolved stat (a role filter is lowered; the triage's correction of
  T29-R13), so it prints "none". A role filter in `stacks.gain_on` counts as well (L0 lowers the gain event's
  conjuncts with the same `roles_match`; review fix). Test `smoke_intersects_scopes_with_when_role_filters`
  (failing: a filter on a role no tried weapon has; the filter moved into `gain_on` still narrows the scope).
- **Effect smoke, distance gates** (T29-R13): an effect with `scope.hit.min_distance` (also on a
  `counter_bonus.applies_to` or a `scope_factor` sub-scope, review fix) is also run with T-27 `distance_m` 1 m beyond its farthest gate, after each run at the
  default 0 m, where it must not move. Range Advantage (11 m) and Spring-Loaded Broadhead (16 m) pass. Test
  `smoke_runs_distance_gated_items_beyond_the_gate` (failing: a mis-scoped copy; a bundle that lost the gate while the
  declared scope keeps it changes the target outside its scope).
- **Integration items verified** (done by 15072e6, tests added here): T23-R15 set members probed with the set bonus
  held fixed (`smoke_probes_set_members_with_the_bonus_held_fixed`: the Gladiator weapon-mod members pass; on the bundle
  that keeps the bonus the member's piece switches on `cc_rel`, "which no effect in scope declares"); augments tried on
  their own weapons, 09 E-9.4 (`smoke_tries_augments_on_their_own_weapons`: Critical Precision passes on the Tiberon,
  without its named weapons it matches no attack); the `N_MECH` superset from `allocation_pool`
  (`n_mech_superset_follows_the_allocation_pool`: 17 distinct mechanics on a melee arcane exceed `N_MECH` on melee
  weapons, never on the Braton Prime).
- **T19c-R1**: `smoke_full_run_evaluates_every_kind` now also counts the set bonuses in its expected table (they
  were missing; the test had stopped at the problems assertion before) and asserts that every kind with
  effect-bearing pool items has a non-zero evaluated count.
- **Tier-1 text loss** (warning, T20-R1; `check_tier1_text_loss`, run in `validate` on every catalogue item): a tier-1
  (`auto`) item whose WFCD max-rank `levelStats` (the text tier 1 imports) lacks a normalised line of the wiki
  Description is reported per line, as a "condition prefix" ("When Aiming:"), a "number" or a "line" ("Fire Rate
  cannot be modified"); markup, case and punctuation are ignored. Key `data.check.cross_source` (weapon = the item,
  field = the line and what it carries). Fixtures `tests/fixtures/curated/tier1_text_loss/` (Measured Burst; `pass.txt`
  keeps the prefix, `fail.txt` drops it); test `validate_tier1_text_loss` (also the Cannonade lines and a lost
  number). A bare "line" (no prefix, no lost number) is reported only when it carries a lock, condition or
  damage-model word (`carries_rule`: "cannot", "only", "when", "damage", "fire rate", …; review fix): descriptive
  prose that restates the numeric line WFCD keeps is noise. On the committed data: 6 warnings, real losses for the
  batches (T29b or the next tier-1 review): Focused Acceleration ("When Aiming:"), Sword Alone ("With Melee
  Equipped:"), Night Stalker, Apex Predator and Bounty Hunter ("On Hit:"), Efficient Beams ("Only consume ammo when
  dealing damage"). The first version also reported "Improves the Blast Radius of weapons with Radial Attacks"
  (Fulmination, Primed Fulmination, Firestorm, Primed Firestorm): noise, not a loss (WFCD keeps the "+x% Blast
  Radius" line); no longer reported, and nothing for the batches to curate.
- **Layer scope on draw inputs** (error; pipeline.md §7 row of T15b's revision, 02 §4.8, EC-02-91, open-items §17;
  `check_layer_scope`, part of `check_item`, so Incarnon perks are checked too): an effect whose target enters a 02
  draw (`enters_draw`: MS, CC, p_vig `tier_raise`, SC, `forced`, the q_t rows `phys`, `phoenix_talons`, elements, and the
  mechanics `proc_on_event`, `proc_after_ticks`, `random_multiplier`, `convert_damage`; a `counter_bonus` on such a
  stat) carries no `Scope.layers` other than all three, on its scope, the file's default scope it inherits, the
  `when` sub-scope of each `scope_factor` (L0 gates a factor through `scope::applies`, which turns a non-full layer
  set into a `StateVar::Layers` gate; review fix), or its `applies_to`. CDM, vulnerability and E-12 masks stay
  allowed. Key `data.check.schema` ("{file}: {detail}"; the detail names the effect, its draw input, where the mask
  sits and the layer names, e.g. "effect …#e0: cc_rel enters a draw, but scope masks the layers to SH; …"). Fixtures
  `layer_scope/` (fail: `cc_rel` on shields; `fail_scope_factor.toml`: `cc_rel` with a shield-only `scope_factor`;
  pass: `cd_rel` on shields); test `validate_layer_scope`. No committed file has a layer mask on an effect: 0
  errors.
- **Literal `\n` lines** (T29-R12; `line_spans`): the "Fire/Charge Rate" check splits upstream lines at a newline and
  at the two characters `\n` of WFCD strings, with byte offsets. Fixtures `fire_charge_rate_wfcd/` (Archgun Ace's WFCD
  text: the pass file failed before, the reload number was read as part of the fire-rate line); test
  `validate_fire_charge_rate_on_wfcd_text`.
- **`scaffold` / `todo` classification** (T24-R14; `curate::cli::todo_kind`): a mod record without a wiki `Type` is
  classified by its Public Export `type` (`WARFRAME` → `frame_mod`, `AURA` → `aura`, `STANCE` → `stance`, else
  `weapon_mod`); `scaffold_path` follows. A wiki `Type` still wins. Test `todo_kind_falls_back_to_the_pe_type`.
- **Duplicate wiki mod records** (T24-R20; `join::preferred_mod_records`): of several `Module:Mods/data` records of one
  InternalName, the one whose Description matches the Public Export max-rank `levelStats` (markup and spacing ignored)
  is the item's record; without a match or a PE text the first in key order stays. The catalogue names of
  `/Lotus/Powersuits/Pirate/LiquifyAugmentCard`, `Ninja/TeleportToAugmentCard` and `Pirate/CannonBarrageAugmentCard`
  become Rousing Plunder, Teleport Rush and Viral Tempest (they were the retired Curative Undertow, Fatal Teleport,
  Corroding Barrage); Negation Armor and Gaseous Quake were already the matching records; the Rifle Riven Mod keeps its
  first record (no PE text). Tests `duplicate_wiki_mod_records_prefer_the_pe_text` (the record choice) and
  `join_takes_the_duplicate_wiki_mod_record_that_matches_the_pe_text` (through `join()`: the matching record second
  in key order becomes the item, name and wiki record, the other is skipped with one conflict line naming both;
  failing case: without a match the first record stays, the behaviour before T24-R20).

### Data findings of the smoke (T29-R13), for T29b and the spec round (not changed here)

The first version of this task also edited T29's `higasa_serration.toml`, `wild_frenzy.toml` and `coverage/T29.toml`
(Wild Frenzy `draft` → `unmodelled`, `min_modelled.weapon_mod` 50 → 49). The review rejected those edits as outside
T19d's ownership (ruling 6 gives the triage's data fixes to T29b; 04 §5.3 models Wild Frenzy) and they are reverted:
the three files are T29's committed versions again.

| # | Point | State |
|---|---|---|
| T19d-R1 | The full effect smoke reports 2 problems on T29's files. **Higasa Serration#e1**: the forced proc's scope `attacks.any_of = ["alt"]` matches no Higasa attack, so the proc does nothing. The Higasa's Alternate Fire is its "Charged Shot" data attack (W:Higasa L4, L7 "pure Blast damage on its Alternate Fire", L11 "Alternate Fire charges a powerful laser"; Module:Weapons/data/primary L5334-5370: Attacks[2] "Charged Shot", Blast 390, Trigger Charge, the other attack "Auto"), whose roles are `charged` and `gauge_gated` (`rules/attack_roles.toml` gives `alt` only to names with "Alt", "Alternate Fire" or "Secondary Fire"). **Wild Frenzy#e0**: `fire_rate` gated on `alt`, but the Grakata has no secondary fire without the mod (Module:Weapons/data/primary L4994-5041: one attack, "Normal Attack", Trigger Auto; W:Arcane_Rise L34 "the Grakata with Wild Frenzy"), so the alt-fire attack 04 §5.3's row gates on ("gate: the alt-fire attack (`06` schedule)") exists in no weapon record | open; to T29b and the spec round. Higasa: give the Charged Shot the `alt` role (T20's `overrides/weapons/primary/higasa.toml` or T18's `attack_roles.toml`; note that `alt` then changes the scope of every `alt`-scoped item on the Higasa), or a scope decision for the file. Wild Frenzy: a construct for an attack a mod grants (the mod's alt-fire: the normal attack fired until the magazine is empty), or a ruling on the item's status. Until then `cargo xtask effect-smoke` exits 1 with these 2 lines, and the zero-problem assertion of the full run is its own test, `smoke_full_run_has_no_problems`, `#[ignore = "T19d-R1 …"]` (run with `--ignored`; it fails on exactly these 2 lines); `smoke_full_run_evaluates_every_kind` keeps the per-kind counts (T19c-R1) and runs. The Higasa test (`smoke_probes_higasa_serration_on_the_higasa_attacks`) proves the smoke on explicit copies (`charged` passes, `alt` reports "would do nothing"), not on the committed scope |
| T19d-R2 | `data/curated/frame_mod/{rousing_plunder,teleport_rush,viral_tempest}.toml` (T24's files): `name` changed to Rousing Plunder, Teleport Rush and Viral Tempest, and the notes say why. Not data curation: T24-R20 (ruling 3, assigned to T19d) makes the catalogue take the current record, and the References check requires `name` to equal the catalogue English name; with the old name `wfd-datagen check` fails (`data.check.references`: "name Fatal Teleport is Teleport Rush in the catalogue", tried with the old name restored). Status and effects unchanged; the old notes already named the current mods and asked for T24-R20 | kept; **needs the manager's approval** (an edit of T24's files as a direct consequence of T24-R20). If refused, T24-R20's join change cannot land without T24 or T29b changing the three names in the same merge |

Also in T19's fixture tree: `crates/wfd-datagen/tests/fixtures/curated/{layer_scope,fire_charge_rate_wfcd,tier1_text_loss}/`
and the fixture `README.md`. `data/generated/` regenerated (`build --offline`): `items/weapon_mod.json` (back to T29's
Higasa Serration and Wild Frenzy), `names/en.json` (the three augment names), `REPORT.md` / `report.json` (the 6
tier-1 warnings, the conflict lines of the duplicate records, the counts) and `manifest.json`. A second build with
`--out target/gen` is identical to the committed tree (the "New items" list too: the integration's committed list of
348 came from a build that compared with an older `stable_keys.json`; it is now empty).

### Results on the committed data

`cargo xtask effect-smoke`: exit 1, **2 problems**, both T19d-R1 (Wild Frenzy#e0, Higasa Serration#e1: "its scope
matches no attack … the effect would do nothing"); 1077 items evaluated, 1349 effects probed in and out of scope, 91
not probed, 3042 mechanic ids distinct, at most 11 `mech.<n>` signatures (Neutralizer). Every kind with
effect-bearing pool items has a non-zero evaluated count (T19c-R1; stance has none). With the data edits of the
first version the run gave 0 problems; those edits are reverted (above), so the acceptance line "0 problems" is not
met by T19d and waits for T29b.
`cargo run -p wfd-datagen -- check`: exit 0 (661 warnings).
`cargo test -p wfd-datagen -p xtask`: wfd-datagen 187 passed, 3 ignored (full_cache) in the lib, the integration
test binaries pass (1 ignored, full_cache); xtask 77 passed, 2 ignored (`smoke_evaluates_placed_files_of_a_datagen_build`,
full_cache; `smoke_full_run_has_no_problems`, T19d-R1). (The first report's "xtask 78 passed" was wrong: it was 77
passed and 1 ignored.)

### Notes for the manager and the batches

- Pain Points, Precision Strike, Range Advantage, Spring-Loaded Broadhead and Critical Precision now pass the smoke;
  their `notes` still say the smoke cannot prove them (T29's files, not edited): T29b can update
  the notes and decide their status (Spring-Loaded Broadhead stays `draft` for its rank-dependent distance, T29-R7).
- pipeline.md §7 has no row for the tier-1 text-loss warning (T20-R1); a doc line for the manager: "Tier-1 text loss |
  a tier-1 item whose WFCD `levelStats` lacks a condition prefix, a number, or a line with a lock, condition or
  damage-model word, of the wiki Description (T20-R1, T19d) | warning". The "Layer scope on draw inputs" row lands with T15b's pipeline.md.
- testing.md §3 could name the two new smoke runs (the `when` role intersection and the distance scenario).
