//! T24-R10 (CONTRACTS.md "2026-12-02 · T18c · Derive and import follow-up"): a squadmate's augment buff
//! ("<augment> (squadmate)", T25) picked with `caster = self` next to the same augment in the build's frame counts the
//! build's own cast twice, so resolution warns (`doc.buff_double_count`); the document still resolves. Owner: T18c.

mod support;

use std::collections::BTreeMap;
use support::*;
use wfd_data::GameData;
use wfd_model::*;

fn braton_doc() -> CalcInput {
    let p = mini_dir().join("../scenarios/braton_prime_lancer_l100_sp.json");
    serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

/// The mini bundle plus an Ember augment, its squadmate buff (default caster `ally`, as T25 authors them) and a
/// squadmate aura buff named after an aura of the fixture.
fn fixture() -> (GameData, StableKey, StableKey, StableKey, StableKey) {
    let mut fx = Fx::mini();
    let augment = fx.frame_mod("Fireball Frenzy", 6, 3, Polarity::Madurai);
    let buff = fx.item(
        "wfd:buff/nourish",
        "Fireball Frenzy (squadmate)",
        |it, _| {
            if let ItemKind::Buff { default_caster, .. } = &mut it.kind {
                *default_caster = CasterKind::Ally;
            }
        },
    );
    let aura = fx.aura("Rifle Amp", -9, 5, Polarity::Madurai);
    let aura_buff = fx.item("wfd:buff/nourish", "Rifle Amp (squadmate)", |it, _| {
        if let ItemKind::Buff { default_caster, .. } = &mut it.kind {
            *default_caster = CasterKind::SelfCast;
        }
    });
    let k = |id: ItemId| fx.b.items[id.idx()].key;
    let keys = (k(augment), k(buff), k(aura), k(aura_buff));
    (fx.gd(), keys.0, keys.1, keys.2, keys.3)
}

fn pick(buff: StableKey, caster: Option<Caster>) -> BuffPick {
    BuffPick {
        buff,
        params: BTreeMap::new(),
        caster,
    }
}

fn slot(slot: SlotId, item: StableKey) -> SlotEntry {
    SlotEntry {
        slot,
        content: SlotContent::Item {
            item,
            rank: None,
            params: BTreeMap::new(),
        },
    }
}

fn warning_keys(gd: &GameData, doc: &CalcInput) -> Vec<String> {
    let (_, w) = gd.resolve(doc).unwrap_or_else(|e| panic!("{e:?}"));
    w.iter().map(|m| m.key.as_str().to_owned()).collect()
}

#[test]
fn self_cast_squadmate_augment_next_to_the_augment_warns() {
    let (gd, augment, buff, _, _) = fixture();
    let mut doc = braton_doc();
    doc.build.slots.push(slot(SlotId::FGen(0), augment));
    doc.scenario.buffs = vec![pick(buff, Some(Caster::SelfCast))];
    let (_, w) = gd.resolve(&doc).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(w.len(), 1, "{w:?}");
    assert_eq!(w[0].key.as_str(), "doc.buff_double_count");
    assert_eq!(
        w[0].args.get("buff"),
        Some(&MsgArg::Str("Fireball Frenzy (squadmate)".into()))
    );
    assert_eq!(
        w[0].args.get("item"),
        Some(&MsgArg::Str("Fireball Frenzy".into()))
    );

    // The exilus slot counts too.
    let mut doc = braton_doc();
    doc.build.slots.push(slot(SlotId::FExilus, augment));
    doc.scenario.buffs = vec![pick(buff, Some(Caster::SelfCast))];
    assert_eq!(warning_keys(&gd, &doc), ["doc.buff_double_count"]);
}

#[test]
fn squadmate_casts_and_buffs_without_the_augment_do_not_warn() {
    let (gd, augment, buff, aura, aura_buff) = fixture();
    // The default caster (a squadmate) next to the augment: two casts, no double count.
    let mut doc = braton_doc();
    doc.build.slots.push(slot(SlotId::FGen(0), augment));
    doc.scenario.buffs = vec![pick(buff, None)];
    assert!(warning_keys(&gd, &doc).is_empty());
    doc.scenario.buffs = vec![pick(buff, Some(Caster::ally()))];
    assert!(warning_keys(&gd, &doc).is_empty());
    // A self cast without the augment in the frame.
    let mut doc = braton_doc();
    doc.scenario.buffs = vec![pick(buff, Some(Caster::SelfCast))];
    assert!(warning_keys(&gd, &doc).is_empty());
    // A squadmate's aura next to the build's own aura of that name: two auras stack, not an augment.
    let mut doc = braton_doc();
    doc.build.slots.push(slot(SlotId::Aura(0), aura));
    doc.scenario.buffs = vec![pick(aura_buff, Some(Caster::SelfCast))];
    assert!(warning_keys(&gd, &doc).is_empty());
}

/// The committed bundle (`data/generated/`): the check links a buff to its augment by English name, so this pins the
/// link on the real data, where a rename of either curated file (T25's buff, T24's frame mod) would otherwise turn the
/// warning off silently. Every T25 augment buff "<augment> (squadmate)" (default caster `ally`) has exactly one frame
/// mod "<augment>", and resolving each pair with `caster = self` warns; the self-cast aura buffs pair with auras only,
/// and "Regurgitate (squadmate)" (an ability, not an augment) has no frame mod of that name.
#[test]
fn committed_augment_buffs_pair_with_their_frame_mods() {
    const AUGMENTS: [&str; 18] = [
        "Abating Link",
        "Beguiling Lantern",
        "Empowered Quiver",
        "Fireball Frenzy",
        "Fracturing Crush",
        "Freeze Force",
        "Prey of Dynar",
        "Radiant Finish",
        "Rift Torrent",
        "Savage Silence",
        "Seeking Shuriken",
        "Shadow Haze",
        "Shock Trooper",
        "Smite Infusion",
        "Smoke Shadow",
        "Temporal Erosion",
        "Thermal Transfer",
        "Venom Dose",
    ];
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/generated");
    let gd = GameData::from_json_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let b = gd.bundle();
    let en = |it: &Item| b.names.get("en", &it.name).unwrap_or_default().to_owned();
    let frame_mods = |name: &str| -> Vec<&Item> {
        b.items
            .iter()
            .filter(|it| matches!(it.kind, ItemKind::FrameMod { .. }) && en(it) == name)
            .collect()
    };
    let mut paired = Vec::new();
    for it in &b.items {
        let ItemKind::Buff { default_caster, .. } = &it.kind else {
            continue;
        };
        let name = en(it);
        let Some(augment) = name.strip_suffix(" (squadmate)") else {
            continue;
        };
        let mods = frame_mods(augment);
        match default_caster {
            CasterKind::Ally if augment == "Regurgitate" => assert!(mods.is_empty(), "{name}"),
            CasterKind::Ally => {
                assert_eq!(mods.len(), 1, "{name}: frame mods {}", mods.len());
                paired.push((augment.to_owned(), it.key, mods[0].key));
            }
            _ => assert!(
                mods.is_empty(),
                "{name}: a self-cast aura buff pairs with a frame mod"
            ),
        }
    }
    let got: Vec<&str> = paired.iter().map(|(a, _, _)| a.as_str()).collect();
    let mut sorted = got.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, AUGMENTS, "the augment buffs of T25 that pair");

    // The resolution path on the committed data: each pair warns once.
    let mut doc = braton_doc();
    doc.build.weapon = b
        .weapons
        .iter()
        .find(|w| w.unique_name.as_str().ends_with("/BratonPrime"))
        .expect("Braton Prime")
        .key;
    doc.scenario.enemy.enemy = b.enemies[0].key;
    for (augment, buff, m) in &paired {
        doc.build.slots = vec![slot(SlotId::FGen(0), *m)];
        doc.scenario.buffs = vec![pick(*buff, Some(Caster::SelfCast))];
        let (_, w) = gd
            .resolve(&doc)
            .unwrap_or_else(|e| panic!("{augment}: {e:?}"));
        let hits: Vec<_> = w
            .iter()
            .filter(|m| m.key.as_str() == "doc.buff_double_count")
            .collect();
        assert_eq!(hits.len(), 1, "{augment}: {w:?}");
        assert_eq!(
            hits[0].args.get("item"),
            Some(&MsgArg::Str(augment.as_str().into())),
            "{augment}"
        );
    }
}
