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

fn furis_riven(rank: Option<u8>, drain: Option<i8>) -> Riven {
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
    Riven {
        class: RivenClass::Pistol,
        traits,
        rank,
        polarity: None,
        drain,
        family: None,
    }
}

#[test]
fn compile_riven_16_6() {
    // User input, class (u)-like: the traits are unconditional, so every T-02 mode gives the same entries.
    let b = mini();
    let w = weapon(&b, FURIS);
    for mode in MODES {
        let cs = cs(&b, &build(w), &scenario(&b, enemy_suffix(&b), mode));
        let c = compiled(&b, &cs, &Pick::Riven(furis_riven(None, None)));
        assert_eq!(c.per_attack.len(), 2, "{mode:?}");
        for a in &c.per_attack {
            assert_eq!(entry(a, "cd_rel"), 1_114_000_000, "{mode:?}");
            assert_eq!(entry(a, "multishot"), 1_481_000_000, "{mode:?}");
            assert_eq!(entry(a, "status_dmg"), 1_114_000_000, "{mode:?}");
            assert_eq!(a.entries.len(), 3, "{mode:?}: zoom has no damage effect");
            assert!(a.coeffs.is_empty() && a.statics.is_empty(), "{mode:?}");
        }
    }
}

#[test]
fn compile_riven_drain_follows_09_e_9_59() {
    // ξ0 = d_u − r_u; without a drain ξ(8) = 18, so ξ0 = 10 and ξ(r) = 10 + r (09 E-9.59).
    let b = mini();
    let cs = cs(
        &b,
        &build(weapon(&b, FURIS)),
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let d = |rank, drain| compiled(&b, &cs, &Pick::Riven(furis_riven(rank, drain))).drain;
    assert_eq!(d(None, None), 18);
    assert_eq!(d(Some(8), None), 18);
    assert_eq!(d(Some(5), None), 15);
    assert_eq!(d(Some(0), None), 10);
    assert_eq!(
        d(Some(5), Some(12)),
        12,
        "the card's drain at its rank wins"
    );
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
    // Class (u) buff: the user's value in every mode, on the `xh.0` slot of its extra-hit kind.
    let b = mini();
    let w = weapon(&b, BRATON);
    for mode in MODES {
        let mut s = scenario(&b, enemy_suffix(&b), mode);
        buff(
            &mut s,
            id(&b, "wfd:buff/xatas_whisper"),
            Some(0.26),
            Caster::SelfCast,
        );
        let cs = cs(&b, &build(w), &s);
        let f = &cs.fixed[0];
        assert_eq!(f.mechanics.len(), 1, "{mode:?}");
        let sl = f.mechanics[0].slot.expect("xh slot");
        assert_eq!(
            StatKey::from_index(usize::from(sl)).expect("slot").name(),
            "xh.0"
        );
        assert_eq!(
            f.entries.iter().find(|e| e.0 == sl).map(|e| e.1),
            Some(260_000_000),
            "{mode:?}"
        );
        assert!(f.coeffs.is_empty(), "{mode:?}");
        assert_eq!(cs.mech_slots.xh.len(), 1);
    }
}

#[test]
fn compile_violet_shard_16_9_finalized_at_l2() {
    // Five normal Violet shards: 5 × (0.30 + 0.10 × 5) = 4.00 (`F:buffs` §5); innate group, ELE; unconditional, so
    // every T-02 mode gives the same value.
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
    for mode in MODES {
        let cs = cs(&b, &bd, &scenario(&b, enemy_suffix(&b), mode));
        let cb = crate::compile::build::compile_build(&b, &cs, &bd).expect("L2");
        let ele = cb.elements[0].sums[wfd_model::DamageType::ELE.index()];
        assert!((ele - 4.0).abs() < 1e-9, "{mode:?}: {ele}");
        // L1 alone: the base 0.30 is a number, the shard-count term waits for L2 (no default count).
        let c = compiled(
            &b,
            &cs,
            &Pick::Shard {
                item: shard,
                tauforged: false,
            },
        );
        let a = &c.per_attack[0];
        assert_eq!(a.elements.len(), 1, "{mode:?}");
        assert_eq!(a.elements[0].value, 300_000_000);
        assert_eq!(a.elem_statics.len(), 1);
        assert!((a.elem_statics[0].value - 0.10).abs() < 1e-12);
        assert!(
            c.has_unknown,
            "element contributions are composition candidates"
        );
        // Tauforged ×1.5 (base and step: 0.45 + 0.15·N).
        let t = compiled(
            &b,
            &cs,
            &Pick::Shard {
                item: shard,
                tauforged: true,
            },
        );
        assert_eq!(t.per_attack[0].elements[0].value, 450_000_000);
        assert!((t.per_attack[0].elem_statics[0].value - 0.15).abs() < 1e-12);
    }
    // One Tauforged and one normal shard: (0.45 + 0.15·2) + (0.30 + 0.10·2) = 1.25.
    let mut two = build(w);
    two.frame.shards[0] = Some(ShardPick {
        item: shard,
        tauforged: true,
    });
    two.frame.shards[1] = Some(ShardPick {
        item: shard,
        tauforged: false,
    });
    let cs = cs(
        &b,
        &two,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let cb = crate::compile::build::compile_build(&b, &cs, &two).expect("L2");
    let ele = cb.elements[0].sums[wfd_model::DamageType::ELE.index()];
    assert!((ele - 1.25).abs() < 1e-9, "{ele}");
}

#[test]
fn compile_furis_perks_16_10() {
    let b = mini();
    let w = weapon(&b, FURIS);
    // Haven Foray: Normal Attack (form normal) gets 28, plus 30 while overshields (class (c)): × max under all_max,
    // off under none, u·v·m = 1·30·1 under simulated (no uptime given); the Incarnon form nothing.
    for (mode, haven_x) in [
        (ConditionMode::AllMax, 58),
        (ConditionMode::None, 28),
        (ConditionMode::Simulated, 58),
    ] {
        let cs = cs(&b, &build(w), &scenario(&b, enemy_suffix(&b), mode));
        let haven = compiled(&b, &cs, &pick_mod(&b, "furis/haven_foray", None));
        assert_eq!(
            entry(&haven.per_attack[0], "incarnon_flat"),
            haven_x * FIXED_SCALE,
            "{mode:?}"
        );
        assert_eq!(entry(&haven.per_attack[1], "incarnon_flat"), 0, "{mode:?}");
        assert!(haven.per_attack[0].coeffs.is_empty(), "{mode:?}");
        // Extended Volley: +25 magazine, normal form only, unconditional.
        let ev = compiled(&b, &cs, &pick_mod(&b, "furis/extended_volley", None));
        assert_eq!(
            entry(&ev.per_attack[0], "magazine_flat"),
            25 * FIXED_SCALE,
            "{mode:?}"
        );
        assert_eq!(entry(&ev.per_attack[1], "magazine_flat"), 0, "{mode:?}");
        // Prelude of Might: CDM0c 3.0 and θ_P 0.40 (a `max` row) in every mode (the CC test is the crit stage's).
        let prelude = compiled(&b, &cs, &pick_mod(&b, "furis/prelude_of_might", None));
        assert_eq!(
            entry(&prelude.per_attack[0], "cd_base_cond"),
            3 * FIXED_SCALE,
            "{mode:?}"
        );
        assert_eq!(prelude.per_attack[0].max_entries.len(), 1);
        assert_eq!(
            entry(&prelude.per_attack[0], "cd_base_cond_thr"),
            400_000_000,
            "{mode:?}"
        );
    }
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
    // A linear use reads the plain state variable: no table entry (engine.md §3, `CondKind::Target`).
    assert!(a.conditions.is_empty());
    assert!(cs.conditions.is_empty());
    assert!(cs.state_vars.position(StateVar::DistinctBelow(3)).is_some());
    // A nonlinear use (a `dot = "twice"` group: Mecha) of a threshold predicate gets its Target entry.
    let mut b2 = mini();
    let mecha = b2
        .items
        .iter_mut()
        .find(|i| i.unique_name.as_str() == "wfd:buff/mecha_empowered")
        .expect("mecha buff");
    mecha.effects[0].when = wfd_model::Cond::Target(wfd_model::TargetPred::DistinctBelow(3));
    let mid = mecha.id;
    let mut s = scenario(&b2, enemy_suffix(&b2), ConditionMode::Simulated);
    buff(&mut s, mid, None, Caster::SelfCast);
    let c = super::testkit::cs(&b2, &build(weapon(&b2, BRATON)), &s);
    assert_eq!(
        c.fixed[0].coeffs[0].vars.as_slice(),
        &[StateVar::DistinctBelow(3)]
    );
    assert_eq!(c.fixed[0].conditions.len(), 1);
    assert!(matches!(
        c.conditions[usize::from(c.fixed[0].conditions[0])].kind,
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
fn compile_buff_ability_gate_drops_shields_first_strip() {
    // 05 E-5.16: "each ability term s_j is 0 when … ability_debuff_immune = all (13.1)": a shields-first ability strip
    // (`strip_ability_sf`, Pillage 0.25) of an ability-source buff is dropped like `strip_ability` (CONTRACTS.md
    // "T19", review fixes). The mini fixture has no Pillage record: Molecular Prime (ability source) carries it here.
    let mut b = mini();
    let mp = id(&b, "wfd:buff/molecular_prime");
    let mut e = wfd_model::EffectDef::new(
        wfd_model::Target::Stat(StatKey::StripAbilitySf),
        wfd_model::ValueExpr::Const(0.25),
    );
    e.id = "sf".into();
    b.items[mp.0 as usize].effects.push(e);
    let w = weapon(&b, BRATON);
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    buff(&mut s, mp, None, Caster::SelfCast);
    let mut en = super::testkit::stub_enemy(&b, &s);
    let l0 = |en| {
        crate::compile::scenario::compile_with(
            &b,
            &build(w),
            &s,
            None,
            super::testkit::stub_weapon(&b, &build(w)),
            en,
        )
        .expect("L0")
    };
    let open = l0(en.clone());
    assert!(entry(&open.fixed[0], "strip_ability_sf") > 0);
    en.flags |= wfd_model::EnemyFlags::ABILITY_DEBUFF_IMMUNE;
    let gated = l0(en);
    assert_eq!(entry(&gated.fixed[0], "strip_ability_sf"), 0);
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
    // An effect without a carrier (here an `any` condition) fails L2 with UnsupportedMechanic in every mode and marks
    // the pick `has_unknown` (with its effect in `unsupported`) at L1.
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
    it.effects[0].when =
        wfd_model::Cond::Any(vec![wfd_model::Cond::Target(wfd_model::TargetPred::Frozen)]);
    let sid = it.id;
    let mut bd = build(&w);
    put(&mut bd, 0, sid, 10);
    for mode in MODES {
        let cs = cs(&b, &bd, &scenario(&b, enemy_suffix(&b), mode));
        let err = crate::compile::build::compile_build(&b, &cs, &bd).expect_err("unsupported");
        assert!(
            matches!(err, crate::EngineError::UnsupportedMechanic { .. }),
            "{mode:?}"
        );
        let c = compiled(
            &b,
            &cs,
            &Pick::Mod {
                item: sid,
                rank: 10,
                params: SmallVec::new(),
            },
        );
        assert!(c.has_unknown && c.unsupported.is_some(), "{mode:?}");
    }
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

// ---------------------------------------------------------------------------------------------------------------
// Review fixes: Strength under derive, per-instance gates, max rows, set counts, legality, provenance, L2 API
// ---------------------------------------------------------------------------------------------------------------

/// An effect in its readable JSON form (domain-model.md §15).
fn eff(json: &str) -> wfd_model::EffectDef {
    serde_json::from_str(json).unwrap_or_else(|e| panic!("{json}: {e}"))
}

fn item_mut<'b>(b: &'b mut wfd_model::Bundle, suffix: &str) -> &'b mut wfd_model::Item {
    b.items
        .iter_mut()
        .find(|i| i.unique_name.as_str().ends_with(suffix))
        .unwrap_or_else(|| panic!("no fixture item {suffix}"))
}

#[test]
fn compile_strength_derive_scales_element_values() {
    // 04 E-4.10: value_e = listed_e·Str_e; a self-cast buff under T-33 `derive` takes Str = 1 + the build's
    // `strength` sources (Arcane Crepuscular +0.30 in farcane0) → Electric Shield ELE 0.50·1.30 = 0.65, the same as
    // `manual` with T-20 = 1.3 (the 04 rows Fireball Frenzy, Thermal Transfer, Venom Dose, Smite Infusion).
    let mut b = mini();
    item_mut(&mut b, "wfd:buff/electric_shield").effects[0].per =
        smallvec::smallvec![wfd_model::Per::Strength];
    let crep = id(&b, "Utility/AbilityStrengthAndCritDamageWhenInvisible");
    let mut bd = build(weapon(&b, BRATON));
    bd.frame.arcanes[0] = Some((crep, 5));
    let ele = |mode: wfd_model::StrengthMode, t20: f64| {
        let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
        s.toggles.strength_mode = mode;
        s.toggles.strength = t20;
        buff(
            &mut s,
            id(&b, "wfd:buff/electric_shield"),
            None,
            Caster::SelfCast,
        );
        let c = cs(&b, &bd, &s);
        let cb = crate::compile::build::compile_build(&b, &c, &bd).expect("L2");
        (c, cb.elements[0].sums[wfd_model::DamageType::ELE.index()])
    };
    let (_, manual) = ele(wfd_model::StrengthMode::Manual, 1.3);
    assert!((manual - 0.65).abs() < 1e-12, "{manual}");
    let (c, derive) = ele(wfd_model::StrengthMode::Derive, 1.0);
    assert!((derive - 0.65).abs() < 1e-12, "{derive}");
    // Under derive the fixed contribution keeps the element pending (no default Strength of 1).
    assert!(c.fixed[0].elements.is_empty());
    assert_eq!(c.fixed[0].elem_statics.len(), 1);
    // Chromatic Blade's status chance `per = ["strength"]` (a stat term) under derive: 3.0·1.3 = 3.9.
    let cb_item = id(&b, "Excalibur/SwordOfDoomAugmentCard");
    let mut nb = build(weapon(&b, NIKANA));
    nb.frame.arcanes[0] = Some((crep, 5));
    nb.frame.r#gen[0] = Slot::Mod {
        item: cb_item,
        rank: 3,
        params: SmallVec::new(),
    };
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    s.toggles.strength_mode = wfd_model::StrengthMode::Derive;
    let c = cs(&b, &nb, &s);
    let cb = crate::compile::build::compile_build(&b, &c, &nb).expect("L2");
    assert_eq!(cb.sv[0].raw(StatKey::ScRel), fx(3.9));
}

#[test]
fn compile_chromatic_blade_param_conversion_and_strength() {
    // §16.13 Chromatic Blade: `convert_damage` from all to the `element` parameter (default HEA; a pick's choice
    // wins) and status chance 3.0 × Str (T-20 under `manual`); the conversion target joins the innate group at L2
    // (E-1.13). A class-free item: the same in every mode.
    let b = mini();
    let it = item(&b, "Excalibur/SwordOfDoomAugmentCard");
    let mut nb = build(weapon(&b, NIKANA));
    nb.frame.r#gen[0] = Slot::Mod {
        item: it.id,
        rank: 3,
        params: SmallVec::new(),
    };
    for mode in MODES {
        let mut s = scenario(&b, enemy_suffix(&b), mode);
        s.toggles.strength = 2.0;
        let c = cs(&b, &nb, &s);
        let x = compiled(
            &b,
            &c,
            &Pick::FrameMod {
                item: it.id,
                rank: 3,
            },
        );
        for a in &x.per_attack {
            assert_eq!(entry(a, "sc_rel"), 6 * FIXED_SCALE, "{mode:?}: 3.0 × 2.0");
            let m = &a.mechanics[0].mechanic;
            let wfd_model::Mechanic::ConvertDamage(p) = m else {
                panic!("{m:?}")
            };
            assert_eq!(p.to, wfd_model::ElemSel::Type(wfd_model::DamageType::HEA));
        }
        let cb = crate::compile::build::compile_build(&b, &c, &nb).expect("L2");
        // Nikana's physical base converts to Heat: Heat is an innate member (value 0, its base is E-1's B').
        assert!(cb.elements[0].combined.is_empty(), "{mode:?}");
    }
}

#[test]
fn compile_instance_gates_in_every_mode() {
    // domain-model.md §12.2 "Scope.hit.outcome gate: gated per instance" and the Tennokai flag (§16.13, DC-6): a
    // coefficient on the 0/1 instance variable in every mode; L2 accepts the build.
    let mut b = mini();
    let w = weapon(&b, BRATON).clone();
    let it = item_mut(&mut b, "Rifle/WeaponDamageAmountMod");
    it.effects[0].scope.hit.flags = wfd_model::InstanceFlags::TENNOKAI;
    let sid = it.id;
    let mut bd = build(&w);
    put(&mut bd, 0, sid, 10);
    for mode in MODES {
        let cs = cs(&b, &bd, &scenario(&b, enemy_suffix(&b), mode));
        let cb = crate::compile::build::compile_build(&b, &cs, &bd).expect("L2");
        assert_eq!(cb.sv[0].raw(StatKey::BaseDmg), 0, "{mode:?}");
        let k = &cb.coeffs[0][0];
        assert_eq!(k.slot, slot("base_dmg"));
        assert!((k.coef - 1.65).abs() < 1e-12);
        assert_eq!(
            k.vars.as_slice(),
            &[StateVar::InstanceFlag(wfd_model::InstanceFlags::TENNOKAI)]
        );
        assert!(
            cs.state_vars
                .position(StateVar::InstanceFlag(wfd_model::InstanceFlags::TENNOKAI))
                .is_some()
        );
    }
    // A hit-outcome gate `{ crit = "none", status = "none" }`, `pellet = extra_only`, a DoT-tick-only kind and a
    // layer-limited scope: one indicator each, and the outcome gate is a non-monotone crit-tier and proc reader.
    let mut b = mini();
    let it = item_mut(&mut b, "Rifle/WeaponDamageAmountMod");
    let h = &mut it.effects[0].scope.hit;
    h.outcome = Some(wfd_model::OutcomeFilter {
        crit: wfd_model::CritOutcome::None,
        status: wfd_model::ProcOutcome::None,
    });
    h.pellet = wfd_model::PelletSel::ExtraOnly;
    h.kinds = smallvec::smallvec![wfd_model::HitKind::DotTick];
    it.effects[0].scope.layers = wfd_model::LayerSet::HP;
    let sid = it.id;
    for mode in MODES {
        let cs = rifle_cs(&b, mode);
        let c = compiled(
            &b,
            &cs,
            &Pick::Mod {
                item: sid,
                rank: 10,
                params: SmallVec::new(),
            },
        );
        let vars = &c.per_attack[0].coeffs[0].vars;
        assert_eq!(
            vars.as_slice(),
            &[
                StateVar::HitKinds(crate::state::hit_kind_bit(wfd_model::HitKind::DotTick)),
                StateVar::Outcome {
                    crit: wfd_model::CritOutcome::None,
                    status: wfd_model::ProcOutcome::None
                },
                StateVar::ExtraPellet,
                StateVar::Layers(wfd_model::LayerSet::HP),
            ],
            "{mode:?}"
        );
        assert!(!c.has_unknown || c.unsupported.is_none());
        assert!(c.readers.iter().any(|r| !r.monotone
            && r.reads == crate::compile::ReadQuantity::CritTier { crit_damage: false }));
        assert!(
            c.readers
                .iter()
                .any(|r| !r.monotone && r.reads == crate::compile::ReadQuantity::ProcOutcome)
        );
    }
}

#[test]
fn compile_gotva_set_override_max_row_in_three_modes() {
    // §16.13 Gotva Prime passive: `cc_set` 3.0 on `on_any_status` (chance 0.15), one stack consumed by the next shot.
    // all_max: a constant on the max row; none: nothing; simulated: a gated override, Coeff { cc_set, 3.0,
    // [CondStacks(id)] } (stats::Coeff on a max row), accepted by L2.
    let mut b = mini();
    let gotva = eff(
        r#"{"stat": "cc_set", "value": 3.0, "when": {"trigger": "on_any_status", "chance": 0.15},
            "stacks": {"max": 1, "consume_on": "next_shot"}}"#,
    );
    let wi = weapon(&b, BRATON).id.idx();
    b.weapons[wi].passives.push(gotva);
    let w = b.weapons[wi].clone();
    for mode in MODES {
        let c = cs(&b, &build(&w), &scenario(&b, enemy_suffix(&b), mode));
        let cb = crate::compile::build::compile_build(&b, &c, &build(&w)).expect("L2");
        match mode {
            ConditionMode::AllMax => {
                assert_eq!(cb.sv[0].raw(StatKey::CcSet), 3 * FIXED_SCALE);
                assert!(cb.coeffs[0].is_empty());
            }
            ConditionMode::None => {
                assert_eq!(cb.sv[0].raw(StatKey::CcSet), 0);
                assert!(cb.coeffs[0].is_empty());
            }
            ConditionMode::Simulated => {
                assert_eq!(cb.sv[0].raw(StatKey::CcSet), 0);
                let k = &cb.coeffs[0][0];
                assert_eq!(k.slot, slot("cc_set"));
                assert!((k.coef - 3.0).abs() < 1e-12);
                let StateVar::CondStacks(id) = k.vars[0] else {
                    panic!("{:?}", k.vars)
                };
                assert_eq!(cb.conditions.as_slice(), &[id]);
            }
        }
    }
    // A count variable on a max row has no `max` semantics: rejected (UnsupportedMechanic).
    let mut b = mini();
    let bad = eff(r#"{"stat": "cc_set", "value": 1.0, "per": ["distinct_status"]}"#);
    let wi = weapon(&b, BRATON).id.idx();
    b.weapons[wi].passives.push(bad);
    let w = b.weapons[wi].clone();
    let s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    let r = crate::compile::scenario::compile_with(
        &b,
        &build(&w),
        &s,
        None,
        super::testkit::stub_weapon(&b, &build(&w)),
        super::testkit::stub_enemy(&b, &s),
    );
    assert!(matches!(
        r,
        Err(crate::EngineError::UnsupportedMechanic { .. })
    ));
}

#[test]
fn compile_set_member_uptime_by_set_piece_per_count() {
    // §16.13 Mecha Empowered form on a set member: `uptime.on` indexed by `set_piece` ([3, 6, 9, 12]), period 60,
    // `when = marked`, a `dot = "twice"` group: a Switch under simulated whose on-time is the build's count's
    // (2 pieces → 6 s), never the 1-piece default; L0 allocates every count, L1 lowers every count.
    let mut b = mini();
    let mecha = eff(
        r#"{"mult": "mecha", "value": 1.5, "when": {"target": "marked"},
            "uptime": {"on": {"scalar": "set_piece", "values": [3.0, 6.0, 9.0, 12.0]}, "period": 60.0}}"#,
    );
    item_mut(&mut b, "Vigilante/PrimaryVigilanteArmamentsMod")
        .effects
        .push(mecha);
    let arm = id(&b, "Vigilante/PrimaryVigilanteArmamentsMod");
    let fervor = id(&b, "Vigilante/PrimaryVigilanteFervorMod");
    let mut bd = build(weapon(&b, BRATON));
    put(&mut bd, 0, arm, 5);
    put(&mut bd, 1, fervor, 5);
    let c = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::Simulated),
    );
    let ons: Vec<f64> = c
        .conditions
        .iter()
        .filter_map(|x| match x.kind {
            CondKind::Switch { on, .. } => Some(on),
            _ => None,
        })
        .collect();
    // Counts 1 ..= 6 of the 6-piece set; 5 and 6 take the table's last value (`TableBy` clamps its index).
    assert_eq!(ons, vec![3.0, 6.0, 9.0, 12.0], "every count of the set");
    let cb = crate::compile::build::compile_build(&b, &c, &bd).expect("L2");
    let sw: Vec<_> = cb.coeffs[0]
        .iter()
        .filter_map(|k| match k.vars.first() {
            Some(StateVar::Switch(id)) => Some(&c.conditions[usize::from(*id)].kind),
            _ => None,
        })
        .collect();
    assert_eq!(sw.len(), 1);
    assert!(
        matches!(sw[0], CondKind::Switch { on, period } if (*on - 6.0).abs() < 1e-12 && (*period - 60.0).abs() < 1e-12)
    );
    // L1: per_attack is N_S = 1, the variants N_S = 2 ..= 6; a composition candidate.
    let x = compiled(
        &b,
        &c,
        &Pick::Mod {
            item: arm,
            rank: 5,
            params: SmallVec::new(),
        },
    );
    assert_eq!(x.by_set_count.len(), 5);
    assert!(x.has_unknown && x.unsupported.is_none());
}

#[test]
fn compile_sacrificial_member_scale_16_13() {
    // §16.13 Sacrificial: member_scale [1.0, 1.25] (index = pieces − 1): Sacrificial Pressure base_dmg 1.10 alone,
    // 1.375 with Sacrificial Steel; Steel's cc_rel 2.20 → 2.75 (×2 on heavy attacks by its scope factor).
    let b = mini();
    let a = id(&b, "Sacrifice/MeleeSacrificeModA");
    let bb = id(&b, "Sacrifice/MeleeSacrificeModB");
    let nik = weapon(&b, NIKANA);
    for mode in MODES {
        let mut one = build(nik);
        put(&mut one, 0, a, 10);
        let c1 = cs(&b, &one, &scenario(&b, enemy_suffix(&b), mode));
        let cb = crate::compile::build::compile_build(&b, &c1, &one).expect("L2");
        assert_eq!(cb.sv[0].raw(StatKey::BaseDmg), fx(1.10), "{mode:?}");
        let mut two = one.clone();
        put(&mut two, 1, bb, 10);
        let c2 = cs(&b, &two, &scenario(&b, enemy_suffix(&b), mode));
        let cb = crate::compile::build::compile_build(&b, &c2, &two).expect("L2");
        assert_eq!(cb.sv[0].raw(StatKey::BaseDmg), fx(1.375), "{mode:?}");
        assert_eq!(cb.sv[0].raw(StatKey::CcRel), fx(2.75), "{mode:?}");
        let heavy = cb
            .attacks
            .iter()
            .position(|x| {
                nik.attacks[x.idx()]
                    .roles
                    .contains(wfd_model::AttackRoles::HEAVY)
            })
            .expect("heavy attack");
        assert_eq!(cb.sv[heavy].raw(StatKey::CcRel), fx(5.5), "{mode:?}");
        let x = compiled(
            &b,
            &c2,
            &Pick::Mod {
                item: a,
                rank: 10,
                params: SmallVec::new(),
            },
        );
        assert_eq!(entry(&x.per_attack[0], "base_dmg"), fx(1.10));
        assert_eq!(
            entry(&x.by_set_count[0].per_attack[0], "base_dmg"),
            fx(1.375)
        );
    }
}

#[test]
fn compile_counter_bonus_animosity_and_power_throw_16_13() {
    // §16.13 Melee Animosity (`counter_bonus` on cc_rel 0.42, max 10, heavy attacks only) and Power Throw
    // (base_dmg_universal 1.00, max 3, every attack): × max under all_max, nothing under none, a coefficient on
    // `Counter(mech)` under simulated (domain-model.md §12.2) and for an `unbounded` counter under all_max (04 §4.3).
    let b = mini();
    let nik = weapon(&b, NIKANA);
    let heavy = nik
        .attacks
        .iter()
        .position(|x| x.roles.contains(wfd_model::AttackRoles::HEAVY))
        .expect("heavy");
    let ani = item(&b, "Offensive/HeavyCritOnRegularMelee");
    let pick = Pick::Arcane {
        item: ani.id,
        rank: ani.max_rank,
    };
    let mut bd = build(nik);
    bd.arcanes[0] = Some((ani.id, ani.max_rank));
    for mode in MODES {
        let c = cs(&b, &bd, &scenario(&b, enemy_suffix(&b), mode));
        let x = compiled(&b, &c, &pick);
        let h = &x.per_attack[heavy];
        match mode {
            ConditionMode::AllMax => {
                assert_eq!(entry(h, "cc_rel"), fx(4.2));
                assert_eq!(entry(&x.per_attack[0], "cc_rel"), 0, "applies_to heavy");
            }
            ConditionMode::None => {
                assert!(h.entries.is_empty() && h.coeffs.is_empty() && h.mechanics.is_empty());
            }
            ConditionMode::Simulated => {
                assert_eq!(entry(h, "cc_rel"), 0);
                let k = h
                    .coeffs
                    .iter()
                    .find(|k| k.slot == slot("cc_rel"))
                    .expect("counter coefficient");
                assert!((k.coef - 0.42).abs() < 1e-12);
                assert!(matches!(k.vars.as_slice(), [StateVar::Counter(_)]));
                assert!(
                    x.per_attack[0]
                        .coeffs
                        .iter()
                        .all(|k| k.slot != slot("cc_rel"))
                );
            }
        }
    }
    let glaive = weapon(&b, "Glaives/LightGlaive/LightGlaiveWeapon");
    let pt = pick_mod(&b, "Melee/WeaponGlaivePowerthrowMod", None);
    let mut gb = build(glaive);
    put(&mut gb, 0, p_item(&pt), 5);
    for (mode, v) in [
        (ConditionMode::AllMax, Some(3 * FIXED_SCALE)),
        (ConditionMode::None, None),
        (ConditionMode::Simulated, Some(0)),
    ] {
        let c = cs(&b, &gb, &scenario(&b, enemy_suffix(&b), mode));
        let x = compiled(&b, &c, &pt);
        let a = &x.per_attack[0];
        match v {
            Some(v) => assert_eq!(entry(a, "base_dmg_universal"), v, "{mode:?}"),
            None => assert!(a.mechanics.is_empty(), "{mode:?}"),
        }
        if mode == ConditionMode::Simulated {
            assert!(a.coeffs.iter().any(|k| k.slot == slot("base_dmg_universal")
                && matches!(k.vars.as_slice(), [StateVar::Counter(_)])));
        }
    }
    // `unbounded`: no maximum to assume, so a Counter coefficient even under all_max.
    let mut b2 = mini();
    let it = item_mut(&mut b2, "Melee/WeaponGlaivePowerthrowMod");
    if let wfd_model::Target::Mechanic(wfd_model::Mechanic::CounterBonus(p)) =
        &mut it.effects[1].target
    {
        p.unbounded = true;
    } else {
        panic!("Power Throw counter");
    }
    let c = cs(
        &b2,
        &gb,
        &scenario(&b2, enemy_suffix(&b2), ConditionMode::AllMax),
    );
    let x = compiled(&b2, &c, &pt);
    assert_eq!(entry(&x.per_attack[0], "base_dmg_universal"), 0);
    assert!(
        x.per_attack[0]
            .coeffs
            .iter()
            .any(|k| matches!(k.vars.as_slice(), [StateVar::Counter(_)]))
    );
}

#[test]
fn compile_emerald_shard_tauforged_values_16_13() {
    // §16.13: `stack_cap.COR` 2, Tauforged 3 by `tauforged_values` (integers do not take ×1.5); a stat without
    // `tauforged_values` takes ×1.5 (Toxin status damage 0.30 → 0.45). Unconditional: every mode.
    let mut b = mini();
    // Make the override visible: 2 × 1.5 = 3 would hide it, so the test value is 4.
    item_mut(&mut b, "wfd:shard/emerald/corrosive_stack").effects[0].tauforged_values =
        smallvec::smallvec![4.0];
    let cor = id(&b, "wfd:shard/emerald/corrosive_stack");
    let tox = id(&b, "wfd:shard/emerald/toxin_status_damage");
    for mode in MODES {
        let c = rifle_cs(&b, mode);
        let at = |item, tauforged| compiled(&b, &c, &Pick::Shard { item, tauforged });
        assert_eq!(
            entry(&at(cor, false).per_attack[0], "stack_cap.COR"),
            2 * FIXED_SCALE
        );
        assert_eq!(
            entry(&at(cor, true).per_attack[0], "stack_cap.COR"),
            4 * FIXED_SCALE
        );
        assert_eq!(
            entry(&at(tox, false).per_attack[0], "status_dmg_type.TOX"),
            fx(0.30)
        );
        assert_eq!(
            entry(&at(tox, true).per_attack[0], "status_dmg_type.TOX"),
            fx(0.45)
        );
    }
}

#[test]
fn compile_lingering_judgement_count_within_16_13() {
    // §16.13 Phenmor Lingering Judgement: hs_mult 0.50 on `count_within(on_headshot, n = 2, window = 2 s)`, one stack
    // of 8 s: class (b): constant under all_max, off under none, a single-stack CondStacks coefficient under
    // simulated whose gain event is the count_within trigger.
    let b = mini();
    let lj = pick_mod(&b, "phenmor/lingering_judgement", None);
    let mut bd = build(weapon(&b, BRATON));
    put(&mut bd, 0, p_item(&lj), 0);
    for mode in MODES {
        let c = cs(&b, &bd, &scenario(&b, enemy_suffix(&b), mode));
        let a = &compiled(&b, &c, &lj).per_attack[0];
        match mode {
            ConditionMode::AllMax => assert_eq!(entry(a, "hs_mult"), fx(0.5)),
            ConditionMode::None => assert!(a.entries.is_empty() && a.coeffs.is_empty()),
            ConditionMode::Simulated => {
                assert!((a.coeffs[0].coef - 0.5).abs() < 1e-12);
                let StateVar::CondStacks(id) = a.coeffs[0].vars[0] else {
                    panic!("{:?}", a.coeffs[0].vars)
                };
                let CondKind::Stacks(sc) = &c.conditions[usize::from(id)].kind else {
                    panic!("stacks")
                };
                assert!(matches!(
                    &sc.gain,
                    wfd_model::Cond::Trigger {
                        trigger: wfd_model::TriggerId::CountWithin { .. },
                        ..
                    }
                ));
                assert_eq!(sc.stacks.as_ref().map(|s| s.max), Some(1));
            }
        }
    }
}

#[test]
fn compile_multi_stack_presence_term_is_rejected() {
    // A class (b) value `base + add·stack` with 3 stacks under simulated: the constant part needs 1{stacks > 0},
    // which CondStacks is not: UnsupportedMechanic (under all_max it is base + add·3).
    let mut b = mini();
    let w = weapon(&b, BRATON).clone();
    let it = item_mut(&mut b, "Rifle/WeaponDamageAmountMod");
    it.effects[0] = eff(
        r#"{"stat": "base_dmg", "value": {"base": 1.0, "add": [{"coeff": 0.5, "per": ["stack"]}]},
            "when": {"trigger": "on_hit"}, "stacks": {"max": 3, "duration": 5.0}}"#,
    );
    let sid = it.id;
    let mut bd = build(&w);
    put(&mut bd, 0, sid, 10);
    let c = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let cb = crate::compile::build::compile_build(&b, &c, &bd).expect("L2 all_max");
    assert_eq!(cb.sv[0].raw(StatKey::BaseDmg), fx(2.5));
    let c = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::Simulated),
    );
    assert!(matches!(
        crate::compile::build::compile_build(&b, &c, &bd),
        Err(crate::EngineError::UnsupportedMechanic { .. })
    ));
}

#[test]
fn compile_rifle_objective_pool_is_legal_and_keeps_cc_inc() {
    // ENG-R8 / P3-1: the objective pool holds the items legal on the weapon (09 legality): no melee arcane (Melee
    // Duplicate's repeat_hit reads the crit tier), no sniper-only mod, no other weapon's Incarnon perks; a rifle
    // objective scenario keeps cc_rel `Inc` and has no coupled crit-tier reader.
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
    for mode in MODES {
        let c = super::testkit::cs_obj(&b, &build(w), &scenario(&b, enemy_suffix(&b), mode), &obj);
        assert_eq!(
            c.slot_class[StatKey::CcRel.index()],
            wfd_model::Monotone::Inc,
            "{mode:?}"
        );
        assert!(
            c.readers
                .iter()
                .all(|r| !matches!(r.reads, crate::compile::ReadQuantity::CritTier { .. })),
            "{mode:?}: {:?}",
            c.readers
        );
        assert!(
            c.mech_slots
                .signatures
                .iter()
                .all(|m| m.kind != wfd_model::MechanicKind::RepeatHit),
            "{mode:?}"
        );
    }
    let pool = crate::compile::sources::allocation_pool(&b, w, &build(w));
    let has = |suffix: &str| {
        let i = id(&b, suffix);
        pool.iter().any(|p| match p {
            Pick::Mod { item, .. } | Pick::Arcane { item, .. } => *item == i,
            _ => false,
        })
    };
    assert!(has("Hunter/PrimaryHunterMunitionsMod"));
    assert!(
        has("Offensive/PrimaryDamagePerAmmoOnReload"),
        "primary arcane"
    );
    assert!(
        has("Defensive/CritChanceOnDamage"),
        "warframe arcane (frame position)"
    );
    assert!(!has("Offensive/ReplayLightCritHits"), "melee arcane");
    assert!(
        !has("Rifle/EventSniperReloadDamageMod"),
        "sniper-only mod (09 E-9.4)"
    );
    assert!(!has("Melee/WeaponDamageIfVictimProcActive"), "melee mod");
    assert!(
        !pool.iter().any(|p| matches!(p, Pick::Perk { .. })),
        "no Incarnon line"
    );
}

#[test]
fn compile_source_index_is_per_effect() {
    // ENG-19: (slot, effect, contribution) per effect: Galvanized Aptitude's sc_rel is effect 0, its co_per_status
    // effect 1; two fixed buffs keep their own items; finalized statics (Vigilante's set bonus) are indexed.
    let b = mini();
    let w = weapon(&b, BRATON);
    let ga = id(&b, "Rifle/WeaponStatusChanceSPMod");
    let mut bd = build(w);
    put(&mut bd, 0, ga, 10);
    let mut s = scenario(&b, enemy_suffix(&b), ConditionMode::AllMax);
    buff(&mut s, id(&b, "wfd:buff/roar"), Some(0.30), Caster::ally());
    buff(
        &mut s,
        id(&b, "wfd:buff/electric_shield"),
        None,
        Caster::SelfCast,
    );
    let c = cs(&b, &bd, &s);
    let cb = crate::compile::build::compile_build(&b, &c, &bd).expect("L2");
    let row = |k: &str| -> Vec<(ItemId, u16, i64)> {
        cb.sources
            .entries
            .iter()
            .filter(|e| e.0 == slot(k))
            .map(|e| (e.1.item, e.1.effect, e.2))
            .collect()
    };
    assert_eq!(row("sc_rel"), vec![(ga, 0, 800_000_000)]);
    assert_eq!(row("co_per_status"), vec![(ga, 1, 800_000_000)]);
    assert_eq!(
        row("faction"),
        vec![(id(&b, "wfd:buff/roar"), 0, 300_000_000)]
    );
    assert_eq!(
        row("cd_field_mul"),
        vec![(id(&b, "wfd:buff/electric_shield"), 1, FIXED_SCALE)]
    );
    // Ordered by slot.
    assert!(cb.sources.entries.windows(2).all(|p| p[0].0 <= p[1].0));
    // Rows of a slot sum to its stat-vector value.
    assert_eq!(
        row("sc_rel").iter().map(|r| r.2).sum::<i64>(),
        cb.sv[0].raw(StatKey::ScRel)
    );
    // Vigilante tier_raise 0.05 × 2 pieces (a set bonus, lowered at L0 for the build's count) and Gladiator's
    // per-piece static finalized at L2 are indexed too.
    let mut vb = build(w);
    put(
        &mut vb,
        0,
        id(&b, "Vigilante/PrimaryVigilanteArmamentsMod"),
        5,
    );
    put(&mut vb, 1, id(&b, "Vigilante/PrimaryVigilanteFervorMod"), 5);
    let c = cs(
        &b,
        &vb,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let cb = crate::compile::build::compile_build(&b, &c, &vb).expect("L2");
    let tr: i64 = cb
        .sources
        .entries
        .iter()
        .filter(|e| e.0 == slot("tier_raise"))
        .map(|e| e.2)
        .sum();
    assert_eq!(tr, fx(0.10));
    assert_eq!(cb.sv[0].raw(StatKey::TierRaise), fx(0.10));
}

#[test]
fn compile_l2_api_finalizes_compiled_picks() {
    // engine.md §3 "incremental in search": BuildSum + finalize on picks compiled once equals compile_build, and a
    // child node is its parent's sum plus one item.
    let b = mini();
    let w = weapon(&b, BRATON);
    let mut bd = build(w);
    put(&mut bd, 0, id(&b, "Rifle/WeaponDamageAmountMod"), 10);
    put(&mut bd, 1, id(&b, "Rifle/WeaponToxinDamageMod"), 5);
    put(&mut bd, 2, id(&b, "Rifle/WeaponElectricityDamageMod"), 5);
    put(
        &mut bd,
        3,
        id(&b, "Vigilante/PrimaryVigilanteArmamentsMod"),
        5,
    );
    put(&mut bd, 4, id(&b, "Vigilante/PrimaryVigilanteFervorMod"), 5);
    for mode in MODES {
        let c = cs(&b, &bd, &scenario(&b, enemy_suffix(&b), mode));
        let ctx = crate::compile::lower::StaticCtx::of(&b, &bd);
        let picks = crate::compile::sources::build_picks(&b, w, &bd);
        let items: Vec<CompiledItem> = picks.iter().map(|(_, p)| compiled(&b, &c, p)).collect();
        let mut sum = crate::compile::build::BuildSum::new(&c);
        let mut parent = None;
        for (i, ((sl, _), it)) in picks.iter().zip(items.iter()).enumerate() {
            if i + 1 == picks.len() {
                parent = Some(sum.clone());
            }
            sum.add(
                &c,
                crate::compile::build::Placement {
                    slot: Some(*sl),
                    riven: false,
                },
                it,
                &ctx,
            );
        }
        let fast = crate::compile::build::finalize(&b, &c, &sum, &ctx).expect("finalize");
        let full = crate::compile::build::compile_build(&b, &c, &bd).expect("L2");
        assert_eq!(fast, full, "{mode:?}");
        let mut child = parent.expect("parent");
        let (sl, _) = picks.last().expect("a pick");
        child.add(
            &c,
            crate::compile::build::Placement {
                slot: Some(*sl),
                riven: false,
            },
            items.last().expect("an item"),
            &ctx,
        );
        assert_eq!(child, sum, "{mode:?}");
    }
}

#[test]
fn compile_stance_drain_uses_the_build_rank() {
    // 09 E-9.12: ξ(r) = baseDrain − r for a stance (base −2): rank 3 → −5, rank 1 → −3 (`Build.stance_rank`).
    let b = mini();
    let st = item(&b, "MeleeTrees/KatanaCmbThreeMeleeTree");
    let c = cs(
        &b,
        &build(weapon(&b, NIKANA)),
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
    );
    let p = Pick::Stance {
        item: st.id,
        combo: wfd_model::ComboKey::new("neutral"),
    };
    assert_eq!(crate::compile::pick::compile_pick(&b, &c, &p).drain, -5);
    assert_eq!(
        crate::compile::pick::compile_pick_ranked(&b, &c, &p, Some(1)).drain,
        -3
    );
}

#[test]
fn compile_state_vars_include_static_terms_in_canonical_order() {
    // Plated Round under simulated holds no coefficient at L1 (a static term with [CondStacks, ReloadedFraction]):
    // its variables are in the scenario's table, which is in canonical order.
    let b = mini();
    let it = item(&b, "Offensive/PrimaryDamagePerAmmoOnReload");
    let mut bd = build(weapon(&b, BRATON));
    bd.arcanes[0] = Some((it.id, it.max_rank));
    bd.r#gen[0] = Slot::Mod {
        item: id(&b, "Event/ComboCritChanceMod"),
        rank: 5,
        params: SmallVec::new(),
    };
    let c = cs(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::Simulated),
    );
    assert!(c.state_vars.position(StateVar::ReloadedFraction).is_some());
    assert!(
        c.state_vars
            .vars
            .iter()
            .any(|v| matches!(v, StateVar::CondStacks(_)))
    );
    let keys: Vec<_> = c
        .state_vars
        .vars
        .iter()
        .map(|v| v.canonical_key())
        .collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
}

#[test]
fn compile_magazine_normal_form_reads_the_normal_attack() {
    // 06 E-6.6 for `magazine_normal_form`: with an objective holding only the Furis Incarnon form, the normal form is
    // kept as the last build attack, so a Plated-Round-type term reads the normal form's modded magazine (35 + 25
    // with Extended Volley, normal form only) and not the Incarnon form's.
    let mut b = mini();
    let wi = weapon(&b, FURIS).id.idx();
    b.weapons[wi].passives.push(eff(
        r#"{"stat": "base_dmg", "value": 0.01,
            "per": [{"resolved": {"stat": "magazine_normal_form", "curve": {"pow": {"scale": 1.0, "exp": 1.0}}}}]}"#,
    ));
    let w = b.weapons[wi].clone();
    let form = w
        .attacks
        .iter()
        .position(|a| a.roles.contains(wfd_model::AttackRoles::INCARNON_FORM))
        .expect("incarnon form");
    let obj = crate::ev::ObjectiveSpec {
        metric: wfd_model::api::Metric::default(),
        view: wfd_model::View::Health,
        units: smallvec::smallvec![(
            crate::EvalUnit {
                attacks: smallvec::smallvec![AttackIdx(form as u8)],
                combined: false
            },
            1.0
        )],
        window: 20.0,
    };
    let mut bd = build(&w);
    bd.genesis_installed = true;
    bd.incarnon[1] = Some(1); // tier 3, index 1: Extended Volley
    let c = super::testkit::cs_obj(
        &b,
        &bd,
        &scenario(&b, enemy_suffix(&b), ConditionMode::AllMax),
        &obj,
    );
    assert_eq!(
        c.build_attacks().as_slice(),
        &[AttackIdx(form as u8), AttackIdx(0)]
    );
    let cb = crate::compile::build::compile_build(&b, &c, &bd).expect("L2");
    // Both build attacks read the normal form's magazine: 0.01 × 60.
    assert_eq!(cb.sv[0].raw(StatKey::BaseDmg), fx(0.60));
    assert_eq!(cb.sv[1].raw(StatKey::BaseDmg), fx(0.60));
}

#[test]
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

// ---------------------------------------------------------------------------------------------------------------
// T13c: partial uptimes on the composition rows; no orphan condition from a dropped term
// ---------------------------------------------------------------------------------------------------------------

/// The coefficient of `row` that reads one switch: (coef, on, period).
fn switch_on(c: &CompiledScenario, f: &SparseContrib, row: &str) -> Option<(f64, f64, f64)> {
    let k = f.coeffs.iter().find(|k| k.slot == slot(row))?;
    let [StateVar::Switch(id)] = k.vars[..] else {
        panic!("{row}: {:?}", k.vars)
    };
    assert!(f.conditions.contains(&id));
    match c.conditions[usize::from(id)].kind {
        CondKind::Switch { on, period } => Some((k.coef, on, period)),
        ref x => panic!("{row}: {x:?}"),
    }
}

#[test]
fn compile_partial_uptime_on_composition_rows_is_a_switch() {
    // 04 §4.3 "User uptime outside `simulated`" (second item), 01 E-1.14, 08 §5.10 (T13c): a contribution to the
    // composition (a P_t entry `phys.*`, a non-combining element) with 0 < u_e < 1 is the on/off mixture, never the
    // point value u_e·v: for a class (u) buff's own uptime in every T-02 mode, for a class (c) mod under `simulated`
    // only (all_max: on at v; none: off). A linear bucket (`base_dmg`) keeps the constant u_e·v.
    let on_kill = r#""when": {"trigger": "on_kill"}, "uptime": {"on": 5.0, "period": 20.0}"#;
    let mut b = mini();
    item_mut(&mut b, "buff/mecha_empowered").effects = vec![
        eff(&format!(
            r#"{{"stat": "phys.IMP", "value": 0.5, {on_kill}}}"#
        )),
        eff(&format!(r#"{{"element": "RAD", "value": 0.6, {on_kill}}}"#)),
        eff(&format!(
            r#"{{"stat": "base_dmg", "value": 0.4, {on_kill}}}"#
        )),
    ];
    item_mut(&mut b, "Rifle/WeaponDamageAmountMod").effects = vec![eff(&format!(
        r#"{{"stat": "phys.IMP", "value": 0.5, {on_kill}}}"#
    ))];
    let buff_id = id(&b, "buff/mecha_empowered");
    let p = pick_mod(&b, "Rifle/WeaponDamageAmountMod", None);
    let w = weapon(&b, BRATON).clone();
    let mut bd = build(&w);
    put(&mut bd, 0, p_item(&p), 0);
    for mode in MODES {
        let mut s = scenario(&b, enemy_suffix(&b), mode);
        buff(&mut s, buff_id, None, Caster::SelfCast);
        let c = cs(&b, &bd, &s);
        // Class (u): a switch in every mode, the same cycle on both rows.
        let f = &c.fixed[0];
        assert_eq!(
            switch_on(&c, f, "phys.IMP"),
            Some((0.5, 5.0, 20.0)),
            "{mode:?}"
        );
        assert_eq!(
            switch_on(&c, f, "elem_nc.RAD"),
            Some((0.6, 5.0, 20.0)),
            "{mode:?}"
        );
        assert_eq!(entry(f, "phys.IMP"), 0, "{mode:?}: no point value");
        assert_eq!(entry(f, "base_dmg"), fx(0.4 * 0.25), "{mode:?}: linear");
        // Class (c): a switch under simulated, the mode's point mass otherwise.
        let m = &compiled(&b, &c, &p).per_attack[0];
        match mode {
            ConditionMode::Simulated => {
                assert_eq!(switch_on(&c, m, "phys.IMP"), Some((0.5, 5.0, 20.0)));
                assert_eq!(entry(m, "phys.IMP"), 0);
            }
            ConditionMode::AllMax => {
                assert!(m.coeffs.is_empty() && m.conditions.is_empty());
                assert_eq!(entry(m, "phys.IMP"), fx(0.5));
            }
            ConditionMode::None => {
                assert!(m.coeffs.is_empty() && m.entries.is_empty() && m.conditions.is_empty());
            }
        }
    }
}

#[test]
fn compile_user_uptime_on_a_buffs_aiming_condition_follows_t02() {
    // 04 §4.3 "User uptime outside `simulated`" (first item) and 08 E-8.9 step 4c (T13c review): "while aiming" is a
    // T-02-governed uptime also on a class (u) buff, so the user's uptime 0.5 on it is read under `simulated` only
    // (all_max: on at v; none: off); the uptime of the buff itself (an external trigger) is read in every mode.
    let mut b = mini();
    let it = item_mut(&mut b, "buff/mecha_empowered");
    it.effects = vec![
        eff(
            r#"{"id": "aim", "stat": "base_dmg", "value": 0.4, "when": {"trigger": "while_aiming"}}"#,
        ),
        eff(r#"{"id": "own", "stat": "sc_rel", "value": 0.6, "when": {"trigger": "on_kill"}}"#),
    ];
    let unique = it.unique_name.clone();
    let buff_id = it.id;
    let w = weapon(&b, BRATON).clone();
    for (mode, aim, own) in [
        (ConditionMode::AllMax, 0.4, 0.3),
        (ConditionMode::None, 0.0, 0.3),
        (ConditionMode::Simulated, 0.2, 0.3),
    ] {
        let mut s = scenario(&b, enemy_suffix(&b), mode);
        buff(&mut s, buff_id, None, Caster::SelfCast);
        for id in ["aim", "own"] {
            s.conditions.overrides.insert(
                EffectKey::of(&unique, id),
                CondOverride::Uptime {
                    u: 0.5,
                    stacks: None,
                },
            );
        }
        let c = cs(&b, &build(&w), &s);
        let f = &c.fixed[0];
        assert_eq!(entry(f, "base_dmg"), fx(aim), "{mode:?}");
        assert_eq!(entry(f, "sc_rel"), fx(own), "{mode:?}");
        assert!(f.coeffs.is_empty() && f.conditions.is_empty(), "{mode:?}");
    }
}

#[test]
fn compile_finish_leaves_no_orphan_condition() {
    // T13b's note on `lower::finish` (T13c): a coefficient or static term whose second variable names a condition
    // outside the L0 allocation is dropped and reported; the condition id its first variable resolved must not stay
    // in `SparseContrib.conditions` (the build's condition list, MAX_COND_VARS).
    use crate::compile::conditions::CompiledCondition;
    use crate::compile::lower::{Raw, RawCoeff, RawStatic, RawVar, SlotRef, Tables, finish};
    use crate::compile::scenario::MechSlotTable;
    use crate::stats::EffectRef;
    let cond = |key: &str| CompiledCondition {
        source: EffectRef {
            item: ItemId(0),
            effect: 0,
        },
        key: EffectKey(key.into()),
        class: wfd_model::ClassSet::C,
        kind: CondKind::Switch {
            on: 1.0,
            period: 2.0,
        },
    };
    let known = cond("a#e0");
    let unknown = cond("b#e0");
    let vars: SmallVec<[RawVar; 2]> = SmallVec::from_vec(vec![
        RawVar::Switch(Box::new(known.clone())),
        RawVar::Switch(Box::new(unknown)),
    ]);
    let row = SlotRef::Fixed(slot("base_dmg"));
    let raw = Raw {
        coeffs: vec![RawCoeff {
            slot: row.clone(),
            coef: 1.0,
            vars: vars.clone(),
        }],
        statics: vec![RawStatic {
            slot: row,
            per: wfd_model::Per::Strength,
            more: SmallVec::new(),
            value: 1.0,
            vars,
            source: EffectRef {
                item: ItemId(0),
                effect: 0,
            },
        }],
        keys: SmallVec::from_elem(EffectKey("a#e0".into()), 1),
        ..Raw::default()
    };
    let table = [known];
    let mech = MechSlotTable::default();
    let (out, missing) = finish(
        &raw,
        Tables {
            conditions: &table,
            mech: &mech,
        },
    );
    assert!(out.coeffs.is_empty() && out.statics.is_empty());
    assert!(out.conditions.is_empty(), "orphan: {:?}", out.conditions);
    assert_eq!(missing.len(), 2);
    // With both conditions in the table the terms stay and name both ids.
    let raw2 = Raw {
        coeffs: raw.coeffs.clone(),
        ..Raw::default()
    };
    let RawVar::Switch(u) = &raw.coeffs[0].vars[1] else {
        unreachable!()
    };
    let table = [table[0].clone(), (**u).clone()];
    let (out, missing) = finish(
        &raw2,
        Tables {
            conditions: &table,
            mech: &mech,
        },
    );
    assert!(missing.is_empty());
    assert_eq!(out.conditions.as_slice(), &[0, 1]);
    assert_eq!(out.coeffs.len(), 1);
}
