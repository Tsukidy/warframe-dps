//! T18b (T19-R8; CONTRACTS.md "2026-12-02 · Manager · Rulings on T19 and SF18", ruling 2): the non-catalogue curated
//! files reach the bundle. The fixture tree `tests/fixtures/placed/curated/` holds one file of each kind (a buff, a
//! custom stat, a set bonus, an Incarnon family; README.md there); the catalogue is hand-made (one rifle, the three
//! members of the test set). Each test runs the merge (tier 3), the validators of the curated files, derive with the
//! committed `data/curated/rules/` and spec tables, writes the `data/generated/` files of the bundle
//! (`emit::bundle_files`) and loads them with `wfd-data` (the reference validator of pipeline.md §8.2), then checks
//! its kind on the loaded bundle.

use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use wfd_datagen::derive::overrides::Overrides;
use wfd_datagen::derive::{PrevKeys, derive_bundle};
use wfd_datagen::join::{Joined, JoinedItem, JoinedSet};
use wfd_datagen::wiki::{WikiMod, WikiModSet, WikiWeapon};
use wfd_datagen::{
    EffectInputs, InputTree, JoinedWeapon, PipelineConfig, Report, SpecTablesConfig,
    ValidationConfig, attach_effects, ingest_spec_tables, validate,
};
use wfd_model::{
    BuffGroup, Bundle, CasterKind, EffectStatus, EffectTier, Item, ItemKind, ParamValue, Target,
    UniqueName, ValueExpr,
};

const RIFLE: &str = "/Lotus/Weapons/Test/PlacementRifle";
const SET: &str = "/Lotus/Upgrades/Mods/Sets/Test/PlacementSetMod";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture_tree() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/placed/curated")
}

/// The hand-made catalogue: the rifle of the Incarnon family and the members of the test set (piece C never counts).
fn catalogue() -> Joined {
    let mut j = Joined::default();
    let wiki: WikiWeapon = serde_json::from_value(json!({
        "Name": "Placement Rifle", "InternalName": RIFLE, "Slot": "Primary", "Class": "Rifle", "Trigger": "Auto",
        "Magazine": 30, "Reload": 2.0, "MaxRank": 30, "_TooltipAttackDisplay": 1,
        "Attacks": [{ "AttackName": "Normal Attack", "Damage": { "Impact": 10, "Puncture": 10, "Slash": 10 },
                      "CritChance": 0.2, "CritMultiplier": 2.0, "StatusChance": 0.1, "FireRate": 10.0,
                      "Multishot": 1, "ShotType": "Hit-Scan" }]
    }))
    .expect("wiki weapon");
    j.weapons.push(JoinedWeapon {
        unique_name: UniqueName::from(RIFLE),
        name: "Placement Rifle".into(),
        module: "Module:Weapons/data/primary".into(),
        key: "Placement Rifle".into(),
        wiki,
        pe: None,
        wfcd: None,
    });
    for piece in ["A", "B", "C"] {
        let name = format!("Placement Set Piece {piece}");
        let mut it: JoinedItem = wfd_datagen::curated::merge::bare_item(&name);
        it.unique_name = UniqueName::from(
            format!("/Lotus/Upgrades/Mods/Test/PlacementSetPiece{piece}").as_str(),
        );
        let m: WikiMod = serde_json::from_value(json!({
            "Name": name, "Type": "Rifle", "Set": "Placement Test Set", "MaxRank": 5, "Rarity": "Rare"
        }))
        .expect("wiki mod");
        it.wiki_mod = Some(m);
        j.items.push(it);
    }
    let wiki_set: WikiModSet = serde_json::from_value(json!({
        "Name": "Placement Test Set", "InternalName": SET, "NumUpgradesInSet": 3,
        "Description": "+10% Critical Chance per set piece"
    }))
    .expect("wiki set");
    j.sets.push(JoinedSet {
        unique_name: UniqueName::from(SET),
        name: "Placement Test Set".into(),
        wiki: Some(wiki_set),
        ..JoinedSet::default()
    });
    j
}

/// The bundle of the fixture tree, its build report and the loaded `data/generated/` form.
struct Placed {
    bundle: Bundle,
    report: Report,
}

fn placed() -> &'static Placed {
    static P: OnceLock<Placed> = OnceLock::new();
    P.get_or_init(|| {
        let cfg = PipelineConfig::developer(&repo());
        let mut curated = cfg.curated.load_curated().expect("data/curated loads");
        let fixtures = InputTree::Dir(fixture_tree())
            .load_curated()
            .expect("the fixture tree loads");
        assert_eq!(fixtures.items.len(), 3, "buff, custom stat, set");
        assert_eq!(fixtures.incarnon.len(), 1);
        curated.items = fixtures.items;
        curated.incarnon = fixtures.incarnon;
        let mut spec = ingest_spec_tables(
            &cfg.spec,
            &SpecTablesConfig::read(&cfg.spec_tables).expect("spec_tables.toml"),
        )
        .expect("spec tables");
        // The catalogue has none of the weapons the 04 §2.14 rows name.
        spec.co_catalogue.clear();
        let mut j = catalogue();
        let mut report = Report::default();
        attach_effects(&mut j, &EffectInputs::from_curated(&curated), &mut report)
            .expect("effects");
        let v = ValidationConfig {
            curated: curated.clone(),
            ..ValidationConfig::default()
        };
        validate(&j, &v, &mut report).expect("validation runs");
        let d = derive_bundle(
            &j,
            &json!({}),
            &curated,
            &Overrides::default(),
            &spec,
            &PrevKeys::default(),
            &mut report,
        )
        .expect("derive");
        // pipeline.md §8.1 files, loaded by `wfd-data` (schema and the reference validator, pipeline.md §8.2).
        let dir =
            std::env::temp_dir().join(format!("wfd-datagen-placement-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (rel, text) in
            wfd_datagen::emit::bundle_files(&d.bundle, &d.weapon_files, &d.enemy_files)
        {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        let gd = wfd_data::GameData::from_json_dir(&dir).expect("the generated files load");
        let bundle = gd.bundle().clone();
        assert_eq!(bundle, d.bundle, "the JSON form round-trips");
        let _ = std::fs::remove_dir_all(&dir);
        Placed { bundle, report }
    })
}

fn item<'b>(b: &'b Bundle, u: &str) -> &'b Item {
    b.items
        .iter()
        .find(|i| i.unique_name.as_str() == u)
        .unwrap_or_else(|| panic!("{u} is not in the bundle"))
}

/// The fixture files pass every validator and placement check (the build report has no error), and the "not placed
/// yet" warning of T19 is gone.
#[test]
fn placed_fixtures_build_without_errors() {
    let p = placed();
    assert!(p.report.errors.is_empty(), "{:?}", p.report.errors);
    assert!(
        !p.report
            .warnings
            .iter()
            .any(|m| format!("{m:?}").contains("not placed in the bundle")),
        "the T19 warning about unplaced files is gone"
    );
}

/// A `buff/<group>/` file with a `wfd:` id is an `ItemKind::Buff` item with every kind field of the file, its effects
/// (ids assigned), status, tier, rank and sources; it is in `items/buff.json`, has a stable key and an English name.
#[test]
fn placed_buff_reaches_the_bundle() {
    let b = &placed().bundle;
    let it = item(b, "wfd:buff/placement_test");
    assert_eq!(
        it.kind,
        ItemKind::Buff {
            group: BuffGroup::Ability,
            toggle: Some(wfd_model::ToggleId("T-13".into())),
            strength_scaled: true,
            duration_scaled: true,
            default_caster: CasterKind::Ally,
            subsumable: true,
            inspiration_key: Some("o.test".into()),
            ability_source: true,
        }
    );
    assert_eq!(it.status, EffectStatus::Draft);
    assert_eq!(it.effect_tier, Some(EffectTier::Curated));
    assert_eq!(it.max_rank, 3);
    assert_eq!(it.effects.len(), 1);
    assert_eq!(&*it.effects[0].id, "e0");
    assert_eq!(
        it.effects[0].target,
        Target::Stat(wfd_model::StatKey::BaseDmg)
    );
    assert_eq!(it.compat.slot_type, None);
    assert_eq!(&*it.sources, &["T18b placement fixture".into()]);
    assert_eq!(b.names.get("en", &it.name), Some("Placement Test Buff"));
    assert!(
        b.stable_keys
            .iter()
            .any(|(k, u)| *k == it.key && u == &it.unique_name)
    );
}

/// A `custom/` file is an `ItemKind::CustomStat` item with its `inspiration_key`, `[[param]]` and the effect that
/// reads the user's value.
#[test]
fn placed_custom_stat_reaches_the_bundle() {
    let b = &placed().bundle;
    let it = item(b, "wfd:custom/placement_test");
    assert_eq!(
        it.kind,
        ItemKind::CustomStat {
            inspiration_key: "p.test".into()
        }
    );
    assert_eq!(it.params.len(), 1);
    assert_eq!(it.params[0].key.as_str(), "value");
    assert_eq!(it.params[0].default, ParamValue::Num(0.0));
    assert!(matches!(&it.effects[0].value, ValueExpr::Param(p) if p.as_str() == "value"));
    assert_eq!(it.status, EffectStatus::Draft);
    assert_eq!(
        b.names.get("en", &it.name),
        Some("Placement Test Custom Stat")
    );
}

/// A `set/` file fills its `SetDef`: the bonus (`per = set_piece`), `noncounting` as the member's item id (09 E-9.40)
/// and `member_scale`; the members keep their set.
#[test]
fn placed_set_bonus_reaches_the_bundle() {
    let b = &placed().bundle;
    let s = b
        .sets
        .iter()
        .find(|s| s.unique_name.as_str() == SET)
        .expect("the test set");
    assert_eq!(s.members.len(), 3);
    let c = item(b, "/Lotus/Upgrades/Mods/Test/PlacementSetPieceC");
    assert_eq!(s.noncounting.as_slice(), &[c.id]);
    assert_eq!(s.member_scale.as_deref(), Some(&[1.0, 1.5, 2.0][..]));
    assert_eq!(s.bonus.len(), 1);
    assert_eq!(&*s.bonus[0].id, "bonus");
    assert_eq!(s.bonus[0].per.as_slice(), &[wfd_model::Per::SetPiece]);
    for m in &s.members {
        assert_eq!(b.items[m.0 as usize].set, Some(s.id));
    }
    // Two counting pieces equipped: N_S = 2 (09 E-9.40; C never counts).
    let pieces: Vec<_> = s.members.iter().copied().collect();
    assert_eq!(
        wfd_model::sets::count_pieces(&b.items, &b.sets, pieces).as_slice(),
        &[(s.id, 2)]
    );
}

/// An `incarnon/` family is `Weapon.family` and `Weapon.incarnon` on its variant weapon (the variant column, perks by
/// evolution and index) and one `ItemKind::IncarnonPerk` item per perk in `items/incarnon.json`.
#[test]
fn placed_incarnon_family_reaches_the_bundle() {
    let b = &placed().bundle;
    let w = b
        .weapons
        .iter()
        .find(|w| w.unique_name.as_str() == RIFLE)
        .expect("the rifle");
    let inc = w.incarnon.as_ref().expect("the rifle's Incarnon line");
    assert_eq!(w.family, Some(inc.family));
    assert_eq!(&*inc.variant, "placement_rifle");
    // A native line: five evolutions (09 E-9.60 T(W)); placement rejects evolution V on a Genesis line.
    assert!(inc.native);
    let names: Vec<Vec<&str>> = inc
        .tiers
        .iter()
        .map(|t| {
            t.iter()
                .map(|id| b.items[id.0 as usize].unique_name.as_str())
                .collect()
        })
        .collect();
    assert_eq!(
        names,
        [
            vec!["wfd:perk/placement_test/form"],
            vec![
                "wfd:perk/placement_test/second_a",
                "wfd:perk/placement_test/second_b"
            ],
            vec!["wfd:perk/placement_test/third"],
            vec!["wfd:perk/placement_test/fourth"],
            vec!["wfd:perk/placement_test/fifth"],
        ]
    );
    for (t, perks) in inc.tiers.iter().enumerate() {
        for (i, id) in perks.iter().enumerate() {
            assert_eq!(
                b.items[id.0 as usize].kind,
                ItemKind::IncarnonPerk {
                    family: inc.family,
                    tier: t as u8 + 1,
                    index: i as u8
                }
            );
        }
    }
    let a = item(b, "wfd:perk/placement_test/second_a");
    assert_eq!(a.status, EffectStatus::Draft);
    assert!(matches!(&a.effects[0].value, ValueExpr::Variants { by } if by.len() == 1));
    assert_eq!(
        item(b, "wfd:perk/placement_test/fifth").status,
        EffectStatus::Unmodelled
    );
    assert_eq!(b.names.get("en", &a.name), Some("Placement Second A"));
    // The perk's sources fall back to the family file's.
    assert_eq!(&*a.sources, &["T18b placement fixture".into()]);
}

/// The placement inputs are the committed layout of pipeline.md §6.1 (the loader classifies them by directory).
#[test]
fn fixture_tree_is_in_the_curated_layout() {
    for d in ["buff/ability", "custom", "set", "incarnon/primary"] {
        assert!(Path::new(&fixture_tree()).join(d).is_dir(), "{d}");
    }
}
