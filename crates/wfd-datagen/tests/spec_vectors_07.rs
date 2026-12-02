//! Spec vectors of 07 that the data pipeline implements: TV-07-10 (heavy table resolution, E-7.40, E-7.41;
//! `heavy_def`) and TV-07-12 (stance normalisation, E-7.0; `normalise_stances`). The inputs are the vectors' own
//! numbers, written as the `Module:Stances/data` entries they quote (07-melee.md L1807-1825); the 9-A and 9-B rows
//! are the curated tables `data/curated/rules/melee/{heavy_class,heavy_kappa}.toml`. The last test checks the
//! committed `data/generated/` against the vectors' real-data facts (Blind Justice Neutral N_K = 8, the Machete and
//! Hirudo heavies).

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use wfd_datagen::wiki::WikiAttack;
use wfd_datagen::wiki::WikiWeapon;
use wfd_datagen::{JoinedWeapon, Report, heavy_def, normalise_stances};
use wfd_model::curated::{
    AttackTriggersFile, CuratedFile, HeavyClassFile, HeavyKappaFile, parse_curated,
};
use wfd_model::{
    AttackIdx, ComboSource, ComboTable, ComboType, CrowdControl, HeavySource, MeleeClass,
    MeleeRules, StanceId, StatusType, Strike, StrikeType, UniqueName,
};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load<T: CuratedFile>(rel: &str) -> T {
    let path = repo().join(rel);
    let text = std::fs::read_to_string(&path).unwrap();
    parse_curated(&path, &text).unwrap()
}

fn melee_rules() -> MeleeRules {
    let hc: HeavyClassFile = load("data/curated/rules/melee/heavy_class.toml");
    let hk: HeavyKappaFile = load("data/curated/rules/melee/heavy_kappa.toml");
    MeleeRules {
        heavy_class: hc.row,
        heavy_kappa: hk.row.iter().map(|r| (r.weapon.clone(), r.kappa)).collect(),
        ..MeleeRules::default()
    }
}

fn tables(module: Value, stances: &[(&str, u16)]) -> (Vec<ComboTable>, Report) {
    let ids: BTreeMap<Box<str>, StanceId> = stances
        .iter()
        .map(|(n, i)| ((*n).into(), StanceId(*i)))
        .collect();
    let mut r = Report::default();
    let t = normalise_stances(&module, &ids, &mut r);
    (t, r)
}

fn combo<'t>(t: &'t [ComboTable], source: &ComboSource, kind: ComboType) -> &'t [Strike] {
    &t.iter()
        .find(|x| &x.source == source)
        .unwrap()
        .combos
        .iter()
        .find(|c| c.kind == kind)
        .unwrap()
        .strikes
}

fn input(s: &[Strike], u: u8) -> Vec<&Strike> {
    s.iter().filter(|x| x.input == u).collect()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} vs {b}");
}

/// TV-07-12: every case of the vector, as the module's evaluated entries.
#[test]
fn tv_07_12_stance_normalisation() {
    let pad = json!({"Dmg": [100]});
    let module = json!({
        "__Legend": {},
        "Blind Justice": {"StanceName": "Blind Justice", "WeaponType": "Nikana",
            "Forward Block": {"Name": "Heeding Call", "Attacks": [pad, pad,
                {"Dmg": [200, 400, 100], "Hits": [1, 1, 1], "Procs": {"1": "", "3": ""}, "Types": ["Sweep", "", "Slam"]}]}},
        "Hysteria": {"StanceName": "Hysteria", "WeaponType": "Exalted Weapon",
            "Neutral": {"Attacks": [pad, pad, pad, pad, {"Dmg": [300], "Procs": ["Slash", "Stagger"]}]}},
        "Gaia's Tragedy": {"StanceName": "Gaia's Tragedy", "WeaponType": "Sword",
            "Forward Block": {"Attacks": [{"Dmg": [200, 100], "Hits": [2, 1], "Types": ["", "Slam"],
                "Procs": ["Knockback"], "SlashMultiplier": [2]}]}},
        "Bullet Dance": {"StanceName": "Bullet Dance", "WeaponType": "Gunblade",
            "Neutral": {"Attacks": [pad, pad, pad, pad, {"Dmg": [300], "Hits": [3], "Procs": ["Knockback"],
                "SlashMultiplier": [1.25, 1], "ImpactMultiplier": [1.25, 1], "PunctureMultiplier": [1.25, 1]}]}},
        "Galeforce Dawn": {"StanceName": "Galeforce Dawn", "WeaponType": "Heavy Blade",
            "Forward Block": {"Attacks": [pad, {"Dmg": [100, 200, 100, 300], "Procs": ["Knockback", "Knockback", "Bleed", ""],
                "Types": ["Slam"]}]}},
        "High Noon": {"StanceName": "High Noon", "WeaponType": "Gunblade",
            "Block": {"Attacks": [{"Dmg": [300, 100], "Procs": ["Stagger", "Knockback"], "Types": ["Slam"],
                "SlashMultiplier": [1.25, 1], "ImpactMultiplier": [1.25, 1], "PunctureMultiplier": [1.25, 1]}]}},
        "Conclave Stance": {"StanceName": "Conclave Stance", "WeaponType": "Sword", "ConclaveOnly": true,
            "Neutral": {"Attacks": [pad]}}
    });
    let names = [
        ("Blind Justice", 0),
        ("Hysteria", 1),
        ("Gaia's Tragedy", 2),
        ("Bullet Dance", 3),
        ("Galeforce Dawn", 4),
        ("High Noon", 5),
    ];
    let (t, r) = tables(module, &names);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(t.len(), 6, "the Conclave-only table is dropped");
    let st = |i: u16| ComboSource::Stance(StanceId(i));

    // Blind Justice Forward Block input 3: procs [[], [], []]; 3 strikes, the third a Slam.
    let s = input(combo(&t, &st(0), ComboType::ForwardBlock), 2);
    assert_eq!(s.len(), 3);
    assert!(s.iter().all(|x| x.procs.is_empty() && x.cc.is_empty()));
    assert_eq!(
        s.iter().map(|x| x.ty).collect::<Vec<_>>(),
        [StrikeType::Sweep, StrikeType::Plain, StrikeType::Slam]
    );
    // Hysteria Neutral input 5: one strike with procs [Slash, Stagger].
    let s = input(combo(&t, &st(1), ComboType::Neutral), 4);
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].procs.as_slice(), [StatusType::SLA]);
    assert_eq!(s[0].cc.as_slice(), [CrowdControl::Stagger]);
    // Gaia's Tragedy Forward Block input 1: (200 %, Knockback, S_SLA 1.0) ×2 and one Slam (100 %, no proc, factor 1).
    let s = input(combo(&t, &st(2), ComboType::ForwardBlock), 0);
    assert_eq!(s.len(), 3);
    for x in &s[..2] {
        close(x.mult, 2.0);
        assert_eq!(x.procs.as_slice(), [StatusType::IMP]);
        assert_eq!(x.phys, [1.0, 0.0, 0.0]);
        assert_eq!(x.ty, StrikeType::Plain);
    }
    close(s[2].mult, 1.0);
    assert_eq!(s[2].ty, StrikeType::Slam);
    assert!(s[2].procs.is_empty());
    assert_eq!(s[2].phys, [0.0, 0.0, 0.0]);
    // Bullet Dance Neutral input 5: 3 strikes of 300 % with Knockback and S^phys 0.25 on SLA, IMP, PUN.
    let s = input(combo(&t, &st(3), ComboType::Neutral), 4);
    assert_eq!(s.len(), 3);
    for x in s {
        close(x.mult, 3.0);
        assert_eq!(x.procs.as_slice(), [StatusType::IMP]);
        assert_eq!(x.phys, [0.25, 0.25, 0.25]);
    }
    // Galeforce Dawn Forward Block input 2: padded [Slam, "", "", ""]; direct sum 600 % of 700 %.
    let s = input(combo(&t, &st(4), ComboType::ForwardBlock), 1);
    assert_eq!(
        s.iter().map(|x| x.ty).collect::<Vec<_>>(),
        [
            StrikeType::Slam,
            StrikeType::Plain,
            StrikeType::Plain,
            StrikeType::Plain
        ]
    );
    assert_eq!(s[0].procs.as_slice(), [StatusType::IMP]);
    assert_eq!(s[2].procs.as_slice(), [StatusType::SLA]);
    assert!(s[3].procs.is_empty());
    let direct: f64 = s
        .iter()
        .filter(|x| x.ty != StrikeType::Slam)
        .map(|x| x.mult)
        .sum();
    close(direct, 6.0);
    // High Noon Block input 1: the step-0 override ["", Slam]: a direct 300 % strike (Stagger, S^phys 0.25) and a Slam.
    let s = input(combo(&t, &st(5), ComboType::Block), 0);
    assert_eq!(s.len(), 2);
    assert_eq!((s[0].ty, s[1].ty), (StrikeType::Plain, StrikeType::Slam));
    close(s[0].mult, 3.0);
    assert_eq!(s[0].cc.as_slice(), [CrowdControl::Stagger]);
    assert_eq!(s[0].phys, [0.25, 0.25, 0.25]);
    assert_eq!(s[1].procs.as_slice(), [StatusType::IMP]);
    // Every correction is a report line (07 E-7.0 "every step writes a data-report line").
    let lines: Vec<String> = r
        .corrections
        .iter()
        .map(|m| format!("{:?}", m.args))
        .collect();
    for needle in [
        "Blind Justice Forward Block input 3",
        "Galeforce Dawn Forward Block input 2",
        "High Noon Block input 1",
        "Conclave",
    ] {
        assert!(
            lines.iter().any(|l| l.contains(needle)),
            "{needle}: {lines:?}"
        );
    }
}

fn weapon(name: &str, class: &str, un: &str) -> JoinedWeapon {
    JoinedWeapon {
        unique_name: UniqueName::from(un),
        name: name.into(),
        module: "Module:Weapons/data/melee".into(),
        key: name.into(),
        wiki: WikiWeapon {
            name: name.into(),
            class: Some(class.into()),
            slot: Some("Melee".into()),
            attacks: vec![Default::default(); 3],
            ..WikiWeapon::default()
        },
        pe: None,
        wfcd: None,
    }
}

/// TV-07-10: Machete (σ_1 = 1.2, heavy 2 σ = 1), Sparring (heavy 1 σ = 2.4 with the Slam excluded, heavy 2 the 9-A
/// breakdown), Hirudo (κ = 6.5/12).
#[test]
fn tv_07_10_heavy_table_resolution() {
    let rules = melee_rules();
    let module = json!({
        "Machete": {"StanceName": "Machete", "WeaponType": "Machete", "StancelessStance": true,
            "Heavy": {"FromWeapon": true, "Attacks": [
                {"Dmg": [125, 125, 125], "Hits": [2, 1, 1], "Procs": ["", "Bleed", ""], "Types": ["360", "360", "360"]},
                {"Dmg": [500], "Hits": [1], "Procs": ["Knockdown"]}]}},
        "Sparring": {"StanceName": "Sparring", "WeaponType": "Sparring", "StancelessStance": true,
            "Heavy": {"FromWeapon": true, "Attacks": [
                {"Dmg": [500, 400], "Types": ["", "Slam"]},
                {"Dmg": [100], "Hits": [4]}]}}
    });
    let (t, r) = tables(module, &[]);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut rep = Report::default();

    let m = heavy_def(
        &weapon("Machete", "Machete", "/test/Machete"),
        &t,
        &rules,
        &mut rep,
    )
    .unwrap();
    assert_eq!(m.source, HeavySource::ClassTable { sigma: [1.2, 1.0] });
    assert_eq!(m.hits[0].len(), 4);
    for (j, s) in m.hits[0].iter().enumerate() {
        close(s.mult, 1.5);
        assert_eq!(
            s.procs.as_slice(),
            if j == 2 {
                &[StatusType::SLA][..]
            } else {
                &[][..]
            }
        );
    }
    assert_eq!(m.hits[1].len(), 1);
    close(m.hits[1][0].mult, 5.0);
    close(m.kappa, 1.0);
    assert_eq!(
        m.attack.0, 3,
        "the synthesized heavy follows the three data attacks"
    );

    let s = heavy_def(
        &weapon("Sparring", "Sparring", "/test/Sparring"),
        &t,
        &rules,
        &mut rep,
    )
    .unwrap();
    assert_eq!(s.hits[0].len(), 1);
    close(s.hits[0][0].mult, 12.0);
    assert!(s.hits[0][0].procs.is_empty());
    let h2: Vec<f64> = s.hits[1].iter().map(|x| x.mult).collect();
    assert_eq!(h2.len(), 5);
    h2.iter().for_each(|x| close(*x, 3.0));
    assert!(
        s.hits[1][3].procs.contains(&StatusType::SLA)
            && s.hits[1][4].procs.contains(&StatusType::SLA)
    );

    let hirudo = "/Lotus/Weapons/Infested/Melee/InfWFAccompanyingSparring/InfestedKogake";
    assert!(
        rules.heavy_kappa.iter().any(|(u, _)| u.as_str() == hirudo),
        "Hirudo is a 9-B member"
    );
    let h = heavy_def(&weapon("Hirudo", "Sparring", hirudo), &t, &rules, &mut rep).unwrap();
    close(h.kappa, 6.5 / 12.0);
    close(h.hits[0][0].mult, 6.5);
    assert_eq!(h.hits[1].len(), 5);
    h.hits[1].iter().for_each(|x| close(x.mult, 1.625));
    // Glaives use their own rules (07 §9.4): no synthesized heavy.
    assert!(
        heavy_def(
            &weapon("Glaive", "Glaive", "/test/Glaive"),
            &t,
            &rules,
            &mut rep
        )
        .is_none()
    );
    let _ = MeleeClass::Machete;
}

/// A weapon whose wiki attacks carry these `AttackName`s (in bundle order: no `_TooltipAttackDisplay`).
fn weapon_with(name: &str, class: &str, un: &str, attacks: &[&str]) -> JoinedWeapon {
    let mut w = weapon(name, class, un);
    w.wiki.attacks = attacks
        .iter()
        .map(|a| WikiAttack {
            attack_name: (*a).into(),
            ..WikiAttack::default()
        })
        .collect();
    w
}

/// E-7.40 rule 1 with Ranged entries (TV-07-10 style, the real `Module:Stances/data` entries of Edun and Syam,
/// cached Stances_data.lua L3708-3725 and L10193-10205, and the 9-C rows of
/// `data/curated/rules/melee/attack_triggers.toml`, 07 §9.7 L1304, L1308): a weapon-unique heavy keeps its Ranged
/// entries as strikes that spawn the 9-C attack. Edun's one-attack heavy spawns `Polearm Throw` for h = 1 and h = 2
/// (its Slam excluded); Syam's heavy 1 spawns `First Shockwave`, heavy 2 `Second Shockwave`.
#[test]
fn rule_1_ranged_entries_spawn_their_9c_attacks() {
    let triggers: AttackTriggersFile = load("data/curated/rules/melee/attack_triggers.toml");
    let rules = MeleeRules {
        attack_triggers: triggers.row,
        ..melee_rules()
    };
    let module = json!({
        "Edun": {"StanceName": "Edun", "UniqueToWeapon": true, "WeaponType": "Polearm",
            "Heavy": {"Attacks": [{"Dmg": [220, 180], "Hits": [1, 1], "Procs": ["Knockback", "Knockback"],
                "Types": ["Ranged", "Slam"]}]}},
        "Syam": {"StanceName": "Syam", "UniqueToWeapon": true, "WeaponType": "Nikana",
            "Heavy": {"Attacks": [{"Dmg": [185], "Hits": [1], "Procs": ["Knockback"], "Types": ["Ranged"]},
                {"Dmg": [555], "Hits": [1], "Types": ["Ranged"]}]}}
    });
    let (t, r) = tables(module, &[]);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut rep = Report::default();

    let edun = weapon_with(
        "Edun",
        "Polearm",
        "/Lotus/Weapons/Tenno/Melee/Polearms/DaxDuviriPolearm/DaxDuviriPolearmWeapon",
        &[
            "Normal Attack",
            "Polearm Throw",
            "Polearm Explosion",
            "Slam Attack",
            "Heavy Slam Attack",
        ],
    );
    let e = heavy_def(&edun, &t, &rules, &mut rep).expect("Edun has a heavy");
    assert_eq!(e.source, HeavySource::UniqueOverride);
    assert_eq!(e.attack, AttackIdx(5));
    for h in &e.hits {
        assert_eq!(h.len(), 1, "the Slam entry is excluded (07 §7.1)");
        assert_eq!(h[0].spawns, Some(AttackIdx(1)), "Polearm Throw");
        close(h[0].mult, 2.2);
    }

    let syam = weapon_with(
        "Syam",
        "Nikana",
        "/Lotus/Weapons/Tenno/Melee/Swords/DaxDuviriKatana/DaxDuviriKatanaWeapon",
        &[
            "Normal Attack",
            "First Shockwave",
            "Second Shockwave",
            "Slam Attack",
            "Heavy Slam Attack",
        ],
    );
    let s = heavy_def(&syam, &t, &rules, &mut rep).expect("Syam has a heavy");
    assert_eq!(s.source, HeavySource::UniqueOverride);
    assert_eq!(s.hits[0].len(), 1);
    assert_eq!(s.hits[0][0].spawns, Some(AttackIdx(1)), "First Shockwave");
    close(s.hits[0][0].mult, 1.85);
    assert_eq!(s.hits[0][0].procs.as_slice(), [StatusType::IMP]);
    assert_eq!(s.hits[1].len(), 1);
    assert_eq!(s.hits[1][0].spawns, Some(AttackIdx(2)), "Second Shockwave");
    close(s.hits[1][0].mult, 5.55);
    assert!(rep.errors.is_empty() && rep.warnings.is_empty(), "{rep:?}");

    // Without a 9-C row the Ranged entry deals no damage and is reported (07 §9.7, OQ-727).
    let mut rep = Report::default();
    let other = weapon_with("Syam", "Nikana", "/test/NoRows", &["Normal Attack"]);
    assert!(heavy_def(&other, &t, &rules, &mut rep).is_none());
    assert!(rep.warnings.len() >= 2, "{:?}", rep.warnings);
}

/// The committed `data/generated/` agrees with the vectors on the real data: Blind Justice Neutral N_K = 8
/// (TV-07-12), the Machete and Hirudo heavies (TV-07-10).
#[test]
fn committed_bundle_matches_tv_07_10_and_tv_07_12() {
    let dir = repo().join("data/generated");
    if !dir.join("manifest.json").is_file() {
        panic!("data/generated/ is missing: run `wfd-datagen build --offline` (pipeline.md §8.1)");
    }
    let read = |rel: &str| -> Value {
        serde_json::from_str(&std::fs::read_to_string(dir.join(rel)).unwrap()).unwrap()
    };
    let names = read("names/en.json");
    let tables = read("combo_tables.json");
    let stances = read("stances.json");
    let items = read("items/stance.json");
    let bj_item = items
        .as_array()
        .unwrap()
        .iter()
        .find(|i| names[i["name"].as_str().unwrap()] == "Blind Justice")
        .unwrap();
    let st = stances
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["item"] == bj_item["id"])
        .unwrap();
    let table = &tables[st["table"].as_u64().unwrap() as usize];
    let neutral = table["combos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == "neutral")
        .unwrap();
    assert_eq!(
        neutral["strikes"].as_array().unwrap().len(),
        8,
        "Blind Justice Neutral N_K"
    );
    let melee = read("weapons/melee.json");
    let find = |u: &str| {
        melee
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["unique_name"] == u)
            .unwrap()
            .clone()
    };
    let machete = find("/Lotus/Weapons/Grineer/Melee/GrineerMachetteAndCleaver/Machete");
    let h = &machete["melee"]["heavy"];
    assert_eq!(h["source"]["class_table"]["sigma"], json!([1.2, 1.0]));
    let hirudo = find("/Lotus/Weapons/Infested/Melee/InfWFAccompanyingSparring/InfestedKogake");
    let k = hirudo["melee"]["heavy"]["kappa"].as_f64().unwrap();
    close(k, 6.5 / 12.0);
    close(
        hirudo["melee"]["heavy"]["hits"][0][0]["mult"]
            .as_f64()
            .unwrap(),
        6.5,
    );
}
