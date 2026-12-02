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
