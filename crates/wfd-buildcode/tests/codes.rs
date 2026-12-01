//! Share codes (AD-18; server-api.md §7) on the scenario fixtures: encode → decode identity in every accepted text
//! form, determinism, migration of the current version, rejection of what is not ours, the sample codes of every
//! released version (`tests/codes/v<n>/`, kept forever), and the proptest round trip over generated documents with
//! session-local keys (work-breakdown.md T10 acceptance). The inspiration link tests live in the crate
//! (`src/inspiration/tests.rs`, on the mini fixture bundle); `tests/game_data.rs` runs them through `GameData` once
//! T04 implements it.

use proptest::prelude::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use wfd_buildcode::{CODE_PREFIX, CodeError, DecodeStage, decode, encode, migrate};
use wfd_model::*;

/// `data/fixtures/scenarios/*.json` (global keys) and `real/*.json` (session-local keys with `x`).
fn scenario_documents() -> Vec<(PathBuf, CalcInput)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/scenarios");
    let mut out = Vec::new();
    for dir in [root.clone(), root.join("real")] {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        paths.sort();
        for p in paths {
            let text = std::fs::read_to_string(&p).unwrap();
            let input: CalcInput =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            out.push((p, input));
        }
    }
    assert!(!out.is_empty());
    out
}

/// The fixtures themselves are documents.
#[test]
fn scenario_fixtures_are_documents() {
    let docs = scenario_documents();
    assert!(
        docs.iter().any(|(_, d)| !d.x.is_empty()),
        "real/ documents carry local keys in x (AD-18)"
    );
}

#[test]
fn codes_round_trip_in_every_text_form() {
    for (path, input) in scenario_documents() {
        let code = encode(&input);
        assert!(code.starts_with(CODE_PREFIX), "{}: {code}", path.display());
        assert!(
            code[CODE_PREFIX.len()..]
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'),
            "base64url without padding: {code}"
        );
        assert_eq!(encode(&input), code, "deterministic");
        for text in [
            code.clone(),
            format!("/?b={code}"),
            format!("http://127.0.0.1:8765/?b={code}"),
        ] {
            let (back, report) =
                decode(&text).unwrap_or_else(|e| panic!("{}: {text}: {e}", path.display()));
            assert_eq!(back, input, "{}: {text}", path.display());
            assert!(
                report.unmapped.is_empty() && report.warnings.is_empty(),
                "{report:?}"
            );
        }
    }
}

#[test]
fn current_version_migrates_unchanged_and_newer_is_rejected() {
    for (path, input) in scenario_documents() {
        let raw = serde_json::to_value(&input).unwrap();
        assert_eq!(
            migrate(DOC_VERSION, raw.clone()).unwrap(),
            input,
            "{}",
            path.display()
        );
        assert!(matches!(
            migrate(DOC_VERSION + 1, raw),
            Err(CodeError::VersionUnsupported { v, max }) if v == DOC_VERSION + 1 && max == DOC_VERSION
        ));
    }
}

#[test]
fn text_that_is_not_ours_is_rejected() {
    assert!(matches!(decode("hello"), Err(CodeError::Unrecognized)));
    assert!(matches!(
        decode("https://warframe-damage.com/?p=N4Ig&n=1"),
        Err(CodeError::Unrecognized)
    ));
    assert!(matches!(decode("wfd1-!!!"), Err(CodeError::Corrupt { .. })));
}

#[test]
fn corrupt_codes_name_their_stage() {
    use base64::Engine as _;
    let b64 = |bytes: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes);
    let stage = |text: &str| match decode(text) {
        Err(CodeError::Corrupt { stage, .. }) => stage,
        other => panic!("{text}: {other:?}"),
    };
    assert_eq!(stage("wfd1-***"), DecodeStage::Base64);
    assert_eq!(
        stage(&format!("wfd1-{}", b64(b"\xff\xff\xff"))),
        DecodeStage::Deflate
    );
    let deflate = |s: &str| miniz_oxide::deflate::compress_to_vec(s.as_bytes(), 6);
    assert_eq!(
        stage(&format!("wfd1-{}", b64(&deflate("not json")))),
        DecodeStage::Json
    );
    assert_eq!(
        stage(&format!("wfd1-{}", b64(&deflate(r#"{"v":1}"#)))),
        DecodeStage::Json
    );
    assert_eq!(
        stage(&format!("wfd1-{}", b64(&deflate(r#"{"v":0}"#)))),
        DecodeStage::Json
    );
    assert!(matches!(
        decode(&format!("wfd1-{}", b64(&deflate(r#"{"v":2}"#)))),
        Err(CodeError::VersionUnsupported { v: 2, max: 1 })
    ));
    // Whitespace around a pasted code and padding are accepted; other URL parameters are ignored.
    let (_, input) = &scenario_documents()[0];
    let code = encode(input);
    assert_eq!(decode(&format!("  {code}=\n")).unwrap().0, *input);
    assert_eq!(decode(&format!("/?x=1&b={code}#top")).unwrap().0, *input);
}

/// Canonical form (AD-18): defaults are omitted, keys sorted, and the seed `"auto"` stays `"auto"`.
#[test]
fn codes_are_canonical_compact_json() {
    let mut input: CalcInput = scenario_documents()[0].1.clone();
    input.scenario.eval.seed = SeedSel::Auto;
    let json = inflate(&encode(&input));
    assert!(json.contains(r#""seed":"auto""#), "{json}");
    assert!(
        !json.contains(' ') && !json.contains('\n'),
        "compact: {json}"
    );
    assert!(
        !json.contains("\"toggles\""),
        "default toggles omitted: {json}"
    );
    assert!(!json.contains("party"), "default party omitted: {json}");
    let (back, _) = decode(&encode(&input)).unwrap();
    assert_eq!(back.scenario.eval.seed, SeedSel::Auto);
    // Slots in any order encode as the canonical (09 §2.1) order.
    let mut shuffled = input.clone();
    shuffled.build.slots.reverse();
    assert_eq!(encode(&shuffled), encode(&input));
}

fn inflate(code: &str) -> String {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(&code[CODE_PREFIX.len()..])
        .unwrap();
    String::from_utf8(miniz_oxide::inflate::decompress_to_vec(&bytes).unwrap()).unwrap()
}

/// `tests/codes/v1/<name>.code` decodes to `<name>.json` (the stored document), forever. With `WFD_WRITE_CODES=1`
/// the test writes the files from the scenario fixtures instead (once per released version; never rewrite the
/// codes of a released version).
#[test]
fn sample_codes_of_v1_decode_to_their_documents() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/codes/v1");
    if std::env::var_os("WFD_WRITE_CODES").is_some() {
        for (path, input) in scenario_documents() {
            let stem = path.file_stem().unwrap().to_str().unwrap();
            let name = if path.parent().unwrap().ends_with("real") {
                format!("real_{stem}")
            } else {
                stem.to_owned()
            };
            std::fs::write(dir.join(format!("{name}.code")), encode(&input) + "\n").unwrap();
            let json = serde_json::to_string_pretty(&input).unwrap();
            std::fs::write(dir.join(format!("{name}.json")), json + "\n").unwrap();
        }
    }
    let mut n = 0;
    let mut codes: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "code"))
        .collect();
    codes.sort();
    for code_path in codes {
        let code = std::fs::read_to_string(&code_path).unwrap();
        let want: CalcInput = serde_json::from_str(
            &std::fs::read_to_string(code_path.with_extension("json")).unwrap(),
        )
        .unwrap();
        let (got, report) =
            decode(code.trim()).unwrap_or_else(|e| panic!("{}: {e}", code_path.display()));
        assert_eq!(got, want, "{}", code_path.display());
        assert!(report.warnings.is_empty(), "v1 needs no migration");
        n += 1;
    }
    assert!(n >= 8, "every scenario fixture has a sample code ({n})");
}

// ---- proptest round trip (AD-18) ----

const LOCAL: u32 = LOCAL_KEY_BASE;

fn key() -> impl Strategy<Value = StableKey> {
    prop_oneof![
        3 => (1u32..10_000).prop_map(StableKey),
        1 => (0u32..40).prop_map(|i| StableKey(LOCAL + i)),
    ]
}

fn num() -> impl Strategy<Value = f64> {
    prop_oneof![
        Just(0.0),
        Just(1.0),
        -1.0e6..1.0e6f64,
        (0u32..1000).prop_map(|i| f64::from(i) / 1000.0),
    ]
}

fn param_value() -> impl Strategy<Value = ParamValue> {
    prop_oneof![
        num().prop_map(ParamValue::Num),
        "[a-z]{1,6}".prop_map(|s| ParamValue::Choice(s.into())),
        any::<bool>().prop_map(ParamValue::Bool),
    ]
}

fn params() -> impl Strategy<Value = BTreeMap<ParamKey, ParamValue>> {
    prop::collection::btree_map("[a-z_]{1,8}".prop_map(ParamKey::new), param_value(), 0..3)
}

fn riven() -> impl Strategy<Value = Riven> {
    (
        prop::sample::select(vec![
            RivenClass::Rifle,
            RivenClass::Pistol,
            RivenClass::Melee,
        ]),
        prop::collection::vec(("[a-z_]{3,12}", num()), 0..=4),
        prop::option::of(0u8..=8),
        prop::option::of(prop::sample::select(vec![
            Polarity::Madurai,
            Polarity::Naramon,
        ])),
    )
        .prop_map(|(class, traits, rank, polarity)| Riven {
            class,
            traits: traits
                .into_iter()
                .map(|(t, value)| RivenTrait {
                    trait_id: t.into(),
                    value,
                })
                .collect(),
            rank,
            polarity,
            drain: None,
            family: None,
        })
}

fn content(slot: SlotId) -> BoxedStrategy<SlotContent> {
    let item = (key(), prop::option::of(0u8..=10), params())
        .prop_map(|(item, rank, params)| SlotContent::Item { item, rank, params });
    match slot {
        SlotId::Gen(_) => prop_oneof![3 => item, 1 => riven().prop_map(SlotContent::Riven)].boxed(),
        SlotId::Inc(_) => (0u8..3)
            .prop_map(|index| SlotContent::Perk { index })
            .boxed(),
        SlotId::Shard(_) => (key(), any::<bool>())
            .prop_map(|(item, tauforged)| SlotContent::Shard { item, tauforged })
            .boxed(),
        SlotId::Subsumed => (key(), prop::option::of("[A-Za-z ]{1,10}"))
            .prop_map(|(ability, r)| SlotContent::Subsumed {
                ability,
                replaced: r.map(Into::into),
            })
            .boxed(),
        _ => item.boxed(),
    }
}

fn slots() -> impl Strategy<Value = Vec<SlotEntry>> {
    prop::sample::subsequence(SlotId::all(), 0..10).prop_flat_map(|ids| {
        ids.into_iter()
            .map(|slot| content(slot).prop_map(move |content| SlotEntry { slot, content }))
            .collect::<Vec<_>>()
    })
}

fn toggles() -> impl Strategy<Value = Toggles> {
    (
        prop::sample::select(vec![
            HitLocation::Body,
            HitLocation::Head,
            HitLocation::WeakPoint,
            HitLocation::Part(NameKey::new("belly")),
        ]),
        prop::option::of(1u8..=10),
        num(),
        prop::option::of(1u8..=12),
        prop::option::of(prop::collection::vec(0u8..4, 0..3)),
        prop::sample::select(vec![
            MeleePlanSel::Auto,
            MeleePlanSel::LightLoop,
            MeleePlanSel::BuildSpend { k: None },
            MeleePlanSel::HeavyLoop {
                policy: HeavyPolicy::BackToBack,
                heavy_cancel: Some(0.4),
            },
        ]),
        any::<bool>(),
        prop::sample::select(vec![
            CapacityMode::AnyForma,
            CapacityMode::Ignore,
            CapacityMode::Budget(3),
        ]),
        prop::collection::btree_map(
            prop::sample::select(vec![StatusType::VIR, StatusType::COR, StatusType::HEA]),
            1u8..5,
            0..2,
        ),
        prop::option::of(prop::sample::select(vec![
            FinisherMode::Back,
            FinisherMode::Stealth,
        ])),
    )
        .prop_map(
            |(hit, viral, strip, ac, groups, plan, aiming, capacity, ext, finisher)| Toggles {
                hit_location: hit,
                external_viral: viral,
                armor_strip: strip,
                ability_combo: ac,
                combine_groups: groups.map(Into::into),
                melee_plan: plan,
                aiming,
                capacity,
                external_statuses: ext,
                finisher,
                ..Toggles::default()
            },
        )
}

fn enemy() -> impl Strategy<Value = EnemySetup> {
    (
        key(),
        1u16..=9999,
        any::<bool>(),
        any::<bool>(),
        1u8..=4,
        prop::collection::vec(num(), 0..2),
    )
        .prop_map(|(k, level, sp, ex, party, strips)| {
            let mut e = EnemySetup::new(k, level);
            e.steel_path = sp;
            e.eximus = ex;
            e.party = party;
            e.shield_strips = strips;
            e
        })
}

fn buffs() -> impl Strategy<Value = Vec<BuffPick>> {
    prop::collection::vec(
        (
            key(),
            params(),
            prop::option::of(prop::sample::select(vec![Caster::SelfCast, Caster::ally()])),
        )
            .prop_map(|(buff, params, caster)| BuffPick {
                buff,
                params,
                caster,
            }),
        0..3,
    )
}

fn eval() -> impl Strategy<Value = EvalSettings> {
    (
        1.0..600.0f64,
        1u32..100_000,
        prop_oneof![Just(SeedSel::Auto), (0..=MAX_SEED).prop_map(SeedSel::Fixed)],
    )
        .prop_map(|(window_s, mc_runs, seed)| EvalSettings {
            window_s,
            mc_runs,
            seed,
            ..EvalSettings::default()
        })
}

/// Every local key a document uses (the keys `x` must map).
fn local_keys(d: &CalcInput) -> Vec<StableKey> {
    let mut ks = vec![d.build.weapon, d.scenario.enemy.enemy];
    for s in &d.build.slots {
        match &s.content {
            SlotContent::Item { item, .. } | SlotContent::Shard { item, .. } => ks.push(*item),
            SlotContent::Subsumed { ability, .. } => ks.push(*ability),
            _ => {}
        }
    }
    ks.extend(d.scenario.buffs.iter().map(|b| b.buff));
    ks.retain(|k| k.is_local());
    ks.sort();
    ks.dedup();
    ks
}

fn document() -> impl Strategy<Value = CalcInput> {
    (
        key(),
        slots(),
        prop::option::of(1u8..=40),
        any::<bool>(),
        prop::option::of(any::<bool>()),
        enemy(),
        toggles(),
        buffs(),
        prop::collection::btree_map("[a-zA-Z_]{1,10}", num(), 0..3),
        prop::sample::select(vec![
            ConditionMode::AllMax,
            ConditionMode::None,
            ConditionMode::Simulated,
        ]),
        eval(),
    )
        .prop_map(
            |(
                weapon,
                slots,
                rank,
                catalyst,
                genesis,
                enemy,
                toggles,
                buffs,
                custom,
                mode,
                eval,
            )| {
                let mut build = BuildDoc::of_weapon(weapon);
                build.slots = slots;
                build.weapon_item.rank = rank;
                build.weapon_item.catalyst = catalyst;
                build.weapon_item.genesis_installed = genesis;
                let mut scenario = ScenarioDoc::against(enemy);
                scenario.toggles = toggles;
                scenario.buffs = buffs;
                scenario.custom = custom.into_iter().map(|(k, v)| (k.into(), v)).collect();
                scenario.conditions.mode = mode;
                scenario.eval = eval;
                let mut d = CalcInput {
                    v: DOC_VERSION,
                    build,
                    scenario,
                    x: BTreeMap::new(),
                };
                // A document made by `GameData::to_doc`: `x` maps every local key (AD-18).
                for k in local_keys(&d) {
                    d.x.insert(
                        k,
                        UniqueName::new(format!("/Lotus/Test/Item{}", k.0 - LOCAL)),
                    );
                }
                d
            },
        )
}

/// The document with every key `f` maps replaced (the key positions of [`local_keys`]), and `x` rebuilt for the new
/// local keys from `names` (new key → uniqueName).
fn rekey(
    d: &CalcInput,
    f: &dyn Fn(StableKey) -> StableKey,
    names: &BTreeMap<StableKey, UniqueName>,
) -> CalcInput {
    let mut d = d.clone();
    d.build.weapon = f(d.build.weapon);
    d.scenario.enemy.enemy = f(d.scenario.enemy.enemy);
    for s in &mut d.build.slots {
        match &mut s.content {
            SlotContent::Item { item, .. } | SlotContent::Shard { item, .. } => *item = f(*item),
            SlotContent::Subsumed { ability, .. } => *ability = f(*ability),
            _ => {}
        }
    }
    for b in &mut d.scenario.buffs {
        b.buff = f(b.buff);
    }
    d.x = local_keys(&d)
        .into_iter()
        .map(|k| (k, names[&k].clone()))
        .collect();
    d
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// encode → decode is the identity, and the code alone carries every local key's uniqueName. Machine B numbers
    /// the same uniqueNames under other local keys: the decoded document, resolved through its own `x` only (what
    /// `GameData::resolve` does by uniqueName, AD-18), equals the document built directly in B's numbering from the
    /// original, and that B document round-trips too. This checks the code side of the cross-numbering clause of the
    /// acceptance; the same flow through a real second bundle (`GameData::from_json_dir` → `resolve` → `to_doc`) is
    /// `tests/game_data.rs::local_key_codes_resolve_on_another_numbering`, ignored until T04 implements `GameData`.
    #[test]
    fn round_trip_with_local_keys(d in document(), shift in 1u32..1000) {
        let code = encode(&d);
        prop_assert!(code.starts_with(CODE_PREFIX));
        prop_assert_eq!(&encode(&d), &code, "deterministic");
        let (back, report) = decode(&code).unwrap();
        prop_assert_eq!(&back, &d);
        prop_assert!(report.warnings.is_empty());

        // Machine B: its key table (uniqueName → key), a different local numbering of the same records.
        let b_table: BTreeMap<UniqueName, StableKey> = d
            .x
            .values()
            .enumerate()
            .map(|(i, u)| (u.clone(), StableKey(LOCAL + shift + u32::try_from(i).unwrap() * 7)))
            .collect();
        let b_names: BTreeMap<StableKey, UniqueName> =
            b_table.iter().map(|(u, k)| (*k, u.clone())).collect();
        // Resolve the decoded document on B through nothing but its `x`.
        let mut missing = Vec::new();
        let via_code = rekey(
            &back,
            &|k| {
                if !k.is_local() {
                    return k;
                }
                match back.x.get(&k).and_then(|u| b_table.get(u)) {
                    Some(n) => *n,
                    None => k,
                }
            },
            &b_names,
        );
        for k in local_keys(&back) {
            if !back.x.get(&k).is_some_and(|u| b_table.contains_key(u)) {
                missing.push(k);
            }
        }
        prop_assert!(missing.is_empty(), "local keys without a uniqueName in x: {:?}", missing);
        // B's document built from the original, independently of the code.
        let a_names: BTreeMap<StableKey, StableKey> = d
            .x
            .iter()
            .map(|(k, u)| (*k, b_table[u]))
            .collect();
        let direct = rekey(&d, &|k| a_names.get(&k).copied().unwrap_or(k), &b_names);
        prop_assert_eq!(&via_code, &direct);
        let (b_back, _) = decode(&encode(&direct)).unwrap();
        prop_assert_eq!(&b_back, &direct);
    }
}

/// JSON has no NaN or infinity: `encode` documents that it needs finite numbers and asserts it in debug builds.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "non-finite")]
fn encode_asserts_finite_numbers() {
    let (_, mut d) = scenario_documents().remove(0);
    d.scenario.toggles.armor_strip = f64::NAN;
    let _ = encode(&d);
}
