//! Tests of the effect constructs of T13d (work-breakdown.md "T13d Effect constructs follow-up"; CONTRACTS.md
//! "2026-12-02 · T13d · Effect constructs follow-up"): Primary Compression at L2 (T23-R6), the `slide` instance flag
//! (T22-R6), aura strength (T24-R4), the rank curves `chance_rank`, `count_rank`, `min_distance_rank` (T23-R7, T29-R7),
//! the extra-hit element parameter (T25-R4), the `mproj_mode` selector (T25-R10) and the parameter-typed `target_vuln`
//! group (T23-R10, R-T13-6).
//!
//! Fixture items: the mini bundle has no record for these constructs, so each test puts its fixture item's effects
//! (written in the readable form of domain-model.md §16, with the item's sources in the comment) on a mini record of
//! the right kind, as the TV-04-15 test of T13c does; the merged fixture (`extra/*.json`) that other tasks' tests load
//! stays unchanged. Values are hand-computed in the comments; fixed-point units are 1e-9.

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, Bundle, Caster, ConditionMode, EffectDef, Item, ItemId, Mechanic, MprojMode,
    ParamKey, ParamValue, Pick, Slot, StatKey,
};

use super::testkit::{buff, build, cs, id, mini, put, scenario, weapon};
use crate::compile::CondKind;
use crate::compile::build::{aura_factor, compile_build};
use crate::state::StateVar;
use crate::stats::to_fixed;

const MODES: [ConditionMode; 3] = [
    ConditionMode::AllMax,
    ConditionMode::None,
    ConditionMode::Simulated,
];

const BRATON: &str = "Rifle/BratonPrime";
const NIKANA: &str = "Swords/PrimeKatana/PrimeNikana";
const ACCELTRA: &str = "SapientPrimaryWeapon";
const SERRATION: &str = "Rifle/WeaponDamageAmountMod";

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

fn effects(json: serde_json::Value) -> Vec<EffectDef> {
    serde_json::from_value(json).expect("readable effects")
}

fn item_mut<'b>(b: &'b mut Bundle, suffix: &str) -> &'b mut Item {
    b.items
        .iter_mut()
        .find(|i| i.unique_name.as_str().ends_with(suffix))
        .unwrap_or_else(|| panic!("no fixture item {suffix}"))
}

/// Replaces the effects of the mini record `suffix` (the fixture item of a test) and returns its id.
fn fixture_item(b: &mut Bundle, suffix: &str, json: serde_json::Value) -> ItemId {
    let it = item_mut(b, suffix);
    it.effects = effects(json);
    it.id
}

/// A Grineer enemy of the fixture (any enemy serves these tests).
fn enemy(b: &Bundle) -> String {
    b.enemies[0].unique_name.as_str().to_owned()
}

fn mult_group(b: &mut Bundle, json: serde_json::Value) -> usize {
    b.rules
        .mult_groups
        .push(serde_json::from_value(json).expect("group"));
    b.rules.mult_groups.len() - 1
}

/// The `mult.<n>` slot of group `gi` in a compiled scenario.
fn mult_key(c: &crate::compile::CompiledScenario, gi: usize) -> StatKey {
    let n = c
        .mult_slots
        .groups
        .iter()
        .position(|g| g.idx() == gi)
        .expect("a mult slot");
    StatKey::Mult(wfd_model::MultSlot::new(u8::try_from(n).expect("slot")).expect("slot"))
}

// ---- T23-R6: Primary Compression (04 §3.1, EC-04-32, TV-04-15; 09 §5 rank row) -------------------------------------

/// The fixture item: domain-model.md §16.13 Primary Compression (`W:Primary_Compression`: dpm 0.50 + 0.10·rank,
/// radius lost 0.8·R_mod while aiming, so 0.8·dpm per metre of R_mod: 0.40 … 0.80; 04 §3.1 "Multiplies" G_F factor,
/// "Adds" into A) plus the ammo-efficiency line (09 §5 row: `0.030 + 0.005·r` per metre lost, 0.8 of R_mod: 0.024 …
/// 0.044 per metre of R_mod; the page grants it whatever the damage mode). Rank table of 6 entries on a record of
/// maximum rank 10 (Serration): ranks above 5 read the last entry.
fn compression_effects() -> serde_json::Value {
    let radius = serde_json::json!({ "resolved": { "stat": "radius", "curve": { "pow": { "scale": 1.0, "exp": 1.0 } } } });
    let table = serde_json::json!({ "max": 0.80, "rank": { "table": [0.40, 0.48, 0.56, 0.64, 0.72, 0.80] } });
    serde_json::json!([
        { "id": "mult", "mult": "primary_compression", "value": table,
          "per": [radius, { "compression_eff": "multiplies" }], "when": { "trigger": "while_aiming" } },
        { "id": "adds", "stat": "base_dmg", "value": table,
          "per": [radius, { "compression_eff": "adds" }], "when": { "trigger": "while_aiming" } },
        { "id": "ammo", "stat": "ammo_eff",
          "value": { "max": 0.044, "rank": { "table": [0.024, 0.028, 0.032, 0.036, 0.040, 0.044] } },
          "per": [radius], "when": { "trigger": "while_aiming" } }
    ])
}

fn compression_bundle() -> (Bundle, usize, ItemId) {
    let mut b = mini();
    let gi = mult_group(
        &mut b,
        serde_json::json!({ "id": "primary_compression", "stage": "GF", "dot": "inherit",
                            "sources": ["04 §3.1", "W:Primary_Compression"] }),
    );
    let it = fixture_item(&mut b, SERRATION, compression_effects());
    (b, gi, it)
}

/// T23-R6: on a weapon without any AoE (Braton Prime: no radius, no radial child) the arcane's terms are 0 (R_mod =
/// 0, `compression_eff` 0 on its attacks), and L2 accepts the build in every mode (before T13d the `Per::Resolved`
/// radius read rejected it with `UnsupportedMechanic`, which kept Primary Compression out of every pool).
#[test]
fn primary_compression_on_a_weapon_without_aoe_compiles_to_nothing() {
    let (b, gi, it) = compression_bundle();
    let w = weapon(&b, BRATON).clone();
    let mut bd = build(&w);
    put(&mut bd, 0, it, 10);
    for mode in MODES {
        let c = cs(&b, &bd, &scenario(&b, &enemy(&b), mode));
        let cb = compile_build(&b, &c, &bd).expect("L2 accepts Primary Compression");
        for k in 0..cb.attacks.len() {
            assert_eq!(cb.sv[k].raw(mult_key(&c, gi)), 0, "{mode:?}");
            assert_eq!(cb.sv[k].raw(StatKey::BaseDmg), 0, "{mode:?}");
            assert_eq!(cb.sv[k].raw(StatKey::AmmoEff), 0, "{mode:?}");
            assert!(cb.coeffs[k].iter().all(|x| x.coef == 0.0), "{mode:?}");
        }
    }
}

/// T23-R6, TV-04-15: Acceltra's Rocket Impact ("Multiplies", eff_a 1.00) reads R_mod = 4.0 m from its explosion: the
/// G_F member is 0.8 × 4.0 × 1.00 = 3.20 (factor 4.2) at rank 5, 0.40 × 4.0 = 1.60 at rank 0; nothing in A; ammo
/// efficiency 0.044 × 4.0 = 0.176 (the radius-scaling line of 09 §5). "While aiming" is a T-02-governed state (04
/// §4.3): the same constants under `all_max` and `simulated` (T-38 aiming on), nothing under `none` or with T-38 off.
/// The same attack marked "Adds" puts 3.20 into A instead (04 §3.1, EC-04-32).
#[test]
fn primary_compression_finalized_from_the_resolved_radius() {
    let (mut b, gi, it) = compression_bundle();
    let wi = b
        .weapons
        .iter()
        .position(|w| w.unique_name.as_str().ends_with(ACCELTRA))
        .expect("Acceltra");
    b.weapons[wi].attacks[0].compression_eff = Some(1.0);
    for (mode_attack, mult_v, base_v) in [
        (wfd_model::CompressionMode::Multiplies, 3.2, 0.0),
        (wfd_model::CompressionMode::Adds, 0.0, 3.2),
    ] {
        let mut b = b.clone();
        b.weapons[wi].attacks[0].compression_mode = mode_attack;
        let w = b.weapons[wi].clone();
        // (rank, value scale of the damage lines 0.40 / 0.80 at rank 0, ammo efficiency per metre of R_mod)
        for (rank, scale, ammo) in [(10u8, 1.0, 0.044), (5, 1.0, 0.044), (0, 0.5, 0.024)] {
            let mut bd = build(&w);
            put(&mut bd, 0, it, rank);
            for mode in MODES {
                let c = cs(&b, &bd, &scenario(&b, &enemy(&b), mode));
                let cb = compile_build(&b, &c, &bd).expect("L2");
                let k = cb.position(AttackIdx(0)).expect("Rocket Impact");
                let mk = mult_key(&c, gi);
                assert!(cb.coeffs[k].is_empty(), "{mode:?}");
                if mode == ConditionMode::None {
                    assert_eq!(cb.sv[k].raw(mk), 0);
                    assert_eq!(cb.sv[k].raw(StatKey::AmmoEff), 0);
                    continue;
                }
                let (m, a, ae) = (
                    crate::stats::fixed_to_f64(cb.sv[k].raw(mk)),
                    crate::stats::fixed_to_f64(cb.sv[k].raw(StatKey::BaseDmg)),
                    crate::stats::fixed_to_f64(cb.sv[k].raw(StatKey::AmmoEff)),
                );
                let tag = format!("{mode_attack:?} rank {rank} {mode:?}");
                assert!(close(m, mult_v * scale), "{tag}: G_F member {m}");
                assert!(close(a, base_v * scale), "{tag}: A {a}");
                assert!(close(ae, ammo * 4.0), "{tag}: ammo efficiency {ae}");
                // T-38 off: no aiming, no Compression.
                let mut s = scenario(&b, &enemy(&b), mode);
                s.toggles.aiming = false;
                let c = cs(&b, &bd, &s);
                let cb = compile_build(&b, &c, &bd).expect("L2");
                assert_eq!(cb.sv[k].raw(mk), 0, "{tag}: not aiming");
                assert_eq!(cb.sv[k].raw(StatKey::BaseDmg), 0, "{tag}: not aiming");
            }
        }
    }
}

// ---- T22-R6: the `slide` instance flag (07 §7.5) -------------------------------------------------------------------

/// T22-R6: Maiming Strike's form (04 §5.3 row "CC_rel +1.50, gate slide", D-414; the fixture item on Pressure Point's
/// record) parses from `flags = ["slide"]` and its scope resolves to the 0/1 `InstanceFlag(SLIDE)` gate on the melee
/// attack (the schedule marks slide strikes, `schedule::melee::instance_flags`). Until the evaluators read the flag
/// (R-T13d-1: EV would read 1, MC 0 on every instance) L1 reports the effect as unsupported and L2 rejects the build
/// in every mode; a `tennokai` gate is unaffected. The assertion of the lowered coefficient (`cc_rel` 1.5 on
/// `InstanceFlag(SLIDE)`) returns with R-T13d-1.
#[test]
fn slide_flag_gates_per_instance() {
    let mut b = mini();
    let e: EffectDef = toml::from_str(
        "stat = \"cc_rel\"\nvalue = 1.50\nscope = { hit = { flags = [\"slide\"] } }",
    )
    .expect("Maiming Strike form");
    assert_eq!(e.scope.hit.flags, wfd_model::InstanceFlags::SLIDE);
    let scope = e.scope.clone();
    let it = item_mut(&mut b, "WeaponMeleeDamageMod");
    it.effects = vec![e];
    let pid = it.id;
    let w = weapon(&b, NIKANA).clone();
    let mut bd = build(&w);
    put(&mut bd, 0, pid, 5);
    for mode in MODES {
        let c = cs(&b, &bd, &scenario(&b, &enemy(&b), mode));
        let attacks = c.build_attacks();
        let a = attacks[0];
        let attack = &c.weapon.weapon.attacks[a.idx()];
        let gate = crate::compile::scope::applies(&c.env(&b, &attacks), &scope, attack, a);
        assert_eq!(
            gate.vars(),
            Some(&[StateVar::InstanceFlag(wfd_model::InstanceFlags::SLIDE)][..]),
            "{mode:?}"
        );
        assert!(crate::compile::lower::unread_gate(
            gate.vars().unwrap_or_default()
        ));
        let err = compile_build(&b, &c, &bd).expect_err("R-T13d-1: the slide gate is not read yet");
        assert!(
            matches!(err, crate::EngineError::UnsupportedMechanic { .. }),
            "{mode:?}: {err:?}"
        );
    }
    assert!(!crate::compile::lower::unread_gate(&[
        StateVar::InstanceFlag(wfd_model::InstanceFlags::TENNOKAI)
    ]));
}

// ---- T24-R4: aura strength (04 E-4.11) -----------------------------------------------------------------------------

/// T24-R4, 04 E-4.11 and its vectors (04 L2525): Coaction Drift (fixture item on Nira's Warframe mod record:
/// `aura_strength` +0.15 at rank 5, `W:Coaction_Drift`) makes the build's own Steel Charge (fixture item on the
/// second aura record: `base_dmg` +0.60, `W:Steel_Charge`) 0.60 × 1.15² = 0.7935 and its Corrosive Projection 0.18 ×
/// 1.15 = 0.207 (an enemy debuff: the wearer's aura strength only); without Coaction Drift 0.60 and 0.18.
#[test]
fn aura_strength_scales_the_build_auras() {
    let mut b = mini();
    let cd = fixture_item(
        &mut b,
        "Nira/NiraWarframeMod",
        serde_json::json!([{ "stat": "aura_strength", "value": 0.15 }]),
    );
    let steel = fixture_item(
        &mut b,
        "Aura/PlayerMeleeStartingComboAuraMod",
        serde_json::json!([{ "stat": "base_dmg", "value": 0.60 }]),
    );
    let cp = id(&b, "Aura/EnemyArmorReductionAuraMod");
    let w = weapon(&b, NIKANA).clone();
    for with_cd in [false, true] {
        let mut bd = build(&w);
        bd.frame.auras = [
            Slot::Mod {
                item: steel,
                rank: 5,
                params: SmallVec::new(),
            },
            Slot::Mod {
                item: cp,
                rank: 5,
                params: SmallVec::new(),
            },
        ];
        if with_cd {
            bd.frame.r#gen[0] = Slot::Mod {
                item: cd,
                rank: 5,
                params: SmallVec::new(),
            };
        }
        for mode in MODES {
            let c = cs(&b, &bd, &scenario(&b, &enemy(&b), mode));
            let cb = compile_build(&b, &c, &bd).expect("L2");
            let (base, strip) = if with_cd {
                (0.7935, 0.207)
            } else {
                (0.60, 0.18)
            };
            assert_eq!(cb.sv[0].raw(StatKey::BaseDmg), to_fixed(base), "{mode:?}");
            assert_eq!(
                cb.sv[0].raw(StatKey::StripAura),
                to_fixed(strip),
                "{mode:?}"
            );
            // The source rows still sum to the slot (ENG-19).
            let rows: i64 = cb
                .sources
                .entries
                .iter()
                .filter(|r| usize::from(r.0) == StatKey::BaseDmg.index())
                .map(|r| r.2)
                .sum();
            assert_eq!(rows, to_fixed(base), "{mode:?}");
        }
    }
    assert!(close(
        aura_factor(StatKey::BaseDmg.index() as u16, 0.15),
        1.3225
    ));
    assert!(close(
        aura_factor(StatKey::StripAura.index() as u16, 0.15),
        1.15
    ));
    assert!(close(
        aura_factor(StatKey::ShieldStripAura.index() as u16, 0.15),
        1.15
    ));
}

// ---- T23-R7, T29-R7: rank curves (09 E-9.13) -----------------------------------------------------------------------

/// T23-R7: `chance_rank` (Arcane Pistoleer 10 … 60 %, WFCD `levelStats`) gives the gain event's chance at the pick's
/// rank in the compiled condition (rank 2 of the table: 0.30; rank 5: 0.60). Fixture item on Serration's record
/// (maximum rank 10: ranks above the table read its last entry).
#[test]
fn chance_rank_sets_the_condition_chance() {
    let mut b = mini();
    let it = fixture_item(
        &mut b,
        SERRATION,
        serde_json::json!([{ "stat": "cc_rel", "value": 0.45,
            "when": { "trigger": "on_crit", "chance": 0.6,
                      "chance_rank": { "table": [0.10, 0.20, 0.30, 0.40, 0.50, 0.60] } },
            "stacks": { "max": 1, "duration": 6.0 } }]),
    );
    let w = weapon(&b, BRATON).clone();
    for (rank, chance) in [(2u8, 0.30), (5, 0.60), (10, 0.60)] {
        let mut bd = build(&w);
        put(&mut bd, 0, it, rank);
        let c = cs(&b, &bd, &scenario(&b, &enemy(&b), ConditionMode::Simulated));
        let x = crate::compile::pick::compile_pick(
            &b,
            &c,
            &Pick::Mod {
                item: it,
                rank,
                params: SmallVec::new(),
            },
        );
        let id = x.per_attack[0].conditions[0];
        let cond = &c.conditions[usize::from(id)];
        let CondKind::Stacks(sc) = &cond.kind else {
            panic!("{:?}", cond.kind)
        };
        match &sc.gain {
            wfd_model::Cond::Trigger { chance: p, .. } => {
                assert!(close(*p, chance), "rank {rank}: {p}");
            }
            other => panic!("{other:?}"),
        }
    }
}

/// T23-R7: `count_rank` of `proc_on_event` (Secondary Cryogenic 1 / 1 / 2 / 2 / 3 / 3, WFCD `levelStats`): the
/// instance carries the count at the pick's rank, every rank shares one `mech.<n>` slot (the signature keeps the
/// curve, so the L0 allocation counts one signature, T23-R2). Fixture item on Serration's record.
#[test]
fn count_rank_sets_the_proc_count() {
    let mut b = mini();
    let e: EffectDef = toml::from_str(
        "mechanic = \"proc_on_event\"\nvalue = 1.0\n[params]\non = \"hit\"\nproc = \"COL\"\ncount = 3\ncount_rank = { table = [1, 1, 2, 2, 3, 3] }",
    )
    .expect("Cryogenic form");
    let back: EffectDef = toml::from_str(&toml::to_string(&e).expect("toml")).expect("round trip");
    assert_eq!(back, e);
    let it = item_mut(&mut b, SERRATION);
    it.effects = vec![e];
    let it = it.id;
    let w = weapon(&b, BRATON).clone();
    let mut slots = Vec::new();
    for (rank, count) in [(0u8, 1u8), (2, 2), (3, 2), (5, 3), (10, 3)] {
        let mut bd = build(&w);
        put(&mut bd, 0, it, rank);
        let c = cs(&b, &bd, &scenario(&b, &enemy(&b), ConditionMode::AllMax));
        let cb = compile_build(&b, &c, &bd).expect("L2");
        let m = &cb.mechanics[0].insts[0];
        match &m.mechanic {
            Mechanic::ProcOnEvent(p) => {
                assert_eq!(p.count, count, "rank {rank}");
                assert_eq!(p.count_rank, None);
            }
            other => panic!("{other:?}"),
        }
        slots.push(m.slot);
        assert_eq!(
            c.mech_slots.signatures.len(),
            1,
            "one signature for every rank"
        );
    }
    assert!(slots.windows(2).all(|w| w[0] == w[1]));
}

/// T29-R7: `min_distance_rank` (Spring-Loaded Broadhead `45 − 6·r` m, 09 §5 row; 04 §3.2 "d > x m" strictly
/// greater) evaluated at the pick's rank against T-27: at d = 30 m rank 5 (15 m) and rank 3 (27 m) apply, rank 2 (33
/// m) and rank 0 (45 m) do not. Fixture item on Serration's record (`base_dmg` 0.40 stands in for the group).
#[test]
fn min_distance_rank_gates_at_the_pick_rank() {
    let mut b = mini();
    let it = fixture_item(
        &mut b,
        SERRATION,
        serde_json::json!([{ "stat": "base_dmg", "value": 0.40,
            "scope": { "hit": { "min_distance": 15.0,
                                "min_distance_rank": { "table": [45.0, 39.0, 33.0, 27.0, 21.0, 15.0] } } } }]),
    );
    let w = weapon(&b, BRATON).clone();
    for (rank, applies) in [(5u8, true), (3, true), (2, false), (0, false)] {
        let mut bd = build(&w);
        put(&mut bd, 0, it, rank);
        let mut s = scenario(&b, &enemy(&b), ConditionMode::AllMax);
        s.toggles.distance_m = 30.0;
        let c = cs(&b, &bd, &s);
        let cb = compile_build(&b, &c, &bd).expect("L2");
        let v = cb.sv[0].raw(StatKey::BaseDmg);
        assert_eq!(v != 0, applies, "rank {rank}");
    }
    // The same curve in a `counter_bonus` `applies_to` (T13d review): evaluated at the pick's rank too, not at R.
    let it = fixture_item(
        &mut b,
        SERRATION,
        serde_json::json!([{ "mechanic": "counter_bonus", "value": 0.10,
            "params": { "stat": "base_dmg", "per_event": "hit", "max": 3,
                "applies_to": { "hit": { "min_distance": 15.0,
                    "min_distance_rank": { "table": [45.0, 39.0, 33.0, 27.0, 21.0, 15.0] } } } } }]),
    );
    for (rank, applies) in [(5u8, true), (3, true), (2, false), (0, false)] {
        let mut bd = build(&w);
        put(&mut bd, 0, it, rank);
        let mut s = scenario(&b, &enemy(&b), ConditionMode::AllMax);
        s.toggles.distance_m = 30.0;
        let c = cs(&b, &bd, &s);
        let cb = compile_build(&b, &c, &bd).expect("L2");
        let v = cb.sv[0].raw(StatKey::BaseDmg);
        assert_eq!(v != 0, applies, "counter_bonus, rank {rank}");
    }
}

// ---- T25-R4: the extra-hit element parameter (04 §6.1) ------------------------------------------------------------

/// T25-R4: Resupply's form (04 §6.1: an extra hit of the element chosen in the gear wheel, forced; the fixture item on
/// the Xata's Whisper buff record with an `element` choice parameter): `element = { param = "element" }` round-trips,
/// and L1 resolves the scenario's choice (COL; default HEA) into the instance's element.
#[test]
fn extra_hit_element_from_a_parameter() {
    let mut b = mini();
    let e: EffectDef = toml::from_str(
        "mechanic = \"extra_hit\"\nvalue = { param = \"value\" }\n[params]\nelement = { param = \"element\" }\nstatus = \"forced\"",
    )
    .expect("Resupply form");
    let back: EffectDef = toml::from_str(&toml::to_string(&e).expect("toml")).expect("round trip");
    assert_eq!(back, e);
    assert!(
        toml::from_str::<EffectDef>(
            "mechanic = \"extra_hit\"\nvalue = 0.25\n[params]\nelement = \"target_weakness\""
        )
        .is_err()
    );
    let it = item_mut(&mut b, "wfd:buff/xatas_whisper");
    it.effects = vec![e];
    it.params.push(
        serde_json::from_value(serde_json::json!({
            "key": "element", "kind": "choice", "default": "HEA",
            "choices": [{ "value": "HEA" }, { "value": "COL" }, { "value": "ELE" }, { "value": "TOX" }]
        }))
        .expect("param"),
    );
    let xid = it.id;
    let w = weapon(&b, BRATON).clone();
    for (choice, ty) in [
        (None, wfd_model::DamageType::HEA),
        (Some("COL"), wfd_model::DamageType::COL),
    ] {
        let mut s = scenario(&b, &enemy(&b), ConditionMode::AllMax);
        buff(&mut s, xid, Some(0.25), Caster::SelfCast);
        if let Some(ch) = choice {
            s.buffs[0]
                .params
                .push((ParamKey::new("element"), ParamValue::Choice(ch.into())));
        }
        let c = cs(&b, &build(&w), &s);
        let m = &c.fixed[0].mechanics[0].mechanic;
        match m {
            Mechanic::ExtraHit(p) => {
                assert_eq!(p.element, ty);
                assert_eq!(p.element_param, None);
            }
            other => panic!("{other:?}"),
        }
    }
}

// ---- T25-R10: the `mproj_mode` selector (04 §3.4) ------------------------------------------------------------------

/// T25-R10: Shooting Gallery's form (04 §3.4: W on standard attacks, A_w on the `two_bucket` and `universal_only` melee
/// projectiles; the fixture item on Serration's record): with `scope.hit.mproj_mode` each effect reaches only the
/// attacks of its modes.
#[test]
fn mproj_mode_selects_the_bucket_per_attack() {
    let mut b = mini();
    let it = fixture_item(
        &mut b,
        SERRATION,
        serde_json::json!([
            { "id": "w", "stat": "base_dmg", "value": 0.25,
              "scope": { "hit": { "mproj_mode": ["standard"] } } },
            { "id": "aw", "stat": "base_dmg_universal", "value": 0.25,
              "scope": { "hit": { "mproj_mode": ["two_bucket", "universal_only"] } } }
        ]),
    );
    let wi = b
        .weapons
        .iter()
        .position(|w| w.unique_name.as_str().ends_with(BRATON))
        .expect("Braton");
    for (mode, w_on, aw_on) in [
        (MprojMode::Standard, true, false),
        (MprojMode::TwoBucket, false, true),
        (MprojMode::UniversalOnly, false, true),
        (MprojMode::SingleBucket, false, false),
    ] {
        let mut b = b.clone();
        for a in &mut b.weapons[wi].attacks {
            a.co.mproj = mode;
        }
        let w = b.weapons[wi].clone();
        let mut bd = build(&w);
        put(&mut bd, 0, it, 10);
        let c = cs(&b, &bd, &scenario(&b, &enemy(&b), ConditionMode::AllMax));
        let cb = compile_build(&b, &c, &bd).expect("L2");
        assert_eq!(cb.sv[0].raw(StatKey::BaseDmg) != 0, w_on, "{mode:?}");
        assert_eq!(
            cb.sv[0].raw(StatKey::BaseDmgUniversal) != 0,
            aw_on,
            "{mode:?}"
        );
    }
}

// ---- T23-R10 (R-T13-6): parameter-typed vulnerabilities (05 E-5.19) ------------------------------------------------

/// R-T13-6: a multiplicative `target_vuln` group typed by the source's `element` parameter (fixture group
/// `param_vuln`, HP; fixture item on the Eclipse buff record, +2.00, choice COL) beside additive Cold vulnerabilities on
/// health (fixture effects on the Roar buff record: +0.50 on COL and Theorem Contagion's own form, `stat = "vuln_add"`
/// with `vuln = { types = { param = "element" } }`, 04 §5.5, domain-model.md §16.13, +0.25 on the chosen COL): V(HP,
/// COL) = (1 + 0.75)·(1 + 2.00) = 5.25, carried as `vuln_add.HP.COL` = 0.75 + 1.75 × 2.00 = 4.25; Heat untouched. Buffs
/// are class (u): the same in both modes. A conditional member on a mod (fixture item on Serration's record, a class
/// (b) single stack on crits, the pick's own `element` parameter) is the coefficient (1 + Σadd)·x of its condition
/// under `simulated` and a constant under `all_max`.
#[test]
fn parameter_typed_target_vuln_folds_into_the_additive_slot() {
    let mut b = mini();
    mult_group(
        &mut b,
        serde_json::json!({ "id": "param_vuln", "stage": "target_vuln", "dot": "none",
            "vuln": { "types": { "param": "element" }, "layers": ["HP"] }, "sources": ["R-T13-6 (test)"] }),
    );
    let choice = serde_json::json!({
        "key": "element", "kind": "choice", "default": "HEA",
        "choices": [{ "value": "HEA" }, { "value": "COL" }, { "value": "ELE" }, { "value": "TOX" }]
    });
    let ecl = item_mut(&mut b, "wfd:buff/eclipse");
    ecl.effects = effects(serde_json::json!([{ "mult": "param_vuln", "value": 2.0 }]));
    ecl.params = vec![serde_json::from_value(choice.clone()).expect("param")];
    let ecl = ecl.id;
    let roar = item_mut(&mut b, "wfd:buff/roar");
    roar.effects = effects(serde_json::json!([
        { "stat": "vuln_add", "value": 0.5, "vuln": { "types": ["COL"] } },
        { "stat": "vuln_add", "value": 0.25, "vuln": { "types": { "param": "element" } } }
    ]));
    roar.params = vec![serde_json::from_value(choice.clone()).expect("param")];
    let roar = roar.id;
    let ser = item_mut(&mut b, SERRATION);
    ser.effects = effects(serde_json::json!([{ "mult": "param_vuln", "value": 2.0,
        "when": { "trigger": "on_crit" }, "stacks": { "max": 1, "duration": 6.0 } }]));
    ser.params = vec![serde_json::from_value(choice).expect("param")];
    let ser = ser.id;
    let w = weapon(&b, BRATON).clone();
    let hp_col = StatKey::parse("vuln_add.HP.COL").expect("slot");
    let hp_hea = StatKey::parse("vuln_add.HP.HEA").expect("slot");
    let col = || {
        let mut p: SmallVec<[(ParamKey, ParamValue); 1]> = SmallVec::new();
        p.push((ParamKey::new("element"), ParamValue::Choice("COL".into())));
        p
    };
    let coef = |cb: &crate::compile::CompiledBuild| -> f64 {
        cb.coeffs[0]
            .iter()
            .filter(|x| usize::from(x.slot) == hp_col.index())
            .map(|x| x.coef)
            .sum()
    };
    for mode in [ConditionMode::AllMax, ConditionMode::Simulated] {
        let mut s = scenario(&b, &enemy(&b), mode);
        for item in [ecl, roar] {
            s.buffs.push(wfd_model::BuffInstance {
                item,
                params: col(),
                caster: Caster::SelfCast,
            });
        }
        let bd = build(&w);
        let c = cs(&b, &bd, &s);
        let cb = compile_build(&b, &c, &bd).expect("L2 carries the parameter type");
        let v = crate::stats::fixed_to_f64(cb.sv[0].raw(hp_col));
        assert_eq!(
            cb.sv[0].raw(hp_hea),
            0,
            "{mode:?}: the parameter's type only"
        );
        assert!(close(v, 0.75 + 1.75 * 2.0), "{mode:?}: {v}");
        assert!(coef(&cb).abs() < 1e-12, "{mode:?}");

        // The conditional member on a mod, with the additive buff alone (+0.75).
        let mut s = scenario(&b, &enemy(&b), mode);
        s.buffs.push(wfd_model::BuffInstance {
            item: roar,
            params: col(),
            caster: Caster::SelfCast,
        });
        let mut bd = build(&w);
        bd.r#gen[0] = Slot::Mod {
            item: ser,
            rank: 10,
            params: col(),
        };
        let c = cs(&b, &bd, &s);
        let cb = compile_build(&b, &c, &bd).expect("L2");
        let v = crate::stats::fixed_to_f64(cb.sv[0].raw(hp_col));
        match mode {
            ConditionMode::AllMax => {
                assert!(close(v, 4.25), "{v}");
                assert!(coef(&cb).abs() < 1e-12);
            }
            _ => {
                assert!(close(v, 0.75), "{v}");
                assert!(close(coef(&cb), 3.5), "{}", coef(&cb));
            }
        }
    }
}
