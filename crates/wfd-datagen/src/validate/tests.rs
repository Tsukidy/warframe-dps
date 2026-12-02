//! Each validator on its passing and failing fixture (`tests/fixtures/curated/<check>/{pass,fail}.toml`, testing.md
//! §3), and the bundle-level checks on the mini fixture bundle and on `data/generated/`.

use super::checks::{self, ItemCtx};
use super::*;
use crate::curated::merge::{apply_file, bare_item};
use crate::join::JoinedItem;
use crate::wfcd::{WfcdItem, WfcdLevelStats};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use wfd_model::EffectStatus;
use wfd_model::curated::{CuratedItemFile, CuratedRules, IncarnonFamilyFile, MultGroupsFile};

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/curated")
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load(check: &str, which: &str) -> CuratedItemFile {
    let p = fixture_dir().join(check).join(format!("{which}.toml"));
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    wfd_model::curated::parse_curated(&p, &text).unwrap_or_else(|e| panic!("{e}"))
}

fn rules() -> CuratedRules {
    let p = repo().join("data/curated/rules/mult_groups.toml");
    let g: MultGroupsFile =
        wfd_model::curated::parse_toml(&p, &std::fs::read_to_string(&p).unwrap()).unwrap();
    CuratedRules {
        mult_groups: Some(g),
        ..Default::default()
    }
}

/// The catalogue item of a fixture: its id and English name (the passing file's), the upstream text as the wiki
/// description and, when the check directory has `ranks.txt`, those WFCD rank texts.
fn joined(check: &str) -> JoinedItem {
    let f = load(check, "pass");
    let mut it = bare_item(&f.name);
    it.unique_name = f.id.clone();
    let desc = f
        .upstream
        .as_ref()
        .map(|u| u.text.to_string())
        .unwrap_or_default();
    it.wiki_mod = Some(
        serde_json::from_value(
            serde_json::json!({ "Name": &*f.name, "Description": desc, "Type": "Rifle" }),
        )
        .unwrap(),
    );
    if let Ok(r) = std::fs::read_to_string(fixture_dir().join(check).join("ranks.txt")) {
        let mut w: WfcdItem = serde_json::from_value(
            serde_json::json!({ "uniqueName": f.id.as_str(), "name": &*f.name }),
        )
        .unwrap();
        w.level_stats = r
            .lines()
            .map(|l| WfcdLevelStats {
                stats: vec![l.into()],
                rest: Default::default(),
            })
            .collect();
        it.wfcd = Some(w);
    }
    it
}

fn keys(r: &Report, errors: bool) -> Vec<String> {
    let v = if errors { &r.errors } else { &r.warnings };
    v.iter().map(|m| m.key.as_str().to_owned()).collect()
}

/// Runs `check` on the fixture pair: the passing file gives no message of `key`, the failing file one at least, as
/// an error (`errors`) or a warning.
fn pair(check: &str, key: &str, errors: bool, run: fn(&ItemCtx<'_>, &mut Report)) {
    let rules = rules();
    let weapons: BTreeMap<&str, &str> =
        [("/Lotus/Weapons/Tenno/Rifle/BratonPrime", "Braton Prime")].into();
    let item = joined(check);
    for which in ["pass", "fail"] {
        let f = load(check, which);
        let path = PathBuf::from(format!("{check}/{which}.toml"));
        let cx = ItemCtx {
            path: &path,
            file: &f,
            item: (!f.id.as_str().starts_with("wfd:")).then_some(&item),
            rules: &rules,
            weapons: &weapons,
            set_exists: false,
        };
        let mut r = Report::default();
        run(&cx, &mut r);
        let found = keys(&r, errors).iter().any(|k| k == key);
        assert_eq!(
            found,
            which == "fail",
            "{check}/{which}: {:?} {:?}",
            r.errors,
            r.warnings
        );
        if which == "pass" {
            assert!(r.errors.is_empty(), "{check}/pass: {:?}", r.errors);
        }
    }
}

#[test]
fn validate_schema() {
    pair("schema", "data.check.schema", true, checks::check_schema);
}

#[test]
fn validate_references() {
    pair(
        "references",
        "data.check.references",
        true,
        checks::check_references,
    );
}

#[test]
fn validate_class() {
    pair("class", "data.check.class", true, checks::check_class);
}

#[test]
fn validate_element_order() {
    pair(
        "element_order",
        "data.check.element_order",
        true,
        checks::check_element_order,
    );
}

/// M-19: a squad buff never encodes a squadmate's Corrosive Projection (T-23 `squad_cp`).
#[test]
fn validate_squad_auras() {
    pair(
        "squad_auras",
        "data.check.applicability",
        true,
        checks::check_squad_auras,
    );
}

#[test]
fn validate_binding() {
    pair("binding", "data.check.binding", true, checks::check_binding);
}

#[test]
fn validate_unbound_numbers() {
    pair(
        "unbound_numbers",
        "data.check.unbound_numbers",
        true,
        checks::check_unbound_numbers,
    );
}

#[test]
fn validate_rank_scaling() {
    pair(
        "rank_scaling",
        "data.check.rank_scaling",
        true,
        checks::check_rank_scaling,
    );
}

/// 09 §5.3: Primary Acuity's display truncates 350·8/11 = 254.5 to 254; within one display unit the linear curve
/// passes, a table 4 units off at rank 7 fails.
#[test]
fn validate_rank_scaling_display_unit() {
    pair(
        "rank_scaling_display",
        "data.check.rank_scaling",
        true,
        checks::check_rank_scaling,
    );
}

/// Ranges and units: a negative duration (DC-21: ≥ 0, 0 = no expiry).
#[test]
fn validate_ranges() {
    pair("ranges", "data.check.ranges", true, checks::check_ranges);
}

/// Ranges and units: a chance above 1 inside `when = { all = [...] }` and in `stacks.gain_on` (not only a top-level
/// trigger). The TOML reader already rejects such a chance (`trigger chance must be in [0, 1]`), so the failing case
/// is the passing file changed in memory, as a file built by a tool (`curate scaffold`) could be.
#[test]
fn validate_ranges_nested_chance() {
    let rules = rules();
    let weapons: BTreeMap<&str, &str> = BTreeMap::new();
    let item = joined("ranges_nested_chance");
    let run = |f: &CuratedItemFile| {
        let path = PathBuf::from("ranges_nested_chance/x.toml");
        let cx = ItemCtx {
            path: &path,
            file: f,
            item: Some(&item),
            rules: &rules,
            weapons: &weapons,
            set_exists: false,
        };
        let mut r = Report::default();
        checks::check_ranges(&cx, &mut r);
        keys(&r, true).iter().any(|k| k == "data.check.ranges")
    };
    let pass = load("ranges_nested_chance", "pass");
    assert!(!run(&pass));
    let set_chance = |c: &mut wfd_model::Cond| {
        if let wfd_model::Cond::All(v) = c
            && let Some(wfd_model::Cond::Trigger { chance, .. }) = v.first_mut()
        {
            *chance = 60.0;
        }
    };
    let mut fail = pass.clone();
    set_chance(&mut fail.effects[0].when);
    assert!(run(&fail));
    let mut fail = pass.clone();
    let mut gain = pass.effects[0].when.clone();
    set_chance(&mut gain);
    fail.effects[0].when = wfd_model::Cond::Always;
    fail.effects[0].stacks.as_mut().unwrap().gain_on = Some(gain);
    assert!(run(&fail));
}

/// A `verified` file without `upstream` cannot bypass Binding and Unbound numbers (pipeline.md §7: errors).
#[test]
fn validate_binding_without_upstream() {
    pair(
        "binding_no_upstream",
        "data.check.binding",
        true,
        checks::check_binding,
    );
    pair(
        "binding_no_upstream",
        "data.check.unbound_numbers",
        true,
        checks::check_unbound_numbers,
    );
}

/// T08b-3 (07 E-7.17): Mentor's Legacy carries T_tk = 2 s; a `tennokai_chance` of 0 is no substitute.
#[test]
fn validate_tennokai_window() {
    pair(
        "tennokai",
        "data.check.applicability",
        true,
        checks::check_tennokai,
    );
}

/// T08b-3 (07 E-7.17): Opportunity's Reach names a 4 s window; 2 s (the default) is not enough.
#[test]
fn validate_tennokai_named_window() {
    pair(
        "tennokai_named_window",
        "data.check.applicability",
        true,
        checks::check_tennokai,
    );
}

/// T08a-R1 (06 E-6.4): Archgun Ace's "Fire/Charge Rate" line is one `fire_rate` row, never also `charge_rate`.
#[test]
fn validate_fire_charge_rate() {
    pair(
        "fire_charge_rate",
        "data.check.applicability",
        true,
        checks::check_fire_charge_rate,
    );
    // An unbound (constant) `charge_rate` row beside the line fails as well.
    pair(
        "fire_charge_rate_const",
        "data.check.applicability",
        true,
        checks::check_fire_charge_rate,
    );
}

/// Fingerprint (warning): the stored text "+150% Damage" no longer matches the catalogue's "+165% Damage"; the
/// numbers are auto-patched (same token structure).
#[test]
fn validate_fingerprint() {
    let item = joined("fingerprint");
    for which in ["pass", "fail"] {
        let f = load("fingerprint", which);
        let mut it = item.clone();
        let mut r = Report::default();
        apply_file(&mut it, &f, &mut r);
        let stale = keys(&r, false)
            .iter()
            .any(|k| k == "data.check.fingerprint");
        assert_eq!(stale, which == "fail");
        if which == "fail" {
            assert_eq!(it.status, EffectStatus::Stale);
            assert!(it.auto_patched);
            assert!(
                matches!(&it.effects[0].value, wfd_model::ValueExpr::Ranked { max, .. } if (max - 1.65).abs() < 1e-12)
            );
        }
    }
}

/// Overview R-2: a `verified` file with `count_within` is capped at draft (pipeline.md §6.2); a draft without the
/// construct stays draft and nothing is reported.
#[test]
fn validate_r2_draft_cap() {
    let item = joined("r2_draft_cap");
    for which in ["pass", "fail"] {
        let f = load("r2_draft_cap", which);
        let mut it = item.clone();
        let mut r = Report::default();
        apply_file(&mut it, &f, &mut r);
        assert_eq!(it.status, EffectStatus::Draft);
        let capped = keys(&r, false).iter().any(|k| k == "data.correction");
        assert_eq!(capped, which == "fail");
    }
}

/// Upgrade types (warning): `WEAPON_DAMAGE_AMOUNT` expects a `base_dmg` effect.
#[test]
fn validate_upgrade_types() {
    let mut item = joined("upgrade_types");
    if let Some(m) = &mut item.wiki_mod {
        m.upgrade_types = vec!["WEAPON_DAMAGE_AMOUNT".into()];
    }
    for which in ["pass", "fail"] {
        let f = load("upgrade_types", which);
        let mut it = item.clone();
        let mut r = Report::default();
        apply_file(&mut it, &f, &mut r);
        let mut r = Report::default();
        checks::check_upgrade_types(&it, &mut r);
        assert_eq!(!r.warnings.is_empty(), which == "fail");
    }
}

/// Incarnon completeness: a family file without a tier-3 perk is an error.
#[test]
fn validate_incarnon_completeness() {
    let weapons: BTreeMap<&str, &str> =
        [("/Lotus/Weapons/Tenno/Rifle/BratonPrime", "Braton Prime")].into();
    for which in ["pass", "fail"] {
        let p = fixture_dir().join("incarnon").join(format!("{which}.toml"));
        let f: IncarnonFamilyFile =
            wfd_model::curated::parse_curated(&p, &std::fs::read_to_string(&p).unwrap()).unwrap();
        let tree = wfd_model::curated::CuratedTree {
            incarnon: vec![(p.clone(), f)],
            ..Default::default()
        };
        let mut r = Report::default();
        checks::check_incarnon(&tree, &weapons, &mut r);
        assert_eq!(!r.errors.is_empty(), which == "fail", "{:?}", r.errors);
    }
}

/// Incarnon completeness per line (09 E-9.60 T(W); T18b): a Genesis family (`native = false`) is complete with
/// evolutions II-IV (domain-model.md §16.10 Furis), a native family needs evolution V as well.
#[test]
fn validate_incarnon_completeness_per_line() {
    let weapons: BTreeMap<&str, &str> = [("/Lotus/Weapons/W", "W")].into();
    let perk = |t: u8| {
        format!(
            "[[perk]]\nid = \"wfd:perk/f/p{t}\"\nname = \"P{t}\"\ntier = {t}\nindex = 0\nstatus = \"draft\"\n"
        )
    };
    let genesis = format!(
        "schema = 1\nfamily = \"f\"\nvariants = {{ f = \"/Lotus/Weapons/W\" }}\n{}{}{}{}",
        perk(1),
        perk(2),
        perk(3),
        perk(4)
    );
    let native = genesis.replace("family = \"f\"\n", "family = \"f\"\nnative = true\n");
    for (text, missing) in [(genesis, false), (native, true)] {
        let p = PathBuf::from("incarnon/primary/f.toml");
        let f: IncarnonFamilyFile = wfd_model::curated::parse_curated(&p, &text).unwrap();
        let tree = wfd_model::curated::CuratedTree {
            incarnon: vec![(p, f)],
            ..Default::default()
        };
        let mut r = Report::default();
        checks::check_incarnon(&tree, &weapons, &mut r);
        let msgs: Vec<String> = r.errors.iter().map(|m| format!("{m:?}")).collect();
        assert_eq!(
            msgs.iter().any(|m| m.contains("tier 5 has no perk")),
            missing,
            "{msgs:?}"
        );
        assert_eq!(msgs.len(), usize::from(missing), "{msgs:?}");
    }
}

/// Coverage: a stated minimum above the batch's modelled count is an error; minimum 0 never blocks (ratchet).
#[test]
fn validate_coverage_minimums() {
    for which in ["pass", "fail"] {
        let p = fixture_dir().join("coverage").join(format!("{which}.toml"));
        let f: CoverageFile =
            wfd_model::curated::parse_toml(&p, &std::fs::read_to_string(&p).unwrap()).unwrap();
        let v = ValidationConfig {
            coverage: vec![(p, f)],
            ..Default::default()
        };
        let mut r = Report::default();
        coverage::check_coverage(&Joined::default(), &v, &mut r);
        assert_eq!(
            keys(&r, true).iter().any(|k| k == "data.check.coverage"),
            which == "fail"
        );
        assert!(r.targets.iter().any(|t| &*t.target == "damage_arcanes"));
    }
}

/// Priority names the catalogue lacks are reported (a warning), never skipped silently.
#[test]
fn validate_priority_names_resolve() {
    let mut j = Joined::default();
    j.items.push(bare_item("Serration"));
    for (names, warned) in [
        (vec!["Serration"], false),
        (vec!["Serration", "Emergence Savior"], true),
    ] {
        let v = ValidationConfig {
            priority: Some(PriorityFile {
                parity: names.iter().map(|n| (*n).into()).collect(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let mut r = Report::default();
        coverage::check_coverage(&j, &v, &mut r);
        let w = r
            .warnings
            .iter()
            .any(|m| m.key.as_str() == "data.check.references");
        assert_eq!(w, warned, "{:?}", r.warnings);
        assert!(r.errors.is_empty());
    }
}

fn mini() -> wfd_model::Bundle {
    wfd_data::GameData::from_json_dir(&repo().join("data/fixtures/mini"))
        .expect("mini fixture")
        .bundle()
        .clone()
}

fn generated() -> wfd_model::Bundle {
    wfd_data::GameData::from_json_dir(&repo().join(crate::GENERATED_DIR))
        .expect("data/generated")
        .bundle()
        .clone()
}

/// Applicability: a combo stat on a primary mod is an error; the committed bundle passes.
#[test]
fn validate_applicability() {
    let mut b = generated();
    let mut r = Report::default();
    bundle::check_applicability(&b, &mut r);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let it = b
        .items
        .iter_mut()
        .find(|i| {
            matches!(i.kind, wfd_model::ItemKind::WeaponMod { .. })
                && i.compat.slot_type == Some(wfd_model::ModSlotType::Primary)
        })
        .expect("a primary mod");
    let mut e = wfd_model::EffectDef::new(
        wfd_model::Target::Stat(wfd_model::StatKey::ComboDurFlat),
        wfd_model::ValueExpr::Const(12.0),
    );
    e.id = "bad".into();
    it.effects.push(e);
    let mut r = Report::default();
    bundle::check_applicability(&b, &mut r);
    assert!(
        keys(&r, true)
            .iter()
            .any(|k| k == "data.check.applicability")
    );
}

/// Rule invariants: a weapon without attacks, an attack without a fire model and a melee weapon without a Neutral
/// combo (07 E-7.0b) are errors; the mini fixture and the committed bundle pass.
#[test]
fn validate_rule_invariants() {
    let fails = |b: &wfd_model::Bundle| {
        let mut r = Report::default();
        bundle::check_rule_invariants(b, &mut r);
        keys(&r, true)
            .iter()
            .any(|k| k == "data.check.rule_invariants")
    };
    let b = mini();
    let mut r = Report::default();
    bundle::check_rule_invariants(&b, &mut r);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let g = generated();
    let mut r = Report::default();
    bundle::check_rule_invariants(&g, &mut r);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    // No attack.
    let mut x = b.clone();
    x.weapons[0].attacks.clear();
    assert!(fails(&x));
    // No fire model: a top-level attack of a whole weapon with neither a rate nor a charge time.
    let mut x = b.clone();
    let w = x
        .weapons
        .iter_mut()
        .find(|w| w.modular.is_none() && !w.attacks.is_empty())
        .expect("a weapon");
    let a = w
        .attacks
        .iter_mut()
        .find(|a| a.parent.is_none())
        .expect("a top-level attack");
    a.fire.rate = 0.0;
    a.fire.charge_time = None;
    assert!(fails(&x));
    // A melee weapon whose stanceless table lost its Neutral combo (no unique table, not exempt by E-7.0b).
    let mut x = b.clone();
    let (wi, table) = x
        .weapons
        .iter()
        .enumerate()
        .find_map(|(i, w)| {
            let m = w.melee.as_ref()?;
            (m.unique.is_none()
                && m.class != wfd_model::MeleeClass::Bayonet
                && !w.traits.contains(wfd_model::WeaponTraits::EXALTED))
            .then_some((i, m.stanceless))
        })
        .expect("a stanceless melee weapon");
    assert_eq!(bundle::resolves_neutral(&x, &x.weapons[wi]), Some(true));
    for t in x.combo_tables.iter_mut().filter(|t| t.id == table) {
        t.combos.retain(|c| c.kind != wfd_model::ComboType::Neutral);
    }
    assert_eq!(bundle::resolves_neutral(&x, &x.weapons[wi]), Some(false));
    assert!(fails(&x));
}

/// Spec anchors (00 §3.8): the committed bundle carries the worked example's inputs; Serration without its effect
/// fails.
#[test]
fn validate_spec_anchors() {
    let mut b = generated();
    let mut r = Report::default();
    bundle::check_spec_anchors(&b, &mut r);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let ser = b
        .items
        .iter_mut()
        .find(|i| i.unique_name.as_str() == "/Lotus/Upgrades/Mods/Rifle/WeaponDamageAmountMod")
        .expect("Serration");
    ser.effects.clear();
    let mut r = Report::default();
    bundle::check_spec_anchors(&b, &mut r);
    assert_eq!(keys(&r, true), ["data.check.spec_anchors"]);
}

/// Exalted and zoom gates (N-1, P3-2): an `exalted` override citing 01 Table 4.3-A equals its row; missing entries
/// are a warning until T29's minimum.
#[test]
fn validate_exalted_gate() {
    let b = generated();
    let md =
        std::fs::read_to_string(repo().join("docs/mechanics/01-damage-composition.md")).unwrap();
    let rows = parse_table_4_3_a(&md);
    let blade = rows
        .iter()
        .find(|r| r.weapons.iter().any(|w| w == "Exalted Blade"))
        .expect("row");
    assert_eq!(
        (blade.model, blade.values.as_slice()),
        (1, &[100.0, 125.0, 200.0, 250.0][..])
    );
    let ex = b
        .weapons
        .iter()
        .find(|w| b.names.get("en", &w.name) == Some("Exalted Blade"))
        .expect("Exalted Blade");
    for (which, s) in [
        ("pass", [100.0, 125.0, 200.0, 250.0]),
        ("fail", [100.0, 150.0, 200.0, 250.0]),
    ] {
        let text = format!(
            "schema = 1\nsources = [\"01 Table 4.3-A\"]\nid = \"{}\"\nexalted = {{ base_x_str = {{ s = {:?} }} }}\n",
            ex.unique_name, s
        );
        let o: wfd_model::curated::WeaponOverrideFile =
            wfd_model::curated::parse_toml(Path::new("x.toml"), &text).unwrap();
        let v = ValidationConfig {
            weapon_overrides: vec![(PathBuf::from("overrides/weapons/exalted/x.toml"), o)],
            exalted_rows: rows.clone(),
            ..Default::default()
        };
        let mut r = Report::default();
        bundle::check_exalted_and_zoom(&b, &v, &mut r);
        assert_eq!(!r.errors.is_empty(), which == "fail", "{:?}", r.errors);
        assert!(
            keys(&r, false).iter().any(|k| k == "data.check.coverage"),
            "missing entries are counted"
        );
    }
}

/// Exalted gate, per attack (N-1): Noctua's active attack has its own model-1 table 2000 / 2250 / 2500 / 2750 in
/// 01 Table 4.3-A; an `[[attack]] exalted_s` equal to it passes, another table fails.
#[test]
fn validate_exalted_attack_table() {
    let b = generated();
    let md =
        std::fs::read_to_string(repo().join("docs/mechanics/01-damage-composition.md")).unwrap();
    let rows = parse_table_4_3_a(&md);
    let noctua = rows
        .iter()
        .find(|r| r.weapons.iter().any(|w| w == "Noctua"))
        .expect("Noctua row");
    assert_eq!(noctua.values, [175.0, 200.0, 225.0, 250.0]);
    assert_eq!(noctua.attack_values, [vec![2000.0, 2250.0, 2500.0, 2750.0]]);
    let claws = rows
        .iter()
        .find(|r| r.weapons.iter().any(|w| w == "Shadow Claws"))
        .expect("Shadow Claws row");
    assert!(
        claws.attack_values.is_empty(),
        "the UNVERIFIED infobox row is no attack table"
    );
    let w = b
        .weapons
        .iter()
        .find(|w| b.names.get("en", &w.name) == Some("Noctua"))
        .expect("Noctua");
    for (which, s) in [
        ("pass", [2000.0, 2250.0, 2500.0, 2750.0]),
        ("fail", [2000.0, 2250.0, 2500.0, 2700.0]),
    ] {
        let text = format!(
            "schema = 1\nsources = [\"01 Table 4.3-A\"]\nid = \"{}\"\n\n[[attack]]\nname = \"Active\"\nexalted_s = {:?}\n",
            w.unique_name, s
        );
        let o: wfd_model::curated::WeaponOverrideFile =
            wfd_model::curated::parse_toml(Path::new("x.toml"), &text).unwrap();
        let v = ValidationConfig {
            weapon_overrides: vec![(PathBuf::from("overrides/weapons/exalted/noctua.toml"), o)],
            exalted_rows: rows.clone(),
            ..Default::default()
        };
        let mut r = Report::default();
        bundle::check_exalted_and_zoom(&b, &v, &mut r);
        assert_eq!(!r.errors.is_empty(), which == "fail", "{:?}", r.errors);
    }
}

/// Exalted coverage below T29's stated minimum is an error (P3-2); a zoom level the weapon does not have is an error
/// (06 §9.1).
#[test]
fn validate_exalted_minimum_and_zoom_level() {
    let b = generated();
    let cov: CoverageFile = wfd_model::curated::parse_toml(
        Path::new("T29.toml"),
        "schema = 1\ntask = \"T29\"\n[min_modelled]\nexalted = 1000\n",
    )
    .unwrap();
    let v = ValidationConfig {
        coverage: vec![(PathBuf::from("coverage/T29.toml"), cov)],
        ..Default::default()
    };
    let mut r = Report::default();
    bundle::check_exalted_and_zoom(&b, &v, &mut r);
    assert!(keys(&r, true).iter().any(|k| k == "data.check.coverage"));
    let w = b
        .weapons
        .iter()
        .find(|w| !w.zoom.is_empty())
        .expect("a weapon with zoom levels");
    for (z, bad) in [(0usize, false), (w.zoom.len(), true)] {
        let text = format!(
            "schema = 1\nsources = [\"06 §9.1\"]\nweapon = \"{}\"\n\n[[attack]]\nname = \"x\"\nzoom_level = {z}\n",
            w.unique_name
        );
        let o: wfd_model::curated::AttackOverrideFile =
            wfd_model::curated::parse_toml(Path::new("x.toml"), &text).unwrap();
        let v = ValidationConfig {
            attack_overrides: vec![(PathBuf::from("overrides/attacks/x.toml"), o)],
            ..Default::default()
        };
        let mut r = Report::default();
        bundle::check_exalted_and_zoom(&b, &v, &mut r);
        assert_eq!(
            keys(&r, true)
                .iter()
                .any(|k| k == "data.check.rule_invariants"),
            bad,
            "{:?}",
            r.errors
        );
    }
}
