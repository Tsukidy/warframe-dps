//! The fields T19b puts into `data/generated/` (CONTRACTS.md "2026-12-02 · T19b · Curation tools follow-up"), read from
//! the committed output: a regeneration that loses one of them fails here. Owner: T19b.

use serde_json::Value;
use std::path::Path;

fn generated(file: &str) -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/generated")
        .join(file);
    serde_json::from_str(
        &std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display())),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn record<'v>(list: &'v Value, unique_name: &str) -> &'v Value {
    list.as_array()
        .expect("a list of records")
        .iter()
        .find(|r| r["unique_name"] == unique_name)
        .unwrap_or_else(|| panic!("{unique_name}"))
}

fn attack<'v>(w: &'v Value, slug: &str) -> &'v Value {
    w["attacks"]
        .as_array()
        .expect("attacks")
        .iter()
        .find(|a| a["key"]["slug"] == slug)
        .unwrap_or_else(|| panic!("{slug}"))
}

fn roles(a: &Value) -> Vec<&str> {
    a["roles"]
        .as_array()
        .expect("roles")
        .iter()
        .filter_map(Value::as_str)
        .collect()
}

/// T22-R3: a catalogue item's curated `[[param]]` reaches the bundle (Chromatic Blade's `element`, the target of its
/// conversion; `derive_bundle` copies `CuratedItemFile.params`).
#[test]
fn curated_item_parameters_reach_the_bundle() {
    let items = generated("items/frame_mod.json");
    let cb = record(&items, "/Lotus/Powersuits/Excalibur/SwordOfDoomAugmentCard");
    let params = cb["params"].as_array().expect("params");
    assert_eq!(params.len(), 1, "{params:?}");
    assert_eq!(params[0]["key"], "element");
    assert_eq!(params[0]["default"], "HEA");
}

/// T22-R9 (07 §9.4): the Glaive's recall detonations are `heavy` explosions; the bounce (Volatile) explosions are not.
#[test]
fn glaive_recall_explosions_are_heavy() {
    let melee = generated("weapons/melee.json");
    let g = record(
        &melee,
        "/Lotus/Weapons/Tenno/Melee/Glaives/LightGlaive/LightGlaiveWeapon",
    );
    for slug in ["throw_recall_explosion", "charged_throw_recall_explosion"] {
        let r = roles(attack(g, slug));
        assert!(
            r.contains(&"heavy") && r.contains(&"explosion"),
            "{slug}: {r:?}"
        );
    }
    for slug in ["throw_bounce_explosion", "charged_throw_bounce_explosion"] {
        let r = roles(attack(g, slug));
        assert!(
            !r.contains(&"heavy") && r.contains(&"explosion"),
            "{slug}: {r:?}"
        );
    }
}

/// T20-R14 (06 §7.4 E-6.18): the Kohm's "Single Pellet" is a `feeder` attack; "Fully Spooled" is the one evaluated.
#[test]
fn kohm_single_pellet_is_a_feeder() {
    let primary = generated("weapons/primary.json");
    let k = record(
        &primary,
        "/Lotus/Weapons/Grineer/LongGuns/GrnSpark/GrnSparkRifle",
    );
    assert_eq!(roles(attack(k, "single_pellet")), ["feeder"]);
    assert!(!roles(attack(k, "fully_spooled")).contains(&"feeder"));
}

/// T20-R4: without the `CEDO_GLAIVE_RETURN` fallback, both Cedo glaives take T_ret = 5 s from their authored
/// `return_time` (06 §6.4), and the provenance names the attack override, not a derived `reload_override`.
#[test]
fn cedo_glaive_return_comes_from_the_override() {
    let primary = generated("weapons/primary.json");
    for un in [
        "/Lotus/Weapons/Tenno/LongGuns/TnAlchemistShotgun/TnAlchemistShotgun",
        "/Lotus/Weapons/Tenno/LongGuns/PrimeCedo/PrimeCedoWeapon",
    ] {
        let w = record(&primary, un);
        assert_eq!(attack(w, "alt_fire_glaive")["reload_override"], 5.0, "{un}");
        let overridden = w["provenance"]["overridden"]
            .as_array()
            .expect("overridden");
        assert!(
            overridden
                .iter()
                .any(|o| o == "attacks.alt_fire_glaive.fire"),
            "{un}: {overridden:?}"
        );
        assert!(
            !overridden
                .iter()
                .any(|o| o == "attacks.alt_fire_glaive.reload_override"),
            "{un}: {overridden:?}"
        );
    }
}

/// T18b-R3: every set carries the status of its bonus (`unmodelled` for a set without a curated file).
/// A set whose effect is `member_scale` (Sacrificial, Umbral; 09) has an empty bonus and any status (T23-R17).
#[test]
fn sets_carry_a_status() {
    let sets = generated("sets.json");
    for s in sets.as_array().expect("sets") {
        let status = s["status"].as_str().expect("status");
        if s["bonus"].as_array().is_some_and(Vec::is_empty) && s["member_scale"].is_null() {
            assert!(
                ["unmodelled", "no_damage_effect"].contains(&status),
                "{}: {status}",
                s["unique_name"]
            );
        }
    }
}
