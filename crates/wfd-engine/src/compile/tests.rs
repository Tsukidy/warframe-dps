//! Tests of the compile levels on the mini fixture: the encoded examples of domain-model.md §16 and §18 in all three
//! T-02 modes, the allocation rule, the finalizers and the per-attack build. Values are hand-computed (the arithmetic
//! is in the comments); fixed-point units are 1e-9.

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, Caster, CondOverride, ConditionMode, EffectKey, ItemId, Pick, Riven, RivenClass,
    RivenTrait, ShardPick, Slot, StatKey, StatusType,
};

use super::testkit::{buff, build, cs, id, item, mini, put, scenario, weapon};
use crate::compile::{CompiledItem, CompiledScenario, CondKind};
use crate::state::StateVar;
use crate::stats::{FIXED_SCALE, SparseContrib};

const MODES: [ConditionMode; 3] = [
    ConditionMode::AllMax,
    ConditionMode::None,
    ConditionMode::Simulated,
];

fn slot(k: &str) -> u16 {
    StatKey::parse(k)
        .unwrap_or_else(|| panic!("registry key {k}"))
        .index() as u16
}

/// The constant entry of a slot (0 when absent).
fn entry(c: &SparseContrib, k: &str) -> i64 {
    let s = slot(k);
    c.entries
        .iter()
        .chain(c.max_entries.iter())
        .find(|e| e.0 == s)
        .map(|e| e.1)
        .unwrap_or(0)
}

fn fx(x: f64) -> i64 {
    crate::stats::to_fixed(x)
}

fn pick_mod(b: &wfd_model::Bundle, suffix: &str, rank: Option<u8>) -> Pick {
    let it = item(b, suffix);
    Pick::Mod {
        item: it.id,
        rank: rank.unwrap_or(it.max_rank),
        params: SmallVec::new(),
    }
}

fn compiled(b: &wfd_model::Bundle, cs: &CompiledScenario, p: &Pick) -> CompiledItem {
    crate::compile::pick::compile_pick(b, cs, p)
}

const BRATON: &str = "Rifle/BratonPrime";
const NIKANA: &str = "Swords/PrimeKatana/PrimeNikana";
const FURIS: &str = "Pistol/AutoPistol";
const LANCER: &str = "Lancer";

fn rifle_cs(b: &wfd_model::Bundle, mode: ConditionMode) -> CompiledScenario {
    let w = weapon(b, BRATON);
    cs(b, &build(w), &scenario(b, enemy_suffix(b), mode))
}

/// A Grineer enemy of the fixture (the first record whose faction slug is `grineer`).
fn enemy_suffix(b: &wfd_model::Bundle) -> &str {
    let g = b
        .rules
        .factions
        .iter()
        .find(|f| &*f.slug == "grineer")
        .expect("grineer faction")
        .id;
    let e = b
        .enemies
        .iter()
        .find(|e| e.faction == g)
        .expect("a grineer enemy");
    let _ = LANCER;
    e.unique_name.as_str()
}

#[test]
fn compile_serration_16_1_every_mode_and_rank() {
    // 16.1: StatVec[base_dmg] += 1_650_000_000 at max rank; rank r gives 1.65·(r + 1)/11.
    let b = mini();
    for mode in MODES {
        let cs = rifle_cs(&b, mode);
        let c = compiled(&b, &cs, &pick_mod(&b, "Rifle/WeaponDamageAmountMod", None));
        assert_eq!(
            entry(&c.per_attack[0], "base_dmg"),
            1_650_000_000,
            "{mode:?}"
        );
        assert!(c.per_attack[0].coeffs.is_empty());
        let c4 = compiled(
            &b,
            &cs,
            &pick_mod(&b, "Rifle/WeaponDamageAmountMod", Some(4)),
        );
        // 1.65·5/11 = 0.75
        assert_eq!(entry(&c4.per_attack[0], "base_dmg"), 750_000_000);
        assert_eq!(c.drain, 14, "09 E-9.12: Serration 4 → 14");
    }
}

#[test]
fn compile_galvanized_aptitude_16_2_and_18_in_three_modes() {
    let b = mini();
    let p = pick_mod(&b, "Rifle/WeaponStatusChanceSPMod", None);
    // all_max: co = 0.40 × max 2 = 0.80; simulated: class (c) u·m = 1 × 2 → 0.80 (§18); none: only sc_rel.
    for (mode, co) in [
        (ConditionMode::AllMax, 800_000_000),
        (ConditionMode::Simulated, 800_000_000),
        (ConditionMode::None, 0),
    ] {
        let cs = rifle_cs(&b, mode);
        let c = &compiled(&b, &cs, &p).per_attack[0];
        assert_eq!(entry(c, "sc_rel"), 800_000_000, "{mode:?}");
        assert_eq!(entry(c, "co_per_status"), co, "{mode:?}");
        assert!(
            c.coeffs.is_empty(),
            "§18: no coefficient (class (c) is an uptime input)"
        );
        assert!(c.conditions.is_empty());
    }
    // §18: override Uptime { u: 0.5, stacks: Some(1) } → 0.40·0.5·1 = 0.20.
    let w = weapon(&b, BRATON);
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::Simulated);
    let key = EffectKey::of(&item(&b, "Rifle/WeaponStatusChanceSPMod").unique_name, "co");
    s.conditions.overrides.insert(
        key,
        CondOverride::Uptime {
            u: 0.5,
            stacks: Some(1),
        },
    );
    let cs2 = cs(&b, &build(w), &s);
    let c = &compiled(&b, &cs2, &p).per_attack[0];
    assert_eq!(entry(c, "co_per_status"), 200_000_000);
    // Rank 4: 0.80·5/11 and 0.40·5/11·2.
    let c4 = &compiled(
        &b,
        &rifle_cs(&b, ConditionMode::AllMax),
        &pick_mod(&b, "Rifle/WeaponStatusChanceSPMod", Some(4)),
    )
    .per_attack[0];
    assert_eq!(entry(c4, "sc_rel"), fx(0.80 * 5.0 / 11.0));
    assert_eq!(entry(c4, "co_per_status"), fx(0.40 * 5.0 / 11.0 * 2.0));
}

#[test]
fn compile_condition_overload_16_3_melee_only() {
    let b = mini();
    let p = pick_mod(&b, "Melee/WeaponDamageIfVictimProcActive", None);
    let nik = weapon(&b, NIKANA);
    for (mode, v) in [
        (ConditionMode::AllMax, 800_000_000),
        (ConditionMode::Simulated, 800_000_000),
        (ConditionMode::None, 0),
    ] {
        let cs = cs(&b, &build(nik), &scenario(&b, enemy_suffix(&b), mode));
        for c in &compiled(&b, &cs, &p).per_attack {
            assert_eq!(
                entry(c, "co_per_status"),
                v,
                "{mode:?}: class (a), × n in the kernel"
            );
        }
    }
    // A rifle is outside the scope (`weapon.slots = ["melee"]`).
    let c = compiled(&b, &rifle_cs(&b, ConditionMode::AllMax), &p);
    assert_eq!(entry(&c.per_attack[0], "co_per_status"), 0);
}

#[test]
fn compile_primary_deadhead_16_4() {
    let b = mini();
    let it = item(&b, "Offensive/PrimaryDamageOnNoMelee");
    let p = Pick::Arcane {
        item: it.id,
        rank: it.max_rank,
    };
    // all_max: 1.20 × 3 stacks = 3.60 (class (c) on weak-point kill); simulated: u·m = 3.60; none: only hs_mult.
    for (mode, dmg) in [
        (ConditionMode::AllMax, 3_600_000_000),
        (ConditionMode::Simulated, 3_600_000_000),
        (ConditionMode::None, 0),
    ] {
        let c = &compiled(&b, &rifle_cs(&b, mode), &p).per_attack[0];
        assert_eq!(entry(c, "base_dmg"), dmg, "{mode:?}");
        assert_eq!(entry(c, "hs_mult"), 300_000_000, "{mode:?}");
    }
}

#[test]
fn compile_hunter_munitions_16_5_mechanic_slot() {
    let b = mini();
    let p = pick_mod(&b, "Hunter/PrimaryHunterMunitionsMod", None);
    let internal = pick_mod(&b, "Rifle/WeaponBleedOnImpactProcRifleMod", None);
    let w = weapon(&b, BRATON);
    let mut bd = build(w);
    put(&mut bd, 0, p_item(&p), 5);
    put(&mut bd, 1, p_item(&internal), 5);
    for mode in MODES {
        // The calculator allocates the build's picks (ENG-R8).
        let cs = cs(&b, &bd, &scenario(&b, enemy_suffix(&b), mode));
        let c = &compiled(&b, &cs, &p).per_attack[0];
        assert_eq!(c.mechanics.len(), 1, "{mode:?}");
        let s = c.mechanics[0].slot.expect("mech slot");
        let k = StatKey::from_index(usize::from(s)).expect("slot");
        assert!(k.name().starts_with("mech."), "{}", k.name());
        assert_eq!(
            c.entries.iter().find(|e| e.0 == s).map(|e| e.1),
            Some(300_000_000)
        );
        // Internal Bleeding is another signature of the same exclusive group: its own slot (domain-model.md §10).
        let d = &compiled(&b, &cs, &internal).per_attack[0];
        assert_ne!(d.mechanics[0].slot, Some(s));
    }
}

#[test]
fn compile_riven_16_6() {
    let b = mini();
    let w = weapon(&b, FURIS);
    let cs = cs(
        &b,
        &build(w),
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let mut traits = arrayvec::ArrayVec::new();
    for (t, v) in [
        ("critical_damage", 1.114),
        ("multishot", 1.481),
        ("status_damage", 1.114),
        ("zoom", -0.793),
    ] {
        traits.push(RivenTrait {
            trait_id: t.into(),
            value: v,
        });
    }
    let r = Riven {
        class: RivenClass::Pistol,
        traits,
        rank: None,
        polarity: None,
        drain: None,
        family: None,
    };
    let c = compiled(&b, &cs, &Pick::Riven(r));
    for a in &c.per_attack {
        assert_eq!(entry(a, "cd_rel"), 1_114_000_000);
        assert_eq!(entry(a, "multishot"), 1_481_000_000);
        assert_eq!(entry(a, "status_dmg"), 1_114_000_000);
        assert_eq!(a.entries.len(), 3, "zoom has no damage effect");
    }
}

#[test]
fn compile_roar_16_7_faction_bucket() {
    let b = mini();
    let w = weapon(&b, BRATON);
    for mode in MODES {
        let mut s = scenario(&b, enemy_suffix(&b), mode);
        buff(&mut s, id(&b, "wfd:buff/roar"), Some(0.30), Caster::ally());
        let cs = cs(&b, &build(w), &s);
        // Class (u): the user's value in every mode (04 §4.1).
        assert_eq!(entry(&cs.fixed[0], "faction"), 300_000_000, "{mode:?}");
    }
}

#[test]
fn compile_xatas_whisper_16_8_extra_hit_slot() {
    let b = mini();
    let w = weapon(&b, BRATON);
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    buff(
        &mut s,
        id(&b, "wfd:buff/xatas_whisper"),
        Some(0.26),
        Caster::SelfCast,
    );
    let cs = cs(&b, &build(w), &s);
    let f = &cs.fixed[0];
    assert_eq!(f.mechanics.len(), 1);
    let sl = f.mechanics[0].slot.expect("xh slot");
    assert_eq!(
        StatKey::from_index(usize::from(sl)).expect("slot").name(),
        "xh.0"
    );
    assert_eq!(
        f.entries.iter().find(|e| e.0 == sl).map(|e| e.1),
        Some(260_000_000)
    );
    assert_eq!(cs.mech_slots.xh.len(), 1);
}

#[test]
fn compile_violet_shard_16_9_finalized_at_l2() {
    // Five normal Violet shards: 5 × (0.30 + 0.10 × 5) = 4.00 (`F:buffs` §5); innate group, ELE.
    let b = mini();
    let w = weapon(&b, BRATON);
    let mut bd = build(w);
    let shard = id(&b, "wfd:shard/violet/primary_electricity");
    for i in 0..5 {
        bd.frame.shards[i] = Some(ShardPick {
            item: shard,
            tauforged: false,
        });
    }
    let cs = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let cb = crate::compile::build::compile_build(&b, &cs, &bd).expect("L2");
    let ele = cb.elements[0].sums[wfd_model::DamageType::ELE.index()];
    assert!((ele - 4.0).abs() < 1e-9, "{ele}");
    // L1 alone: the shard counts itself (N = 1): 0.40.
    let c = compiled(
        &b,
        &cs,
        &Pick::Shard {
            item: shard,
            tauforged: false,
        },
    );
    assert_eq!(c.per_attack[0].elements[0].value, 400_000_000);
    // Tauforged ×1.5 (base and step: 0.45 + 0.15·N).
    let t = compiled(
        &b,
        &cs,
        &Pick::Shard {
            item: shard,
            tauforged: true,
        },
    );
    assert_eq!(t.per_attack[0].elements[0].value, 600_000_000);
}

#[test]
fn compile_furis_perks_16_10() {
    let b = mini();
    let w = weapon(&b, FURIS);
    let cs = cs(
        &b,
        &build(w),
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let haven = compiled(&b, &cs, &pick_mod(&b, "furis/haven_foray", None));
    // Normal Attack (form normal) gets 28 (+30 while overshields under all_max, class (c)); the Incarnon form nothing.
    assert_eq!(
        entry(&haven.per_attack[0], "incarnon_flat"),
        58 * FIXED_SCALE
    );
    assert_eq!(entry(&haven.per_attack[1], "incarnon_flat"), 0);
    let prelude = compiled(&b, &cs, &pick_mod(&b, "furis/prelude_of_might", None));
    assert_eq!(
        entry(&prelude.per_attack[0], "cd_base_cond"),
        3 * FIXED_SCALE
    );
    // θ_P travels as a `max` row.
    assert_eq!(prelude.per_attack[0].max_entries.len(), 1);
    assert_eq!(
        entry(&prelude.per_attack[0], "cd_base_cond_thr"),
        400_000_000
    );
}

#[test]
fn compile_blood_rush_16_11_combo_coefficient() {
    let b = mini();
    let nik = weapon(&b, NIKANA);
    let p = pick_mod(&b, "Event/ComboCritChanceMod", None);
    for mode in MODES {
        let cs = cs(&b, &build(nik), &scenario(&b, enemy_suffix(&b), mode));
        let c = &compiled(&b, &cs, &p).per_attack[0];
        // 0.40·(M − 1) = 0.40·M − 0.40, not switched off by T-02.
        assert_eq!(c.coeffs.len(), 1, "{mode:?}");
        assert_eq!(c.coeffs[0].vars.as_slice(), &[StateVar::ComboTier]);
        assert!((c.coeffs[0].coef - 0.40).abs() < 1e-12);
        assert_eq!(entry(c, "cc_rel"), -400_000_000);
    }
}

#[test]
fn compile_arcane_avenger_16_12() {
    let b = mini();
    let it = item(&b, "Defensive/CritChanceOnDamage");
    let p = Pick::Arcane {
        item: it.id,
        rank: it.max_rank,
    };
    for (mode, v) in [
        (ConditionMode::AllMax, 450_000_000),
        (ConditionMode::Simulated, 450_000_000),
        (ConditionMode::None, 0),
    ] {
        let c = &compiled(&b, &rifle_cs(&b, mode), &p).per_attack[0];
        assert_eq!(entry(c, "cc_abs"), v, "{mode:?}");
    }
}

#[test]
fn compile_class_b_stacks_under_simulated_is_a_cond_stacks_coefficient() {
    // §18 last paragraph with the fixture's class (b) stacking effect (Laetum Overwhelming Attrition: on_plain_hit,
    // 3 stacks): all_max 4.0 × 3 = 12.0; none 0; simulated Coeff { base_dmg, 4.0, [CondStacks(id)] } with a Stacks
    // condition in the table and the id in `conditions`.
    let b = mini();
    let p = pick_mod(&b, "laetum/overwhelming_attrition", None);
    let c = compiled(&b, &rifle_cs(&b, ConditionMode::AllMax), &p);
    assert_eq!(entry(&c.per_attack[0], "base_dmg"), 12 * FIXED_SCALE);
    let c = compiled(&b, &rifle_cs(&b, ConditionMode::None), &p);
    assert!(c.per_attack[0].entries.is_empty() && c.per_attack[0].coeffs.is_empty());
    // Under simulated the pick is in the build so L0 allocates its condition.
    let w = weapon(&b, BRATON);
    let mut bd = build(w);
    put(&mut bd, 0, p_item(&p), 0);
    let cs = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::Simulated),
    );
    let c = compiled(&b, &cs, &p);
    let a = &c.per_attack[0];
    assert_eq!(a.coeffs.len(), 1);
    assert_eq!(a.coeffs[0].slot, slot("base_dmg"));
    assert!((a.coeffs[0].coef - 4.0).abs() < 1e-12);
    let StateVar::CondStacks(cid) = a.coeffs[0].vars[0] else {
        panic!("{:?}", a.coeffs[0].vars)
    };
    assert_eq!(a.conditions.as_slice(), &[cid]);
    let CondKind::Stacks(sc) = &cs.conditions[usize::from(cid)].kind else {
        panic!("stacks condition")
    };
    assert_eq!(sc.stacks.as_ref().map(|s| s.max), Some(3));
    // Reader: on_plain_hit reads the crit tier and the proc outcome (non-monotone, domain-model.md §10).
    assert!(c.readers.iter().any(|r| !r.monotone));
    // The build lists the active id.
    let cb = crate::compile::build::compile_build(&b, &cs, &bd).expect("L2");
    assert_eq!(cb.conditions.as_slice(), &[cid]);
    // The MC id of the condition is registered (engine.md §8.2).
    assert!(
        cs.mech_ids
            .get(&format!(
                "eff/{}",
                cs.conditions[usize::from(cid)].key.as_str()
            ))
            .is_some()
    );
}

fn p_item(p: &Pick) -> ItemId {
    match p {
        Pick::Mod { item, .. } => *item,
        _ => panic!("mod pick"),
    }
}

#[test]
fn compile_target_thresholds_follow_the_mode() {
    // Spiteful Defilement (`distinct_below = 3`) and the Kunai perk (`health_below = 0.5`): constant under all_max,
    // off under none, a coefficient on the predicate's state variable under simulated (with a Target condition).
    let b = mini();
    let w = weapon(&b, BRATON);
    let spite = pick_mod(&b, "phenmor/spiteful_defilement", None);
    assert_eq!(
        entry(
            &compiled(&b, &rifle_cs(&b, ConditionMode::AllMax), &spite).per_attack[0],
            "cd_abs"
        ),
        FIXED_SCALE
    );
    assert!(
        compiled(&b, &rifle_cs(&b, ConditionMode::None), &spite).per_attack[0]
            .entries
            .is_empty()
    );
    let mut bd = build(w);
    put(&mut bd, 0, p_item(&spite), 0);
    let cs = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::Simulated),
    );
    let a = &compiled(&b, &cs, &spite).per_attack[0];
    assert_eq!(a.coeffs[0].vars.as_slice(), &[StateVar::DistinctBelow(3)]);
    assert_eq!(a.conditions.len(), 1);
    assert!(matches!(
        cs.conditions[usize::from(a.conditions[0])].kind,
        CondKind::Target(_)
    ));
}

#[test]
fn compile_schedule_terms_in_every_mode() {
    // Primed Chamber (`shot = first_of_magazine`): schedule-driven in every mode, a FirstShot coefficient on the
    // chamber group's mult slot; Synth Charge's base-magazine minimum 6 is a static gate.
    let b = mini();
    let p = pick_mod(&b, "Rifle/EventSniperReloadDamageMod", None);
    for mode in MODES {
        let c = &compiled(&b, &rifle_cs(&b, mode), &p).per_attack[0];
        assert_eq!(c.coeffs.len(), 1, "{mode:?}");
        assert_eq!(c.coeffs[0].vars.as_slice(), &[StateVar::FirstShot]);
        assert!(
            StatKey::from_index(usize::from(c.coeffs[0].slot))
                .expect("slot")
                .name()
                .starts_with("mult.")
        );
    }
    let synth = pick_mod(&b, "Synth/PistolSynthChargeMod", None);
    let furis = weapon(&b, FURIS);
    let cs = cs(
        &b,
        &build(furis),
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let c = compiled(&b, &cs, &synth);
    assert_eq!(
        c.per_attack[0].coeffs[0].vars.as_slice(),
        &[StateVar::LastShot],
        "Furis magazine 35 ≥ 6"
    );
    assert!(c.per_attack[1].coeffs.is_empty(), "none_of incarnon_form");
}

#[test]
fn compile_plated_round_finalizes_resolved_with_reloaded_fraction() {
    // Primary Plated Round (TV-04-16 form): base_dmg 0.15·sqrt(5·Mag) × reloaded fraction; under all_max the fraction
    // is 1 and the trigger (b) on_reload is at max (1 stack): Braton Prime Mag 75 → 0.15·sqrt(375) = 2.904737...
    let b = mini();
    let w = weapon(&b, BRATON);
    let it = item(&b, "Offensive/PrimaryDamagePerAmmoOnReload");
    let mut bd = build(w);
    bd.arcanes[0] = Some((it.id, it.max_rank));
    let cs = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let c = compiled(
        &b,
        &cs,
        &Pick::Arcane {
            item: it.id,
            rank: it.max_rank,
        },
    );
    assert_eq!(
        c.per_attack[0].statics.len(),
        1,
        "L1 keeps the resolved-stat term"
    );
    let cb = crate::compile::build::compile_build(&b, &cs, &bd).expect("L2");
    let expect = fx(0.15 * libm::sqrt(5.0 * 75.0));
    assert_eq!(cb.sv[0].raw(StatKey::BaseDmg), expect);
    // Under simulated: a coefficient on [CondStacks, ReloadedFraction] whose coefficient is the finalized scalar.
    let cs = super::testkit::cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::Simulated),
    );
    let cb = crate::compile::build::compile_build(&b, &cs, &bd).expect("L2");
    let k = &cb.coeffs[0];
    assert_eq!(k.len(), 1);
    assert!((k[0].coef - 0.15 * libm::sqrt(375.0)).abs() < 1e-12);
    assert!(
        k[0].vars
            .iter()
            .any(|v| matches!(v, StateVar::CondStacks(_)))
    );
    assert!(k[0].vars.contains(&StateVar::ReloadedFraction));
}

#[test]
fn compile_sets_vigilante_and_gladiator_at_l2() {
    let b = mini();
    // Vigilante: tier_raise 0.05 per piece; three pieces on Braton Prime → 0.15.
    let w = weapon(&b, BRATON);
    let mut bd = build(w);
    put(
        &mut bd,
        0,
        id(&b, "Vigilante/PrimaryVigilanteArmamentsMod"),
        5,
    );
    put(&mut bd, 1, id(&b, "Vigilante/PrimaryVigilanteFervorMod"), 5);
    put(
        &mut bd,
        2,
        id(&b, "Vigilante/PrimaryVigilanteOffenseMod"),
        5,
    );
    let cs = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let cb = crate::compile::build::compile_build(&b, &cs, &bd).expect("L2");
    assert_eq!(cb.sv[0].raw(StatKey::TierRaise), fx(0.15));
    // Gladiator: cc_rel 0.10 × pieces × (M − 1): two pieces → 0.20·M − 0.20.
    let nik = weapon(&b, NIKANA);
    let mut bd = build(nik);
    put(&mut bd, 0, id(&b, "Gladiator/MeleeGladiatorMightMod"), 5);
    put(&mut bd, 1, id(&b, "Gladiator/MeleeGladiatorRushMod"), 5);
    let cs = super::testkit::cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let cb = crate::compile::build::compile_build(&b, &cs, &bd).expect("L2");
    let gl: Vec<_> = cb.coeffs[0]
        .iter()
        .filter(|c| c.slot == slot("cc_rel") && c.vars.as_slice() == [StateVar::ComboTier])
        .collect();
    assert!(
        gl.iter().any(|c| (c.coef - 0.20).abs() < 1e-12),
        "{:?}",
        cb.coeffs[0]
    );
}

#[test]
fn compile_buff_ability_gate_05_13_1() {
    // Molecular Prime (ability source, target_vuln group) does nothing against an ABILITY_DEBUFF_IMMUNE enemy; Roar's
    // faction bonus is never gated.
    let b = mini();
    let w = weapon(&b, BRATON);
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    buff(
        &mut s,
        id(&b, "wfd:buff/molecular_prime"),
        None,
        Caster::SelfCast,
    );
    buff(&mut s, id(&b, "wfd:buff/roar"), Some(0.30), Caster::ally());
    let mut e = super::testkit::stub_enemy(&b, &s);
    let open = crate::compile::scenario::compile_with(
        &b,
        &build(w),
        &s,
        None,
        super::testkit::stub_weapon(&b, &build(w)),
        e.clone(),
    )
    .expect("L0");
    let mult_entries = |cs: &CompiledScenario| {
        cs.fixed[0]
            .entries
            .iter()
            .filter(|x| {
                StatKey::from_index(usize::from(x.0)).is_some_and(|k| k.name().starts_with("mult."))
            })
            .count()
    };
    assert_eq!(mult_entries(&open), 1);
    e.flags |= wfd_model::EnemyFlags::ABILITY_DEBUFF_IMMUNE;
    let gated = crate::compile::scenario::compile_with(
        &b,
        &build(w),
        &s,
        None,
        super::testkit::stub_weapon(&b, &build(w)),
        e,
    )
    .expect("L0");
    assert_eq!(mult_entries(&gated), 0);
    assert_eq!(entry(&gated.fixed[0], "faction"), 300_000_000);
}

#[test]
fn compile_magus_accelerant_vuln_add_user_count() {
    // vuln_add 0.65 per application, user count default 1, HEA on HP only (05 §13 default mask).
    let b = mini();
    let w = weapon(&b, BRATON);
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::None);
    buff(
        &mut s,
        id(&b, "wfd:buff/magus_accelerant"),
        None,
        Caster::SelfCast,
    );
    let cs = cs(&b, &build(w), &s);
    assert_eq!(entry(&cs.fixed[0], "vuln_add.HP.HEA"), 650_000_000);
    assert_eq!(entry(&cs.fixed[0], "vuln_add.SH.HEA"), 0);
}

#[test]
fn compile_build_is_per_attack_and_unions_conditions() {
    // ENG-7: Synth Charge applies to the Furis Normal Attack, not to its Incarnon form; each build attack has its own
    // stat vector, coefficients and element outcome.
    let b = mini();
    let w = weapon(&b, FURIS);
    let mut bd = build(w);
    put(&mut bd, 0, id(&b, "Synth/PistolSynthChargeMod"), 3);
    put(&mut bd, 1, id(&b, "Pistol/WeaponDamageAmountMod"), 10);
    let cs = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let cb = crate::compile::build::compile_build(&b, &cs, &bd).expect("L2");
    assert_eq!(cb.attacks.as_slice(), &[AttackIdx(0), AttackIdx(1)]);
    assert_eq!(cb.coeffs[0].len(), 1);
    assert!(cb.coeffs[1].is_empty());
    assert_eq!(
        cb.sv[0].raw(StatKey::BaseDmg),
        cb.sv[1].raw(StatKey::BaseDmg)
    );
    assert_eq!(cb.position(AttackIdx(1)), Some(1));
}

#[test]
fn compile_objective_allocation_covers_the_pool() {
    // With an objective, L0 allocates every condition and mechanic of the items legal on the weapon at every rank,
    // so a candidate not in the build still resolves its ids (ENG-R8, P3-1).
    let b = mini();
    let w = weapon(&b, BRATON);
    let obj = crate::ev::ObjectiveSpec {
        metric: wfd_model::api::Metric::default(),
        view: wfd_model::View::Health,
        units: smallvec::smallvec![(
            crate::EvalUnit {
                attacks: smallvec::smallvec![AttackIdx(0)],
                combined: false
            },
            1.0
        )],
        window: 20.0,
    };
    let cs = super::testkit::cs_obj(
        &b,
        &build(w),
        &scenario(&b, enemy_suffix(&b), ConditionMode::Simulated),
        &obj,
    );
    for rank in 0..=5 {
        let c = compiled(
            &b,
            &cs,
            &pick_mod(&b, "Hunter/PrimaryHunterMunitionsMod", Some(rank)),
        );
        assert!(c.per_attack[0].mechanics[0].slot.is_some(), "rank {rank}");
    }
    // A frame arcane (frame position) with a condition: Arcane Avenger is class (c) (constant), so take the class (b)
    // perk: in the pool only when the weapon has the perk's line; Plated Round is a weapon arcane with a (b) trigger.
    let it = item(&b, "Offensive/PrimaryDamagePerAmmoOnReload");
    for rank in 0..=it.max_rank {
        let c = compiled(&b, &cs, &Pick::Arcane { item: it.id, rank });
        assert_eq!(c.per_attack[0].statics.len(), 1, "rank {rank}");
        assert!(
            !c.per_attack[0].conditions.is_empty(),
            "rank {rank}: id allocated"
        );
    }
    assert!(cs.mech_slots.signatures.len() <= 16);
}

#[test]
fn compile_external_and_hit_fraction() {
    let b = mini();
    let w = weapon(&b, BRATON);
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    s.toggles.external_viral = Some(4);
    s.toggles.external_statuses.insert(StatusType::COR, 3);
    s.toggles.pellet_hit.push(wfd_model::AttackFraction {
        attack: wfd_model::AttackKey {
            slug: "normal_attack".into(),
            idx: 0,
        },
        fraction: 0.5,
    });
    let cs = cs(&b, &build(w), &s);
    assert_eq!(cs.external[StatusType::VIR.index()], 4);
    assert_eq!(cs.external[StatusType::COR.index()], 3);
    assert_eq!(cs.hit_fraction.as_slice(), &[0.5]);
    assert!((cs.horizon - 60.0).abs() < 1e-12);
    // FIXED_MECHANIC_IDS are registered.
    assert!(cs.mech_ids.get("crit_roll").is_some());
}

#[test]
fn compile_build_rejects_unsupported_constructs() {
    // An effect without a carrier (here an instance-flag gate) fails L2 with UnsupportedMechanic and marks the pick
    // `has_unknown` at L1.
    let mut b = mini();
    let w = weapon(&b, BRATON).clone();
    let it = b
        .items
        .iter_mut()
        .find(|i| {
            i.unique_name
                .as_str()
                .ends_with("Rifle/WeaponDamageAmountMod")
        })
        .expect("serration");
    it.effects[0].scope.hit.flags = wfd_model::InstanceFlags::TENNOKAI;
    let sid = it.id;
    let mut bd = build(&w);
    put(&mut bd, 0, sid, 10);
    let cs = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let err = crate::compile::build::compile_build(&b, &cs, &bd).expect_err("unsupported");
    assert!(matches!(
        err,
        crate::EngineError::UnsupportedMechanic { .. }
    ));
    let c = compiled(
        &b,
        &cs,
        &Pick::Mod {
            item: sid,
            rank: 10,
            params: SmallVec::new(),
        },
    );
    assert!(c.has_unknown);
    let _ = Slot::Empty;
}

#[test]
fn compile_mecha_partial_uptime_is_a_switch_under_simulated() {
    // 04 §4.3 "Nonlinear use of a partial uptime": a `dot = "twice"` group (Mecha) with u_e < 1 is an on/off switch
    // under simulated (TV-04-41 mixture), a constant under all_max and off under none (`marked` is class (a)).
    let mut b = mini();
    let mecha = b
        .items
        .iter_mut()
        .find(|i| i.unique_name.as_str() == "wfd:buff/mecha_empowered")
        .expect("mecha buff");
    mecha.effects[0].uptime = Some(wfd_model::UptimeSpec {
        on: wfd_model::ValueExpr::Const(3.0),
        period: wfd_model::ValueExpr::Const(60.0),
    });
    let mid = mecha.id;
    let w = weapon(&b, BRATON).clone();
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::Simulated);
    buff(&mut s, mid, None, Caster::SelfCast);
    let c = cs(&b, &build(&w), &s);
    let f = &c.fixed[0];
    assert_eq!(f.coeffs.len(), 1);
    let StateVar::Switch(id) = f.coeffs[0].vars[0] else {
        panic!("{:?}", f.coeffs[0].vars)
    };
    assert!((f.coeffs[0].coef - 1.5).abs() < 1e-12);
    assert!(
        matches!(c.conditions[usize::from(id)].kind, CondKind::Switch { on, period } if (on - 3.0).abs() < 1e-12 && (period - 60.0).abs() < 1e-12)
    );
    assert!(
        c.mech_ids
            .get(&format!(
                "eff/{}/phase",
                c.conditions[usize::from(id)].key.as_str()
            ))
            .is_some()
    );
    s.conditions.mode = ConditionMode::AllMax;
    assert_eq!(
        entry(&cs(&b, &build(&w), &s).fixed[0], "mult.3"),
        1_500_000_000
    );
    s.conditions.mode = ConditionMode::None;
    assert!(cs(&b, &build(&w), &s).fixed[0].entries.is_empty());
}

#[test]
fn compile_toxic_lash_implies_the_frame_passive() {
    // T-16 implies Saryn (spec 00 §6.1, D-037): the non-subsumable self-cast buff names its frame, whose passive
    // (status_dur +0.25, `Frame.passives`) joins the fixed contributions once.
    let b = mini();
    let w = weapon(&b, BRATON);
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    buff(
        &mut s,
        id(&b, "wfd:buff/toxic_lash"),
        Some(0.30),
        Caster::SelfCast,
    );
    let c = cs(&b, &build(w), &s);
    assert_eq!(entry(&c.fixed[0], "status_dur"), 250_000_000);
    // An ally's Roar names no frame.
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    buff(&mut s, id(&b, "wfd:buff/roar"), Some(0.30), Caster::ally());
    assert_eq!(entry(&cs(&b, &build(w), &s).fixed[0], "status_dur"), 0);
}

#[test]
fn compile_tv_01_39_l2_elements_and_elem_dot() {
    // Braton Prime; Infected Clip slot 0, Stormbringer slot 1; Electric Shield ELE 0.5 (non-combining, no DoT scaling):
    // COR 1.80 formed, ELE 0.5 separate; elem_dot TOX 0.9, ELE 0.9 (Electric Shield excluded), E-1.15.
    let b = mini();
    let w = weapon(&b, BRATON);
    let mut bd = build(w);
    put(&mut bd, 0, id(&b, "Rifle/WeaponToxinDamageMod"), 5);
    put(&mut bd, 1, id(&b, "Rifle/WeaponElectricityDamageMod"), 5);
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    buff(
        &mut s,
        id(&b, "wfd:buff/electric_shield"),
        None,
        Caster::SelfCast,
    );
    let c = cs(&b, &bd, &s);
    let cb = crate::compile::build::compile_build(&b, &c, &bd).expect("L2");
    let o = &cb.elements[0];
    use wfd_model::DamageType as T;
    assert_eq!(o.combined.len(), 1);
    assert_eq!(o.combined[0].result, T::COR);
    assert!((o.sums[T::COR.index()] - 1.8).abs() < 1e-12);
    assert!((o.sums[T::ELE.index()] - 0.5).abs() < 1e-12);
    assert!((o.elem_dot[T::TOX.index()] - 0.9).abs() < 1e-12);
    assert!((o.elem_dot[T::ELE.index()] - 0.9).abs() < 1e-12);
    // The slot order decides the pairing: Stormbringer slot 0, Infected Clip slot 1 gives the same COR (two primaries).
    let mut swapped = build(w);
    put(
        &mut swapped,
        0,
        id(&b, "Rifle/WeaponElectricityDamageMod"),
        5,
    );
    put(&mut swapped, 1, id(&b, "Rifle/WeaponToxinDamageMod"), 5);
    let cb2 = crate::compile::build::compile_build(&b, &c, &swapped).expect("L2");
    assert_eq!(cb2.elements[0].combined[0].from, [T::ELE, T::TOX]);
}

#[test]
#[ignore = "needs T13 `assemble`, T07 `scale_enemy` and T08b's melee tables (todo bodies until those tasks land)"]
fn compile_scenario_through_the_engine_entry_point() {
    let b = mini();
    let w = weapon(&b, BRATON);
    let bd = build(w);
    let s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    let e = crate::Engine::new(&b);
    let c = e.compile_scenario(&bd, &s, None).expect("L0");
    let cb = e.compile_build(&c, &bd).expect("L2");
    assert_eq!(cb.attacks.len(), w.attacks.len());
}
