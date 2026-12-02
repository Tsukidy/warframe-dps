//! Link import and export on the mini fixture bundle (work-breakdown.md T10 acceptance): the user's Furis link imports
//! with zero unmapped entries, export → import is the identity on supported scenarios, and what cannot be mapped or
//! expressed is reported.

use super::{export_bundle, import_bundle};
use crate::error::CodeError;
use crate::test_support::{mini, mini_with_curated_riven_traits, renumbered};
use serde_json::{Value, json};
use std::path::Path;
use wfd_model::api::CodeSource;
use wfd_model::message::{DocKey, ImportKey};
use wfd_model::*;

fn furis_json() -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../research/test-cases/user-example-furis.json");
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

/// The link the research decoder (`research/tools/decode-inspiration-url.js --encode`, lz-string 1.5.0) makes of the
/// stored build.
fn furis_url() -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/codes/inspiration/user-example-furis.url");
    std::fs::read_to_string(p).unwrap().trim().to_owned()
}

fn lz_link(v: &Value) -> String {
    super::link::write_link(&v.to_string())
}

fn key_of(un: &str) -> StableKey {
    mini()
        .stable_keys
        .iter()
        .find(|(_, u)| u.as_str() == un)
        .unwrap_or_else(|| panic!("{un}"))
        .0
}

fn item_slot(slot: &str, un: &str) -> SlotEntry {
    SlotEntry {
        slot: slot.parse().unwrap(),
        content: SlotContent::Item {
            item: key_of(un),
            rank: None,
            params: Default::default(),
        },
    }
}

/// The JavaScript LZString of the site and lz-str agree: the research tool's link decodes to the stored object.
#[test]
fn site_links_decode_to_the_stored_build() {
    let (v, src) = super::link::read_link(&furis_url()).unwrap();
    assert_eq!(src, CodeSource::InspirationLz);
    assert_eq!(v, furis_json());
    // And our writer makes a link the reader takes back.
    let (back, _) = super::link::read_link(&lz_link(&furis_json())).unwrap();
    assert_eq!(back, furis_json());
}

/// Acceptance: `research/test-cases/user-example-furis.json` imports with zero unmapped entries (fixtures + aliases),
/// and every slot, the riven and the options land where 09 §2.4 says.
#[test]
fn user_furis_link_imports_completely() {
    let (doc, src, report) = import_bundle(&furis_url(), mini()).unwrap();
    assert_eq!(src, CodeSource::InspirationLz);
    assert!(report.unmapped.is_empty(), "{:#?}", report.unmapped);
    assert!(report.warnings.is_empty(), "{:#?}", report.warnings);
    assert!(report.retired_items.is_empty());

    let b = &doc.build;
    assert_eq!(b.weapon, StableKey(1300), "Furis");
    let mut want = vec![
        item_slot(
            "gen0",
            "/Lotus/Upgrades/Mods/Pistol/Expert/WeaponFireDamageModExpert",
        ),
        item_slot(
            "gen1",
            "/Lotus/Upgrades/Mods/Pistol/WeaponFireIterationsSPMod",
        ),
        item_slot(
            "gen2",
            "/Lotus/Upgrades/Mods/Pistol/PistolStatusDamageDuoMod",
        ),
        item_slot(
            "gen3",
            "/Lotus/Upgrades/Mods/Pistol/DualStat/CorruptedCritChanceFireRatePistol",
        ),
        item_slot("gen4", "/Lotus/Upgrades/Mods/Pistol/WeaponDamageAmountMod"),
        item_slot(
            "gen5",
            "/Lotus/Upgrades/Mods/Pistol/Expert/PrimedWeaponCritDamageMod",
        ),
        item_slot("gen6", "/Lotus/Upgrades/Mods/Pistol/DualStat/GrinderMod"),
    ];
    // gen7: the riven of rows r.1-r.4, typed values converted by 04 §8.2 (the fixture scenario's riven).
    let riven: Riven = serde_json::from_value(json!({
        "class": "pistol",
        "traits": [
            { "trait": "critical_damage", "value": 1.114 },
            { "trait": "multishot", "value": 1.481 },
            { "trait": "status_damage", "value": 1.114 },
            { "trait": "zoom", "value": -0.793 }
        ]
    }))
    .unwrap();
    want.push(SlotEntry {
        slot: SlotId::Gen(7),
        content: SlotContent::Riven(riven),
    });
    assert_eq!(b.slots, want);
    assert_eq!(
        b.weapon_item,
        WeaponItemDoc::default(),
        "Genesis default (09 §2.4)"
    );
    assert_eq!(b.variant, VariantDoc::default());

    let s = &doc.scenario;
    let mut enemy = EnemySetup::new(StableKey(9004), 1000);
    enemy.steel_path = true;
    assert_eq!(
        s.enemy, enemy,
        "Corrupted Heavy Gunner, level 1000, Steel Path"
    );
    assert_eq!(s.conditions.mode, ConditionMode::AllMax, "o.m true");
    assert_eq!(s.toggles, Toggles::default(), "every option off, o.t = 1");
    assert!(s.buffs.is_empty() && s.custom.is_empty());
    assert!(doc.x.is_empty(), "global keys only");
    // The four riven values are reported as conversions.
    assert_eq!(report.converted.len(), 4);
    assert!(
        report
            .converted
            .iter()
            .all(|m| m.key == ImportKey::Converted)
    );
    // Export and import again: the same document (export → import identity).
    let url = export_bundle(&doc, mini()).unwrap();
    let (again, src, r2) = import_bundle(&url, mini()).unwrap();
    assert_eq!(src, CodeSource::InspirationLz);
    assert_eq!(again, doc);
    assert!(r2.unmapped.is_empty());
}

/// The same build as a legacy link (base64 of the JSON, no `n`) and as the bare `p` value.
#[test]
fn legacy_and_bare_forms() {
    use base64::Engine as _;
    let json = furis_json().to_string();
    let legacy = base64::engine::general_purpose::STANDARD.encode(&json);
    let (a, src, _) =
        import_bundle(&format!("https://warframe-damage.com/?p={legacy}"), mini()).unwrap();
    assert_eq!(src, CodeSource::InspirationBase64);
    let (b, src_b, _) = import_bundle(&legacy, mini()).unwrap();
    assert_eq!(src_b, CodeSource::InspirationBase64);
    let bare = lz_str::compress_to_encoded_uri_component(json.as_str());
    let (c, src_c, _) = import_bundle(&bare, mini()).unwrap();
    assert_eq!(src_c, CodeSource::InspirationLz);
    let (d, _, _) = import_bundle(&furis_url(), mini()).unwrap();
    assert_eq!(a, d);
    assert_eq!(b, d);
    assert_eq!(c, d);
}

fn base_link() -> Value {
    json!({ "w": "Furis", "e": "Corrupted Heavy Gunner", "l": "100", "sp": 0, "ex": 0, "m": { "0": 0 } })
}

fn import_value(v: &Value) -> (CalcInput, wfd_model::api::ImportReport) {
    let (doc, _, report) = import_bundle(&lz_link(v), mini()).unwrap();
    (doc, report)
}

#[test]
fn unmapped_names_and_keys_are_reported_not_rejected() {
    let mut v = base_link();
    v["m"] = json!({ "0": "No Such Mod", "3": "Hornet Strike", "40": "x", "19": { "mId": 19, "pId": 9 } });
    v["zz"] = json!(1);
    v["o"] = json!({ "unknown": true, "m": true });
    v["p"] = json!({ "n": 0.5, "a": 0.25 });
    v["r"] = json!({ "1": { "t": "Critical Multiplier", "p": "crit_mult", "a": "", "v": "100" } });
    let (doc, report) = import_value(&v);
    let fields: Vec<&str> = report.unmapped.iter().map(|u| &*u.field).collect();
    for f in ["zz", "m.0", "m.40", "m.19", "o.unknown", "p.n", "r"] {
        assert!(fields.contains(&f), "{f} not in {fields:?}");
    }
    assert_eq!(
        report.unmapped.len(),
        report.warnings.len(),
        "one import.unmapped warning each"
    );
    assert_eq!(doc.build.slots.len(), 1, "Hornet Strike kept");
    assert_eq!(doc.scenario.custom.get("base"), Some(&0.25), "p.a");
}

#[test]
fn weapon_and_enemy_are_required() {
    let mut v = base_link();
    v["w"] = json!("Not A Weapon");
    let err = import_bundle(&lz_link(&v), mini()).unwrap_err();
    let CodeError::Invalid(msgs) = err else {
        panic!("{err:?}")
    };
    assert_eq!(msgs.len(), 1);
    assert!(msgs[0].key == ImportKey::Unmapped);
    let mut v = base_link();
    v.as_object_mut().unwrap().remove("e");
    assert!(matches!(
        import_bundle(&lz_link(&v), mini()),
        Err(CodeError::Invalid(_))
    ));
    assert!(matches!(
        import_bundle("hello", mini()),
        Err(CodeError::Unrecognized)
    ));
}

/// `o.*` options and the never-touched defaults of `I:feat` §15.
#[test]
fn options_map_to_toggles_and_buffs() {
    let mut v = base_link();
    v["o"] = json!({
        "hs": true, "s": true, "m": false, "h": true, "md": true, "w": true,
        "v": { "is_set": true, "stucks": 0 },
        "r": { "is_set": true, "val": 45 },
        "z": { "is_set": true, "val": 0 },
        "x": { "is_set": false, "val": 26 },
        "j": { "is_set": true, "val": 50 },
        "d": { "is_set": true, "val": 40 },
        "ms": { "is_set": true, "val": 3 },
        "g": { "is_set": true },
        "t": 1.5,
        "sc": { "is_set": true, "val": 2.5 },
        "ac": { "is_set": true, "val": 7 }
    });
    let (doc, report) = import_value(&v);
    assert!(report.unmapped.is_empty(), "{:?}", report.unmapped);
    let t = &doc.scenario.toggles;
    assert_eq!(t.hit_location, HitLocation::Head);
    assert_eq!(t.stealth, Some(Stealth::default()));
    assert_eq!(doc.scenario.conditions.mode, ConditionMode::None);
    assert_eq!(t.heavy, Some(Heavy::default()));
    assert!(t.co_multiplicative && t.wp_cc_multiplicative);
    assert_eq!(
        t.external_viral,
        Some(10),
        "o.v.stucks 0 → 10 (00 §6.1 T-06)"
    );
    assert_eq!(t.armor_strip, 0.4);
    assert_eq!(t.co_status_count.mode, CoCountMode::Manual);
    assert_eq!(t.co_status_count.n, Some(3));
    assert_eq!(t.strength, 1.5);
    assert_eq!(t.sniper_combo, Some(2.5));
    assert_eq!(t.ability_combo, Some(7));
    let buffs: Vec<(StableKey, Option<f64>)> = doc
        .scenario
        .buffs
        .iter()
        .map(|p| {
            let v = p.params.get(&ParamKey::new("value")).map(|v| match v {
                ParamValue::Num(x) => *x,
                _ => f64::NAN,
            });
            (p.buff, v)
        })
        .collect();
    assert_eq!(
        buffs,
        vec![
            (key_of("wfd:buff/roar"), Some(0.45)),
            (key_of("wfd:buff/eclipse"), None), // val 0 → the default 0.30, reported
            (key_of("wfd:buff/flat_crit_chance"), None), // 50 % = the item default
            (key_of("wfd:buff/phoenix_talons"), None),
        ]
    );
    let defaults: Vec<String> = report
        .defaults_applied
        .iter()
        .map(|m| format!("{:?}", m.args.get("field")))
        .collect();
    for f in ["o.v.stucks", "o.z.val", "o.h.start_combo"] {
        assert!(defaults.iter().any(|d| d.contains(f)), "{f}: {defaults:?}");
    }
    // Export → import gives the same document.
    let url = export_bundle(&doc, mini()).unwrap();
    let (again, _, _) = import_bundle(&url, mini()).unwrap();
    assert_eq!(again, doc);
}

/// `p.u` is the T-11 value (M-18), converted as N-8; `o.ac` wins.
#[test]
fn ability_combo_custom_stat_is_t11() {
    let cases: [(Value, Option<u8>, bool); 5] = [
        (json!(0), None, false),
        (json!(4.5), Some(5), false),
        (json!(30), Some(12), true),
        (json!(-2), Some(1), true),
        (json!(0.4), Some(1), true),
    ];
    for (u, want, warned) in cases {
        let mut v = base_link();
        v["p"] = json!({ "u": u });
        let (doc, report) = import_value(&v);
        assert_eq!(doc.scenario.toggles.ability_combo, want, "p.u = {u}");
        assert!(doc.scenario.custom.is_empty(), "never in custom");
        let range = report.warnings.iter().any(|m| m.key == DocKey::ValueRange);
        assert_eq!(range, warned, "p.u = {u}: {:?}", report.warnings);
    }
    let mut v = base_link();
    v["p"] = json!({ "u": 3 });
    v["o"] = json!({ "ac": { "is_set": true, "val": 9 } });
    assert_eq!(import_value(&v).0.scenario.toggles.ability_combo, Some(9));
}

/// T25-R11: `p.l` (`absolute_status_chance`) is in percent points in the link (its form field `data-d="0"`,
/// min.pretty.js@7bb6 L15237-15250; added inside a status chance kept in percent, L9918-9945): `l = 50` imports as
/// +0.50 (not +50 = +5,000 %), reported as a conversion, and exports back as 50. Its neighbours `p.j` (data-d 1, the
/// site divides by 100) and `p.q` (a raw fraction) are already in model units and stay as they are.
#[test]
fn absolute_status_chance_is_in_percent_points() {
    let mut v = base_link();
    v["p"] = json!({ "l": 50, "j": 0.5, "q": 0.5 });
    let (doc, report) = import_value(&v);
    let custom = &doc.scenario.custom;
    assert_eq!(custom.get("absolute_status_chance"), Some(&0.5), "p.l");
    assert_eq!(custom.get("status_chance"), Some(&0.5), "p.j");
    assert_eq!(custom.get("multishot"), Some(&0.5), "p.q");
    assert!(report.unmapped.is_empty(), "{:?}", report.unmapped);
    assert!(
        report
            .converted
            .iter()
            .any(|m| m.args.get("field") == Some(&MsgArg::Str("p.l".into()))),
        "{:?}",
        report.converted
    );

    // Export writes percent points again, and the link round-trips.
    let url = export_bundle(&doc, mini()).unwrap_or_else(|e| panic!("{e:?}"));
    let (link, _) = super::link::read_link(&url).unwrap();
    assert_eq!(link["p"]["l"], json!(50.0), "{link}");
    assert_eq!(link["p"]["j"], json!(0.5), "{link}");
    let (back, _, _) = import_bundle(&url, mini()).unwrap();
    assert_eq!(back.scenario.custom, doc.scenario.custom);

    // Fractional points keep their decimals (`shift_decimal`, no binary noise): 12.5 points = 0.125.
    v["p"] = json!({ "l": 12.5 });
    let (doc, _) = import_value(&v);
    assert_eq!(
        doc.scenario.custom.get("absolute_status_chance"),
        Some(&0.125)
    );
}

/// Progenitor, Incarnon perks, shards, arcanes, frame slots: export → import identity.
#[test]
fn export_import_identity_on_supported_scenarios() {
    let furis = StableKey(1300);
    let karak = key_of("/Lotus/Weapons/Grineer/KuvaLich/LongGuns/Karak/KuvaKarak");
    let mut docs = Vec::new();

    let mut d = CalcInput {
        v: DOC_VERSION,
        build: BuildDoc::of_weapon(furis),
        scenario: ScenarioDoc::against(EnemySetup::new(StableKey(9004), 150)),
        x: Default::default(),
    };
    d.build.slots = vec![
        item_slot("gen0", "/Lotus/Upgrades/Mods/Pistol/WeaponDamageAmountMod"),
        SlotEntry {
            slot: SlotId::Inc(2),
            content: SlotContent::Perk { index: 1 },
        },
        SlotEntry {
            slot: SlotId::Inc(4),
            content: SlotContent::Perk { index: 2 },
        },
        SlotEntry {
            slot: SlotId::Shard(0),
            content: SlotContent::Shard {
                item: key_of("wfd:shard/violet/primary_electricity"),
                tauforged: true,
            },
        },
        SlotEntry {
            slot: SlotId::Shard(2),
            content: SlotContent::Shard {
                item: key_of("wfd:shard/violet/primary_electricity"),
                tauforged: false,
            },
        },
    ];
    d.scenario.enemy.eximus = true;
    d.scenario.toggles.external_viral = Some(4);
    d.scenario.custom.insert("crit_chance".into(), 0.75);
    d.scenario.custom.insert("heatAdd".into(), 1.25);
    docs.push(d);

    let mut d = CalcInput {
        v: DOC_VERSION,
        build: BuildDoc::of_weapon(karak),
        scenario: ScenarioDoc::against(EnemySetup::new(StableKey(9001), 1)),
        x: Default::default(),
    };
    d.build.variant.progenitor = Some(ProgenitorPick {
        element: DamageType::TOX,
        v10: 571,
    });
    d.build.slots = vec![
        item_slot("gen0", "/Lotus/Upgrades/Mods/Rifle/WeaponDamageAmountMod"),
        item_slot(
            "arcane0",
            "/Lotus/Upgrades/CosmeticEnhancers/Offensive/PrimaryDamageOnNoMelee",
        ),
        item_slot(
            "aura0",
            "/Lotus/Upgrades/Mods/Aura/EnemyArmorReductionAuraMod",
        ),
        item_slot(
            "farcane1",
            "/Lotus/Upgrades/CosmeticEnhancers/Defensive/CritChanceOnDamage",
        ),
        item_slot(
            "fgen2",
            "/Lotus/Upgrades/Mods/Sets/Vigilante/WarframeVigilantePursuitMod",
        ),
    ];
    d.scenario.toggles.armor_strip = 0.35;
    d.scenario.toggles.strength = 2.25;
    d.scenario.buffs.push(BuffPick {
        buff: key_of("wfd:buff/nourish"),
        params: [(ParamKey::new("value"), ParamValue::Num(0.61))]
            .into_iter()
            .collect(),
        caster: None,
    });
    docs.push(d);

    for d in docs {
        let url = export_bundle(&d, mini()).unwrap_or_else(|e| panic!("{e:?}"));
        let (back, _, report) = import_bundle(&url, mini()).unwrap();
        assert_eq!(back, crate::canonical::canonical_doc(&d), "{url}");
        assert!(report.unmapped.is_empty(), "{:?}", report.unmapped);
    }
}

#[test]
fn export_refuses_what_the_link_cannot_express() {
    let (doc, _, _) = import_bundle(&furis_url(), mini()).unwrap();
    type Edit = Box<dyn Fn(&mut CalcInput)>;
    let cases: Vec<(&str, Edit)> = vec![
        (
            "build.weapon_item.rank",
            Box::new(|d| d.build.weapon_item.rank = Some(3)),
        ),
        (
            "build.weapon_item",
            Box::new(|d| d.build.weapon_item.catalyst = false),
        ),
        (
            "build.warframe",
            Box::new(|d| d.build.warframe.frame = Some(StableKey(8000))),
        ),
        (
            "build.slots.fgen5",
            Box::new(|d| {
                d.build.slots.push(item_slot(
                    "fgen5",
                    "/Lotus/Upgrades/Mods/Sets/Vigilante/WarframeVigilanteVigorMod",
                ))
            }),
        ),
        (
            "build.slots.gen0.rank",
            Box::new(|d| {
                if let SlotContent::Item { rank, .. } = &mut d.build.slots[0].content {
                    *rank = Some(1);
                }
            }),
        ),
        ("scenario.enemy", Box::new(|d| d.scenario.enemy.party = 3)),
        (
            "scenario.conditions",
            Box::new(|d| d.scenario.conditions.mode = ConditionMode::Simulated),
        ),
        (
            "scenario.toggles.melee_plan",
            Box::new(|d| d.scenario.toggles.melee_plan = MeleePlanSel::LightLoop),
        ),
        (
            "scenario.toggles.hit_location",
            Box::new(|d| d.scenario.toggles.hit_location = HitLocation::WeakPoint),
        ),
        (
            "scenario.custom.bogus",
            Box::new(|d| {
                d.scenario.custom.insert("bogus".into(), 1.0);
            }),
        ),
        (
            "scenario.buffs.wfd:buff/sonar",
            Box::new(|d| {
                d.scenario.buffs.push(BuffPick {
                    buff: key_of("wfd:buff/sonar"),
                    params: Default::default(),
                    caster: None,
                })
            }),
        ),
    ];
    for (feature, edit) in cases {
        let mut d = doc.clone();
        edit(&mut d);
        match export_bundle(&d, mini()) {
            Err(CodeError::ExportUnsupported { feature: f }) => assert_eq!(&*f, feature),
            other => panic!("{feature}: {other:?}"),
        }
    }
    let mut d = doc.clone();
    d.build.weapon = StableKey(77);
    assert!(matches!(
        export_bundle(&d, mini()),
        Err(CodeError::Invalid(_))
    ));
}

/// Session-local keys (AD-18): on a bundle that numbers the Furis and a mod as local keys, the import writes their
/// uniqueNames into `x`; the export reads them back through `x`.
#[test]
fn local_keys_carry_their_unique_names() {
    let hornet = key_of("/Lotus/Upgrades/Mods/Pistol/WeaponDamageAmountMod");
    let (b, map) = renumbered(&[StableKey(1300), hornet], 7);
    let (doc, _, report) = import_bundle(&furis_url(), &b).unwrap();
    assert!(report.unmapped.is_empty());
    assert_eq!(doc.build.weapon, map[&StableKey(1300)]);
    assert!(doc.build.weapon.is_local());
    assert_eq!(doc.x.len(), 2);
    assert_eq!(
        doc.x[&map[&StableKey(1300)]].as_str(),
        "/Lotus/Weapons/Tenno/Pistol/AutoPistol"
    );
    assert_eq!(
        doc.x[&map[&hornet]].as_str(),
        "/Lotus/Upgrades/Mods/Pistol/WeaponDamageAmountMod"
    );
    let url = export_bundle(&doc, &b).unwrap();
    let (again, _, _) = import_bundle(&url, &b).unwrap();
    assert_eq!(again, doc);
}

fn riven_traits(doc: &CalcInput) -> Vec<(String, f64)> {
    doc.build
        .slots
        .iter()
        .find_map(|s| match &s.content {
            SlotContent::Riven(r) => Some(
                r.traits
                    .iter()
                    .map(|t| (t.trait_id.to_string(), t.value))
                    .collect(),
            ),
            _ => None,
        })
        .expect("a riven slot")
}

/// Riven rows of every kind on the full curated trait table (04 §8.2 conversion table): Weapon Recoil keeps its sign
/// (`±x %` → `±x/100`, although its b is negative), Ammo Efficiency is negated (`v = −x/100`), faction rows are
/// `y − 1`, raw rows stay raw, and the shared keys `base` / `speed` take the trait of the riven's coefficient column.
#[test]
fn riven_rows_convert_by_trait_kind() {
    let b = mini_with_curated_riven_traits();
    let import = |v: &Value| {
        let (doc, _, report) = import_bundle(&lz_link(v), b).unwrap();
        assert!(report.unmapped.is_empty(), "{:?}", report.unmapped);
        doc
    };
    let mut v = base_link();
    v["m"] = json!({ "0": "Riven" });
    v["r"] = json!({
        "1": { "t": "Weapon Recoil", "p": "recoil", "a": "", "v": "-50" },
        "2": { "t": "Ammo Efficiency", "p": "ammoEff", "a": "", "v": "30" },
        "3": { "t": "Damage to Corpus", "p": "Corpus", "a": "SMITE", "v": "1.45" },
        "4": { "t": "Damage", "p": "base", "a": "", "v": "120.5" }
    });
    let doc = import(&v);
    assert_eq!(
        riven_traits(&doc),
        vec![
            ("recoil".into(), -0.5),
            ("ammo_efficiency".into(), -0.3),
            ("damage_to_corpus".into(), 0.45),
            ("damage".into(), 1.205),
        ]
    );
    let url = export_bundle(&doc, b).unwrap();
    let (again, _, _) = import_bundle(&url, b).unwrap();
    assert_eq!(again, doc);

    v["r"] = json!({
        "1": { "t": "Fire Rate / Attack Speed", "p": "speed", "a": "", "v": "60.2" },
        "2": { "t": "Punch Through", "p": "punch_through", "a": "", "v": "2.1" },
        "3": { "t": "Weapon Recoil", "p": "recoil", "a": "", "v": "75" },
        "4": { "t": "Damage to Grineer", "p": "Grineer", "a": "SMITE", "v": "0.85" }
    });
    assert_eq!(
        riven_traits(&import(&v)),
        vec![
            ("fire_rate".into(), 0.602),
            ("punch_through".into(), 2.1),
            ("recoil".into(), 0.75),
            ("damage_to_grineer".into(), -0.15),
        ]
    );

    // A melee riven: `base` and `speed` are the melee traits; Range and Combo Duration are raw.
    let melee = b
        .weapons
        .iter()
        .find(|w| w.riven_class == Some(RivenClass::Melee))
        .expect("a melee weapon in the fixture");
    let mut d = CalcInput {
        v: DOC_VERSION,
        build: BuildDoc::of_weapon(melee.key),
        scenario: ScenarioDoc::against(EnemySetup::new(StableKey(9004), 100)),
        x: Default::default(),
    };
    let riven: Riven = serde_json::from_value(json!({
        "class": "melee",
        "traits": [
            { "trait": "melee_damage", "value": 1.653 },
            { "trait": "attack_speed", "value": 0.551 },
            { "trait": "range", "value": 1.94 },
            { "trait": "combo_duration", "value": 8.1 }
        ]
    }))
    .unwrap();
    d.build.slots.push(SlotEntry {
        slot: SlotId::Gen(0),
        content: SlotContent::Riven(riven),
    });
    let url = export_bundle(&d, b).unwrap_or_else(|e| panic!("{e:?}"));
    let (link, _) = super::link::read_link(&url).unwrap();
    assert_eq!(link["r"]["1"]["p"], "base");
    assert_eq!(link["r"]["2"]["p"], "speed");
    assert_eq!(link["r"]["2"]["v"], "55.1");
    assert_eq!(link["r"]["3"]["v"], "1.94");
    let (back, _, report) = import_bundle(&url, b).unwrap();
    assert!(report.unmapped.is_empty(), "{:?}", report.unmapped);
    assert_eq!(back, d);
}

/// Every percent trait of the curated table except the two of 04 §8.2 imports as `x/100` with the typed sign.
#[test]
fn only_ammo_efficiency_and_combo_gain_are_display_negated() {
    let b = mini_with_curated_riven_traits();
    for id in super::table::DISPLAY_NEGATED {
        assert!(
            b.rules.riven_traits.iter().any(|d| &*d.id == id),
            "{id} is a curated trait"
        );
    }
    for def in &b.rules.riven_traits {
        let v = super::table::riven_value_from_link(def, "10", 10.0);
        let want = match def.input {
            RivenUnit::Percent if super::table::DISPLAY_NEGATED.contains(&&*def.id) => -0.1,
            RivenUnit::Percent => 0.1,
            RivenUnit::FactionMultiplier => 9.0,
            RivenUnit::Absolute => 10.0,
        };
        assert_eq!(v, want, "{}", def.id);
        assert_eq!(
            super::table::riven_value_to_link(def, v),
            "10",
            "{}",
            def.id
        );
    }
}

/// T-24 (00 §6.1): seven elements, 0.25 ..= 0.60; anything else is reported.
#[test]
fn progenitor_element_and_value_follow_t24() {
    let mut v = base_link();
    v["j"] = json!("viral");
    v["jv"] = json!(0.5);
    let (doc, report) = import_value(&v);
    assert_eq!(doc.build.variant.progenitor, None);
    let fields: Vec<&str> = report.unmapped.iter().map(|u| &*u.field).collect();
    assert_eq!(fields, ["j", "jv"]);
    for (jv, want, warned) in [(0.9, 600, true), (0.1, 250, true), (0.571, 571, false)] {
        v["j"] = json!("toxin");
        v["jv"] = json!(jv);
        let (doc, report) = import_value(&v);
        assert_eq!(
            doc.build.variant.progenitor,
            Some(ProgenitorPick {
                element: DamageType::TOX,
                v10: want
            }),
            "jv = {jv}"
        );
        let range = report.warnings.iter().any(|m| m.key == DocKey::ValueRange);
        assert_eq!(range, warned, "jv = {jv}");
    }
}

/// Link content that has no place in the document is reported, not dropped.
#[test]
fn dropped_link_content_is_reported() {
    let mut v = base_link();
    // A riven value without a trait key; a perk whose `mId` names another slot; `p.u` while `o.ac` sets T-11.
    v["m"] = json!({ "0": "Riven", "19": { "mId": 20, "pId": 1 }, "20": { "mId": 20, "pId": 1 } });
    v["r"] = json!({ "1": { "t": "", "p": "", "a": "", "v": "12" } });
    v["o"] = json!({ "ac": { "is_set": true, "val": 9 } });
    v["p"] = json!({ "u": 3 });
    let (doc, report) = import_value(&v);
    let fields: Vec<&str> = report.unmapped.iter().map(|u| &*u.field).collect();
    for f in ["r.1", "m.19", "p.u"] {
        assert!(fields.contains(&f), "{f} not in {fields:?}");
    }
    assert!(!fields.contains(&"m.20"), "{fields:?}");
    assert!(
        doc.build
            .slots
            .iter()
            .any(|s| s.slot == SlotId::Inc(3) && s.content == SlotContent::Perk { index: 1 })
    );
    assert_eq!(doc.scenario.toggles.ability_combo, Some(9));
}

/// `x` maps the keys the document references, not the items behind a perk index or a custom stat id (AD-18).
#[test]
fn x_holds_only_referenced_keys() {
    let furis = mini()
        .weapons
        .iter()
        .find(|w| w.key == StableKey(1300))
        .unwrap();
    let perk = mini().items[furis.incarnon.as_ref().unwrap().tiers[1][1].idx()].key;
    let custom = mini()
        .items
        .iter()
        .find(|i| matches!(&i.kind, ItemKind::CustomStat { inspiration_key } if &**inspiration_key == "crit_chance"))
        .expect("the crit_chance custom stat")
        .key;
    let (b, _) = renumbered(&[perk, custom], 3);
    let mut v = base_link();
    v["m"] = json!({ "19": { "mId": 19, "pId": 1 } });
    v["p"] = json!({ "c": 0.5 });
    let (doc, _, report) = import_bundle(&lz_link(&v), &b).unwrap();
    assert!(report.unmapped.is_empty(), "{:?}", report.unmapped);
    assert_eq!(doc.scenario.custom.get("crit_chance"), Some(&0.5));
    assert!(
        doc.build
            .slots
            .iter()
            .any(|s| s.content == SlotContent::Perk { index: 1 })
    );
    assert!(doc.x.is_empty(), "{:?}", doc.x);
}

/// Values the import would read back as something else are refused by the export (identity on what it accepts).
#[test]
fn export_refuses_values_the_import_reads_differently() {
    let (doc, _, _) = import_bundle(&furis_url(), mini()).unwrap();
    type Edit = Box<dyn Fn(&mut CalcInput)>;
    let cases: Vec<(&str, Edit)> = vec![
        (
            "scenario.toggles.co_status_count",
            Box::new(|d| {
                d.scenario.toggles.co_status_count = CoStatusCount {
                    mode: CoCountMode::Manual,
                    n: None,
                }
            }),
        ),
        (
            "scenario.toggles.external_viral",
            Box::new(|d| d.scenario.toggles.external_viral = Some(0)),
        ),
        (
            "scenario.toggles.armor_strip",
            Box::new(|d| d.scenario.toggles.armor_strip = 1.0),
        ),
        (
            "scenario.toggles.strength",
            Box::new(|d| d.scenario.toggles.strength = 12.0),
        ),
        (
            "scenario.buffs.wfd:buff/roar.value",
            Box::new(|d| {
                d.scenario.buffs.push(BuffPick {
                    buff: key_of("wfd:buff/roar"),
                    params: [(ParamKey::new("value"), ParamValue::Num(0.0))]
                        .into_iter()
                        .collect(),
                    caster: None,
                })
            }),
        ),
        (
            "scenario.custom.crit_chance",
            Box::new(|d| {
                d.scenario.custom.insert("crit_chance".into(), 0.0);
            }),
        ),
        (
            "scenario.custom.abilityCombo",
            Box::new(|d| {
                d.scenario.custom.insert("abilityCombo".into(), 3.0);
            }),
        ),
        (
            "build.variant.progenitor",
            Box::new(|d| {
                d.build.variant.progenitor = Some(ProgenitorPick {
                    element: DamageType::VIR,
                    v10: 600,
                })
            }),
        ),
        (
            "build.variant.progenitor",
            Box::new(|d| {
                d.build.variant.progenitor = Some(ProgenitorPick {
                    element: DamageType::TOX,
                    v10: 100,
                })
            }),
        ),
        (
            "build.slots.gen7.riven.zoom",
            Box::new(|d| {
                for s in &mut d.build.slots {
                    if let SlotContent::Riven(r) = &mut s.content {
                        r.traits[3].value = 0.0;
                    }
                }
            }),
        ),
        (
            "scenario.enemy.level",
            Box::new(|d| d.scenario.enemy.level = 10_000),
        ),
    ];
    for (feature, edit) in cases {
        let mut d = doc.clone();
        edit(&mut d);
        match export_bundle(&d, mini()) {
            Err(CodeError::ExportUnsupported { feature: f }) => assert_eq!(&*f, feature),
            other => panic!("{feature}: {other:?}"),
        }
    }
}
