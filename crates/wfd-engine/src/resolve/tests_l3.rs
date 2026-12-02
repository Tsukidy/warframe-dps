//! Unit tests of the L3 rules of `resolve::point` and `assemble` that the scenario vectors cannot reach before T17's
//! probe (CONTRACTS.md "T13 · review fixes"): the TV-02-05 caller rules of 02 E-2.10 and the spot rows, the T-32 spot
//! parameters, T-04 on an `adding` row with ρ_co ≠ 1, the gate fold of engine.md §7.4, the T-08 stealth bonus
//! (TV-04-12), the G_F falloff terms (TV-06-33, TV-07-22), the Exalted Blade wave arithmetic (TV-07-22), the Blood
//! Rush check of TV-07-02, kitgun assembly on the TV-06-16 parts, the T-38 zoom child (TV-06-32), the TV-02-16
//! inputs and the compat register rows D-007 and D-211.

// Exact comparisons are intended where the values are exact in binary (grid values, copies, products of small
// integers).
#![allow(clippy::float_cmp)]

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, AttackRoles, BuffPick, CoBehaviour, CoSpec, CompatFlags, ConditionMode, DamageType,
    HitLocation, ParamKey, ParamValue, StableKey, StatKey,
};

use crate::compile::conditions::{CompiledCondition, CondKind, StackCond};
use crate::compile::testkit::{build, cs, mini, scenario, weapon};
use crate::enemy::{PartFlags, ScaledPart};
use crate::resolve::crit::{crit_chance, crit_factor, crit_multiplier_terms};
use crate::resolve::point::{
    PartInputs, SpotTerm, a_buckets, fold_gates, part_factors, split_gates, stealth_sdb,
};
use crate::resolve::scalar::{base_scalar, base_scalar_resolved};
use crate::resolve::tests::{game_data, input, resolve_input};
use crate::resolve::{ABuckets, BaseVector, GateAssign, MAX_SPLIT_GATES, ResolvedAttack};
use crate::state::StateVar;
use crate::stats::{Coeff, EffectRef, StatVec};
use crate::{Engine, StageCtx};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

fn rules() -> wfd_model::Rules {
    crate::test_support::mini_rules()
}

/// A scaled part.
fn part(p: f64, h: f64, wp: bool, head: bool) -> ScaledPart {
    ScaledPart {
        multiplier: p,
        headcrit: h,
        tier_add: 0,
        weak_point: wp,
        headshot: head,
        non_body: false,
        crit_disabled: false,
        part_dr: 0.0,
    }
}

const BODY: ScaledPart = ScaledPart {
    multiplier: 1.0,
    headcrit: 1.0,
    tier_add: 0,
    weak_point: false,
    headshot: false,
    non_body: false,
    crit_disabled: false,
    part_dr: 0.0,
};

/// The ST-6 inputs of a direct hit on `hit` (T-03 part) with the body part as the radial part, no build terms.
fn inputs<'a>(parts: &'a [ScaledPart], flags: &'a [PartFlags]) -> PartInputs<'a> {
    PartInputs {
        parts,
        flags,
        t03_body: false,
        is_object: false,
        torso_only: false,
        one_x: false,
        radial_part: 1,
        m_hsu: 1.0,
        wp: 0.0,
        hs: 0.0,
        bp: 0.0,
        spots: &[],
    }
}

const FLAGS: [PartFlags; 2] = [
    PartFlags {
        no_armor: false,
        no_faction_mod: false,
        status_ok: true,
        wp_bonus_ok: true,
    },
    PartFlags {
        no_armor: false,
        no_faction_mod: false,
        status_ok: true,
        wp_bonus_ok: true,
    },
];

fn sonar(s: f64) -> SpotTerm {
    SpotTerm {
        s,
        torso: false,
        nodes: 1.0,
    }
}

/// TV-02-05, the caller rules of 02 E-2.10 (the scenario rows of the twin): 1×-headshot weapon head 1.3 (h = 1),
/// Cernos Prime head 5.85, Meticulous Aim body 0.55, 1×-headshot attack on a non-head weak point 1 (0.55 with ΣBP
/// 0.45) and on a Sonar limb 5, Symbilyst body 0.55 and its `non_body` shield 1, the Efervon `non_body` weak point 1,
/// radial with Meticulous Aim 0.55, the Zymos Headshot Explosion on its parent's head (Part 3, × c_1 13.784615993499756,
/// EV at CC 0.05 3.5392307996749874), the Juggernaut maw (part(maw) P 10, h 4: 80.01954078674316) and the Acuity head
/// hit factor 72.61773326396943.
#[test]
fn tv_02_05_caller_rules() {
    let rules = rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    let head = part(3.0, 2.0, true, true);
    // 1×-headshot weapon, head: P 3, ΣWP 3.5, ΣHS 0.3 → 1.3, h = 1.
    let parts = [head, BODY];
    let r = part_factors(
        &ctx,
        &PartInputs {
            one_x: true,
            wp: 3.5,
            hs: 0.3,
            ..inputs(&parts, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 1.3, 1e-12) && r.direct.h == 1.0);
    // Cernos Prime head: P 3, ΣHS 0.3, M_hsu 1.5 → 5.85.
    let r = part_factors(
        &ctx,
        &PartInputs {
            hs: 0.3,
            m_hsu: 1.5,
            ..inputs(&parts, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 5.85, 1e-12));
    // Meticulous Aim body (T-03 body): P 1, ΣBP 0.45 → 0.55; radial with Meticulous Aim 0.55.
    let body = [BODY, BODY];
    let r = part_factors(
        &ctx,
        &PartInputs {
            t03_body: true,
            bp: 0.45,
            ..inputs(&body, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 0.55, 1e-12) && close(r.radial.factor, 0.55, 1e-12));
    // 1×-headshot attack on a non-head weak point: P 3, ΣWP 3.5 → 1 (with ΣBP 0.45: 0.55).
    let wp_part = [part(3.0, 1.0, true, false), BODY];
    for (bp, want) in [(0.0, 1.0), (0.45, 0.55)] {
        let r = part_factors(
            &ctx,
            &PartInputs {
                one_x: true,
                wp: 3.5,
                bp,
                ..inputs(&wp_part, &FLAGS)
            },
        );
        assert!(close(r.direct.factor, want, 1e-12), "{bp}");
    }
    // 1×-headshot attack on a Sonar limb (T-03 part(limb), L = hit_part): P 1, ΣWP 3.5, s_son 5 → 5.
    let limb = [BODY, BODY];
    let r = part_factors(
        &ctx,
        &PartInputs {
            one_x: true,
            wp: 3.5,
            spots: &[sonar(5.0)],
            ..inputs(&limb, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 5.0, 1e-12) && r.direct.weak_point);
    // Symbilyst: the body hit with Meticulous Aim 0.55, its `non_body` shield part 1 (EC-02-90).
    let mut shield = BODY;
    shield.non_body = true;
    let r = part_factors(
        &ctx,
        &PartInputs {
            bp: 0.45,
            ..inputs(&[shield, BODY], &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 1.0, 1e-12) && !r.direct.headshot);
    // Efervon Tank growth: `non_body` weak point P 1, `wp_bonus_ok = false`, ΣWP 3.5, ΣBP 0.45 → 1, still a weak point.
    let mut growth = part(1.0, 1.0, true, false);
    growth.non_body = true;
    let mut fl = FLAGS;
    fl[0].wp_bonus_ok = false;
    let r = part_factors(
        &ctx,
        &PartInputs {
            wp: 3.5,
            bp: 0.45,
            ..inputs(&[growth, BODY], &fl)
        },
    );
    assert!(close(r.direct.factor, 1.0, 1e-12) && r.direct.weak_point);
    // A non-head weak point with `wp_bonus_ok = false` (illustrative P 1.5): 1.5; with it true: 5.0.
    let wp15 = [part(1.5, 1.0, true, false), BODY];
    let r = part_factors(
        &ctx,
        &PartInputs {
            wp: 3.5,
            ..inputs(&wp15, &fl)
        },
    );
    assert!(close(r.direct.factor, 1.5, 1e-12));
    let r = part_factors(
        &ctx,
        &PartInputs {
            wp: 3.5,
            ..inputs(&wp15, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 5.0, 1e-12));
    // Zymos Headshot Explosion (`radial_parent_part`, T-03 head): the radial instance on the parent's head, P 3, h 2,
    // ΣHS 0.3 not applied; CDM0 2.3 (Q 2.297435998916626), k = 1 → 13.784615993499756; EV at CC 0.05.
    let r = part_factors(
        &ctx,
        &PartInputs {
            hs: 0.3,
            radial_part: 0,
            ..inputs(&parts, &FLAGS)
        },
    );
    assert!(close(r.radial.factor, 3.0, 1e-12) && r.radial.h == 2.0 && !r.radial.headshot);
    let cdm = crit_multiplier_terms(2.3, &[], 0.0, 0.0, 0.0, 1.0).cdm;
    assert_eq!(cdm, 2.297435998916626);
    let c1 = crit_factor(1, cdm, r.radial.h, 0.0);
    assert!(close(r.radial.factor * c1, 13.784615993499756, 1e-12));
    let ev = 0.95 * crit_factor(0, cdm, r.radial.h, 0.0) + 0.05 * c1;
    assert!(close(r.radial.factor * ev, 3.5392307996749874, 1e-12));
    // The unflagged radial instance is on the body: 1 × 2.297435998916626.
    let r = part_factors(&ctx, &inputs(&parts, &FLAGS));
    assert!(close(
        r.radial.factor * crit_factor(1, cdm, r.radial.h, 0.0),
        cdm,
        1e-12
    ));
    // Juggernaut maw (T-03 part(maw): P 10, h 4, a weak point), CDM0 2.0 quantized, no mods, k = 1 → 80.01954078674316.
    let maw = [part(10.0, 4.0, true, false), BODY];
    let r = part_factors(&ctx, &inputs(&maw, &FLAGS));
    let cdm = crit_multiplier_terms(2.0, &[], 0.0, 0.0, 0.0, 1.0).cdm;
    assert!(close(
        r.direct.factor * crit_factor(1, cdm, r.direct.h, 0.0),
        80.01954078674316,
        1e-12
    ));
    // Acuity head: Part 8.25 (P 3, ΣWP 3.5, k_wp 1.5), CDM 4.401074743270875, h 2 → 72.61773326396943.
    let r = part_factors(
        &ctx,
        &PartInputs {
            wp: 3.5,
            ..inputs(&parts, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 8.25, 1e-12));
    let cdm = crit_multiplier_terms(2.0, &[], 0.0, 1.2, 0.0, 1.0).cdm;
    assert!(close(
        r.direct.factor * crit_factor(1, cdm, r.direct.h, 0.0),
        72.61773326396943,
        1e-12
    ));
    // Sonar and Detect Vulnerability on one 1× limb (s 5 × 2.75): 72.1875; Sonar with 2 nodes: 131.25.
    for (spots, want) in [
        (vec![sonar(5.0), sonar(2.75)], 72.1875),
        (
            vec![SpotTerm {
                s: 5.0,
                torso: false,
                nodes: 2.0,
            }],
            131.25,
        ),
    ] {
        let r = part_factors(
            &ctx,
            &PartInputs {
                wp: 4.25,
                spots: &spots,
                ..inputs(&limb, &FLAGS)
            },
        );
        assert!(close(r.direct.factor, want, 1e-12), "{want}");
    }
}

/// 02 E-2.10 spot_σ by T-03, L_σ and `torso_only` (the radial-spot rule, OQ-224): radial with a Sonar spot at T-03
/// body and L = hit_part is 5 (TV-02-05 "radial with a torso Sonar spot"); a `torso_only` attack with T-03 head takes
/// a `hit_part` spot on neither its body hit nor its radial instances (the spot sits on the head), and a `torso`
/// spot on both.
#[test]
fn e_2_10_spot_rows_follow_t03() {
    let rules = rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    // T-03 body (the default), L = hit_part: the body hit is a weak spot (Part_A = 1 + ΣWP, ΣWP 0 here) and the
    // radial instance takes M_son: 5 and 5.
    let body = [BODY, BODY];
    let r = part_factors(
        &ctx,
        &PartInputs {
            t03_body: true,
            spots: &[sonar(5.0)],
            ..inputs(&body, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 5.0, 1e-12) && r.direct.weak_point);
    assert!(close(r.radial.factor, 5.0, 1e-12) && !r.radial.weak_point);
    // T-03 head, L = hit_part, an ordinary attack: the head hit takes the spot, the radial instance does not.
    let head = [part(3.0, 2.0, true, true), BODY];
    let r = part_factors(
        &ctx,
        &PartInputs {
            spots: &[sonar(5.0)],
            ..inputs(&head, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 15.0, 1e-12) && r.direct.h == 2.0);
    assert!(close(r.radial.factor, 1.0, 1e-12));
    // T-03 head, a `torso_only` attack: its direct hit is on the body, which is not the T-03 part, so a hit_part spot
    // reaches neither the body hit (no weak point, no M_son) nor the radial instance.
    let r = part_factors(
        &ctx,
        &PartInputs {
            torso_only: true,
            wp: 3.5,
            spots: &[sonar(5.0)],
            ..inputs(&head, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 1.0, 1e-12) && !r.direct.weak_point);
    assert!(close(r.radial.factor, 1.0, 1e-12));
    // A torso spot (L = torso) reaches the torso-only body hit and the radial instance, at T-03 head as at body.
    let torso = [SpotTerm {
        s: 5.0,
        torso: true,
        nodes: 1.0,
    }];
    let r = part_factors(
        &ctx,
        &PartInputs {
            torso_only: true,
            spots: &torso,
            ..inputs(&head, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 5.0, 1e-12) && r.direct.weak_point);
    assert!(close(r.radial.factor, 5.0, 1e-12));
    // ... and not an ordinary head hit at T-03 head (the head is not the body part).
    let r = part_factors(
        &ctx,
        &PartInputs {
            spots: &torso,
            ..inputs(&head, &FLAGS)
        },
    );
    assert!(close(r.direct.factor, 3.0, 1e-12));
    assert!(close(r.radial.factor, 5.0, 1e-12));
}

/// D-211 (compat): every headshot part takes the inspiration's P 3, h 2; the row is touched on headshot parts in both
/// profiles.
#[test]
fn d211_compat_head_multiplier() {
    let rules = rules();
    let murmur_head = [part(1.5, 1.5, true, true), BODY];
    let game = StageCtx::new(&rules, CompatFlags::empty());
    let r = part_factors(&game, &inputs(&murmur_head, &FLAGS));
    assert_eq!((r.direct.factor, r.direct.h), (1.5, 1.5));
    let compat = StageCtx::new(&rules, CompatFlags::D211_HEAD_MULTIPLIER_PER_ENEMY);
    let r = part_factors(&compat, &inputs(&murmur_head, &FLAGS));
    assert_eq!((r.direct.factor, r.direct.h), (3.0, 2.0));
}

/// T-32 through L0 and L3: the fixture's Sonar buff with `spot_location = torso` and `spot_nodes = 2` reaches
/// `CompiledScenario.spots`, and M_son = s_son² lands on the T-03 body hit and the radial instance; at T-03 head the
/// torso spot leaves the head hit alone; at T-03 head with `hit_part` it is on the head hit only.
#[test]
fn t32_spot_params_reach_l3() {
    let gd = game_data();
    let sonar_key = StableKey(3612);
    for (loc, nodes, t03, direct, radial) in [
        ("torso", 2.0, HitLocation::Body, 25.0, 25.0),
        ("torso", 2.0, HitLocation::Head, 1.0, 25.0),
        ("hit_part", 1.0, HitLocation::Head, 5.0, 1.0),
        ("hit_part", 1.0, HitLocation::Body, 5.0, 5.0),
    ] {
        let mut inp = input("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json");
        inp.scenario.toggles.hit_location = t03.clone();
        let mut params = std::collections::BTreeMap::new();
        params.insert(
            ParamKey::new("spot_location"),
            ParamValue::Choice(loc.into()),
        );
        params.insert(ParamKey::new("spot_nodes"), ParamValue::Num(nodes));
        inp.scenario.buffs.push(BuffPick {
            buff: sonar_key,
            params,
            caster: None,
        });
        let (r, _) = gd.resolve(&inp).expect("the scenario resolves");
        let e = Engine::new(gd.bundle());
        let c = e
            .compile_scenario(&r.build, &r.scenario, None)
            .expect("L0 compiles");
        assert_eq!(c.spots.len(), 1, "{loc}");
        assert_eq!(c.spots[0].torso, loc == "torso");
        assert_eq!(c.spots[0].nodes, nodes);
        let cb = e.compile_build(&c, &r.build).expect("L2 compiles");
        let ra = e.resolve(&c, &cb, cb.attacks[0]);
        // The Lancer head is P 3 (Grineer); the body P 1.
        let p_direct = if t03 == HitLocation::Head { 3.0 } else { 1.0 };
        assert!(
            close(ra.part.direct.factor, p_direct * direct, 1e-12),
            "{loc} {t03:?}: {}",
            ra.part.direct.factor
        );
        assert!(
            close(ra.part.radial.factor, radial, 1e-12),
            "{loc} {t03:?}: radial {}",
            ra.part.radial.factor
        );
    }
}

/// The resolved attack of `attack` for the testkit scenario of `w` with toggles `tg` (no mods).
fn resolve_kit(
    b: &wfd_model::Bundle,
    w: &wfd_model::Weapon,
    tg: impl Fn(&mut wfd_model::Toggles),
    attack: AttackIdx,
) -> ResolvedAttack {
    let enemy = b.enemies[0].unique_name.as_str().to_owned();
    let mut s = scenario(b, &enemy, ConditionMode::AllMax);
    tg(&mut s.toggles);
    let bd = build(w);
    let c = cs(b, &bd, &s);
    let cb = crate::compile::build::compile_build(b, &c, &bd).expect("L2 compiles");
    Engine::new(b).resolve(&c, &cb, attack)
}

fn base_of(ra: &ResolvedAttack) -> BaseVector {
    BaseVector {
        b: ra.base,
        total: ra.base_total,
        b_ref: ra.base_ref,
        x: [0.0; wfd_model::N_DT],
    }
}

/// 00 §6.1 T-04 on an `adding` row with ρ_co ≠ 1 (the fixture bow's charged shot, ρ_co 0.5, 04 §2.7): `multiplying`
/// with ρ_co = 1, so Y = Y0·(1 + C)·G_F, not Y0·(1 + 0.5·C)·G_F; T-04 off: Y = Y0 + 0.5·B_ref·C.
#[test]
fn t04_adding_uses_multiplying_with_rho_1() {
    let b = mini();
    let w = weapon(&b, "HuntingBow").clone();
    let charged = AttackIdx(1);
    assert_eq!(w.attacks[1].co.behaviour, CoBehaviour::Adding);
    assert_eq!(w.attacks[1].co.ratio, 0.5);
    let ctx = StageCtx::new(&b.rules, CompatFlags::empty());
    let c = 1.6;
    let off = resolve_kit(&b, &w, |_| {}, charged);
    assert_eq!((off.co.behaviour, off.co.rho), (CoBehaviour::Adding, 0.5));
    let y0 = off.base_total;
    let y = base_scalar_resolved(&ctx, &base_of(&off), a_buckets(&off), off.g_f, &off.co);
    assert!(close(y.at(c), y0 + 0.5 * off.base_ref * c, 1e-12));
    let on = resolve_kit(&b, &w, |t| t.co_multiplicative = true, charged);
    assert_eq!(
        (on.co.behaviour, on.co.rho, on.co.b_co),
        (CoBehaviour::Multiplying, 1.0, on.base_ref)
    );
    let y = base_scalar_resolved(&ctx, &base_of(&on), a_buckets(&on), on.g_f, &on.co);
    assert!(
        close(y.at(c), y0 * (1.0 + c) * on.g_f, 1e-12),
        "{}",
        y.at(c)
    );
}

fn cond(kind: CondKind) -> CompiledCondition {
    CompiledCondition {
        source: EffectRef {
            item: wfd_model::ItemId(0),
            effect: 0,
        },
        key: wfd_model::EffectKey::new("test#c"),
        class: wfd_model::ClassSet::C,
        kind,
    }
}

fn coeff(slot: StatKey, coef: f64, vars: &[StateVar]) -> Coeff {
    Coeff {
        slot: slot.index() as u16,
        coef,
        vars: SmallVec::from_slice(vars),
    }
}

/// engine.md §7.4: the gate fold. `Fixed(bits)` folds a split gate's terms on (a switch at 1) or leaves them out;
/// `Mean` folds a switch at u_e = on/period and leaves a stack gate (mean unknown at L3) out; a `cc_set` term folds
/// only when its gate is fixed on. With five gates the fifth is beyond the split limit: `linearized`, and folded at
/// its mean under every `Fixed` assignment.
#[test]
fn gate_fold_fixed_mean_and_split_limit() {
    let sla = StatKey::Phys(wfd_model::Ips::SLA);
    let switch = |on: f64, period: f64| cond(CondKind::Switch { on, period });
    let stack = cond(CondKind::Stacks(Box::new(StackCond {
        gain: wfd_model::Cond::Always,
        active: wfd_model::Cond::Always,
        stacks: None,
    })));
    let conds = vec![switch(2.0, 8.0), stack, switch(1.0, 2.0)];
    let coeffs = vec![
        coeff(sla, 0.4, &[StateVar::Switch(0)]),
        coeff(sla, 0.2, &[StateVar::CondStacks(1)]),
        coeff(StatKey::CcSet, 0.9, &[StateVar::Switch(2)]),
        // A linear row: never folded at L3.
        coeff(StatKey::BaseDmg, 1.0, &[StateVar::Switch(0)]),
    ];
    let g = split_gates(&conds, &coeffs, &[]);
    assert_eq!(
        (&g.ids[..usize::from(g.len)], g.linearized),
        (&[0u16, 1, 2][..], false)
    );
    let fold = |a: GateAssign| {
        let mut sv = StatVec::ZERO.to_f64();
        fold_gates(&conds, &coeffs, &g, a, &mut sv);
        (
            sv.get(sla),
            sv.get(StatKey::CcSet),
            sv.get(StatKey::BaseDmg),
        )
    };
    assert_eq!(fold(GateAssign::Fixed(0b000)), (0.0, 0.0, 0.0));
    assert_eq!(fold(GateAssign::Fixed(0b001)), (0.4, 0.0, 0.0));
    assert_eq!(
        fold(GateAssign::Fixed(0b011)),
        (0.6000000000000001, 0.0, 0.0)
    );
    assert_eq!(fold(GateAssign::Fixed(0b100)), (0.0, 0.9, 0.0));
    // Mean: the switch at u_e = 2/8 (0.4 × 0.25 = 0.1); the stack gate out; no override from a mean.
    assert_eq!(fold(GateAssign::Mean), (0.1, 0.0, 0.0));
    // Five switch gates: four are split, the fifth (id 4, u_e 0.5) is linearized at its mean.
    let conds: Vec<CompiledCondition> = (0..5).map(|_| switch(1.0, 2.0)).collect();
    let coeffs: Vec<Coeff> = (0..5u16)
        .map(|i| coeff(sla, 0.1 * f64::from(i + 1), &[StateVar::Switch(i)]))
        .collect();
    let g = split_gates(&conds, &coeffs, &[]);
    assert_eq!(usize::from(g.len), MAX_SPLIT_GATES);
    assert!(g.linearized);
    let mut sv = StatVec::ZERO.to_f64();
    fold_gates(&conds, &coeffs, &g, GateAssign::Fixed(0b0001), &mut sv);
    // Gate 0 on (0.1), gates 1-3 off, gate 4 at its mean 0.5 × 0.5.
    assert!(close(sv.get(sla), 0.1 + 0.25, 1e-15), "{}", sv.get(sla));
}

/// 04 E-4.16 / 00 §2.4 `stealth_bonus` (TV-04-12): on a maximum-rank-30 weapon at CDM 3, h 1: rank 30 SDB 7 (c_0 8,
/// c_1 10, c_2 12), rank 15 SDB 4 (c_0 5, c_1 7), rank 0 SDB 1 (c_0 2); the rank-40 form `1 + 0.15·rank` (OQ-407,
/// adopted by 00 §2.4 and T-08 for weapons with maximum rank 40): rank 30 → 5.5, rank 20 → 4, rank 40 → 7.
#[test]
fn tv_04_12_stealth_bonus_by_maximum_rank() {
    let sdb = stealth_sdb(30, 30);
    assert_eq!(sdb, 7.0);
    let c: Vec<f64> = (0..3).map(|k| crit_factor(k, 3.0, 1.0, sdb)).collect();
    assert_eq!(c, vec![8.0, 10.0, 12.0]);
    let sdb = stealth_sdb(30, 15);
    assert!(close(sdb, 4.0, 1e-15));
    assert!(close(crit_factor(0, 3.0, 1.0, sdb), 5.0, 1e-15));
    assert!(close(crit_factor(1, 3.0, 1.0, sdb), 7.0, 1e-15));
    assert_eq!(stealth_sdb(30, 0), 1.0);
    assert_eq!(crit_factor(0, 3.0, 1.0, stealth_sdb(30, 0)), 2.0);
    assert!(close(stealth_sdb(40, 30), 5.5, 1e-15));
    assert!(close(stealth_sdb(30, 20), 5.0, 1e-15));
    assert!(close(stealth_sdb(40, 20), 4.0, 1e-15));
    assert!(close(stealth_sdb(40, 40), 7.0, 1e-15));
}

/// TV-06-33 "Rubico at 500 m": L3 puts the falloff of 06 E-6.20 into G_F at the T-27 distance (400-600 m to 50 %:
/// Φ = 0.75); at 0 m G_F carries no falloff.
#[test]
fn tv_06_33_rubico_falloff_in_g_f() {
    let gd = game_data();
    let at = |d: f64| {
        let mut inp =
            input("crates/wfd-engine/tests/spec_vectors/scenarios/rubico_d500_lancer_l100_sp.json");
        inp.scenario.toggles.distance_m = d;
        resolve_input(&gd, &inp)[0]
    };
    let far = at(500.0);
    let near = at(0.0);
    assert!(
        close(far.g_f / near.g_f, 0.75, 1e-12),
        "{} / {}",
        far.g_f,
        near.g_f
    );
}

/// TV-07-22 (07 E-7.43, 04 rows 188-189), the Exalted Blade arithmetic on T13's functions: Normal Attack IMP 37.5,
/// PUN 37.5, SLA 175 (q 5, 5, 22 /32); Neutral input 1 at 300 %: blade 117.1875, 117.1875, 515.625 (Σ 750); a light
/// wave 750 at 0 m and 375 at 35 m (Φ_w in G_F); Heavy 1 at M_h 12 with Killing Blow (A 1.2): blade 33,000, wave
/// 2,750, total 38,500 / 35,750; with CO (C 1.6): blade strike (adding, r_in 1.28) 2,286, light wave (adding, ρ_co 2)
/// 3,150 / 2,775, heavy wave (multiplying) 7,150 / 3,575, heavy blade 57,000, heavy total 71,300.
#[test]
fn tv_07_22_exalted_blade_waves() {
    use crate::resolve::melee::wave_falloff;
    use crate::resolve::{ComposeInputs, compose};
    let rules = rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    let mut b = [0.0; wfd_model::N_DT];
    b[DamageType::IMP.index()] = 37.5;
    b[DamageType::PUN.index()] = 37.5;
    b[DamageType::SLA.index()] = 175.0;
    let base = BaseVector {
        b,
        total: 250.0,
        b_ref: 250.0,
        x: [0.0; wfd_model::N_DT],
    };
    let sv = StatVec::ZERO.to_f64();
    let comp = compose(
        &ctx,
        &ComposeInputs::new(
            &base,
            &sv,
            &crate::ElemOutcome::default(),
            &[],
            Default::default(),
        ),
        [0.0; 3],
        false,
        wfd_model::StatusSet::empty(),
    );
    assert_eq!(
        DamageType::IPS.map(|t| comp.ratio_q[t.index()] * 32.0),
        [5.0, 5.0, 22.0]
    );
    let co = |behaviour, ratio| CoSpec {
        behaviour,
        ratio,
        ..CoSpec::default()
    };
    let none = co(CoBehaviour::None, 1.0);
    let y = |a: f64, g_f: f64, spec: &CoSpec, c: f64| {
        base_scalar(&ctx, &base, ABuckets { a, a_w: 0.0 }, g_f, spec).at(c)
    };
    // Neutral input 1: the 300 % blade strike per type and the wave by distance.
    let blade = 3.0 * y(0.0, 1.0, &none, 0.0);
    let per_type: Vec<f64> = DamageType::IPS
        .iter()
        .map(|t| comp.ratio_q[t.index()] * blade)
        .collect();
    assert_eq!(per_type, vec![117.1875, 117.1875, 515.625]);
    assert_eq!(blade, 750.0);
    assert_eq!(3.0 * y(0.0, wave_falloff(0.0), &none, 0.0), 750.0);
    assert!(close(
        3.0 * y(0.0, wave_falloff(35.0), &none, 0.0),
        375.0,
        1e-12
    ));
    // Heavy 1 (H 5) at M_h 12 with Killing Blow (A 1.2): the blade strike × M_h, the waves without.
    let heavy_blade = 5.0 * y(1.2, 1.0, &none, 0.0) * 12.0;
    let heavy_wave = |d: f64| 5.0 * y(1.2, wave_falloff(d), &none, 0.0);
    assert!(close(heavy_blade, 33_000.0, 1e-12));
    assert!(close(heavy_wave(0.0), 2_750.0, 1e-12));
    assert!(close(heavy_blade + 2.0 * heavy_wave(0.0), 38_500.0, 1e-12));
    assert!(close(heavy_blade + 2.0 * heavy_wave(35.0), 35_750.0, 1e-12));
    // CO per wave id, C = 1.6. Blade strike: D6 adding with r_in 1.28 (the stance's Neutral cell; 04 E-4.6).
    let adding = co(CoBehaviour::Adding, 1.0);
    let sy = base_scalar(&ctx, &base, ABuckets::default(), 1.0, &adding);
    assert!(close(
        3.0 * (sy.y_const + 1.28 * sy.y_per_c * 1.6),
        2_286.0,
        1e-12
    ));
    // Light wave: adding, ρ_co 2 on B_ref,j = 750 (the strike's), r_in 1; Φ_w in G_F, omitted by the CO term.
    let wave = co(CoBehaviour::Adding, 2.0);
    for (d, want) in [(0.0, 3_150.0), (35.0, 2_775.0)] {
        let w = base_scalar(&ctx, &base, ABuckets::default(), wave_falloff(d), &wave);
        assert!(
            close(3.0 * w.at(1.6), want, 1e-12),
            "{d}: {}",
            3.0 * w.at(1.6)
        );
    }
    // Heavy wave: multiplying, with Killing Blow: 1,250 × 2.2 × 2.6.
    let mult = co(CoBehaviour::Multiplying, 1.0);
    for (d, want) in [(0.0, 7_150.0), (35.0, 3_575.0)] {
        assert!(close(
            5.0 * y(1.2, wave_falloff(d), &mult, 1.6),
            want,
            1e-12
        ));
    }
    // Heavy 1 at M_h 12 with CO: the blade strike (D6, Heavy column blank: r_in 1) (2,750 + 2,000) × 12 = 57,000; the
    // heavy total at 0 m 57,000 + 2 × 7,150 = 71,300.
    let hb =
        5.0 * base_scalar(&ctx, &base, ABuckets { a: 1.2, a_w: 0.0 }, 1.0, &adding).at(1.6) * 12.0;
    assert!(close(hb, 57_000.0, 1e-12));
    assert!(close(
        hb + 2.0 * 5.0 * y(1.2, 1.0, &mult, 1.6),
        71_300.0,
        1e-12
    ));
}

/// L3 puts the Exalted Blade wave falloff Φ_w (07 E-7.43) into G_F of a wave attack (`Synthesized::LightWavesFrom`):
/// at d = 35 m G_F is 0.5 of the blade's.
#[test]
fn wave_falloff_enters_g_f_of_wave_attacks() {
    let mut b = mini();
    let wi = b
        .weapons
        .iter()
        .position(|w| w.unique_name.as_str().ends_with("PrimeNikana"))
        .expect("Nikana Prime");
    let mut wave = b.weapons[wi].attacks[0].clone();
    let n = b.weapons[wi].attacks.len();
    wave.key = wfd_model::AttackKey {
        slug: "light_waves".into(),
        idx: u8::try_from(n).expect("index"),
    };
    wave.synthesized = Some(wfd_model::Synthesized::LightWavesFrom {
        normal: AttackIdx(0),
    });
    b.weapons[wi].attacks.push(wave);
    let w = b.weapons[wi].clone();
    let d35 = |t: &mut wfd_model::Toggles| t.distance_m = 35.0;
    let blade = resolve_kit(&b, &w, d35, AttackIdx(0));
    let wave = resolve_kit(&b, &w, d35, AttackIdx(u8::try_from(n).expect("index")));
    assert!(
        close(wave.g_f, 0.5 * blade.g_f, 1e-12),
        "{} vs {}",
        wave.g_f,
        blade.g_f
    );
}

/// TV-07-02's Blood Rush check (E-2.4 with M_b): the light loop of TV-07-01 on the fixture Nikana Prime (Blind
/// Justice, FR_w 65/60) through T13's melee schedule wrapper; the strike-average crit chance of CC0 0.28 with True
/// Steel 1.20 and Blood Rush 0.40·(M_b − 1) is 1.003821 at ΣAS 0 and 1.466244 at ΣAS 1.45.
#[test]
fn tv_07_02_blood_rush_check() {
    let gd = game_data();
    let mut inp = input("data/fixtures/scenarios/nikana_prime_blind_justice_light_loop.json");
    inp.build
        .slots
        .retain(|s| s.slot == wfd_model::SlotId::Stance);
    let (r, _) = gd.resolve(&inp).expect("the scenario resolves");
    let e = Engine::new(gd.bundle());
    let c = e
        .compile_scenario(&r.build, &r.scenario, None)
        .expect("L0 compiles");
    let cb = e.compile_build(&c, &r.build).expect("L2 compiles");
    let ra0 = e.resolve(&c, &cb, cb.attacks[0]);
    let m0 = ra0.melee.expect("melee stats");
    assert!(
        close(m0.attack_speed, 65.0 / 60.0, 1e-12),
        "AS {}",
        m0.attack_speed
    );
    for (as_sum, want) in [(0.0, 1.003821), (1.45, 1.466244)] {
        let mut ra = ra0;
        if let Some(m) = ra.melee.as_mut() {
            m.as_bonus = as_sum;
            m.attack_speed = 65.0 / 60.0 * (1.0 + as_sum);
        }
        let s =
            crate::resolve::slash::melee_schedule_resolved(gd.bundle(), &c, &cb.point(), &ra, 20.0)
                .expect("the schedule");
        let lights: Vec<f64> = s
            .shots
            .iter()
            .filter_map(|x| x.melee)
            .filter(|m| m.kind == crate::schedule::MeleeKind::Light)
            .map(|m| m.m_b)
            .collect();
        assert!(!lights.is_empty());
        let cc: f64 = lights
            .iter()
            .map(|m_b| crit_chance(0.28, 0.0, 1.2 + 0.4 * (m_b - 1.0), 0.0, 0.0, 1.0))
            .sum::<f64>()
            / lights.len() as f64;
        assert!(close(cc, want, 5e-7), "ΣAS {as_sum}: {cc}");
    }
}

/// TV-06-16 kitgun assembly (06 E-6.30) on the vector's parts: the Catchmoon chamber with the Gibber grip and the
/// Arcroid loader (`M:Modular/data` KitgunSecondary Chamber.Catchmoon L9-46, Loader.Arcroid L246-253) → HEA 119,
/// IMP 41, FR0 3.17, CC0 0.24, CDM0 2.0, SC0 0.24, Mag0 9 (tier Med), R0 1.5; the Tombfinger primary chamber with
/// the Tremor grip and the Splat loader (KitgunPrimary Chamber.Tombfinger L563-589, Loader.Splat L744-751) → IMP 69,
/// RAD 47, FR0 2.13, CT0 1.4, CC0 0.38, CDM0 2.3, SC0 0.16, Mag0 23, R0 1.7. The fixture's Catchmoon chamber gets
/// the Gibber column; the other parts are built here from the module values.
#[test]
fn tv_06_16_kitgun_assembly() {
    use wfd_model::{ChamberGrip, ModularKind, ModularPart, ModularPartKind, ReloadSpec};
    let mut b = mini();
    let template_grip = b
        .modular
        .grips
        .iter()
        .find(|g| g.kind == ModularPartKind::KitgunGrip)
        .expect("a kitgun grip")
        .clone();
    let template_loader = b.modular.loaders[0].clone();
    let grip = |b: &mut wfd_model::Bundle| -> u16 {
        b.modular.grips.push(template_grip.clone());
        u16::try_from(b.modular.grips.len() - 1).expect("grip index")
    };
    let loader = |b: &mut wfd_model::Bundle, cc, cd, sc, tier: &str, reload| -> u16 {
        b.modular.loaders.push(ModularPart {
            cc,
            cd,
            sc,
            magazine_tier: Some(tier.into()),
            reload: Some(reload),
            ..template_loader.clone()
        });
        u16::try_from(b.modular.loaders.len() - 1).expect("loader index")
    };
    let dv = |pairs: &[(DamageType, f64)]| {
        let mut v = [0.0; wfd_model::N_DT];
        for (t, x) in pairs {
            v[t.index()] = *x;
        }
        v
    };
    // Secondary: Catchmoon + Gibber + Arcroid.
    let gibber = grip(&mut b);
    let arcroid = loader(&mut b, 0.03, 0.0, 0.03, "Med", 1.5);
    let wi = b
        .weapons
        .iter()
        .position(|w| {
            w.modular
                .as_ref()
                .is_some_and(|m| m.kind == ModularKind::Kitgun)
        })
        .expect("the fixture kitgun");
    let ci = usize::from(b.weapons[wi].modular.as_ref().expect("modular").base);
    b.modular.chambers[ci].by_grip.push(ChamberGrip {
        grip: gibber,
        damage: dv(&[(DamageType::HEA, 119.0), (DamageType::IMP, 41.0)]),
        fire_rate: 3.17,
        charge_time: None,
        range: Some(20.0),
    });
    let mut bd = build(&b.weapons[wi]);
    bd.variant.kitgun = Some((gibber, arcroid));
    let a = crate::assemble::assemble(&b, &bd, &wfd_model::Toggles::default()).expect("assembles");
    let atk = &a.weapon.attacks[0];
    assert_eq!(
        atk.base,
        dv(&[(DamageType::HEA, 119.0), (DamageType::IMP, 41.0)])
    );
    assert_eq!(atk.fire.rate, 3.17);
    assert!(close(atk.cc, 0.24, 1e-12) && close(atk.cd, 2.0, 1e-12) && close(atk.sc, 0.24, 1e-12));
    assert_eq!(a.weapon.magazine.as_ref().map(|m| m.size), Some(9.0));
    assert_eq!(a.weapon.reload, ReloadSpec::Standard { time: 1.5 });
    // Primary: Tombfinger + Tremor + Splat, the chamber built from the module values (the fixture has no primary
    // kitgun; the secondary record carries it).
    let tremor = grip(&mut b);
    let splat = loader(&mut b, 0.14, 0.3, -0.08, "High", 1.7);
    let mut tomb = b.modular.chambers[ci].clone();
    tomb.cc = 0.24;
    tomb.cd = 2.0;
    tomb.sc = 0.24;
    tomb.magazine_by_tier = [
        ("GigaHighest", 49.0),
        ("High", 23.0),
        ("Highest", 29.0),
        ("Low", 15.0),
        ("Lowest", 9.0),
        ("Med", 19.0),
        ("MegaHighest", 35.0),
        ("SuperHighest", 31.0),
    ]
    .into_iter()
    .map(|(k, v)| (Box::from(k), v))
    .collect();
    tomb.by_grip = vec![ChamberGrip {
        grip: tremor,
        damage: dv(&[(DamageType::IMP, 69.0), (DamageType::RAD, 47.0)]),
        fire_rate: 2.13,
        charge_time: Some(1.4),
        range: None,
    }];
    b.modular.chambers.push(tomb);
    let tci = u8::try_from(b.modular.chambers.len() - 1).expect("chamber index");
    if let Some(m) = b.weapons[wi].modular.as_mut() {
        m.base = tci.into();
    }
    let mut bd = build(&b.weapons[wi]);
    bd.variant.kitgun = Some((tremor, splat));
    let a = crate::assemble::assemble(&b, &bd, &wfd_model::Toggles::default()).expect("assembles");
    let atk = &a.weapon.attacks[0];
    assert_eq!(
        atk.base,
        dv(&[(DamageType::IMP, 69.0), (DamageType::RAD, 47.0)])
    );
    assert_eq!((atk.fire.rate, atk.fire.charge_time), (2.13, Some(1.4)));
    assert!(close(atk.cc, 0.38, 1e-12) && close(atk.cd, 2.3, 1e-12) && close(atk.sc, 0.16, 1e-12));
    assert_eq!(a.weapon.magazine.as_ref().map(|m| m.size), Some(23.0));
    assert_eq!(a.weapon.reload, ReloadSpec::Standard { time: 1.7 });
}

/// TV-06-32's zoom selection at L3 (06 §9.1, T-38) on the fixture's two-level sniper made a Komorex: FR0 5, a semi cap
/// of 8, ΣFR 1.0 (a weapon passive), the 3.5× level with a zoom source −0.75 and a `zoom_only` child it lists. Not
/// aiming: FR 10, FR_trig 8, no child; aiming at 3.5×: ΣFR 0.25, FR 6.25, FR_trig 6.25, the child 1 per projectile;
/// aiming at the 6× level: no child.
#[test]
fn tv_06_32_zoom_child_selection() {
    let mut b = mini();
    let wi = b
        .weapons
        .iter()
        .position(|w| w.unique_name.as_str().ends_with("FiveShotSniper"))
        .expect("the fixture sniper");
    let n = b.weapons[wi].attacks.len();
    let child_idx = AttackIdx(u8::try_from(n).expect("index"));
    {
        let a0 = &mut b.weapons[wi].attacks[0];
        a0.fire.rate = 5.0;
        a0.fire.trigger = wfd_model::Trigger::Semi;
        a0.fire.semi_cap = Some(8.0);
    }
    let mut child = b.weapons[wi].attacks[0].clone();
    child.key = wfd_model::AttackKey {
        slug: "zoom_radial_attack".into(),
        idx: child_idx.0,
    };
    child.roles = AttackRoles::RADIAL | AttackRoles::CHILD | AttackRoles::ZOOM_ONLY;
    child.shot = wfd_model::ShotType::Aoe;
    child.parent = Some(AttackIdx(0));
    b.weapons[wi].attacks.push(child);
    let mut fr_up = wfd_model::EffectDef::new(
        wfd_model::Target::Stat(StatKey::FireRate),
        wfd_model::ValueExpr::Const(1.0),
    );
    fr_up.id = "fr_up".into();
    b.weapons[wi].passives.push(fr_up);
    let zoom = &mut b.weapons[wi].zoom[0];
    let mut fr_zoom = zoom.effects[0].clone();
    fr_zoom.id = "zoom_fr".into();
    fr_zoom.target = wfd_model::Target::Stat(StatKey::FireRate);
    fr_zoom.value = wfd_model::ValueExpr::Const(-0.75);
    zoom.effects.push(fr_zoom);
    zoom.enables.push(child_idx);
    let w = b.weapons[wi].clone();
    let at = |aiming: bool, level: Option<u8>| -> (f64, f64, usize) {
        let ra = resolve_kit(
            &b,
            &w,
            |t| {
                t.aiming = aiming;
                t.zoom_level = level;
            },
            AttackIdx(0),
        );
        let s = &ra.firing.sched;
        let links = s.children[..usize::from(s.n_children)]
            .iter()
            .filter(|l| l.attack == child_idx)
            .count();
        (ra.firing.fire_rate, ra.firing.fire_rate_trig, links)
    };
    let (fr, trig, links) = at(false, Some(0));
    assert!(
        close(fr, 10.0, 1e-12) && close(trig, 8.0, 1e-12),
        "{fr} {trig}"
    );
    assert_eq!(links, 0, "not aiming");
    let (fr, trig, links) = at(true, Some(0));
    assert!(
        close(fr, 6.25, 1e-12) && close(trig, 6.25, 1e-12),
        "{fr} {trig}"
    );
    assert_eq!(links, 1, "3.5× zoom");
    assert_eq!(at(true, Some(1)).2, 0, "6× zoom");
}

/// TV-02-16 inputs at L3 (02 §5 worked example on the 00 §3.8 build): body hit Part 1, h 1, CC 0.30 without Acuity;
/// with Primary Acuity (ΣWP 3.5, ΣCC_WP 3.5) the head hit has Part 8.25, h 2 and the body hit Part 1; the expected
/// crit factors of the probe (`e_c`, `part_ec`) are T17's.
#[test]
fn tv_02_16_part_and_crit_inputs() {
    let gd = game_data();
    let ra = |f: &str| {
        resolve_input(
            &gd,
            &input(&format!(
                "crates/wfd-engine/tests/spec_vectors/scenarios/{f}"
            )),
        )[0]
    };
    let no = ra("braton_prime_no_acuity_lancer_l100_sp_body.json");
    assert!(close(no.crit.cc, 0.30, 1e-12));
    assert_eq!((no.part.direct.factor, no.part.direct.h), (1.0, 1.0));
    let body = ra("braton_prime_acuity_lancer_l100_sp_body.json");
    assert_eq!(body.part.direct.factor, 1.0);
    assert!(!body.part.direct.weak_point);
    let head = ra("braton_prime_acuity_lancer_l100_sp_head.json");
    assert!(
        close(head.part.direct.factor, 8.25, 1e-12),
        "{}",
        head.part.direct.factor
    );
    assert_eq!(head.part.direct.h, 2.0);
    assert!(head.part.direct.weak_point && head.part.direct.headshot);
}

/// D-007 (compat): the inspiration's Madurai factor is off for exalted weapons (`POWER_WEAPON`): L3 drops Phoenix
/// Talons from the composition of an exalted weapon under the compat flag and keeps it in the game profile.
#[test]
fn d007_compat_skips_exalted_weapons() {
    let mut b = mini();
    let w = b
        .weapons
        .iter()
        .find(|w| w.exalted.is_some())
        .expect("a fixture exalted weapon")
        .clone();
    // A Phoenix Talons passive on the exalted weapon (E-1.7, +0.30).
    let mut pt = wfd_model::EffectDef::new(
        wfd_model::Target::Stat(StatKey::PhoenixTalons),
        wfd_model::ValueExpr::Const(0.3),
    );
    pt.id = "pt".into();
    let wi = b.weapons.iter().position(|x| x.id == w.id).expect("index");
    b.weapons[wi].passives.push(pt);
    let w = b.weapons[wi].clone();
    let game = resolve_kit(&b, &w, |_| {}, AttackIdx(0));
    assert!(close(game.compose.pt, 0.3, 1e-12), "{}", game.compose.pt);
    let enemy = b.enemies[0].unique_name.as_str().to_owned();
    let mut s = scenario(&b, &enemy, ConditionMode::AllMax);
    s.profile = wfd_model::Profile::Compat(CompatFlags::D007_PHOENIX_TALONS);
    let bd = build(&w);
    let c = cs(&b, &bd, &s);
    let cb = crate::compile::build::compile_build(&b, &c, &bd).expect("L2 compiles");
    let compat = Engine::new(&b).resolve(&c, &cb, AttackIdx(0));
    assert_eq!(compat.compose.pt, 0.0);
}

// ---- T13b: gated element outcomes (01 E-1.14, TV-01-28; engine.md §7.4) ----

/// The TV-01-28 build (01 §8): Nikana Prime (B' 198) with Proton Snap (key 3960) in slot 0, North Wind (3961) in slot 1
/// and Molten Impact (3962) in slot 2 (fixture pair `extra/T13b.json`), against a level-1 Lancer (no bane, F = 0),
/// T-02 `mode`, with an optional uptime override u on Proton Snap's Toxin (`…SpiderModC#tox`).
fn tv_01_28_input(mode: &str, u: Option<f64>) -> wfd_model::CalcInput {
    let mut overrides = serde_json::Map::new();
    if let Some(u) = u {
        overrides.insert(
            format!("{PROTON_SNAP}#tox"),
            serde_json::json!({ "uptime": { "u": u } }),
        );
    }
    serde_json::from_value(serde_json::json!({
        "v": 1,
        "build": { "weapon": 1400, "slots": [
            { "slot": "gen0", "content": { "item": { "item": 3960 } } },
            { "slot": "gen1", "content": { "item": { "item": 3961 } } },
            { "slot": "gen2", "content": { "item": { "item": 3962 } } }
        ] },
        "scenario": {
            "enemy": { "enemy": 9001, "level": 1 },
            "conditions": { "mode": mode, "overrides": overrides }
        }
    }))
    .expect("TV-01-28 input")
}

const PROTON_SNAP: &str = "/Lotus/Upgrades/Mods/Sets/Spider/SpiderModC";

/// The compiled scenario and build of an input on a bundle (the fixture's, or a modified copy with the same ids).
fn compiled(
    b: &wfd_model::Bundle,
    gd: &wfd_data::GameData,
    inp: &wfd_model::CalcInput,
) -> (
    crate::compile::scenario::CompiledScenario,
    crate::compile::CompiledBuild,
) {
    let (r, _) = gd.resolve(inp).expect("the scenario resolves");
    let e = Engine::new(b);
    let cs = e
        .compile_scenario(&r.build, &r.scenario, None)
        .expect("L0 compiles");
    let cb = e.compile_build(&cs, &r.build).expect("L2 compiles");
    (cs, cb)
}

/// q_t·32 per type and W(0) = Y·Σ_t q_t·(1 + F) at CO count 0 (the vector's `hit.w_total`).
fn q32_and_w_total(ra: &ResolvedAttack) -> ([f64; wfd_model::N_DT], f64) {
    let rules = rules();
    let ctx = StageCtx::new(&rules, CompatFlags::empty());
    let base = BaseVector {
        b: ra.base,
        total: ra.base_total,
        b_ref: ra.base_ref,
        x: [0.0; wfd_model::N_DT],
    };
    let y = base_scalar_resolved(&ctx, &base, a_buckets(ra), ra.g_f, &ra.co).at(0.0);
    let q: f64 = ra.ratio_q.iter().sum();
    (ra.ratio_q.map(|x| x * 32.0), y * q * (1.0 + ra.faction))
}

/// The expected q_t·32 of a TV-01-28 case as a full vector (every other type 0).
fn q32_of(rows: &[(DamageType, f64)]) -> [f64; wfd_model::N_DT] {
    let mut q = [0.0; wfd_model::N_DT];
    for (t, v) in rows {
        q[t.index()] = *v;
    }
    q
}

/// TV-01-28 (a) and (b) at L3 through `GateAssign::Fixed` (T13b; the twin's cases name this test): under `simulated`
/// with the user's uptime u = 0.5 on Proton Snap's Toxin (class (c), 04 §4.3), the Toxin is a gated element entry
/// (01 E-1.14) on one switch gate. (a) gate on: sequence [TOX, COL, HEA] → VIR {TOX, COL} + HEA, q = IMP 2, PUN 2,
/// SLA 29, VIR 61, HEA 29 (/32), W(0) 761.0625; (b) gate off: the Toxin holds no position (EC-01-53), [COL, HEA] →
/// BLA, q = 2, 2, 29, BLA 58, W(0) 563.0625. Every expected value of the two cases is asserted.
#[test]
fn tv_01_28_fixed_masks_active_and_inactive() {
    let gd = game_data();
    let (cs, cb) = compiled(gd.bundle(), &gd, &tv_01_28_input("simulated", Some(0.5)));
    let e = Engine::new(gd.bundle());
    let atk = cb.attacks[0];
    assert_eq!(atk, AttackIdx(0), "normal_attack");
    // L2: one gated entry (Toxin 1.0 at slot 0) on the Proton Snap switch; the constant part is COL, HEA.
    let el = &cb.elements[0];
    assert_eq!(el.gated.len(), 1);
    let g = &el.gated[0];
    assert_eq!((g.elem.0.class_rank, g.elem.0.slot_index), (0, 0));
    assert_eq!((g.elem.1, g.elem.2), (DamageType::TOX, 1.0));
    let id = g.conds[0];
    assert_eq!(g.conds.len(), 1);
    assert!(matches!(
        cs.conditions[usize::from(id)].kind,
        CondKind::Switch { on, period } if close(on / period, 0.5, 1e-15)
    ));
    assert!(cb.conditions.contains(&id));
    // The outcome with every gate off (L2's sums): Blast.
    assert_eq!(el.combined.len(), 1);
    assert_eq!(el.combined[0].result, DamageType::BLA);
    // L3 names the gate.
    let ra = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(0b1));
    assert_eq!(&ra.gates.ids[..usize::from(ra.gates.len)], &[id]);
    assert!(!ra.gates.linearized);
    let (q, w) = q32_and_w_total(&ra);
    let a = q32_of(&[
        (DamageType::IMP, 2.0),
        (DamageType::PUN, 2.0),
        (DamageType::SLA, 29.0),
        (DamageType::VIR, 61.0),
        (DamageType::HEA, 29.0),
    ]);
    assert_eq!(q, a, "(a) ratio_q32");
    assert!(close(w, 761.0625, 1e-12), "(a) w_total {w}");
    let ra = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(0b0));
    let (q, w) = q32_and_w_total(&ra);
    let b = q32_of(&[
        (DamageType::IMP, 2.0),
        (DamageType::PUN, 2.0),
        (DamageType::SLA, 29.0),
        (DamageType::BLA, 58.0),
    ]);
    assert_eq!(q, b, "(b) ratio_q32");
    assert!(close(w, 563.0625, 1e-12), "(b) w_total {w}");
}

/// The point-mass modes of the same build agree with the Fixed masks: `all_max` (Proton Snap active, a constant entry,
/// no gate) gives (a), `none` (inactive) gives (b); without an override `simulated` has no gate either (a class (c)
/// effect without a default uptime is active at u_e = 1, 00 §6.2).
#[test]
fn tv_01_28_point_mass_modes_match_the_masks() {
    let gd = game_data();
    let a = q32_of(&[
        (DamageType::IMP, 2.0),
        (DamageType::PUN, 2.0),
        (DamageType::SLA, 29.0),
        (DamageType::VIR, 61.0),
        (DamageType::HEA, 29.0),
    ]);
    let b = q32_of(&[
        (DamageType::IMP, 2.0),
        (DamageType::PUN, 2.0),
        (DamageType::SLA, 29.0),
        (DamageType::BLA, 58.0),
    ]);
    for (mode, want, w_want) in [
        ("all_max", a, 761.0625),
        ("none", b, 563.0625),
        ("simulated", a, 761.0625),
    ] {
        let ras = resolve_input(&gd, &tv_01_28_input(mode, None));
        assert_eq!(ras[0].gates.len, 0, "{mode}");
        let (q, w) = q32_and_w_total(&ras[0]);
        assert_eq!(q, want, "{mode}");
        assert!(close(w, w_want, 1e-12), "{mode} {w}");
    }
}

/// `GateAssign::Mean` on a switch-gated element (R-T13-2 at u_e, 01 E-1.14): the composition outputs are the mixture of
/// the on and off states with u_e, never the point value. At u = 0.5 E[q]·32 = IMP 2, PUN 2, SLA 29, VIR 30.5, HEA 14.5,
/// BLA 29 and E[W(0)] 662.0625 (the E[q] of TV-01-28 (c), whose EV case stays the evaluators', T17v); the point value
/// (Toxin 0.5 holding slot 0: VIR 45, HEA 29, no Blast) is rejected. At u = 0.25 every mixed output is
/// 0.25·(on) + 0.75·(off), the mask is the union, and `compose` holds the more probable (off) state's inputs.
#[test]
fn gated_element_under_mean_mixes_the_switch_at_u_e() {
    let gd = game_data();
    let e = Engine::new(gd.bundle());
    let (cs, cb) = compiled(gd.bundle(), &gd, &tv_01_28_input("simulated", Some(0.5)));
    let mean = e.resolve(&cs, &cb, cb.attacks[0]);
    let (q, w) = q32_and_w_total(&mean);
    let c = q32_of(&[
        (DamageType::IMP, 2.0),
        (DamageType::PUN, 2.0),
        (DamageType::SLA, 29.0),
        (DamageType::VIR, 30.5),
        (DamageType::HEA, 14.5),
        (DamageType::BLA, 29.0),
    ]);
    for t in 0..wfd_model::N_DT {
        assert!(close(q[t], c[t], 1e-12), "E[q] {t}: {} {}", q[t], c[t]);
    }
    assert!(close(w, 662.0625, 1e-12), "E[w_total] {w}");
    assert_eq!(mean.gates.len, 1);

    let (cs, cb) = compiled(gd.bundle(), &gd, &tv_01_28_input("simulated", Some(0.25)));
    let atk = cb.attacks[0];
    let on = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(1));
    let off = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(0));
    let mean = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Mean);
    let mix = |a: f64, b: f64| 0.25 * a + 0.75 * b;
    for t in 0..wfd_model::N_DT {
        assert!(close(mean.ratio[t], mix(on.ratio[t], off.ratio[t]), 1e-12));
        assert!(close(
            mean.ratio_q[t],
            mix(on.ratio_q[t], off.ratio_q[t]),
            1e-12
        ));
    }
    for s in 0..wfd_model::N_ST {
        assert!(close(
            mean.status.w[s],
            mix(on.status.w[s], off.status.w[s]),
            1e-12
        ));
        assert!(close(
            mean.status.dot_k[s],
            mix(on.status.dot_k[s], off.status.dot_k[s]),
            1e-12
        ));
    }
    // VIR in the on state only, BLA in the off state only: both proc weights are positive in the mixture.
    assert!(mean.status.w[wfd_model::StatusType::VIR.index()] > 0.0);
    assert!(mean.status.w[wfd_model::StatusType::BLA.index()] > 0.0);
    assert_eq!(mean.mask, on.mask | off.mask);
    assert!(close(
        mean.crit.doughty,
        mix(on.crit.doughty, off.crit.doughty),
        1e-12
    ));
    // `compose` is one state's inputs, not the mixture's: the flag tells a per-strike recomposition to resolve each
    // state with Fixed instead (EC-01-53; R-T13b-2). A point state carries no flag.
    assert!(mean.gates.elem_mixed);
    assert!(!on.gates.elem_mixed && !off.gates.elem_mixed);
    assert!(!mean.gates.elem_approx);
    assert_eq!(mean.compose, off.compose);
    assert_ne!(mean.compose, on.compose);
    assert_eq!(mean.ratio_q_og, None);
}

/// The spec's main path (01 E-1.14, 04 §4.3): a class (c) element with a default `EffectDef.uptime` u_e < 1 under
/// `simulated`, no override. Proton Snap's Toxin with uptime 10 s / 40 s (u_e = 0.25): a gated entry on a switch
/// with that cycle; under Mean E[q]·32 = 0.25·(a) + 0.75·(b) of TV-01-28: IMP 2, PUN 2, SLA 29, VIR 15.25, HEA
/// 7.25, BLA 43.5; the Fixed masks give (a) and (b).
#[test]
fn gated_element_default_uptime_under_simulated() {
    let gd = game_data();
    let mut b = gd.bundle().clone();
    let ps = b
        .items
        .iter()
        .position(|i| i.unique_name.0.as_ref() == PROTON_SNAP)
        .expect("Proton Snap");
    b.items[ps].effects[0].uptime = Some(
        serde_json::from_value(serde_json::json!({ "on": 10.0, "period": 40.0 })).expect("uptime"),
    );
    let (cs, cb) = compiled(&b, &gd, &tv_01_28_input("simulated", None));
    let el = &cb.elements[0];
    assert_eq!(el.gated.len(), 1);
    assert!(matches!(
        cs.conditions[usize::from(el.gated[0].conds[0])].kind,
        CondKind::Switch { on, period } if on == 10.0 && period == 40.0
    ));
    let e = Engine::new(&b);
    let atk = cb.attacks[0];
    let mean = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Mean);
    let (q, _) = q32_and_w_total(&mean);
    let want = q32_of(&[
        (DamageType::IMP, 2.0),
        (DamageType::PUN, 2.0),
        (DamageType::SLA, 29.0),
        (DamageType::VIR, 15.25),
        (DamageType::HEA, 7.25),
        (DamageType::BLA, 43.5),
    ]);
    for t in 0..wfd_model::N_DT {
        assert!(
            close(q[t], want[t], 1e-12),
            "E[q] {t}: {} {}",
            q[t],
            want[t]
        );
    }
    assert!(mean.gates.elem_mixed);
    let (q, w) = q32_and_w_total(&e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(1)));
    assert_eq!(q[DamageType::VIR.index()], 61.0);
    assert!(close(w, 761.0625, 1e-12), "{w}");
    let (q, w) = q32_and_w_total(&e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(0)));
    assert_eq!(q[DamageType::BLA.index()], 58.0);
    assert!(close(w, 563.0625, 1e-12), "{w}");
}

/// 04 TV-04-51 (a) (§4.3 "User uptime outside `simulated`", EC-04-100; settles R-T13b-4): the user's uptime u = 0.5
/// on Proton Snap (both effects, its Toxin and its SC_rel; class (c), an uptime T-02 governs) is a `simulated` input.
/// Under `all_max` it is not read and the effect is active (TV-01-28 (a): IMP 2, PUN 2, SLA 29, VIR 61, HEA 29 /32,
/// W(0) 761.0625, SC 0.42); under `none` it is off (TV-01-28 (b): BLA 58, W(0) 563.0625, SC 0.28): no gate, no gated
/// entry and no condition in either mode, so `BuildSum` and the `ElementSolver` see point masses (CONTRACTS.md T13b,
/// T32). Under `simulated` the mixture at u = 0.5: E[q]·32 IMP 2, PUN 2, SLA 29, VIR 30.5, HEA 14.5, BLA 29, E[W(0)]
/// 662.0625 (L3's `Mean` mixture of the switch), E[SC] 0.35. The rejected reading (iii), the constant (Toxin 0.5 at
/// slot 0 in both point-mass modes), no longer occurs.
#[test]
fn uptime_override_outside_simulated_is_no_gate() {
    let gd = game_data();
    let input = |mode: &str| {
        let mut inp = tv_01_28_input(mode, Some(0.5));
        let key = |id: &str| wfd_model::EffectKey(format!("{PROTON_SNAP}#{id}").into());
        inp.scenario.conditions.overrides.insert(
            key("sc"),
            wfd_model::CondOverride::Uptime {
                u: 0.5,
                stacks: None,
            },
        );
        assert!(inp.scenario.conditions.overrides.contains_key(&key("tox")));
        inp
    };
    let a = q32_of(&[
        (DamageType::IMP, 2.0),
        (DamageType::PUN, 2.0),
        (DamageType::SLA, 29.0),
        (DamageType::VIR, 61.0),
        (DamageType::HEA, 29.0),
    ]);
    let b = q32_of(&[
        (DamageType::IMP, 2.0),
        (DamageType::PUN, 2.0),
        (DamageType::SLA, 29.0),
        (DamageType::BLA, 58.0),
    ]);
    for (mode, want, w_want, sc, tox) in [
        ("all_max", a, 761.0625, 0.42, Some(1.0)),
        ("none", b, 563.0625, 0.28, None),
    ] {
        let (cs, cb) = compiled(gd.bundle(), &gd, &input(mode));
        let el = &cb.elements[0];
        assert!(el.gated.is_empty(), "{mode}");
        assert!(cb.conditions.is_empty(), "{mode}");
        let t = el
            .entries
            .iter()
            .find(|(_, t, _)| *t == DamageType::TOX)
            .map(|(k, _, v)| (k.class_rank, *v));
        assert_eq!(t.map(|(_, v)| v), tox, "{mode}: {:?}", el.entries);
        if let Some((rank, _)) = t {
            assert_eq!(rank, 0, "{mode}: slot 0");
        }
        let ra = Engine::new(gd.bundle()).resolve(&cs, &cb, cb.attacks[0]);
        assert_eq!(ra.gates.len, 0, "{mode}");
        assert!(!ra.gates.elem_mixed, "{mode}");
        let (q, w) = q32_and_w_total(&ra);
        assert_eq!(q, want, "{mode}");
        assert!(close(w, w_want, 1e-12), "{mode} {w}");
        assert!(close(ra.status.sc, sc, 1e-12), "{mode} {}", ra.status.sc);
    }
    // simulated: the mixture (the switch's Mean at L3; the EV probe is T17v's, TV-01-28 (c)).
    let (cs, cb) = compiled(gd.bundle(), &gd, &input("simulated"));
    assert_eq!(cb.elements[0].gated.len(), 1);
    let ra = Engine::new(gd.bundle()).resolve(&cs, &cb, cb.attacks[0]);
    let (q, w) = q32_and_w_total(&ra);
    let c = q32_of(&[
        (DamageType::IMP, 2.0),
        (DamageType::PUN, 2.0),
        (DamageType::SLA, 29.0),
        (DamageType::VIR, 30.5),
        (DamageType::HEA, 14.5),
        (DamageType::BLA, 29.0),
    ]);
    for t in 0..wfd_model::N_DT {
        assert!(close(q[t], c[t], 1e-12), "E[q] {t}: {} {}", q[t], c[t]);
    }
    assert!(close(w, 662.0625, 1e-12), "E[w_total] {w}");
    assert!(close(ra.status.sc, 0.35, 1e-12), "E[SC] {}", ra.status.sc);
}

/// A gated primary recombined with an innate element (01 E-1.8, E-1.14): Nikana Prime with an innate Electricity of
/// 20 on its normal attack (a modified copy). `ElemOutcome.entries` holds the innate group's entry; the Fixed masks
/// equal the point-mass modes of the same build (on = `all_max`: [TOX, COL, HEA, ELE] → VIR + RAD; off = `none`:
/// [COL, HEA, ELE] → BLA + ELE), and Mean is their mixture at u_e = 0.5.
#[test]
fn gated_element_recombines_with_an_innate_element() {
    let gd = game_data();
    let inp = tv_01_28_input("simulated", Some(0.5));
    let (r, _) = gd.resolve(&inp).expect("resolves");
    let mut b = gd.bundle().clone();
    let w = r.build.weapon.idx();
    b.weapons[w].attacks[0].base[DamageType::ELE.index()] = 20.0;
    let (cs, cb) = compiled(&b, &gd, &inp);
    let el = &cb.elements[0];
    assert_eq!(el.gated.len(), 1);
    assert!(
        el.entries
            .iter()
            .any(|(k, t, _)| *t == DamageType::ELE && k.class_rank == crate::elements::POS_INNATE),
        "{:?}",
        el.entries
    );
    let e = Engine::new(&b);
    let atk = cb.attacks[0];
    let on = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(1));
    let off = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(0));
    let mean = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Mean);
    let point = |mode: &str| {
        let (cs, cb) = compiled(&b, &gd, &tv_01_28_input(mode, None));
        e.resolve(&cs, &cb, cb.attacks[0])
    };
    let (all_max, none) = (point("all_max"), point("none"));
    assert_eq!(on.ratio_q, all_max.ratio_q);
    assert_eq!(on.status.w, all_max.status.w);
    assert_eq!(off.ratio_q, none.ratio_q);
    assert_eq!(off.status.w, none.status.w);
    let (vir, rad, bla, ele) = (
        DamageType::VIR.index(),
        DamageType::RAD.index(),
        DamageType::BLA.index(),
        DamageType::ELE.index(),
    );
    assert!(on.ratio_q[vir] > 0.0 && on.ratio_q[rad] > 0.0);
    assert_eq!((on.ratio_q[bla], on.ratio_q[ele]), (0.0, 0.0));
    assert!(off.ratio_q[bla] > 0.0 && off.ratio_q[ele] > 0.0);
    assert_eq!((off.ratio_q[vir], off.ratio_q[rad]), (0.0, 0.0));
    for t in 0..wfd_model::N_DT {
        let m = 0.5 * on.ratio_q[t] + 0.5 * off.ratio_q[t];
        assert!(close(mean.ratio_q[t], m, 1e-12), "{t}");
    }
}

/// A combining element whose class (b) gain (on hit) carries an external activity condition (wall latch) with a default
/// uptime 10 s / 40 s, under `simulated` (04 §4.3, 01 E-1.14): the activity condition is a switch, never the point
/// value u_e·v, so the gated entry names both its `CondStacks` and its `Switch` condition. North Wind with its
/// condition replaced (a modified copy).
#[test]
fn gated_element_external_activity_condition_is_a_switch() {
    use wfd_model::{Cond, StackModel, TriggerId};
    let gd = game_data();
    let mut b = gd.bundle().clone();
    let nw = b
        .items
        .iter()
        .position(|i| i.unique_name.0.ends_with("Melee/WeaponFreezeDamageMod"))
        .expect("North Wind");
    let mut stacks: StackModel =
        serde_json::from_value(serde_json::json!({ "max": 1, "duration": 6.0 }))
            .expect("stack model");
    stacks.gain_on = Some(Cond::trigger(TriggerId::OnHit));
    let eff = &mut b.items[nw].effects[0];
    eff.when = Cond::trigger(TriggerId::OnWallLatch);
    eff.stacks = Some(stacks);
    eff.uptime = Some(
        serde_json::from_value(serde_json::json!({ "on": 10.0, "period": 40.0 })).expect("uptime"),
    );
    let (cs, cb) = compiled(&b, &gd, &tv_01_28_input("simulated", None));
    let g = cb.elements[0]
        .gated
        .iter()
        .find(|g| g.elem.1 == DamageType::COL)
        .expect("gated Cold");
    assert!(close(g.elem.2, 0.9, 1e-9), "full value, not u_e·v");
    let kinds: Vec<_> = g
        .conds
        .iter()
        .map(|id| &cs.conditions[usize::from(*id)].kind)
        .collect();
    assert_eq!(kinds.len(), 2, "{kinds:?}");
    assert!(kinds.iter().any(|k| matches!(k, CondKind::Stacks(_))));
    assert!(
        kinds.iter().any(
            |k| matches!(k, CondKind::Switch { on, period } if *on == 10.0 && *period == 40.0)
        )
    );
}

/// More unsplit element switches than [`crate::resolve::point::MAX_MEAN_ELEMENT_SWITCHES`]: the TV-01-28 gated Toxin
/// copied onto seven switch conditions of its own (a modified compiled build). Under Mean six are mixed and the
/// seventh entry is left off with `gates.elem_approx` (01 `comp_approx`); with the first four split by Fixed, the
/// other three are mixed and nothing is dropped. Element-only switches take the split slots after every row gate.
#[test]
fn gated_element_switches_beyond_the_mean_limit_set_elem_approx() {
    use crate::resolve::point::MAX_MEAN_ELEMENT_SWITCHES;
    let gd = game_data();
    let (mut cs, mut cb) = compiled(gd.bundle(), &gd, &tv_01_28_input("simulated", Some(0.5)));
    let g0 = cb.elements[0].gated[0].clone();
    let sw = cs.conditions[usize::from(g0.conds[0])].clone();
    let n = MAX_MEAN_ELEMENT_SWITCHES + 1;
    cb.elements[0].gated.clear();
    for _ in 0..n {
        let id = u16::try_from(cs.conditions.len()).expect("id");
        cs.conditions.push(sw.clone());
        let mut g = g0.clone();
        g.conds = smallvec::smallvec![id];
        cb.elements[0].gated.push(g);
        cb.conditions.push(id);
    }
    let e = Engine::new(gd.bundle());
    let atk = cb.attacks[0];
    let mean = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Mean);
    assert_eq!(usize::from(mean.gates.len), MAX_SPLIT_GATES);
    assert!(mean.gates.linearized);
    assert!(mean.gates.elem_mixed && mean.gates.elem_approx);
    let fixed = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(0b1111));
    assert!(fixed.gates.elem_mixed && !fixed.gates.elem_approx);
}

/// A class (b) element (own-event trigger) under `simulated` is a gated entry on its `CondStacks` condition: Fixed on
/// takes the full stack count (engine.md §7.4), Mean leaves the stack gate out (its mean is the evaluators', R-T13-2);
/// a threshold-predicate element is gated by its `Target` condition; an element gated by a shot mark has no condition
/// to split and stays `UnsupportedMechanic` (01 E-1.14). North Wind of the fixture with its condition replaced.
#[test]
fn gated_element_stack_and_target_gates() {
    use wfd_model::{Cond, StackModel, TargetPred, TriggerId};
    let gd = game_data();
    let inp = tv_01_28_input("simulated", Some(0.5));
    let north_wind = gd
        .bundle()
        .items
        .iter()
        .position(|i| i.unique_name.0.ends_with("Melee/WeaponFreezeDamageMod"))
        .expect("North Wind");
    let with = |when: Cond, stacks: Option<StackModel>| {
        let mut b = gd.bundle().clone();
        let eff = &mut b.items[north_wind].effects[0];
        eff.when = when;
        eff.stacks = stacks;
        b
    };
    // (1) Two stacks of +0.45 Cold gained on hit: Fixed on → 0.90 Cold (the bundle value per stack is 0.90/2 at rank
    // 5 written as max 0.45 per stack).
    let stacks: StackModel =
        serde_json::from_value(serde_json::json!({ "max": 2, "duration": 6.0 }))
            .expect("stack model");
    let mut b = with(Cond::trigger(TriggerId::OnHit), Some(stacks));
    b.items[north_wind].effects[0].per = smallvec::smallvec![wfd_model::Per::Stack];
    b.items[north_wind].effects[0].value = wfd_model::ValueExpr::Ranked {
        max: 0.45,
        rank: wfd_model::RankCurve::Linear,
        bind: None,
    };
    let (cs, cb) = compiled(&b, &gd, &inp);
    let el = &cb.elements[0];
    let cold: Vec<_> = el
        .gated
        .iter()
        .filter(|g| g.elem.1 == DamageType::COL)
        .collect();
    assert_eq!(cold.len(), 1);
    assert!(close(cold[0].elem.2, 0.45, 1e-9));
    let sid = cold[0].conds[0];
    assert!(matches!(
        cs.conditions[usize::from(sid)].kind,
        CondKind::Stacks(_)
    ));
    let e = Engine::new(&b);
    let atk = cb.attacks[0];
    let ra = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Mean);
    let ids = &ra.gates.ids[..usize::from(ra.gates.len)];
    assert_eq!(
        ids.len(),
        2,
        "the Proton Snap switch and the North Wind stacks"
    );
    let k_stack = ids
        .iter()
        .position(|x| *x == sid)
        .expect("stack gate split");
    let k_switch = 1 - k_stack;
    // Both on: [TOX, COL 0.90, HEA] → VIR 61, HEA 29 (TV-01-28 (a)).
    let both = e.resolve_point(
        &cs,
        &cb.point(),
        atk,
        GateAssign::Fixed((1 << k_stack) | (1 << k_switch)),
    );
    assert_eq!(
        both.ratio_q.map(|x| x * 32.0)[DamageType::VIR.index()],
        61.0
    );
    // Stack gate off, switch on: [TOX 1.0, HEA 0.9] → GAS 61.
    let tox_only = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(1 << k_switch));
    assert_eq!(
        tox_only.ratio_q.map(|x| x * 32.0)[DamageType::GAS.index()],
        61.0
    );
    // Mean: the stack gate stays out, the switch is mixed: GAS 30.5, HEA 14.5 (the off state is Heat alone).
    let (q, _) = q32_and_w_total(&ra);
    assert!(close(q[DamageType::GAS.index()], 30.5, 1e-12), "{q:?}");
    assert!(close(q[DamageType::HEA.index()], 14.5, 1e-12), "{q:?}");

    // (2) A threshold predicate (target has Heat) under `simulated`: a `Target` condition gates the Cold.
    let b = with(
        Cond::Target(TargetPred::HasStatus(wfd_model::StatusType::HEA)),
        None,
    );
    let (cs, cb) = compiled(&b, &gd, &inp);
    let g = cb.elements[0]
        .gated
        .iter()
        .find(|g| g.elem.1 == DamageType::COL)
        .expect("gated Cold");
    assert!(matches!(
        cs.conditions[usize::from(g.conds[0])].kind,
        CondKind::Target(_)
    ));
    let tid = g.conds[0];
    let e = Engine::new(&b);
    let atk = cb.attacks[0];
    let ra = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(0b11));
    assert_eq!(ra.ratio_q.map(|x| x * 32.0)[DamageType::VIR.index()], 61.0);
    // Split priority among element-only gates: the target gate before the switch (an unsplit target gate is left
    // off at L3, an unsplit switch is still mixed).
    assert_eq!(ra.gates.ids[0], tid);
    assert_eq!(ra.gates.len, 2);
    // Target gate off, switch on: [TOX, HEA] → GAS 61.
    let ra = e.resolve_point(&cs, &cb.point(), atk, GateAssign::Fixed(0b10));
    let q = ra.ratio_q.map(|x| x * 32.0);
    assert_eq!(
        (q[DamageType::GAS.index()], q[DamageType::COL.index()]),
        (61.0, 0.0)
    );
    // Mean: the target gate stays out (its probability is the evaluators', R-T13-2), the switch is mixed.
    let (q, _) = q32_and_w_total(&e.resolve_point(&cs, &cb.point(), atk, GateAssign::Mean));
    assert!(close(q[DamageType::GAS.index()], 30.5, 1e-12), "{q:?}");
    assert!(close(q[DamageType::HEA.index()], 14.5, 1e-12), "{q:?}");
    assert_eq!(q[DamageType::VIR.index()], 0.0);

    // (3) A shot mark (first shot of a magazine) is no condition of the table: UnsupportedMechanic at L2.
    let b = with(Cond::Shot(wfd_model::ShotPos::FirstOfMagazine), None);
    let (r, _) = gd.resolve(&inp).expect("resolves");
    let e = Engine::new(&b);
    let cs = e
        .compile_scenario(&r.build, &r.scenario, None)
        .expect("L0 compiles");
    assert!(matches!(
        e.compile_build(&cs, &r.build),
        Err(crate::error::EngineError::UnsupportedMechanic { .. })
    ));
}

/// L1 of a gated element (T13b): Proton Snap under `simulated` with the user's uptime 0.5 compiles to one
/// `gated_elements` entry (Toxin 1.0, slot order, `dot_scaling`) on its switch condition (on/period 0.5: the effect's
/// 20 s duration as the on-time, 08 E-8.18), no constant element and no unsupported construct; the pick is
/// `has_unknown` (an element source). Its `sc_rel` line has no default uptime, so it stays a constant (u_e = 1).
#[test]
fn compile_pick_lowers_a_gated_combining_element() {
    let gd = game_data();
    let (cs, _) = compiled(gd.bundle(), &gd, &tv_01_28_input("simulated", Some(0.5)));
    let e = Engine::new(gd.bundle());
    let it = gd
        .bundle()
        .items
        .iter()
        .find(|i| i.unique_name.0.as_ref() == PROTON_SNAP)
        .expect("Proton Snap");
    let item = e.compile_pick(
        &cs,
        &wfd_model::Pick::Mod {
            item: it.id,
            rank: it.max_rank,
            params: SmallVec::new(),
        },
    );
    assert!(item.unsupported.is_none());
    assert!(item.has_unknown);
    let c = &item.per_attack[0];
    assert!(c.elements.is_empty());
    assert_eq!(c.gated_elements.len(), 1);
    let g = &c.gated_elements[0];
    assert_eq!(
        (g.entry.ty, g.entry.value),
        (DamageType::TOX, 1_000_000_000)
    );
    assert!(g.entry.dot_scaling);
    assert_eq!(g.entry.order, wfd_model::ElemOrder::Slot);
    assert!(c.conditions.contains(&g.conds[0]));
    assert!(matches!(
        cs.conditions[usize::from(g.conds[0])].kind,
        CondKind::Switch { on, period } if on == 20.0 && period == 40.0
    ));
    let sc_rel = StatKey::ScRel.index() as u16;
    assert!(
        c.entries
            .iter()
            .any(|(s, v)| *s == sc_rel && *v == 500_000_000)
    );
}

// ---- T13c: partial uptimes in nonlinear uses (04 §4.3, 01 E-1.14, 08 E-8.9 step 4c, E-8.18) ----

/// The Mecha Empowered buff of the fixture (key 3613, `wfd:buff/mecha_empowered`: `mult = "mecha"` 1.50, a
/// `dot = "twice"` group, class (u) with the class (a) sub-condition `marked`) on Nikana Prime against the level-1
/// Lancer, T-02 `mode`.
fn mecha_input(mode: &str) -> wfd_model::CalcInput {
    serde_json::from_value(serde_json::json!({
        "v": 1,
        "build": { "weapon": 1400, "slots": [] },
        "scenario": {
            "enemy": { "enemy": 9001, "level": 1 },
            "buffs": [{ "buff": 3613 }],
            "conditions": { "mode": mode }
        }
    }))
    .expect("Mecha input")
}

/// The fixture bundle with the Mecha buff's effect changed by `f` (a default uptime, Vauban passive's form).
fn mecha_bundle(
    gd: &wfd_data::GameData,
    f: impl FnOnce(&mut wfd_model::EffectDef),
) -> wfd_model::Bundle {
    let mut b = gd.bundle().clone();
    let it = b
        .items
        .iter_mut()
        .find(|i| i.unique_name.as_str() == "wfd:buff/mecha_empowered")
        .expect("Mecha buff");
    f(&mut it.effects[0]);
    b
}

/// The `dot = "twice"` factors of the first attack of [`mecha_input`] on bundle `b` with an optional user uptime u on
/// the buff's effect (`wfd:buff/mecha_empowered#e0`, inserted after `GameData::resolve`, which accepts overrides
/// only for effects with an explicit id): the constant factor f_c = 1 + Σ v of the `mecha` group's `mult.<n>` row
/// (the row starts at its neutral 1) and at most one switch term (v_s on `Switch(id)`, cycle (on, period), u =
/// on/period). Direct factor `f_c + u·v_s`; DoT seed × tick, the mixture with one state for the seed and every tick
/// (04 §4.3, 08 E-8.9 step 4c, A-12; TV-04-41): `u·(f_c + v_s)² + (1 − u)·f_c²`. Returns them with the switch's
/// (on, period). The two factors are this helper's re-derivation of 04 §4.3 from the compiled row and switch, not an
/// engine computation: the twins' `G` and `dot_factor` cases are the EV kernel's (T15a) through the probe, pending
/// T17v (T13c review).
fn twice_factors(
    b: &wfd_model::Bundle,
    mode: &str,
    u: Option<f64>,
) -> (f64, f64, Option<(f64, f64)>) {
    let gd = game_data();
    let (mut r, _) = gd.resolve(&mecha_input(mode)).expect("resolves");
    if let Some(u) = u {
        r.scenario.conditions.overrides.insert(
            wfd_model::EffectKey("wfd:buff/mecha_empowered#e0".into()),
            wfd_model::CondOverride::Uptime { u, stacks: None },
        );
    }
    let e = Engine::new(b);
    let cs = e
        .compile_scenario(&r.build, &r.scenario, None)
        .expect("L0 compiles");
    let cb = e.compile_build(&cs, &r.build).expect("L2 compiles");
    let gi = b
        .rules
        .mult_groups
        .iter()
        .position(|g| &*g.id == "mecha")
        .expect("mecha group");
    let n = cs
        .mult_slots
        .groups
        .iter()
        .position(|g| g.idx() == gi)
        .expect("a mult slot for the mecha group");
    let row =
        StatKey::Mult(wfd_model::MultSlot::new(u8::try_from(n).expect("slot")).expect("slot"))
            .index();
    let x = cb.point();
    let f_c = x.sv[0].to_f64().0[row];
    let mut sw = None;
    let mut v_s = 0.0;
    for c in x.coeffs[0].iter().filter(|c| usize::from(c.slot) == row) {
        assert!(sw.is_none(), "one switch term");
        let [StateVar::Switch(id)] = c.vars[..] else {
            panic!("{:?}", c.vars)
        };
        assert!(cb.conditions.contains(&id));
        let CondKind::Switch { on, period } = cs.conditions[usize::from(id)].kind else {
            panic!("a switch condition")
        };
        sw = Some((on, period));
        v_s = c.coef;
    }
    if sw.is_none() {
        assert!(cb.conditions.is_empty(), "no condition without a process");
    }
    let u = sw.map_or(0.0, |(on, period)| on / period);
    let direct = f_c + u * v_s;
    let dot = u * (f_c + v_s).powi(2) + (1.0 - u) * f_c.powi(2);
    (direct, dot, sw)
}

/// 04 TV-04-51 (b) (§4.3 "User uptime outside `simulated`", EC-04-100; R-T13b-3, R-T13b-4): the user sets u = 0.30
/// on Mecha Empowered (v = 1.50), whose uptime (the Mecha mark, a target state the engine does not simulate) T-02
/// governs. `all_max`: not read, fully on: direct **2.50**, seed × tick **6.25**, no switch; `none`: off, **1.00** and
/// **1.00**; `simulated`: the mixture of a switch at u_e = 0.30, **1.45** and **2.575** (TV-04-41), never the
/// constant: the rejected reading (iii) would give 1.45 and 1.45² = 2.1025 under `all_max`. What is checked is the
/// compiled row and switch per mode; the factors are [`twice_factors`]' formula (the twin's cases are pending T17v).
#[test]
fn tv_04_51_dot_twice_user_uptime_in_three_modes() {
    let gd = game_data();
    let b = gd.bundle();
    for (mode, direct, dot, switch) in [
        ("all_max", 2.50, 6.25, false),
        ("none", 1.00, 1.00, false),
        ("simulated", 1.45, 2.575, true),
    ] {
        let (d, t, sw) = twice_factors(b, mode, Some(0.30));
        assert!(close(d, direct, 1e-12), "{mode} direct {d}");
        assert!(close(t, dot, 1e-12), "{mode} dot {t}");
        assert_eq!(sw.is_some(), switch, "{mode}");
        // A user uptime states no period; without a default uptime or stack duration the unit cycle (08 E-8.18).
        if let Some((on, period)) = sw {
            assert!(close(on, 0.30, 1e-12) && period == 1.0, "{on} {period}");
        }
    }
    assert!(close(1.45f64.powi(2), 2.1025, 1e-12));
}

/// 08 TV-08-33 (E-8.18; 04 §4.3): the on-time and period of a class (c)/(u) on/off process as L1 compiles them
/// (`CondKind::Switch { on, period }`), in s and on the µs grid (08 E-8.0a, `schedule::grid`), and where no process
/// exists. (a) Mecha's default uptime 6 s every 45 s (04 §9, N = 2; set on a copy of the fixture buff): (6, 45),
/// u_e = 0.1333333333. (b) The same with a user uptime 0.5: (22.5, 45); a user uptime equal to the default, (6, 45).
/// (c) Proton Snap (stack duration D = 20 s, no default uptime): u = 0.5 → (20, 40), u = 0.25 → (20, 80). (d) A user
/// uptime 0.3 on an effect with neither (the fixture Mecha buff with its `marked` condition removed: the uptime of a
/// class (u) buff itself): (0.3, 1). (f) Under `all_max` and `none` the class (c) uptimes of (a) to (c) have no
/// process (no switch, no condition); (d) keeps (0.3, 1) in every mode; Vauban passive (v = 0.25 on the copy, a class
/// (u) buff whose uptime is its class (a) incapacitated target) has (0.3, 1) under `simulated` only (direct 1.075,
/// seed × tick 1.16875), `all_max` 1.25 and 1.5625 with no process, `none` 1.00 and 1.00 (the factors by
/// [`twice_factors`]' formula; the twin's (f) cases are pending T17v). Case (e), the phase of the process in an MC
/// run, is T16's.
#[test]
fn tv_08_33_on_off_cycles_of_partial_uptimes() {
    use wfd_model::{Cond, TargetPred, UptimeSpec, ValueExpr};
    let gd = game_data();
    let grid = crate::schedule::grid;
    let cycle = |b: &wfd_model::Bundle, mode: &str, u: Option<f64>| twice_factors(b, mode, u).2;
    let eq = |x: Option<(f64, f64)>, on: f64, period: f64| {
        let (a, p) = x.expect("a process");
        close(a, on, 1e-12) && close(p, period, 1e-12)
    };
    // (a), (b): Mecha with its default uptime (6, 45).
    let default = mecha_bundle(&gd, |e| {
        e.uptime = Some(UptimeSpec {
            on: ValueExpr::Const(6.0),
            period: ValueExpr::Const(45.0),
        });
    });
    let a = cycle(&default, "simulated", None);
    assert!(eq(a, 6.0, 45.0), "{a:?}");
    let (on, period) = a.unwrap();
    assert!(close(on / period, 0.1333333333, 1e-9));
    assert_eq!((grid(on), grid(period)), (6_000_000, 45_000_000));
    let b5 = cycle(&default, "simulated", Some(0.5));
    assert!(eq(b5, 22.5, 45.0), "{b5:?}");
    assert_eq!(
        (grid(b5.unwrap().0), grid(b5.unwrap().1)),
        (22_500_000, 45_000_000)
    );
    assert!(eq(
        cycle(&default, "simulated", Some(6.0 / 45.0)),
        6.0,
        45.0
    ));
    // (c): Proton Snap's Toxin (a gated combining element; its switch condition).
    for (u, period) in [(0.5, 40.0), (0.25, 80.0)] {
        let (cs, cb) = compiled(gd.bundle(), &gd, &tv_01_28_input("simulated", Some(u)));
        let id = cb.elements[0].gated[0].conds[0];
        assert!(
            matches!(cs.conditions[usize::from(id)].kind, CondKind::Switch { on, period: p }
                if close(on, 20.0, 1e-12) && close(p, period, 1e-12)),
            "{u}: {:?}",
            cs.conditions[usize::from(id)].kind
        );
    }
    // (d): the uptime of a class (u) buff itself, neither a default uptime nor a stack duration.
    let own = mecha_bundle(&gd, |e| e.when = Cond::Always);
    // (f): no process for the class (c) uptimes under all_max and none; the class (u) buff's own uptime keeps it.
    for mode in ["all_max", "none"] {
        assert_eq!(cycle(&default, mode, None), None, "{mode}");
        assert_eq!(cycle(&default, mode, Some(0.5)), None, "{mode}");
        let (cs, cb) = compiled(gd.bundle(), &gd, &tv_01_28_input(mode, Some(0.5)));
        assert!(
            cs.conditions.is_empty() && cb.conditions.is_empty(),
            "{mode}"
        );
    }
    for mode in ["all_max", "none", "simulated"] {
        let d = cycle(&own, mode, Some(0.3));
        assert!(eq(d, 0.3, 1.0), "{mode}: {d:?}");
        assert_eq!((grid(0.3), grid(1.0)), (300_000, 1_000_000));
    }
    // Vauban passive: v = 0.25 while the target is incapacitated, user uptime 0.3.
    let vauban = mecha_bundle(&gd, |e| {
        e.value = ValueExpr::Const(0.25);
        e.when = Cond::Target(TargetPred::Incapacitated);
    });
    for (mode, direct, dot, process) in [
        ("simulated", 1.075, 1.16875, true),
        ("all_max", 1.25, 1.5625, false),
        ("none", 1.00, 1.00, false),
    ] {
        let (d, t, sw) = twice_factors(&vauban, mode, Some(0.3));
        assert!(close(d, direct, 1e-12), "{mode} direct {d}");
        assert!(close(t, dot, 1e-12), "{mode} dot {t}");
        assert_eq!(sw.is_some(), process, "{mode}");
        if process {
            assert!(eq(sw, 0.3, 1.0));
        }
    }
}

/// 04 TV-04-15 (§3.1; the T18 engine note, T13c): Primary Compression on Acceltra's Rocket Impact, a direct attack
/// without a radius of its own and marked "Multiplies" (the fixture's default mode; the curated table's Acceltra row),
/// reads R_mod from its radial child (Rocket Explosion, 4.0 m): rank 5, eff_a 1.00, G_F factor `1 + 0.8 × 4.0 × 1.00`
/// = **4.2**; with Primed Firestorm (ΣRadius 0.44) R_mod = 5.76: **5.608**. The fixture has no Primary Compression
/// record, no `primary_compression` group and no effectiveness table, so the test adds the group of
/// `data/curated/rules/mult_groups.toml`, eff_a = 1.00 on Rocket Impact, and the `multiplies` form of domain-model.md
/// §16.13 (`mult = "primary_compression"`, `per = [resolved radius, compression_eff "multiplies"]`, value 0.8·dpm,
/// `when = while_aiming`) on the fixture's Serration (A = 1.65 at rank 10). Y of the vector through L3 (04 E-4.3,
/// adding, B' = 35, the vector's ρ_co = 26/35, which the fixture rounds to 0.7429, C = 1.6 as the stage input): A,
/// G_F and B_co from `resolve`, `35 × 2.65 × 4.2 + 26 × 1.6` = **431.15**, without Compression **134.35**. The radius
/// is the child's modded radius (04 §3.1 "the attack's modded radius"; the page measures the explosion): a radius
/// effect that only AoE attacks receive reaches R_mod, one that only the impact receives does not.
#[test]
fn tv_04_15_compression_radius_of_a_direct_impact_from_its_radial_child() {
    use crate::compile::testkit::{id, put};
    let mut b = mini();
    b.rules.mult_groups.push(
        serde_json::from_value(serde_json::json!({
            "id": "primary_compression",
            "stage": "GF",
            "dot": "inherit",
            "sources": ["04 §3.1", "W:Primary_Compression"]
        }))
        .expect("group"),
    );
    let gi = b.rules.mult_groups.len() - 1;
    let wi = b
        .weapons
        .iter()
        .position(|w| w.unique_name.as_str().ends_with("SapientPrimaryWeapon"))
        .expect("Acceltra");
    {
        let w = &mut b.weapons[wi];
        assert_eq!(w.attacks[0].radius, None, "Rocket Impact has no radius");
        assert_eq!(
            w.attacks[0].compression_mode,
            wfd_model::CompressionMode::Multiplies
        );
        assert_eq!(w.attacks[0].co.behaviour, CoBehaviour::Adding);
        assert_eq!(w.attacks[1].parent, Some(AttackIdx(0)));
        assert_eq!(w.attacks[1].radius, Some(4.0));
        w.attacks[0].compression_eff = Some(1.0);
        w.attacks[0].co.ratio = 26.0 / 35.0;
    }
    let compression: wfd_model::EffectDef = serde_json::from_value(serde_json::json!({
        "mult": "primary_compression",
        "value": 0.8,
        "per": [
            { "resolved": { "stat": "radius", "curve": { "pow": { "scale": 1.0, "exp": 1.0 } } } },
            { "compression_eff": "multiplies" }
        ],
        "when": { "trigger": "while_aiming" }
    }))
    .expect("Primary Compression form");
    let radius = |roles: Option<AttackRoles>| -> wfd_model::EffectDef {
        let mut e: wfd_model::EffectDef =
            serde_json::from_value(serde_json::json!({ "stat": "radius", "value": 0.44 }))
                .expect("radius");
        if let Some(r) = roles {
            e.when = wfd_model::Cond::Attack(wfd_model::AttackPred::Roles(wfd_model::RoleFilter {
                any_of: r,
                ..Default::default()
            }));
        }
        e
    };
    let ser = b
        .items
        .iter()
        .position(|i| {
            i.unique_name
                .as_str()
                .ends_with("Rifle/WeaponDamageAmountMod")
        })
        .expect("Serration");
    let serration = b.items[ser].effects.clone();
    let w = b.weapons[wi].clone();
    let enemy = b.enemies[0].unique_name.as_str().to_owned();
    let s = scenario(&b, &enemy, ConditionMode::AllMax);
    let ctx = StageCtx::new(&b.rules, CompatFlags::empty());
    for (extra, g_f, y) in [
        (vec![], 1.0, Some(134.35)),
        (vec![compression.clone()], 4.2, Some(431.15)),
        (vec![compression.clone(), radius(None)], 5.608, None),
        // Primed Firestorm on the AoE child only: R_mod 5.76 all the same.
        (
            vec![compression.clone(), radius(Some(AttackRoles::RADIAL))],
            5.608,
            None,
        ),
        // A radius bonus that only the direct impact receives leaves the explosion's radius at 4.0.
        (
            vec![compression.clone(), radius(Some(AttackRoles::NORMAL))],
            4.2,
            None,
        ),
    ] {
        let n_extra = extra.len();
        let mut b = b.clone();
        b.items[ser].effects = serration.iter().cloned().chain(extra).collect();
        let mut bd = build(&w);
        put(&mut bd, 0, id(&b, "Rifle/WeaponDamageAmountMod"), 10);
        let c = cs(&b, &bd, &s);
        let cb = crate::compile::build::compile_build(&b, &c, &bd).expect("L2 compiles");
        let k = cb
            .position(AttackIdx(0))
            .expect("Rocket Impact is a build attack");
        assert!(cb.position(AttackIdx(1)).is_some(), "the child too");
        let n = c
            .mult_slots
            .groups
            .iter()
            .position(|g| g.idx() == gi)
            .expect("a mult slot for primary_compression");
        let row =
            StatKey::Mult(wfd_model::MultSlot::new(u8::try_from(n).expect("slot")).expect("slot"));
        let f = cb.sv[k].to_f64().get(row);
        assert!(close(f, g_f, 1e-9), "{n_extra}: G_F factor {f}");
        let ra = Engine::new(&b).resolve(&c, &cb, AttackIdx(0));
        assert!(close(ra.a, 1.65, 1e-12), "A {}", ra.a);
        assert!(close(ra.g_f, g_f, 1e-9), "{n_extra}: g_f {}", ra.g_f);
        if let Some(y_exp) = y {
            let yv =
                base_scalar_resolved(&ctx, &base_of(&ra), a_buckets(&ra), ra.g_f, &ra.co).at(1.6);
            assert!(close(yv, y_exp, 1e-9), "{n_extra}: Y {yv}");
        }
    }
}
