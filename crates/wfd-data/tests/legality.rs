//! The legality cases of T04's acceptance through document resolution (incompatible pair, Semi-only mod, second riven,
//! illegal slot, Jade's second aura, the Helminth host rule), the `x`-map decode of session-local keys (AD-18), the
//! T-11 alias of `abilityCombo` (M-18, N-8), and the read side the server uses (catalogue, details, schema, search,
//! candidates). Validation never blocks evaluation (09 §1.5): every case resolves, and the rule is a violation.

mod support;

use std::collections::BTreeMap;
use support::*;
use wfd_data::{DataError, EntityKind, GameData, SearchQuery, encode_bundle};
use wfd_model::api::ItemKindName;
use wfd_model::*;

fn read_doc(name: &str) -> CalcInput {
    let p = mini_dir().join("../scenarios").join(name);
    serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

fn braton_doc() -> CalcInput {
    read_doc("braton_prime_lancer_l100_sp.json")
}

fn key(gd: &GameData, suffix: &str) -> StableKey {
    gd.bundle()
        .stable_keys
        .iter()
        .find(|(_, u)| u.as_str().ends_with(suffix))
        .unwrap_or_else(|| panic!("{suffix}"))
        .0
}

fn set_slot(doc: &mut CalcInput, slot: SlotId, content: SlotContent) {
    doc.build.slots.retain(|e| e.slot != slot);
    doc.build.slots.push(SlotEntry { slot, content });
}

fn item(k: StableKey) -> SlotContent {
    SlotContent::Item {
        item: k,
        rank: None,
        params: BTreeMap::new(),
    }
}

fn violations(gd: &GameData, doc: &CalcInput) -> Vec<String> {
    let (r, _) = gd.resolve(doc).unwrap_or_else(|e| panic!("{e:?}"));
    keys(&r.violations).into_iter().map(str::to_owned).collect()
}

#[test]
fn incompatible_pair() {
    let gd = mini();
    let mut doc = braton_doc();
    set_slot(
        &mut doc,
        SlotId::Gen(0),
        item(key(&gd, "Rifle/WeaponStatusChanceSPMod")),
    );
    set_slot(
        &mut doc,
        SlotId::Gen(1),
        item(key(&gd, "Rifle/WeaponStunChanceMod")),
    );
    let (r, _) = gd.resolve(&doc).unwrap();
    let v = r
        .violations
        .iter()
        .find(|v| v.key.as_str() == "excl.pair")
        .expect("excl.pair");
    assert_eq!(v.slots.as_slice(), [SlotId::Gen(0), SlotId::Gen(1)]);
    assert_eq!(v.severity, RuleSeverity::Illegal);
}

#[test]
fn semi_only_mod() {
    let gd = mini();
    let semi = key(&gd, "Rifle/RifleSemiAutoFantasyMod");
    let mut doc = braton_doc();
    set_slot(&mut doc, SlotId::Gen(0), item(semi));
    assert!(
        violations(&gd, &doc).contains(&"compat.semi".to_owned()),
        "Braton Prime is automatic"
    );
    let mut doc = read_doc("rubico_eximus_heavy_gunner_l58_overguard.json");
    set_slot(&mut doc, SlotId::Gen(7), item(semi));
    assert!(
        !violations(&gd, &doc).contains(&"compat.semi".to_owned()),
        "Rubico is semi-automatic"
    );
}

#[test]
fn second_riven() {
    let gd = mini();
    let r = Riven {
        class: RivenClass::Rifle,
        traits: [RivenTrait {
            trait_id: "multishot".into(),
            value: 1.2,
        }]
        .into_iter()
        .collect(),
        rank: None,
        polarity: None,
        drain: None,
        family: None,
    };
    let mut doc = braton_doc();
    set_slot(&mut doc, SlotId::Gen(6), SlotContent::Riven(r.clone()));
    assert!(!violations(&gd, &doc).contains(&"dup.riven".to_owned()));
    set_slot(&mut doc, SlotId::Gen(7), SlotContent::Riven(r));
    let (res, _) = gd.resolve(&doc).unwrap();
    let v = res
        .violations
        .iter()
        .find(|v| v.key.as_str() == "dup.riven")
        .unwrap();
    assert_eq!(v.severity, RuleSeverity::IllegalUnverified);
    // A riven can only sit in a general slot.
    let mut bad = braton_doc();
    set_slot(
        &mut bad,
        SlotId::Aura(0),
        SlotContent::Riven(res.build.r#gen[6].clone().riven().unwrap()),
    );
    let issues = gd.resolve(&bad).unwrap_err();
    assert_eq!(issues[0].key.as_str(), "doc.slot_content");
}

trait SlotRiven {
    fn riven(self) -> Option<Riven>;
}

impl SlotRiven for Slot {
    fn riven(self) -> Option<Riven> {
        match self {
            Slot::Riven(r) => Some(r),
            _ => None,
        }
    }
}

#[test]
fn illegal_slots() {
    let gd = mini();
    let mut doc = braton_doc();
    set_slot(
        &mut doc,
        SlotId::Stance,
        item(key(&gd, "MeleeTrees/KatanaCmbThreeMeleeTree")),
    );
    set_slot(
        &mut doc,
        SlotId::Arcane(1),
        item(key(&gd, "Offensive/PrimaryDamageOnNoMelee")),
    );
    let (r, _) = gd.resolve(&doc).unwrap();
    let counts: Vec<SlotId> = r
        .violations
        .iter()
        .filter(|v| v.key.as_str() == "slot.count")
        .flat_map(|v| v.slots.clone())
        .collect();
    assert_eq!(counts, [SlotId::Stance, SlotId::Arcane(1)]);
    // A warframe mod in a weapon slot fails the PE type (E-9.4), a weapon mod in a warframe slot E-9.8.
    let mut doc = braton_doc();
    set_slot(
        &mut doc,
        SlotId::Gen(0),
        item(key(&gd, "Vigilante/WarframeVigilanteVigorMod")),
    );
    set_slot(
        &mut doc,
        SlotId::FGen(0),
        item(key(&gd, "Rifle/WeaponCritChanceMod")),
    );
    let (r, _) = gd.resolve(&doc).unwrap();
    let ct: Vec<SlotId> = r
        .violations
        .iter()
        .filter(|v| v.key.as_str() == "compat.type")
        .map(|v| v.slots[0])
        .collect();
    assert_eq!(ct, [SlotId::Gen(0), SlotId::FGen(0)]);
}

#[test]
fn jade_second_aura() {
    let gd = mini();
    let cp = key(&gd, "Aura/EnemyArmorReductionAuraMod");
    let combo_aura = key(&gd, "Aura/PlayerMeleeStartingComboAuraMod");
    let mut doc = braton_doc();
    set_slot(&mut doc, SlotId::Aura(0), item(cp));
    set_slot(&mut doc, SlotId::Aura(1), item(combo_aura));
    doc.build.warframe.frame = Some(key(&gd, "Powersuits/Choir/Choir"));
    assert!(violations(&gd, &doc).is_empty(), "Jade has two aura slots");
    doc.build.warframe.frame = Some(key(&gd, "Excalibur/Excalibur"));
    let (r, _) = gd.resolve(&doc).unwrap();
    assert_eq!(keys(&r.violations), ["slot.count"]);
    assert_eq!(r.violations[0].slots.as_slice(), [SlotId::Aura(1)]);
}

#[test]
fn helminth_host_rule() {
    let gd = mini();
    let mut doc = braton_doc();
    doc.build.warframe.frame = Some(key(&gd, "Rhino/Rhino"));
    set_slot(
        &mut doc,
        SlotId::Subsumed,
        SlotContent::Subsumed {
            ability: key(&gd, "wfd:buff/eclipse"),
            replaced: None,
        },
    );
    doc.scenario.buffs = vec![BuffPick {
        buff: key(&gd, "wfd:buff/roar"),
        params: BTreeMap::new(),
        caster: Some(Caster::SelfCast),
    }];
    assert_eq!(violations(&gd, &doc), ["helminth.host"]);
    doc.scenario.buffs[0].caster = None;
    assert!(
        violations(&gd, &doc).is_empty(),
        "T-13 Roar is ally-cast by default (T-37)"
    );
}

#[test]
fn x_map_resolves_local_keys_by_unique_name() {
    let gd = mini();
    let real = read_doc("real/braton_prime_lancer_l100_sp.json");
    let (r, w) = gd.resolve(&real).unwrap();
    assert!(w.is_empty());
    let (plain, _) = gd.resolve(&braton_doc()).unwrap();
    assert_eq!(r.build, plain.build);
    assert_eq!(r.scenario, plain.scenario);
    // A local key without an `x` entry; a local key whose uniqueName the bundle does not know.
    let mut unmapped = real.clone();
    unmapped.x.remove(&StableKey(LOCAL_KEY_BASE + 1));
    let issues = gd.resolve(&unmapped).unwrap_err();
    assert_eq!(issues[0].key.as_str(), "doc.local_key_unmapped");
    let mut unknown = real.clone();
    unknown.x.insert(
        StableKey(LOCAL_KEY_BASE + 1),
        UniqueName::new("/Lotus/Upgrades/Mods/Gone"),
    );
    let (r, w) = gd.resolve(&unknown).unwrap();
    assert_eq!(
        w[0].key.as_str(),
        "doc.item_unknown",
        "a slot item is dropped with a warning"
    );
    assert_eq!(r.build.r#gen[0], Slot::Empty);
    let mut unknown_weapon = real;
    unknown_weapon.x.insert(
        StableKey(LOCAL_KEY_BASE),
        UniqueName::new("/Lotus/Weapons/Gone"),
    );
    assert_eq!(
        gd.resolve(&unknown_weapon).unwrap_err()[0].key.as_str(),
        "doc.item_unknown"
    );
}

#[test]
fn retired_and_unknown_keys() {
    let mut fx = Fx::mini();
    fx.b.retired_keys.push((
        StableKey(3999),
        UniqueName::new("/Lotus/Upgrades/Mods/Retired"),
    ));
    let gd = fx.gd();
    assert!(gd.is_retired(StableKey(3999)));
    let mut doc = braton_doc();
    set_slot(&mut doc, SlotId::Gen(0), item(StableKey(3999)));
    let (r, w) = gd.resolve(&doc).unwrap();
    assert_eq!(keys_of(&w), ["doc.item_retired"]);
    assert_eq!(r.build.r#gen[0], Slot::Empty);
    set_slot(&mut doc, SlotId::Gen(0), item(StableKey(3998)));
    assert_eq!(keys_of(&gd.resolve(&doc).unwrap_err()), ["doc.key_unknown"]);
    let mut doc = braton_doc();
    doc.build.weapon = StableKey(3999);
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.item_retired"],
        "the weapon cannot be dropped"
    );
    let mut doc = braton_doc();
    doc.build.weapon = key(&gd, "Rifle/WeaponDamageAmountMod");
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.key_wrong_kind"]
    );
    let mut doc = braton_doc();
    doc.v = DOC_VERSION + 1;
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.version_unsupported"]
    );
}

fn keys_of(ms: &[wfd_model::message::Message]) -> Vec<&str> {
    ms.iter().map(|m| m.key.as_str()).collect()
}

#[test]
fn ability_combo_alias_moves_into_t11() {
    let gd = mini();
    let mut doc = braton_doc();
    doc.scenario.custom.insert("abilityCombo".into(), 4.4);
    let (r, w) = gd.resolve(&doc).unwrap();
    assert!(w.is_empty());
    assert_eq!(r.scenario.toggles.ability_combo, Some(4));
    assert!(r.scenario.custom.is_empty(), "an alias, not an effect");
    doc.scenario.custom.insert("abilityCombo".into(), 30.0);
    let (r, w) = gd.resolve(&doc).unwrap();
    assert_eq!(r.scenario.toggles.ability_combo, Some(12));
    assert_eq!(keys_of(&w), ["doc.value_range"]);
    doc.scenario.custom.insert("abilityCombo".into(), -2.0);
    assert_eq!(
        gd.resolve(&doc).unwrap().0.scenario.toggles.ability_combo,
        Some(1)
    );
    doc.scenario.custom.insert("abilityCombo".into(), 0.0);
    assert_eq!(
        gd.resolve(&doc).unwrap().0.scenario.toggles.ability_combo,
        None
    );
    doc.scenario.custom.insert("abilityCombo".into(), 7.0);
    doc.scenario.toggles.ability_combo = Some(3);
    assert_eq!(
        gd.resolve(&doc).unwrap().0.scenario.toggles.ability_combo,
        Some(3),
        "T-11 wins"
    );
    doc.scenario.custom.insert("base".into(), 0.5);
    let (r, _) = gd.resolve(&doc).unwrap();
    assert_eq!(r.scenario.custom.len(), 1);
    doc.scenario.custom.insert("no_such_stat".into(), 1.0);
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.custom_unknown"]
    );
}

#[test]
fn document_issues() {
    let gd = mini();
    let mut doc = braton_doc();
    doc.build.slots.push(doc.build.slots[0].clone());
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.slot_duplicate"]
    );
    let mut doc = braton_doc();
    set_slot(&mut doc, SlotId::Gen(0), SlotContent::Perk { index: 0 });
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.slot_content"]
    );
    // Slot ids built in code with an index past the build's arrays: doc.slot_unknown, no panic.
    for slot in [
        SlotId::Gen(8),
        SlotId::Aura(2),
        SlotId::Arcane(2),
        SlotId::FArcane(2),
        SlotId::Inc(0),
        SlotId::Inc(1),
        SlotId::Inc(6),
        SlotId::Shard(5),
    ] {
        let mut doc = braton_doc();
        let content = match slot {
            SlotId::Inc(_) => SlotContent::Perk { index: 0 },
            _ => doc.build.slots[0].content.clone(),
        };
        doc.build.slots.push(SlotEntry { slot, content });
        assert_eq!(
            keys_of(&gd.resolve(&doc).unwrap_err()),
            ["doc.slot_unknown"],
            "{slot:?}"
        );
    }
    let mut doc = braton_doc();
    doc.build.stance_combo = Some(ComboKey::new("sideways"));
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.combo_unknown"]
    );
    let mut doc = braton_doc();
    doc.scenario
        .conditions
        .overrides
        .insert(EffectKey::new("wfd:nothing#x"), CondOverride::Force(true));
    let (_, w) = gd.resolve(&doc).unwrap();
    assert_eq!(keys_of(&w), ["doc.effect_unknown"]);
    let mut doc = braton_doc();
    doc.scenario.toggles.pellet_hit = vec![AttackFraction {
        attack: AttackKey {
            slug: "gone".into(),
            idx: 9,
        },
        fraction: 0.5,
    }];
    let (r, w) = gd.resolve(&doc).unwrap();
    assert_eq!(keys_of(&w), ["doc.attack_unknown"]);
    assert!(r.scenario.toggles.pellet_hit.is_empty());
    let a = gd.bundle().weapons[r.build.weapon.idx()].attacks[0]
        .key
        .clone();
    doc.scenario.toggles.pellet_hit = vec![
        AttackFraction {
            attack: a.clone(),
            fraction: 0.5,
        },
        AttackFraction {
            attack: AttackKey { idx: 0, ..a },
            fraction: 0.4,
        },
    ];
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.attack_duplicate"]
    );
    let mut doc = braton_doc();
    doc.scenario.buffs = vec![BuffPick {
        buff: key(&gd, "wfd:buff/roar"),
        params: [(ParamKey::new("nope"), ParamValue::Num(1.0))]
            .into_iter()
            .collect(),
        caster: None,
    }];
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.param_unknown"]
    );
    doc.scenario.buffs[0].params = [(ParamKey::new("value"), ParamValue::Bool(true))]
        .into_iter()
        .collect();
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.param_invalid"]
    );
    let mut doc = braton_doc();
    doc.build.variant.kitgun = Some(KitgunPicks {
        grip: StableKey(6100),
        loader: StableKey(6200),
    });
    assert_eq!(
        keys_of(&gd.resolve(&doc).unwrap_err()),
        ["doc.variant_invalid"],
        "Braton Prime is no kitgun"
    );
}

#[test]
fn to_doc_writes_x_for_local_keys() {
    let mut fx = Fx::mini();
    let w = fx.weapon_id("Rifle/BratonPrime");
    let local = StableKey(LOCAL_KEY_BASE + 7);
    let old = fx.b.weapons[w.idx()].key;
    fx.b.weapons[w.idx()].key = local;
    fx.b.stable_keys
        .iter_mut()
        .find(|(k, _)| *k == old)
        .unwrap()
        .0 = local;
    let gd = fx.gd();
    let mut doc = braton_doc();
    doc.build.weapon = local;
    doc.x
        .insert(local, gd.bundle().weapons[w.idx()].unique_name.clone());
    let (r, _) = gd.resolve(&doc).unwrap();
    let back = gd.to_doc(&r.build, &r.scenario);
    assert_eq!(back.x.len(), 1);
    assert_eq!(
        back.x[&local].as_str(),
        "/Lotus/Weapons/Tenno/Rifle/BratonPrime"
    );
    let (again, _) = gd.resolve(&back).unwrap();
    assert_eq!(again.build, r.build);
}

#[test]
fn validation_never_blocks() {
    let gd = mini();
    let mut doc = braton_doc();
    doc.build.weapon_item.rank = Some(40);
    let (r, _) = gd.resolve(&doc).unwrap();
    assert!(keys(&r.violations).contains(&"cap.rank"));
    assert_eq!(r.build.item.rank, 40, "the value is kept as entered");
}

#[test]
fn reference_validator_rejects_broken_bundles() {
    let mut fx = Fx::mini();
    let first = fx.b.stable_keys[0].clone();
    fx.b.stable_keys.push(first);
    match GameData::from_bytes(&encode_bundle(&fx.b)) {
        Err(DataError::Invalid(p)) => {
            assert!(p.iter().any(|m| m.contains("appears twice")), "{p:?}")
        }
        other => panic!("{other:?}"),
    }
    let mut fx = Fx::mini();
    fx.b.items[0].id = ItemId(7);
    assert!(matches!(
        GameData::from_bytes(&encode_bundle(&fx.b)),
        Err(DataError::Invalid(_))
    ));
    let mut fx = Fx::mini();
    fx.b.items[0].set = Some(SetId(999));
    assert!(matches!(
        GameData::from_bytes(&encode_bundle(&fx.b)),
        Err(DataError::Invalid(_))
    ));
    // A shard item whose uniqueName does not name its colour (`wfd:shard/<colour>/<bonus>`): shard.bonus could never
    // be checked, so the bundle fails to load.
    let mut fx = Fx::mini();
    // (`Fx::item` names the copy `wfd:test/item/not_a_shard_path`.)
    fx.item(
        "wfd:shard/violet/primary_electricity",
        "not_a_shard_path",
        |_, _| {},
    );
    match GameData::from_bytes(&encode_bundle(&fx.b)) {
        Err(DataError::Invalid(p)) => {
            assert!(
                p.iter().any(|m| m.contains("wfd:shard/<colour>/<bonus>")),
                "{p:?}"
            )
        }
        other => panic!("{other:?}"),
    }
    let mut bytes = encode_bundle(&Fx::mini().b);
    let last = bytes.len() - 1;
    bytes[last] ^= 0xFF;
    assert!(matches!(
        GameData::from_bytes(&bytes),
        Err(DataError::HashMismatch)
    ));
}

/// An `extra/<task>.json` file is merged by the rule of `data/fixtures/README.md` ("Extension files").
#[test]
fn json_dir_merges_extension_files() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mini_with_extra");
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(&mini_dir(), &dir);
    std::fs::create_dir_all(dir.join("extra")).unwrap();
    let base = mini();
    let mut item = base.bundle().items[0].clone();
    item.id = ItemId(base.bundle().items.len() as u32);
    item.key = StableKey(3990);
    item.unique_name = UniqueName::new("wfd:test/extra_item");
    item.name = NameKey::new("wfd:test/extra_item");
    // Named to sort after every task's `extra/<task>.json` of the fixture (T10.json …): its item's id continues the
    // sequence of everything loaded before it.
    let file = dir.join("extra/zz_T04_test.json");
    let extra = serde_json::json!({
        "items": [item],
        "names": { "wfd:test/extra_item": "Extra Item" },
        "stable_keys": [[3990, "wfd:test/extra_item"]],
        "rules": { "game_constants": { "T04.test": 1.5 } },
    });
    std::fs::write(&file, serde_json::to_string_pretty(&extra).unwrap()).unwrap();
    let gd = GameData::from_json_dir(&dir).unwrap();
    assert_eq!(gd.bundle().items.len(), base.bundle().items.len() + 1);
    assert_eq!(gd.bundle().rules.game_constants["T04.test"], 1.5);
    assert!(gd.by_unique_name("wfd:test/extra_item").is_some());
    // An extension never overrides a value.
    let clash = serde_json::json!({ "rules": { "riven_formula": { "disposition": 1.5 } } });
    std::fs::write(&file, clash.to_string()).unwrap();
    assert!(matches!(
        GameData::from_json_dir(&dir),
        Err(DataError::Json { .. })
    ));
    std::fs::remove_dir_all(&dir).unwrap();
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let t = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir(&p, &t);
        } else {
            std::fs::copy(&p, &t).unwrap();
        }
    }
}

#[test]
fn catalogue_details_and_schema() {
    // The fixture's Blind Justice carries its stance tag (T04-1, fixture-mini.6), so Nikana Prime lists one stance.
    let fx = Fx::mini();
    let gd = fx.gd();
    let b = gd.bundle();
    let c = gd.catalog();
    assert_eq!(c.data_version, b.manifest.data_version);
    assert_eq!(
        (
            c.weapons.len(),
            c.items.len(),
            c.enemies.len(),
            c.frames.len()
        ),
        (
            b.weapons.len(),
            b.items.len(),
            b.enemies.len(),
            b.frames.len()
        )
    );
    let serration = c.items.iter().find(|i| i.key == StableKey(3301)).unwrap();
    assert_eq!(
        (serration.name.as_ref(), serration.drain, serration.kind),
        ("Serration", 4, ItemKindName::WeaponMod)
    );
    let rhino = c
        .frames
        .iter()
        .find(|f| f.key == key(&gd, "Rhino/Rhino"))
        .unwrap();
    assert_eq!(rhino.helminth_host, Some(key(&gd, "wfd:buff/roar")));
    let wd = gd.weapon_detail(StableKey(1204)).unwrap();
    assert_eq!(wd.name.as_ref(), "Braton Prime");
    assert!(
        wd.slot_layout.slots.contains(&SlotId::Exilus)
            && !wd.slot_layout.slots.contains(&SlotId::Stance)
    );
    assert_eq!(wd.slot_layout.arcane_slots, 1);
    let nikana = gd
        .weapon_detail(key(&gd, "PrimeKatana/PrimeNikana"))
        .unwrap();
    assert_eq!(nikana.stances.len(), 1);
    assert!(
        nikana.stances[0]
            .combos
            .iter()
            .any(|c| c.kind == ComboType::Neutral)
    );
    assert!(
        nikana
            .melee
            .as_ref()
            .unwrap()
            .plans
            .contains(&wfd_model::api::MeleePlanKind::LightLoop)
    );
    let furis = gd.weapon_detail(key(&gd, "Pistol/AutoPistol")).unwrap();
    assert_eq!(
        furis.incarnon.as_ref().unwrap().tiers.len(),
        3,
        "evolutions 2 … 4 of a Genesis weapon"
    );
    let catchmoon = gd
        .weapon_detail(key(&gd, "SUModularSecondaryBarrelAPart"))
        .unwrap();
    assert!(catchmoon.modular.as_ref().unwrap().loaders.is_some());
    assert!(
        gd.weapon_detail(StableKey(3301)).is_none(),
        "an item key names no weapon"
    );
    let id = gd
        .item_detail(key(&gd, "Rifle/WeaponStatusChanceSPMod"))
        .unwrap();
    assert_eq!(id.incompatible, [key(&gd, "Rifle/WeaponStunChanceMod")]);
    assert_eq!(id.compat.categories, ["Rifle".into()] as [Box<str>; 1]);
    let ed = gd.enemy_detail(key(&gd, "grineer/lancer")).unwrap();
    assert_eq!(ed.faction.as_ref(), "grineer");
    assert!(gd.enemy_detail(StableKey(1204)).is_none());
    let s = gd.schema();
    assert_eq!(s.toggles.len(), b.rules.toggles.len());
    assert!(
        s.buffs.iter().any(|x| x.id.as_ref() == "roar"
            && x.toggle.as_ref().is_some_and(|t| t.0.as_ref() == "T-13"))
    );
    let ac = s
        .custom_stats
        .iter()
        .find(|c| c.id.as_ref() == "abilityCombo")
        .unwrap();
    assert_eq!(ac.toggle.as_ref().map(|t| t.0.as_ref()), Some("T-11"));
    assert!(s.riven_traits.iter().all(|t| t.range.is_none()));
    assert_eq!(s.slot_layouts.len(), 7, "every weapon slot");
    assert_eq!(
        s.melee_plans.len(),
        wfd_model::api::MeleePlanKind::ALL.len()
    );
    assert_eq!(s.conditions.classes.len(), 4);
    assert_eq!(s.views[0].label.as_ref(), "view.health.label");
}

#[test]
fn search_by_text_kind_faction_and_stat() {
    let gd = mini();
    let hits = gd.search(&SearchQuery {
        text: "Serration".into(),
        ..Default::default()
    });
    assert_eq!(hits[0].key, StableKey(3301));
    assert_eq!(hits[0].kind, EntityKind::Item);
    let fuzzy = gd.search(&SearchQuery {
        text: "brtn prm".into(),
        ..Default::default()
    });
    assert_eq!(fuzzy[0].key, StableKey(1204));
    let all = gd.search(&SearchQuery::default());
    assert!(
        all.windows(2).all(|w| w[0].key < w[1].key),
        "equal scores ordered by key (AD-19)"
    );
    let weapons = gd.search(&SearchQuery {
        kinds: vec![EntityKind::Weapon],
        ..Default::default()
    });
    assert_eq!(weapons.len(), gd.bundle().weapons.len());
    let grineer = gd.search(&SearchQuery {
        faction: Some("grineer".into()),
        ..Default::default()
    });
    assert!(!grineer.is_empty() && grineer.iter().all(|h| h.kind == EntityKind::Enemy));
    let auras = gd.search(&SearchQuery {
        item_kinds: vec![ItemKindName::Aura],
        ..Default::default()
    });
    assert_eq!(auras.len(), 2);
    let cc = gd.search(&SearchQuery {
        stat: Some("cc_rel".into()),
        ..Default::default()
    });
    assert!(
        cc.iter()
            .any(|h| h.key == key(&gd, "Rifle/WeaponCritChanceMod")),
        "{cc:?}"
    );
    let limited = gd.search(&SearchQuery {
        limit: Some(3),
        ..Default::default()
    });
    assert_eq!(limited.len(), 3);
}

#[test]
fn candidates_follow_legality() {
    let gd = mini();
    let doc = braton_doc();
    let cands = gd.candidates(&doc, SlotId::Gen(0), None, None);
    assert!(!cands.is_empty());
    let stun = cands
        .iter()
        .find(|c| c.key() == key(&gd, "Rifle/WeaponStunChanceMod"));
    assert!(stun.is_some_and(|c| c.is_legal()));
    let installed = cands
        .iter()
        .find(|c| c.key() == key(&gd, "Rifle/WeaponCritChanceMod"))
        .unwrap();
    assert_eq!(
        installed.reason().map(|m| m.key.as_str()),
        Some("dup.mod"),
        "already installed in another slot"
    );
    let semi = cands
        .iter()
        .find(|c| c.key() == key(&gd, "Rifle/RifleSemiAutoFantasyMod"))
        .unwrap();
    assert_eq!(semi.reason().map(|m| m.key.as_str()), Some("compat.semi"));
    assert!(cands.iter().all(|c| {
        gd.bundle()
            .items
            .iter()
            .any(|i| i.key == c.key() && matches!(i.compat.slot_type, Some(ModSlotType::Primary)))
    }));
    let q = gd.candidates(&doc, SlotId::Gen(0), Some("serr"), None);
    assert_eq!(q[0].key(), StableKey(3301));
    let arcanes = gd.candidates(&doc, SlotId::Arcane(0), None, None);
    assert!(arcanes.iter().any(|c| c.is_legal()));
    assert!(arcanes.iter().any(|c| {
        c.reason()
            .is_some_and(|m| m.key.as_str() == "arcane.family")
    }));
    let sub = gd.candidates(&doc, SlotId::Subsumed, None, None);
    assert!(sub.iter().any(|c| c.key() == key(&gd, "wfd:buff/eclipse")));
    let perks = gd.candidates(
        &read_doc("furis_incarnon_corrupted_heavy_gunner_l1000_sp.json"),
        SlotId::Inc(2),
        None,
        None,
    );
    assert_eq!(perks.len(), 2);
}

/// The riven-generation inputs of the optimizer (contract review API-12): the class of a weapon and the traits its
/// riven can roll (E-9.50, E-9.55 T2, T5; §12.3 companion vintage traits).
#[test]
fn riven_class_and_generation_traits() {
    use wfd_data::legality::{riven_class, riven_traits_for};
    let mut fx = Fx::mini();
    let companion = fx.weapon("Rifle/BratonPrime", "sentinel_rifle", |w, _| {
        w.slot = WeaponSlot::Companion;
        w.riven_class = Some(RivenClass::Companion);
    });
    for t in &mut fx.b.rules.riven_traits {
        if &*t.id == "zoom" {
            t.vintage_companion = true;
        }
    }
    let gd = fx.gd();
    let braton = fx.weapon_id("Rifle/BratonPrime");
    let nikana = fx.weapon_id("PrimeKatana/PrimeNikana");
    let glory = fx.weapon_id("Choir/ChoirEruptWeapon");
    assert_eq!(riven_class(&gd, braton), Some(RivenClass::Rifle));
    assert_eq!(riven_class(&gd, glory), None);
    let ids = |w| {
        riven_traits_for(&gd, w)
            .iter()
            .map(|t| t.id.to_string())
            .collect::<Vec<_>>()
    };
    assert!(
        ids(braton).contains(&"multishot".to_owned()) && ids(braton).contains(&"zoom".to_owned())
    );
    assert!(
        !ids(nikana).contains(&"multishot".to_owned()),
        "no Melee coefficient (T2)"
    );
    assert!(ids(glory).is_empty());
    assert!(
        !ids(companion).contains(&"zoom".to_owned()),
        "vintage traits are never generated on companion rivens"
    );
    assert!(
        ids(companion).contains(&"multishot".to_owned()),
        "the Rifle column of the weapon class"
    );
}

/// The used capacity a `cap.exceeded` violation of the whole build reports.
fn cap_exceeded(gd: &GameData, b: &Build, s: &Scenario, mode: CapacityMode) -> Option<f64> {
    let mut s = s.clone();
    s.toggles.capacity = mode;
    wfd_data::legality::check(gd, b, &s)
        .iter()
        .find(|v| v.key.as_str() == "cap.exceeded" && v.slots.is_empty())
        .map(|v| match v.args.get("used") {
            Some(MsgArg::Num(x)) => *x,
            other => panic!("used: {other:?}"),
        })
}

/// T03d: the capacity of the fixture's Braton scenario (spec 00 §3.8) on the Public Export drains (09 EC-09-73: PE
/// wins; `data/fixtures/tools/history/t03d_2026_12_02.py`). E-9.12 ξ(r) = baseDrain + r at maximum rank: Serration
/// 4+10 = 14, Split Chamber 10+5 = 15, Point Strike 4+5 = 9, Vital Sense 4+5 = 9, Infected Clip (Naramon) 6+5 = 11,
/// Stormbringer (Naramon) 6+5 = 11, Primed Bane of Grineer 4+10 = 14, Speed Trigger 4+5 = 9. Braton Prime has no
/// innate polarity: unpolarized U = 92 on capacity 60 (E-9.16, Catalyst). E-9.14: a Forma of the mod's polarity
/// halves its slot, rounding up, so it saves 7, 7, 7, 5, 5, 4, 4, 4 (sorted); E-9.19: five Forma save 31 < 92 − 60,
/// six save 35, so N_forma* = 6 with U = 57, and the best layout with five leaves U = 61. (The `M:Mods` drains the
/// fixture held before gave U = 80 and 4 Forma.)
#[test]
fn braton_scenario_capacity_follows_the_pe_drains() {
    use wfd_data::legality::{min_forma, slot_cost};
    let gd = mini();
    let (r, w) = gd.resolve(&braton_doc()).unwrap();
    assert!(w.is_empty());
    assert!(r.violations.is_empty(), "{:?}", keys(&r.violations));
    let drains: Vec<i16> = (0..8u8)
        .map(|i| {
            let Slot::Mod { item, .. } = &r.build.r#gen[usize::from(i)] else {
                panic!("gen{i}")
            };
            slot_cost(&gd, &r.build, SlotId::Gen(i), &pick(&gd, *item))
                .unwrap()
                .drain
        })
        .collect();
    assert_eq!(drains, [14, 15, 9, 9, 11, 11, 14, 9]);
    assert_eq!(drains.iter().sum::<i16>(), 92);
    let f = min_forma(&gd, &r.build, CapacityMode::AnyForma);
    assert_eq!(
        (f.capacity, f.forma, f.umbra_forma, f.used),
        (60, Some(6), Some(0), 57)
    );
    let s = &r.scenario;
    assert_eq!(s.toggles.capacity, CapacityMode::AnyForma, "T-35 default");
    assert_eq!(cap_exceeded(&gd, &r.build, s, CapacityMode::AnyForma), None);
    assert_eq!(
        cap_exceeded(&gd, &r.build, s, CapacityMode::Current),
        Some(92.0),
        "unpolarized U = 92"
    );
    assert_eq!(
        cap_exceeded(&gd, &r.build, s, CapacityMode::Budget(6)),
        None
    );
    assert_eq!(
        cap_exceeded(&gd, &r.build, s, CapacityMode::Budget(5)),
        Some(61.0),
        "best U with 5 Forma"
    );
}

/// T03d: the 09 §3.1 chains (E-9.4) of every fixture primary weapon (Primary / Rifle and Primary / Launcher: Primary,
/// Rifle, Assault Rifle; Bow: Primary, Rifle, Bow; Sniper Rifle: Primary, Rifle, Sniper; Shotgun: Primary, Shotgun) and
/// of Glory (Secondary / Exalted Weapon: Pistol, Exalted Weapon). Before, Torid held Primary only, so a Rifle mod failed
/// `compat.type` on it, and Glory held none, so no mod fit it. On Glory a Pistol mod (Hornet Strike, Barrel Diffusion:
/// PE type SECONDARY, `Type` Pistol, no tags) now passes E-9.4 (Pistol ∈ nodes(Glory)) and E-9.5 (no
/// incompatibility tag meets Glory's POWER_WEAPON, NO_AIM, AOE; exalt_req of X-EXALT is empty for both), and a Rifle
/// mod (Serration) still fails `compat.type`.
#[test]
fn weapon_categories_follow_the_compatibility_chain() {
    use wfd_data::legality::check_slot;
    let gd = mini();
    let b = gd.bundle();
    let weapon = |suffix: &str| {
        b.weapons
            .iter()
            .find(|w| w.unique_name.as_str().ends_with(suffix))
            .unwrap_or_else(|| panic!("{suffix}"))
    };
    let names = |w: &Weapon| {
        b.rules
            .categories
            .iter()
            .filter(|c| w.categories.contains(CategorySet::bit(c.bit)))
            .map(|c| c.name.to_string())
            .collect::<Vec<_>>()
    };
    let mut primaries = 0;
    for w in b.weapons.iter().filter(|w| w.slot == WeaponSlot::Primary) {
        let chain: &[&str] = match w.class {
            WeaponClass::Rifle | WeaponClass::Launcher => &["Primary", "Rifle", "Assault Rifle"],
            WeaponClass::Bow => &["Primary", "Rifle", "Bow"],
            WeaponClass::Sniper => &["Primary", "Rifle", "Sniper"],
            WeaponClass::Shotgun => &["Primary", "Shotgun"],
            c => panic!("{}: {c:?} has no row here", w.unique_name.as_str()),
        };
        assert_eq!(names(w), chain, "{}", w.unique_name.as_str());
        primaries += 1;
    }
    // 11 base primaries and the Kohm of `extra/T15c.json` (a shotgun: Primary, Shotgun; CONTRACTS.md "T15c").
    assert_eq!(primaries, 12, "every fixture primary weapon");
    let torid = weapon("Bio/BioWeapon");
    assert_eq!(names(torid), ["Primary", "Rifle", "Assault Rifle"]);
    let glory = weapon("Choir/ChoirEruptWeapon");
    assert_eq!(names(glory), ["Pistol", "Exalted Weapon"]);
    let mod_id = |suffix: &str| {
        b.items
            .iter()
            .find(|i| i.unique_name.as_str().ends_with(suffix))
            .unwrap_or_else(|| panic!("{suffix}"))
            .id
    };
    let on = |w: &Weapon, suffix: &str| {
        check_slot(
            &gd,
            &build(&gd, w.id),
            SlotId::Gen(0),
            &pick(&gd, mod_id(suffix)),
        )
    };
    let vs = on(torid, "Rifle/WeaponDamageAmountMod");
    assert!(vs.is_empty(), "Serration on Torid: {:?}", keys(&vs));
    for pistol_mod in [
        "Pistol/WeaponDamageAmountMod",
        "Pistol/WeaponFireIterationsMod",
    ] {
        let vs = on(glory, pistol_mod);
        assert!(vs.is_empty(), "{pistol_mod} on Glory: {:?}", keys(&vs));
    }
    assert_eq!(
        keys(&on(glory, "Rifle/WeaponDamageAmountMod")),
        ["compat.type"],
        "Serration on Glory"
    );
}
