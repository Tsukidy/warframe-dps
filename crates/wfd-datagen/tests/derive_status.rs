//! T19b (CONTRACTS.md "2026-12-02 · T19b · Curation tools follow-up"): two derive paths on a hand-made catalogue with
//! the committed `data/curated/` rules and overrides. `SetDef.status` is the status of the set's curated file after the
//! merge (`JoinedSet.status`: `draft`, `stale`), `unmodelled` without one (T18b-R3); a returning attack that is not a
//! speargun throw and has no authored T_ret is a `data.correction` warning and gets no `reload_override` (06 §6.4; the
//! `CEDO_GLAIVE_RETURN` fallback is gone, T20-R4). Owner: T19b.

use serde_json::json;
use std::path::PathBuf;
use wfd_datagen::derive::overrides::{Overrides, load_overrides};
use wfd_datagen::derive::{Derived, PrevKeys, derive_bundle};
use wfd_datagen::join::{Joined, JoinedSet};
use wfd_datagen::wiki::WikiWeapon;
use wfd_datagen::{JoinedWeapon, PipelineConfig, Report, SpecTablesConfig, ingest_spec_tables};
use wfd_model::{EffectStatus, UniqueName};

/// The uniqueName of Cedo: `overrides/attacks/cedo.toml` makes its "Alt-Fire Glaive" `returning`,
/// `overrides/weapons/primary/cedo.toml` authors its T_ret (5 s).
const CEDO: &str = "/Lotus/Weapons/Tenno/LongGuns/TnAlchemistShotgun/TnAlchemistShotgun";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A Cedo-like shotgun with the alt-fire glaive, and three sets: a `draft` file, a `stale` file, none.
fn catalogue() -> Joined {
    let mut j = Joined::default();
    let wiki: WikiWeapon = serde_json::from_value(json!({
        "Name": "Cedo", "InternalName": CEDO, "Slot": "Primary", "Class": "Shotgun", "Trigger": "Semi-Auto",
        "Magazine": 20, "Reload": 1.5, "MaxRank": 30, "_TooltipAttackDisplay": 1,
        "Attacks": [
            { "AttackName": "Normal Attack", "Damage": { "Impact": 10, "Puncture": 10, "Slash": 10 },
              "CritChance": 0.1, "CritMultiplier": 2.0, "StatusChance": 0.1, "FireRate": 3.0, "Multishot": 5,
              "ShotType": "Hit-Scan" },
            { "AttackName": "Alt-Fire Glaive", "Damage": { "Slash": 100 },
              "CritChance": 0.1, "CritMultiplier": 2.0, "StatusChance": 0.1, "FireRate": 1.0, "Multishot": 1,
              "ShotType": "Projectile" }
        ]
    }))
    .expect("wiki weapon");
    j.weapons.push(JoinedWeapon {
        unique_name: UniqueName::from(CEDO),
        name: "Cedo".into(),
        module: "Module:Weapons/data/primary".into(),
        key: "Cedo".into(),
        wiki,
        pe: None,
        wfcd: None,
    });
    for (n, status) in [
        ("Draft", Some(EffectStatus::Draft)),
        ("Stale", Some(EffectStatus::Stale)),
        ("Bare", None),
    ] {
        j.sets.push(JoinedSet {
            unique_name: UniqueName::from(
                format!("/Lotus/Upgrades/Mods/Sets/Test/{n}SetMod").as_str(),
            ),
            name: format!("{n} Test Set").into(),
            status,
            ..JoinedSet::default()
        });
    }
    j
}

fn derive(ov: &Overrides) -> (Derived, Report) {
    let cfg = PipelineConfig::developer(&repo());
    let curated = cfg.curated.load_curated().expect("data/curated loads");
    let mut spec = ingest_spec_tables(
        &cfg.spec,
        &SpecTablesConfig::read(&cfg.spec_tables).expect("spec_tables.toml"),
    )
    .expect("spec tables");
    // The catalogue has none of the weapons the 04 §2.14 rows name.
    spec.co_catalogue.clear();
    let mut report = Report::default();
    let d = derive_bundle(
        &catalogue(),
        &json!({}),
        &curated,
        ov,
        &spec,
        &PrevKeys::default(),
        &mut report,
    )
    .expect("derive");
    (d, report)
}

fn committed_overrides() -> Overrides {
    load_overrides(&PipelineConfig::developer(&repo()).curated).expect("overrides load")
}

fn no_t_ret(r: &Report) -> bool {
    r.warnings.iter().any(|m| {
        m.key.as_str() == "data.correction"
            && matches!(m.get("detail"), Some(wfd_model::MsgArg::Str(s)) if s.contains("has no T_ret"))
            && matches!(m.get("what"), Some(wfd_model::MsgArg::Str(s)) if &**s == CEDO)
    })
}

fn glaive(d: &Derived) -> &wfd_model::Attack {
    let w = d
        .bundle
        .weapons
        .iter()
        .find(|w| w.unique_name.as_str() == CEDO)
        .expect("Cedo is in the bundle");
    w.attacks
        .iter()
        .find(|a| a.roles.contains(wfd_model::AttackRoles::RETURNING))
        .expect("the returning glaive")
}

/// T18b-R3: a set's curated status reaches `SetDef.status`; a set without a file is `unmodelled`.
#[test]
fn set_status_reaches_the_set_def() {
    let (d, _) = derive(&committed_overrides());
    let status = |n: &str| {
        let u = format!("/Lotus/Upgrades/Mods/Sets/Test/{n}SetMod");
        d.bundle
            .sets
            .iter()
            .find(|s| s.unique_name.as_str() == u)
            .unwrap_or_else(|| panic!("{u}"))
            .status
    };
    assert_eq!(status("Draft"), EffectStatus::Draft);
    assert_eq!(status("Stale"), EffectStatus::Stale);
    assert_eq!(status("Bare"), EffectStatus::Unmodelled);
}

/// T20-R4: with the authored T_ret (the committed `overrides/weapons/primary/cedo.toml`) the glaive returns after 5 s
/// and nothing is reported; without it the returning attack is reported and gets no value.
#[test]
fn returning_attack_without_t_ret_is_reported() {
    let (d, r) = derive(&committed_overrides());
    assert_eq!(glaive(&d).reload_override, Some(5.0));
    assert!(!no_t_ret(&r), "{:?}", r.warnings);

    let mut ov = committed_overrides();
    let before = ov.weapons.len();
    ov.weapons.retain(|(_, f)| f.id.as_str() != CEDO);
    assert_eq!(ov.weapons.len(), before - 1, "the Cedo weapon override");
    let (d, r) = derive(&ov);
    let g = glaive(&d);
    assert!(
        !g.roles.contains(wfd_model::AttackRoles::SPEARGUN_THROW),
        "{:?}",
        g.roles
    );
    assert_eq!(g.reload_override, None);
    assert!(no_t_ret(&r), "{:?}", r.warnings);
}
