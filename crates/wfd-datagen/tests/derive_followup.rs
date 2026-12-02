//! T18c's derive and report fields (CONTRACTS.md "2026-12-02 · T18c · Derive and import follow-up"), read from the
//! committed `data/generated/`: a regeneration that loses one of them fails here. Owner: T18c.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use wfd_data::GameData;
use wfd_model::{Attack, AttackRoles, Bundle, Trigger, Weapon};

fn generated_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/generated")
}

fn bundle() -> &'static Bundle {
    static GD: OnceLock<GameData> = OnceLock::new();
    GD.get_or_init(|| GameData::from_json_dir(&generated_dir()).expect("data/generated loads"))
        .bundle()
}

fn weapon(suffix: &str) -> &'static Weapon {
    bundle()
        .weapons
        .iter()
        .find(|w| w.unique_name.as_str().ends_with(suffix))
        .unwrap_or_else(|| panic!("{suffix}"))
}

fn attack<'w>(w: &'w Weapon, slug: &str) -> &'w Attack {
    w.attacks
        .iter()
        .find(|a| &*a.key.slug == slug)
        .unwrap_or_else(|| panic!("{} {slug}", w.unique_name))
}

const RELOAD_ATTACKS: [&str; 4] = [
    "partial_reload_impact",
    "partial_reload_explosion",
    "reload_from_empty_impact",
    "reload_from_empty_explosion",
];

/// T21-R5 (06 §7.1 "Reload-triggered attacks (9.5) are not HELD and get no ramp"): Catabolyst and Coda Catabolyst keep
/// their HELD primary beam, while the reload grenades have no `beam` role, no ramp and a non-HELD class.
#[test]
fn catabolyst_reload_grenades_are_not_held() {
    for suffix in ["/InfBeamPistol", "/CodaCatabolyst"] {
        let w = weapon(suffix);
        let primary = attack(w, "primary");
        assert_eq!(primary.fire.trigger, Trigger::Held, "{suffix}");
        assert!(
            primary
                .roles
                .contains(AttackRoles::BEAM | AttackRoles::NORMAL)
        );
        for slug in RELOAD_ATTACKS {
            let a = attack(w, slug);
            assert!(
                a.roles.contains(AttackRoles::RELOAD_TRIGGERED),
                "{suffix} {slug}"
            );
            assert!(
                !a.roles.contains(AttackRoles::BEAM),
                "{suffix} {slug}: {:?}",
                a.roles
            );
            assert!(a.fire.held.is_none(), "{suffix} {slug}: a ramp");
            assert_ne!(a.fire.trigger, Trigger::Held, "{suffix} {slug}");
        }
    }
}

/// T21-R5 (04 §3.2 "except Catabolyst reload grenade", `W:Synth_Charge` L35, 06 E-6.13): Synth Charge's scope admits
/// the reload grenades of both Catabolysts (they were dropped by `none_of = ["beam"]`), with its G factor 1 + 2.00 = ×3
/// at max rank. The engine evaluation of the ×3 on a scheduled grenade (the `last` flag of 06 E-6.13 on the
/// reload-triggered instance) is a spec-vector case for T17v, which owns the probe path; this test pins the data side.
#[test]
fn synth_charge_scope_admits_the_catabolyst_reload_grenade() {
    let b = bundle();
    let synth = b
        .items
        .iter()
        .find(|i| i.unique_name.as_str().ends_with("/PistolSynthChargeMod"))
        .expect("Synth Charge");
    assert_eq!(synth.effects.len(), 1);
    let e = &synth.effects[0];
    let f = &e.scope.attacks;
    let v = serde_json::to_value(&e.value).unwrap();
    assert_eq!(v["max"], 2.0, "G factor 1 + 2.00 at max rank: {v}");
    for suffix in ["/InfBeamPistol", "/CodaCatabolyst"] {
        let w = weapon(suffix);
        for slug in RELOAD_ATTACKS {
            let a = attack(w, slug);
            let admitted = !a.roles.intersects(f.none_of)
                && (f.any_of.is_empty() || a.roles.intersects(f.any_of))
                && (f.triggers.is_empty() || f.triggers.contains(&a.fire.trigger));
            assert!(admitted, "{suffix} {slug}: roles {:?}", a.roles);
        }
        // The primary beam stays out of the scope (W:Synth_Charge L29-30: not on beams).
        assert!(attack(w, "primary").roles.intersects(f.none_of));
    }
}

/// T21-R7 (06 §6.4, §9.1, §9.4, EC-06-88): Azima "Turret Expiry", the Quanta family's "Cube (shot by player)" and the
/// Simulor singularity are `unsupported`; the attacks next to them are not.
#[test]
fn unscheduled_attacks_are_unsupported() {
    let cases = [
        ("/SundialPistol", "turret_expiry"),
        ("/CrpShockRifle", "cube_shot_by_player"),
        ("/QuantaVandal", "cube_shot_by_player"),
        ("/CrpBEQuanta", "cube_shot_by_player"),
        ("/CSSimulor", "fully_stacked_orb_singularity"),
    ];
    for (w, slug) in cases {
        let a = attack(weapon(w), slug);
        assert!(a.roles.contains(AttackRoles::UNSUPPORTED), "{w} {slug}");
    }
    for (w, slug) in [
        ("/SundialPistol", "normal_attack"),
        ("/CrpShockRifle", "cube_direct_hit"),
    ] {
        let a = attack(weapon(w), slug);
        assert!(!a.roles.contains(AttackRoles::UNSUPPORTED), "{w} {slug}");
    }
}

/// T21-R7 (06 §6.4: "The data build MUST report every attack with cost0 ≥ Mag0 > 1 that is not in the list"): the
/// current data give exactly the three attacks 06 §6.4 names, and `REPORT.md` lists them; the whole-magazine attacks
/// (Tenet Tetra, Tenet Plinx) and children are not listed.
#[test]
fn report_lists_attacks_whose_cost_reaches_the_magazine() {
    let rows = wfd_datagen::report::magazine_cost_attacks(bundle());
    let got: Vec<(String, String)> = rows
        .iter()
        .map(|r| (r.weapon_name.to_string(), r.attack.to_string()))
        .collect();
    let want = [
        ("Kuva Hek", "alt_fire"),
        ("Azima", "turret_expiry"),
        ("Onos", "incarnon_form_charge_attack"),
    ];
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (w, a) in want {
        assert!(
            got.contains(&(w.into(), a.into())),
            "{w} {a} not in {got:?}"
        );
    }
    let azima = rows.iter().find(|r| &*r.attack == "turret_expiry").unwrap();
    assert!(azima.roles.contains(&"unsupported".to_owned()));
    let md = std::fs::read_to_string(generated_dir().join("REPORT.md")).unwrap();
    assert!(
        md.contains("outside the whole-magazine list (06 §6.4) (3)"),
        "REPORT.md section"
    );
    for r in &rows {
        assert!(
            md.contains(&format!("(`{}`) | {} |", r.weapon, r.attack)),
            "REPORT.md lacks {} {}",
            r.weapon,
            r.attack
        );
    }
}
