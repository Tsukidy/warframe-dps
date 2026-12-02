//! The test vectors of spec 09 §19 (TV-09-01 … TV-09-18), one test per vector, through the public functions of
//! `wfd_data::legality` (TV-09-01 through `slot_cost` / `slot_charge`, TV-09-06 through `wfd_model::RankCurve::value`,
//! TV-09-12 through `fuse_valence`, TV-09-13 through `shard_cav`; work-breakdown.md T04). Records the mini fixture lacks
//! are built from the fields the vector states (`support::Fx`); the drains are the PE values the vectors cite.

mod support;

use support::*;
use wfd_data::legality::{
    self, CapacityModel, PickPolarity, SlotCost, TraitRole, check, check_slot, fuse_valence,
    min_forma, min_forma_with, shard_cav, slot_charge, slot_cost,
};
use wfd_model::*;

use Polarity::{Any as ANY, Madurai as M, Naramon as N, Umbra as UMB, Vazarin as V, Zenurik as Z};

fn cost(d: i16, p: Option<Polarity>) -> SlotCost {
    SlotCost {
        drain: d,
        polarity: p.map_or(PickPolarity::Unpolarized, PickPolarity::Polarized),
        default_drain: false,
    }
}

fn has(vs: &[Violation], key: &str) -> bool {
    vs.iter().any(|v| v.key.as_str() == key)
}

fn arg(v: &Violation, name: &str) -> f64 {
    match v.args.get(name) {
        Some(MsgArg::Num(x)) => *x,
        other => panic!("{name}: {other:?}"),
    }
}

fn scenario_mode(gd: &wfd_data::GameData, mode: CapacityMode) -> Scenario {
    let mut s = scenario(gd);
    s.toggles.capacity = mode;
    s
}

fn cap_exceeded(gd: &wfd_data::GameData, b: &Build, mode: CapacityMode) -> Option<f64> {
    check(gd, b, &scenario_mode(gd, mode))
        .iter()
        .find(|v| v.key.as_str() == "cap.exceeded" && v.slots.is_empty())
        .map(|v| arg(v, "used"))
}

// ---------------------------------------------------------------------------------------------------------------

/// TV-09-01: drain and polarity (E-9.12, E-9.14, E-9.15).
#[test]
fn tv_09_01_drain_and_polarity() {
    let mut fx = Fx::mini();
    let point_strike = fx.rifle_mod("point_strike", 4, 5, M);
    let steel_charge = fx.aura("steel_charge", -4, 5, M);
    let gd = fx.gd();
    let serration = fx.item_id("Rifle/WeaponDamageAmountMod");
    let braton = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    // Serration base 4, r = 10.
    let c = slot_cost(&gd, &braton, SlotId::Gen(0), &pick(&gd, serration)).unwrap();
    assert_eq!(c, cost(14, Some(M)));
    assert_eq!(slot_charge(c, Some(M)), 7);
    assert_eq!(slot_charge(c, None), 14);
    assert_eq!(slot_charge(c, Some(N)), 18);
    assert_eq!(slot_charge(c, Some(ANY)), 7);
    // Point Strike base 4, r = 5, a Madurai mod in a Naramon slot.
    let c = slot_cost(&gd, &braton, SlotId::Gen(1), &pick(&gd, point_strike)).unwrap();
    assert_eq!(c.drain, 9);
    assert_eq!(slot_charge(c, Some(N)), 11);
    for (d, want) in [(1, 1), (5, 6), (13, 16), (17, 21)] {
        assert_eq!(slot_charge(cost(d, Some(M)), Some(N)), want, "d = {d}");
    }
    for slot in [None, Some(M), Some(N), Some(ANY), Some(UMB)] {
        assert_eq!(slot_charge(cost(0, Some(M)), slot), 0);
    }
    // Sacrificial Steel (UMB) d = 16 in an ANY slot.
    let steel = fx.item_id("Sacrifice/MeleeSacrificeModA");
    let nikana = build(&gd, fx.weapon_id("PrimeKatana/PrimeNikana"));
    let c = slot_cost(&gd, &nikana, SlotId::Gen(0), &pick(&gd, steel)).unwrap();
    assert_eq!(c, cost(16, Some(UMB)));
    assert_eq!(slot_charge(c, Some(ANY)), 20);
    // Blind Justice base −2, r = 3 (b = 5).
    let bj = fx.item_id("MeleeTrees/KatanaCmbThreeMeleeTree");
    let c = slot_cost(
        &gd,
        &nikana,
        SlotId::Stance,
        &Pick::Stance {
            item: bj,
            combo: ComboKey::new("neutral"),
        },
    )
    .unwrap();
    assert_eq!(c, cost(-5, Some(M)));
    assert_eq!(
        [
            slot_charge(c, Some(M)),
            slot_charge(c, None),
            slot_charge(c, Some(V))
        ],
        [-10, -5, -4]
    );
    // A stance at r = 0 (b = 2) in a mismatched slot.
    assert_eq!(slot_charge(cost(-2, Some(M)), Some(V)), -1);
    // Steel Charge base −4, r = 5 (b = 9).
    let c = slot_cost(
        &gd,
        &braton,
        SlotId::Aura(0),
        &Pick::Aura {
            item: steel_charge,
            rank: 5,
        },
    )
    .unwrap();
    assert_eq!(c.drain, -9);
    assert_eq!(
        (slot_charge(c, Some(M)), slot_charge(c, Some(V))),
        (-18, -7)
    );
    // A pick that does not go into the slot has no capacity inputs.
    assert_eq!(
        slot_cost(&gd, &braton, SlotId::Arcane(0), &pick(&gd, serration)),
        None
    );
    assert_eq!(c.min_charge(), -18);
    assert_eq!(cost(14, Some(M)).min_charge(), 7);
}

/// The eight mods of TV-09-02 in its order (ξ, polarity).
fn braton_mods(fx: &mut Fx) -> Vec<ItemId> {
    vec![
        fx.rifle_mod("serration", 4, 10, M),
        fx.rifle_mod("galvanized_chamber", 6, 10, M),
        fx.rifle_mod("primed_bane_of_grineer", 4, 10, M),
        fx.rifle_mod("point_strike", 4, 5, M),
        fx.rifle_mod("vital_sense", 4, 5, M),
        fx.rifle_mod("hellfire", 6, 5, N),
        fx.rifle_mod("infected_clip", 6, 5, N),
        fx.rifle_mod("hunter_munitions", 4, 5, M),
    ]
}

/// TV-09-02: capacity and minimum Forma, no innate polarities (E-9.16 to E-9.19).
#[test]
fn tv_09_02_capacity_and_minimum_forma() {
    let mut fx = Fx::mini();
    let mods = braton_mods(&mut fx);
    let supplies = fx.item_id("Vigilante/PrimaryVigilanteSuppliesMod");
    let cats = fx.cats(&["Assault Rifle"]);
    let gun_glide = fx.item("Rifle/WeaponDamageAmountMod", "gun_glide", |it, _| {
        it.base_drain = 4;
        it.max_rank = 5;
        it.polarity = Some(M);
        it.compat.categories = cats;
        it.kind = ItemKind::WeaponMod {
            exilus: true,
            augment_of: None,
        };
    });
    let gd = fx.gd();
    let mut b = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    for (i, m) in mods.iter().enumerate() {
        b.r#gen[i] = at_max(&gd, *m);
    }
    // (a) exilus empty.
    let r = min_forma(&gd, &b, CapacityMode::AnyForma);
    assert_eq!(
        (r.capacity, r.forma, r.umbra_forma, r.used),
        (60, Some(6), Some(0), 57)
    );
    assert_eq!(
        cap_exceeded(&gd, &b, CapacityMode::Current),
        Some(93.0),
        "unpolarized U = 93"
    );
    assert_eq!(cap_exceeded(&gd, &b, CapacityMode::AnyForma), None);
    assert_eq!(cap_exceeded(&gd, &b, CapacityMode::Budget(6)), None);
    assert_eq!(
        cap_exceeded(&gd, &b, CapacityMode::Budget(5)),
        Some(61.0),
        "best U with 5 Forma"
    );
    assert_eq!(cap_exceeded(&gd, &b, CapacityMode::Ignore), None);
    // (b) Vigilante Supplies (N, ξ 9) in the Naramon exilus slot.
    b.exilus = at_max(&gd, supplies);
    let r = min_forma(&gd, &b, CapacityMode::AnyForma);
    assert_eq!((r.forma, r.used), (Some(7), 58));
    // (c) Gun Glide (M, ξ 9) in the Naramon exilus slot: the exilus Forma is chosen by the smaller U.
    b.exilus = at_max(&gd, gun_glide);
    let r = min_forma(&gd, &b, CapacityMode::AnyForma);
    assert_eq!((r.forma, r.used), (Some(8), 58));
    // The model over the context equals the report of the completed build (API-13).
    let mains: Vec<(SlotId, SlotCost)> = (0..8)
        .map(|i| {
            let s = SlotId::Gen(i);
            (
                s,
                slot_cost(&gd, &b, s, &pick(&gd, mods[usize::from(i)])).unwrap(),
            )
        })
        .collect();
    let model = CapacityModel::new(&gd, &b, CapacityMode::AnyForma, FormaTypes::all());
    assert_eq!(model.report(&mains), r);
    assert_eq!(
        min_forma_with(&gd, &b, CapacityMode::AnyForma, FormaTypes::all()),
        r
    );
}

/// TV-09-03: an innate polarity, and an infeasible build.
#[test]
fn tv_09_03_innate_polarity_and_infeasible() {
    let mut fx = Fx::mini();
    let lex = fx.weapon("Pistol/AutoPistol", "lex_prime", |w, _| {
        w.polarities = [M].into_iter().collect();
        w.incarnon = None;
    });
    let pistol = |fx: &mut Fx, n: &str, d: i8, r: u8, p: Polarity| {
        fx.wmod(n, ModSlotType::Secondary, &["Pistol"], d, r, Some(p))
    };
    let mods = [
        pistol(&mut fx, "hornet_strike", 4, 10, M),
        pistol(&mut fx, "galvanized_diffusion", 4, 10, M),
        pistol(&mut fx, "pistol_gambit", 4, 5, M),
        pistol(&mut fx, "primed_target_cracker", 4, 10, M),
        pistol(&mut fx, "lethal_torrent", 6, 5, M),
        pistol(&mut fx, "primed_heated_charge", 6, 10, N),
        pistol(&mut fx, "pistol_elementalist", 4, 5, V),
        pistol(&mut fx, "synth_charge", 6, 3, M),
    ];
    let heavy = (0..8)
        .map(|i| fx.rifle_mod(&format!("heavy_{i}"), 6, 10, M))
        .collect::<Vec<_>>();
    let melee_mods = (0..8)
        .map(|i| {
            fx.wmod(
                &format!("melee_heavy_{i}"),
                ModSlotType::Melee,
                &["Melee"],
                6,
                10,
                Some(M),
            )
        })
        .collect::<Vec<_>>();
    let plain_melee = fx.weapon("PrimeKatana/PrimeNikana", "plain_melee", |w, _| {
        w.polarities = Default::default();
    });
    let gd = fx.gd();
    // (a) Lex Prime.
    let mut b = build(&gd, lex);
    for (i, m) in mods.iter().enumerate() {
        b.r#gen[i] = at_max(&gd, *m);
    }
    let r = min_forma(&gd, &b, CapacityMode::AnyForma);
    assert_eq!((r.forma, r.used), (Some(5), 58));
    // (b) eight Madurai mods of drain 16 on a weapon without a stance slot.
    let mut b = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    for (i, m) in heavy.iter().enumerate() {
        b.r#gen[i] = at_max(&gd, *m);
    }
    let r = min_forma(&gd, &b, CapacityMode::AnyForma);
    assert_eq!((r.forma, r.umbra_forma, r.used), (None, None, 64));
    for mode in [
        CapacityMode::Current,
        CapacityMode::AnyForma,
        CapacityMode::Budget(8),
    ] {
        assert!(cap_exceeded(&gd, &b, mode).is_some(), "{mode:?}");
    }
    assert_eq!(cap_exceeded(&gd, &b, CapacityMode::Ignore), None);
    // (c) the same mods on a melee weapon with a maxed stance in a matching stance slot.
    let mut b = build(&gd, plain_melee);
    for (i, m) in melee_mods.iter().enumerate() {
        b.r#gen[i] = at_max(&gd, *m);
    }
    b.stance = Some(StanceId(0));
    let r = min_forma(&gd, &b, CapacityMode::AnyForma);
    assert_eq!((r.forma, r.used), (Some(8), 54));
}

/// An exalted melee weapon with its fixed X-STANCE stance (Zenurik, baseDrain −2, rank 3; 09 §2.3).
fn exalted_blade(fx: &mut Fx) -> (WeaponId, ItemId) {
    let stance_item = ItemId(fx.b.items.len() as u32);
    let stance_id = StanceId(fx.b.stances.len() as u16);
    fx.item(
        "MeleeTrees/KatanaCmbThreeMeleeTree",
        "exalted_blade_stance",
        |it, _| {
            it.polarity = Some(Z);
            it.base_drain = -2;
            it.max_rank = 3;
            it.kind = ItemKind::Stance { stance: stance_id };
        },
    );
    let table = fx.b.stances[0].table;
    fx.b.stances.push(Stance {
        id: stance_id,
        item: stance_item,
        class: MeleeClass::ExaltedWeapon,
        table,
    });
    let tags = fx.tags(&["POWER_WEAPON"]);
    let w = fx.weapon("PrimeKatana/PrimeNikana", "exalted_blade", |w, _| {
        w.slot = WeaponSlot::Exalted;
        w.class = WeaponClass::ExaltedMelee;
        w.traits = WeaponTraits::EXALTED;
        w.riven_class = None;
        w.polarities = Default::default();
        w.stance_polarity = Some(Z);
        w.compat_tags = tags.into_iter().collect();
        if let Some(m) = &mut w.melee {
            m.fixed_stance = Some(stance_id);
        }
    });
    (w, stance_item)
}

/// TV-09-04: stance capacity and exalted capacity (E-9.3, E-9.3a, E-9.15, E-9.16).
#[test]
fn tv_09_04_stance_and_exalted_capacity() {
    let mut fx = Fx::mini();
    let nikana = fx.weapon_id("PrimeKatana/PrimeNikana");
    let unpolarized = fx.weapon("PrimeKatana/PrimeNikana", "nikana_none", |w, _| {
        w.stance_polarity = None
    });
    let vazarin = fx.weapon("PrimeKatana/PrimeNikana", "nikana_v", |w, _| {
        w.stance_polarity = Some(V)
    });
    let (eb, eb_stance) = exalted_blade(&mut fx);
    let gd = fx.gd();
    for (w, beta) in [(nikana, 10), (unpolarized, 5), (vazarin, 4)] {
        let mut b = build(&gd, w);
        b.stance = Some(StanceId(0));
        let r = min_forma(&gd, &b, CapacityMode::Current);
        assert_eq!((r.capacity, r.used), (60, -beta), "{w:?}");
    }
    // (b) Exalted Blade: Catalyst forced, the fixed Zenurik stance gives β = 10.
    let mut b = build(&gd, eb);
    b.item.catalyst = false;
    b.stance = Some(StanceId(gd.bundle().stances.len() as u16 - 1));
    let r = min_forma(&gd, &b, CapacityMode::AnyForma);
    assert_eq!((r.capacity, r.used, r.forma), (60, -10, Some(0)));
    // The same without a stance entry (a build or link that omits the fixed stance): β = 10 in every mode.
    let mut b0 = b.clone();
    b0.stance = None;
    for mode in [CapacityMode::Current, CapacityMode::AnyForma] {
        let r = min_forma(&gd, &b0, mode);
        assert_eq!((r.capacity, r.used), (60, -10), "{mode:?}");
    }
    let c = slot_cost(
        &gd,
        &b,
        SlotId::Stance,
        &Pick::Stance {
            item: eb_stance,
            combo: ComboKey::new("neutral"),
        },
    );
    assert_eq!(c, Some(cost(-5, Some(Z))));
    assert!(
        check_slot(
            &gd,
            &b,
            SlotId::Stance,
            &Pick::Stance {
                item: eb_stance,
                combo: ComboKey::new("neutral")
            }
        )
        .is_empty()
    );
    // Blind Justice in Exalted Blade's stance slot: slot.kind (stance_fixed).
    let bj = fx.item_id("MeleeTrees/KatanaCmbThreeMeleeTree");
    let vs = check_slot(
        &gd,
        &b,
        SlotId::Stance,
        &Pick::Stance {
            item: bj,
            combo: ComboKey::new("neutral"),
        },
    );
    assert_eq!(keys(&vs), ["slot.kind"]);
}

/// TV-09-05: overlevel (E-9.16).
#[test]
fn tv_09_05_overlevel() {
    let fx = Fx::mini();
    let gd = fx.gd();
    let kuva = fx.weapon_id("Karak/KuvaKarak");
    for (rank, catalyst, cap, forma_min) in [
        (40, true, 80, Some(5)),
        (36, true, 72, Some(3)),
        (31, true, 62, Some(1)),
        (40, false, 40, Some(5)),
        (30, true, 60, None),
    ] {
        let mut b = build(&gd, kuva);
        b.item.rank = rank;
        b.item.catalyst = catalyst;
        let r = min_forma(&gd, &b, CapacityMode::AnyForma);
        assert_eq!(
            (r.capacity, r.forma_applied_min),
            (cap, forma_min),
            "rank {rank}"
        );
        assert!(!has(&check(&gd, &b, &scenario(&gd)), "cap.rank"));
    }
    let mut b = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    b.item.rank = 40;
    assert!(has(&check(&gd, &b, &scenario(&gd)), "cap.rank"));
}

/// TV-09-06: rank scaling (E-9.13 through `RankCurve::value`, E-9.12 through `slot_cost`).
#[test]
fn tv_09_06_rank_scaling() {
    let close = |a: f64, b: f64| assert!((a - b).abs() < 5e-7, "{a} vs {b}");
    let lin = RankCurve::Linear;
    close(lin.value(0.80, 7, 10), 0.5818182);
    close(lin.value(0.30, 7, 10), 0.2181818);
    close(
        lin.value(0.80, 7, 10) + 5.0 * lin.value(0.30, 7, 10),
        1.6727273,
    );
    close(lin.value(0.80, 2, 5), 0.40);
    close(1.0 + lin.value(0.30, 2, 5), 1.15);
    close(1.0 + lin.value(0.55, 4, 10), 1.25);
    for (r, want) in [(0, 1.025), (1, 1.05), (2, 1.075), (3, 1.10)] {
        close(1.0 + lin.value(0.10, r, 3), want);
    }
    let internal_bleeding = RankCurve::Table(vec![0.10, 0.15, 0.20, 0.25, 0.30, 0.35]);
    for r in 0..=5u8 {
        close(
            internal_bleeding.value(0.35, r, 5),
            0.10 + 0.05 * f64::from(r),
        );
    }
    close(lin.value(1.65, 3, 10), 0.60);
    close(lin.value(0.30, 2, 5), 0.15);
    close(1.0 + lin.value(0.33, 4, 10), 1.15);
    close(
        RankCurve::Table(vec![0.25, 0.40, 0.55, 0.70, 0.85, 1.00]).value(1.0, 2, 5),
        0.55,
    );
    close(
        RankCurve::Table(vec![0.5, 0.6, 0.7, 0.8, 0.9, 1.0]).value(1.0, 0, 5),
        0.5,
    );
    close(
        RankCurve::Table(vec![0.025, 0.04, 0.055, 0.07, 0.085, 0.10]).value(0.10, 0, 5),
        0.025,
    );
    close(lin.value(0.20, 1, 3), 0.10);
    close(
        RankCurve::Table(vec![80.0, 40.0, 26.0, 20.0]).value(20.0, 1, 3),
        40.0,
    );
    close(
        RankCurve::Table(vec![2.50, 3.0, 3.5, 4.0, 4.5, 5.0]).value(5.0, 0, 5),
        2.50,
    );
    close(1.0 + lin.value(1.50, 0, 5), 1.25);
    close(
        1.0 + RankCurve::Table(vec![2.0, 3.0, 4.0, 5.0, 6.0, 7.0]).value(7.0, 0, 5),
        3.0,
    );
    close(lin.value(3.0, 3, 5), 2.0);
    close(lin.value(3.0, 2, 5), 1.5);
    // Drains: Galvanized Chamber r 10; Blind Justice r 0; Steel Charge r 5; Synth Charge r 3.
    let mut fx = Fx::mini();
    let galv = fx.rifle_mod("galvanized_chamber", 6, 10, M);
    let steel_charge = fx.aura("steel_charge", -4, 5, M);
    let gd = fx.gd();
    let braton = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    let mut nikana = build(&gd, fx.weapon_id("PrimeKatana/PrimeNikana"));
    assert_eq!(
        slot_cost(&gd, &braton, SlotId::Gen(0), &pick(&gd, galv))
            .unwrap()
            .drain,
        16
    );
    let bj = fx.item_id("MeleeTrees/KatanaCmbThreeMeleeTree");
    nikana.stance = Some(StanceId(0));
    nikana.stance_rank = Some(0);
    let st = Pick::Stance {
        item: bj,
        combo: ComboKey::new("neutral"),
    };
    assert_eq!(
        slot_cost(&gd, &nikana, SlotId::Stance, &st).unwrap().drain,
        -2
    );
    let sc = Pick::Aura {
        item: steel_charge,
        rank: 5,
    };
    assert_eq!(
        slot_cost(&gd, &braton, SlotId::Aura(0), &sc).unwrap().drain,
        -9
    );
    let synth = fx.item_id("Synth/PistolSynthChargeMod");
    let furis = build(&gd, fx.weapon_id("Pistol/AutoPistol"));
    assert_eq!(
        slot_cost(&gd, &furis, SlotId::Gen(0), &pick(&gd, synth))
            .unwrap()
            .drain,
        9
    );
}

/// A copy of Braton Prime as another gun of the TV-09-07 table.
fn gun(
    fx: &mut Fx,
    name: &str,
    slot: WeaponSlot,
    class: WeaponClass,
    cats: &[&str],
    tags: &[&str],
    triggers: &[Trigger],
) -> WeaponId {
    let cats = fx.cats(cats);
    let tags = fx.tags(tags);
    fx.weapon("Rifle/BratonPrime", name, |w, _| {
        w.slot = slot;
        w.class = class;
        w.categories = cats;
        w.compat_tags = tags.into_iter().collect();
        let a0 = w.attacks[0].clone();
        w.attacks.clear();
        for t in triggers {
            let mut a = a0.clone();
            a.fire.trigger = *t;
            w.attacks.push(a);
        }
        w.trigger = triggers[0];
    })
}

/// A weapon mod with the compatibility rule of a TV-09-07 row.
#[allow(clippy::too_many_arguments)]
fn cmod(
    fx: &mut Fx,
    name: &str,
    slot_type: ModSlotType,
    cats: &[&str],
    tags: &[&str],
    forbid: &[&str],
    lift: ExaltedLift,
    req: &[&str],
) -> ItemId {
    let id = fx.wmod(name, slot_type, cats, 4, 5, Some(M));
    let tags = fx.tags(tags);
    let forbid = fx.tags(forbid);
    let req = fx.tags(req);
    let it = &mut fx.b.items[id.idx()];
    it.compat.tags = tags.into_iter().collect();
    it.compat.forbid_tags = forbid.into_iter().collect();
    it.compat.exalt_req = req.into_iter().collect();
    it.compat.exalted_lift = lift;
    id
}

/// The first violation key of putting mod `m` into `gen0` of `w` (`None` = legal).
fn fit(gd: &wfd_data::GameData, w: WeaponId, m: ItemId) -> Option<String> {
    fit_build(gd, &build(gd, w), m)
}

fn fit_build(gd: &wfd_data::GameData, b: &Build, m: ItemId) -> Option<String> {
    check_slot(gd, b, SlotId::Gen(0), &pick(gd, m))
        .first()
        .map(|v| v.key.as_str().to_owned())
}

/// TV-09-07: compatibility (E-9.4 to E-9.8, X-EXALT).
#[test]
fn tv_09_07_compatibility() {
    use ModSlotType::{Melee as Mel, Primary as Pri, Secondary as Sec};
    use Trigger::*;
    use WeaponClass as C;
    use WeaponSlot as S;
    let mut fx = Fx::mini();
    // The fixture's Blind Justice carries its NIKANAS_STANCE tag (wave-1 follow-up, T04-1).
    let bj = fx.item_id("MeleeTrees/KatanaCmbThreeMeleeTree");
    // A stance without tags (as the fixture's Blind Justice record was before fixture-mini.6): E-9.8, it never fits.
    let untagged_stance = StanceId(fx.b.stances.len() as u16);
    let untagged = fx.item(
        "MeleeTrees/KatanaCmbThreeMeleeTree",
        "untagged_stance",
        |it, _| {
            it.compat.tags = Default::default();
            it.kind = ItemKind::Stance {
                stance: untagged_stance,
            };
        },
    );
    let mut st = fx.b.stances[0].clone();
    st.id = untagged_stance;
    st.item = untagged;
    fx.b.stances.push(st);
    let none = ExaltedLift::None;
    // Weapons.
    let braton = fx.weapon_id("Rifle/BratonPrime");
    let rubico = fx.weapon_id("FiveShotSniper/FiveShotSniper");
    let paris = fx.weapon_id("Bows/HuntingBow");
    let amprex = fx.weapon_id("ChainLightningRifle");
    let catchmoon = fx.weapon_id("SUModularSecondaryBarrelAPart");
    let lenz = gun(
        &mut fx,
        "lenz",
        S::Primary,
        C::Bow,
        &["Primary", "Rifle", "Bow"],
        &["CRPBOW", "AOE"],
        &[Charge],
    );
    let gaze_p = fx.weapon("SUModularSecondaryBarrelAPart", "gaze_primary", |w, fx| {
        w.slot = S::Primary;
        w.class = C::Rifle;
        w.categories = fx.cats(&["Primary", "Rifle"]);
        w.compat_tags = fx.tags(&["BEAM"]).into_iter().collect();
    });
    let gaze_s = fx.weapon(
        "SUModularSecondaryBarrelAPart",
        "gaze_secondary",
        |w, fx| {
            w.compat_tags = fx.tags(&["BEAM"]).into_iter().collect();
        },
    );
    let catchmoon_p = fx.weapon(
        "SUModularSecondaryBarrelAPart",
        "catchmoon_primary",
        |w, fx| {
            w.slot = S::Primary;
            w.class = C::Shotgun;
            w.categories = fx.cats(&["Primary", "Shotgun"]);
        },
    );
    let lex = gun(
        &mut fx,
        "lex_prime",
        S::Secondary,
        C::Pistol,
        &["Pistol"],
        &[],
        &[Semi],
    );
    let kulstar = gun(
        &mut fx,
        "kulstar",
        S::Secondary,
        C::Pistol,
        &["Pistol"],
        &[],
        &[Semi],
    );
    let knell = gun(
        &mut fx,
        "knell",
        S::Secondary,
        C::Pistol,
        &["Pistol"],
        &["SINGLESHOT"],
        &[Semi],
    );
    let laetum = gun(
        &mut fx,
        "laetum",
        S::Secondary,
        C::Pistol,
        &["Pistol"],
        &[],
        &[Semi, Auto],
    );
    let latron = gun(
        &mut fx,
        "latron",
        S::Primary,
        C::Rifle,
        &["Primary", "Rifle", "Assault Rifle"],
        &[],
        &[Semi, Semi],
    );
    let argonak = gun(
        &mut fx,
        "argonak",
        S::Primary,
        C::Rifle,
        &["Primary", "Rifle", "Assault Rifle"],
        &[],
        &[Auto],
    );
    let nagantaka = gun(
        &mut fx,
        "nagantaka",
        S::Primary,
        C::Crossbow,
        &["Primary", "Rifle", "Bow"],
        &[],
        &[MagBurst],
    );
    let strun = gun(
        &mut fx,
        "strun",
        S::Primary,
        C::Shotgun,
        &["Primary", "Shotgun"],
        &[],
        &[Semi, Semi],
    );
    let hek = gun(
        &mut fx,
        "hek",
        S::Primary,
        C::Shotgun,
        &["Primary", "Shotgun", "Hek"],
        &[],
        &[Semi],
    );
    let kuva_hek = gun(
        &mut fx,
        "kuva_hek",
        S::Primary,
        C::Shotgun,
        &["Primary", "Shotgun", "Hek"],
        &[],
        &[Semi],
    );
    let vaykor_hek = gun(
        &mut fx,
        "vaykor_hek",
        S::Primary,
        C::Shotgun,
        &["Primary", "Shotgun", "Hek"],
        &["SYNDICATEMODBLOCKED"],
        &[Semi],
    );
    let regulators = gun(
        &mut fx,
        "regulators",
        S::Exalted,
        C::ExaltedRanged,
        &["Pistol"],
        &["POWER_WEAPON", "NO_AIM"],
        &[Auto],
    );
    let balefire = gun(
        &mut fx,
        "balefire",
        S::Exalted,
        C::ExaltedRanged,
        &["Pistol"],
        &["POWER_WEAPON", "AOE"],
        &[Charge],
    );
    let artemis = gun(
        &mut fx,
        "artemis_bow",
        S::Exalted,
        C::ExaltedRanged,
        &["Primary", "Rifle", "Bow"],
        &["POWER_WEAPON"],
        &[Charge],
    );
    let neutralizer = gun(
        &mut fx,
        "neutralizer",
        S::Exalted,
        C::ExaltedRanged,
        &["Primary", "Rifle", "Sniper"],
        &["POWER_WEAPON"],
        &[Held],
    );
    let epitaph = gun(
        &mut fx,
        "epitaph",
        S::Secondary,
        C::Pistol,
        &["Pistol"],
        &["SINGLESHOT"],
        &[Charge],
    );
    let (eb, _) = exalted_blade(&mut fx);
    fx.b.weapons[eb.idx()].categories = fx.cats(&["Melee", "Exalted Weapon"]);
    let shadow_clones = fx.weapon("PrimeKatana/PrimeNikana", "shadow_clones", |w, fx| {
        w.slot = S::Exalted;
        w.class = C::ExaltedMelee;
        w.traits = WeaponTraits::EXALTED | WeaponTraits::PSEUDO_EXALTED;
        w.categories = fx.cats(&["Melee", "Exalted Weapon"]);
        w.compat_tags = fx
            .tags(&["POWER_WEAPON", "POWER_WEAPON_LITE", "NO_SLIDE"])
            .into_iter()
            .collect();
    });
    let dragon_nikana = fx.weapon("PrimeKatana/PrimeNikana", "dragon_nikana", |_, _| {});
    let garuda = fx.weapon("PrimeKatana/PrimeNikana", "garuda_talons", |w, fx| {
        w.categories = fx.cats(&["Melee"]);
        w.compat_tags = fx.tags(&["CLAWS_STANCE_STANCE"]).into_iter().collect();
    });
    for (w, mag) in [
        (lex, 8.0),
        (kulstar, 3.0),
        (knell, 1.0),
        (epitaph, 1.0),
        (balefire, 10.0),
    ] {
        if let Some(m) = &mut fx.b.weapons[w.idx()].magazine {
            m.size = mag;
        }
    }
    // Torid with an Incarnon form whose trigger is Held (the Furis line stands in for its Genesis).
    let torid = fx.weapon_id("Bio/BioWeapon");
    {
        let furis_line = fx.b.weapons[fx.weapon_id("Pistol/AutoPistol").idx()]
            .incarnon
            .clone();
        let w = &mut fx.b.weapons[torid.idx()];
        let mut form = w.attacks[0].clone();
        form.roles = AttackRoles::INCARNON_FORM;
        form.fire.trigger = Held;
        form.key = AttackKey {
            slug: "incarnon_form".into(),
            idx: w.attacks.len() as u8,
        };
        w.attacks.push(form);
        w.incarnon = furis_line;
    }
    // Launchers sit under Primary, Rifle, Assault Rifle (09 §3.1); the fixture's Torid carries that chain since T03d
    // (`data/fixtures/tools/history/t03d_2026_12_02.py`), where this test used to set it.
    let launcher_chain = fx.cats(&["Primary", "Rifle", "Assault Rifle"]);
    assert_eq!(fx.b.weapons[torid.idx()].categories, launcher_chain);
    // Kitgun loaders: Zip (tier Lowest, Mag0 5) and Arcroid (Med, 9).
    let loader0 = fx.b.modular.loaders[0].clone();
    let mut loaders = Vec::new();
    for (name, tier) in [("zip", "Lowest"), ("arcroid", "Med")] {
        let mut l = loader0.clone();
        l.unique_name = UniqueName::new(format!("wfd:test/loader/{name}"));
        l.name = NameKey(l.unique_name.0.clone());
        l.key = StableKey(fx.b.stable_keys.iter().map(|(k, _)| k.0).max().unwrap() + 1);
        fx.b.stable_keys.push((l.key, l.unique_name.clone()));
        l.magazine_tier = Some(tier.into());
        loaders.push(fx.b.modular.loaders.len() as u16);
        fx.b.modular.loaders.push(l);
    }
    // Mods.
    let serration = fx.item_id("Rifle/WeaponDamageAmountMod");
    let primed_chamber = cmod(
        &mut fx,
        "primed_chamber",
        Pri,
        &["Sniper"],
        &[],
        &[],
        none.clone(),
        &[],
    );
    let charged_chamber = cmod(
        &mut fx,
        "charged_chamber",
        Pri,
        &["Sniper"],
        &[],
        &[],
        none.clone(),
        &[],
    );
    let tainted_mag = cmod(
        &mut fx,
        "tainted_mag",
        Pri,
        &["Assault Rifle"],
        &[],
        &[],
        none.clone(),
        &[],
    );
    let split_flights = cmod(
        &mut fx,
        "split_flights",
        Pri,
        &["Bow"],
        &[],
        &[
            "CRPBOW",
            "CROSSBOW",
            "GRNBOW",
            "POWER_WEAPON",
            "INFBOW",
            "OMICRUS",
        ],
        none.clone(),
        &[],
    );
    let sinister_reach = cmod(
        &mut fx,
        "sinister_reach",
        Pri,
        &["Primary"],
        &["BEAM"],
        &[],
        none.clone(),
        &[],
    );
    let ruinous_extension = cmod(
        &mut fx,
        "ruinous_extension",
        Sec,
        &["Pistol"],
        &["BEAM"],
        &[],
        none.clone(),
        &[],
    );
    let synth = cmod(
        &mut fx,
        "synth_charge",
        Sec,
        &["Pistol"],
        &[],
        &["SINGLESHOT", "POWER_WEAPON", "SENTINEL_MOD"],
        none.clone(),
        &[],
    );
    fx.b.items[synth.idx()].compat.min_base_magazine = Some(6.0);
    fx.b.items[synth.idx()].compat.magazine_exempt = [kulstar].into_iter().collect();
    let semi_rifle = cmod(
        &mut fx,
        "semi_rifle_cannonade",
        Pri,
        &["Rifle"],
        &["SEMI_AUTO"],
        &["MODULAR_GUN"],
        none.clone(),
        &[],
    );
    let semi_pistol = cmod(
        &mut fx,
        "semi_pistol_cannonade",
        Sec,
        &["Pistol"],
        &["SEMI_AUTO"],
        &[],
        none.clone(),
        &[],
    );
    let semi_shotgun = cmod(
        &mut fx,
        "semi_shotgun_cannonade",
        Pri,
        &["Shotgun"],
        &["SEMI_AUTO"],
        &["MODULAR_GUN"],
        none.clone(),
        &[],
    );
    let scattered_justice = cmod(
        &mut fx,
        "scattered_justice",
        Pri,
        &["Hek"],
        &[],
        &["SYNDICATEMODBLOCKED"],
        none.clone(),
        &[],
    );
    let bite = cmod(
        &mut fx,
        "bite",
        Mel,
        &["Claws"],
        &[],
        &[],
        none.clone(),
        &[],
    );
    let sniper_ammo = cmod(
        &mut fx,
        "sniper_ammo_mutation",
        Pri,
        &["Sniper"],
        &["SNIPER_AMMO", "LAUNCHER_AMMO"],
        &[],
        none.clone(),
        &[],
    );
    fx.b.items[sniper_ammo.idx()].kind = ItemKind::WeaponMod {
        exilus: true,
        augment_of: None,
    };
    let all = ExaltedLift::AllExalted;
    let blood_rush = cmod(
        &mut fx,
        "blood_rush",
        Mel,
        &["Melee"],
        &[],
        &["POWER_WEAPON"],
        all.clone(),
        &[],
    );
    let maiming = cmod(
        &mut fx,
        "maiming_strike",
        Mel,
        &["Melee"],
        &[],
        &["POWER_WEAPON"],
        all.clone(),
        &["NO_SLIDE"],
    );
    let hydraulic = cmod(
        &mut fx,
        "hydraulic_crosshairs",
        Sec,
        &["Pistol"],
        &[],
        &["POWER_WEAPON"],
        all.clone(),
        &["NO_AIM"],
    );
    let energizing = cmod(
        &mut fx,
        "energizing_shot",
        Sec,
        &["Pistol"],
        &[],
        &["AOE", "POWER_WEAPON"],
        all.clone(),
        &[],
    );
    let harkonar = cmod(
        &mut fx,
        "harkonar_scope",
        Pri,
        &["Sniper"],
        &[],
        &["POWER_WEAPON"],
        ExaltedLift::Only(vec![neutralizer]),
        &[],
    );
    let galv_crosshairs = cmod(
        &mut fx,
        "galvanized_crosshairs",
        Sec,
        &["Pistol"],
        &[],
        &["POWER_WEAPON"],
        none.clone(),
        &[],
    );
    let gd = fx.gd();
    let legal = None;
    let is = |k: &str| Some(k.to_owned());
    assert_eq!(fit(&gd, braton, serration), legal);
    assert_eq!(fit(&gd, braton, primed_chamber), is("compat.type"));
    assert_eq!(fit(&gd, rubico, primed_chamber), legal);
    let mut b = build(&gd, rubico);
    b.r#gen[1] = at_max(&gd, charged_chamber);
    assert_eq!(
        fit_build(&gd, &b, primed_chamber),
        legal,
        "Primed Chamber + Charged Chamber"
    );
    assert_eq!(fit(&gd, paris, tainted_mag), is("compat.type"));
    assert_eq!(fit(&gd, lenz, split_flights), is("compat.tags"));
    assert_eq!(fit(&gd, paris, split_flights), legal);
    assert_eq!(fit(&gd, amprex, sinister_reach), legal);
    assert_eq!(fit(&gd, braton, sinister_reach), is("compat.tags"));
    assert_eq!(fit(&gd, gaze_p, sinister_reach), legal);
    assert_eq!(fit(&gd, gaze_s, ruinous_extension), legal);
    assert_eq!(fit(&gd, catchmoon, ruinous_extension), is("compat.tags"));
    assert_eq!(fit(&gd, lex, synth), legal);
    assert_eq!(
        fit(&gd, fx.weapon_id("Pistol/AutoPistol"), synth),
        legal,
        "Furis (35)"
    );
    assert_eq!(fit(&gd, kulstar, synth), legal, "Kulstar (bug list)");
    assert!(fit(&gd, knell, synth).is_some());
    assert_eq!(fit(&gd, epitaph, synth), is("compat.tags"));
    assert_eq!(fit(&gd, balefire, synth), is("compat.tags"));
    for (loader, want) in [(loaders[0], is("compat.magazine")), (loaders[1], None)] {
        let mut b = build(&gd, catchmoon);
        b.variant.kitgun = Some((0, loader));
        assert_eq!(fit_build(&gd, &b, synth), want, "loader {loader}");
    }
    assert_eq!(fit(&gd, latron, semi_rifle), legal);
    assert_eq!(fit(&gd, argonak, semi_rifle), is("compat.semi"));
    assert_eq!(fit(&gd, nagantaka, semi_rifle), is("compat.semi"));
    let mut b = build(&gd, torid);
    b.genesis_installed = true;
    assert_eq!(
        fit_build(&gd, &b, semi_rifle),
        is("compat.semi"),
        "Torid with Genesis"
    );
    b.genesis_installed = false;
    assert_eq!(
        fit_build(&gd, &b, semi_rifle),
        legal,
        "Torid without Genesis (OQ-923)"
    );
    assert_eq!(fit(&gd, lex, semi_pistol), legal);
    assert_eq!(fit(&gd, laetum, semi_pistol), is("compat.semi"));
    assert_eq!(fit(&gd, catchmoon, semi_pistol), legal);
    assert_eq!(fit(&gd, strun, semi_shotgun), legal);
    assert_eq!(fit(&gd, catchmoon_p, semi_shotgun), is("compat.tags"));
    assert_eq!(fit(&gd, hek, scattered_justice), legal);
    assert_eq!(fit(&gd, kuva_hek, scattered_justice), legal);
    assert_eq!(fit(&gd, vaykor_hek, scattered_justice), is("compat.tags"));
    // Blind Justice: stance slot of Nikana Prime, a general slot, Dragon Nikana's stance slot.
    let stance = Pick::Stance {
        item: bj,
        combo: ComboKey::new("neutral"),
    };
    let nikana = fx.weapon_id("PrimeKatana/PrimeNikana");
    assert!(check_slot(&gd, &build(&gd, nikana), SlotId::Stance, &stance).is_empty());
    let untagged_pick = Pick::Stance {
        item: untagged,
        combo: ComboKey::new("neutral"),
    };
    assert_eq!(
        keys(&check_slot(
            &gd,
            &build(&gd, nikana),
            SlotId::Stance,
            &untagged_pick
        )),
        ["compat.tags"]
    );
    assert_eq!(
        keys(&check_slot(
            &gd,
            &build(&gd, nikana),
            SlotId::Gen(0),
            &pick(&gd, bj)
        )),
        ["slot.kind"]
    );
    assert!(check_slot(&gd, &build(&gd, dragon_nikana), SlotId::Stance, &stance).is_empty());
    assert_eq!(fit(&gd, garuda, bite), is("compat.type"));
    let ammo = check_slot(
        &gd,
        &build(&gd, rubico),
        SlotId::Exilus,
        &pick(&gd, sniper_ammo),
    );
    assert!(ammo.is_empty(), "{ammo:?}");
    assert_eq!(fit(&gd, eb, blood_rush), legal);
    assert_eq!(fit(&gd, eb, maiming), legal);
    assert_eq!(fit(&gd, shadow_clones, maiming), is("compat.tags"));
    assert_eq!(fit(&gd, regulators, hydraulic), is("compat.tags"));
    assert_eq!(fit(&gd, balefire, hydraulic), legal);
    assert_eq!(fit(&gd, regulators, energizing), legal);
    assert_eq!(fit(&gd, balefire, energizing), is("compat.tags"));
    assert_eq!(fit(&gd, artemis, energizing), is("compat.type"));
    assert_eq!(fit(&gd, neutralizer, harkonar), legal);
    assert_eq!(fit(&gd, regulators, galv_crosshairs), is("compat.tags"));
}

/// TV-09-08: exclusion and duplicates (E-9.10, E-9.9).
#[test]
fn tv_09_08_exclusion_and_duplicates() {
    let mut fx = Fx::mini();
    let serration = fx.item_id("Rifle/WeaponDamageAmountMod");
    let amalgam = fx.rifle_mod("amalgam_serration", 4, 5, M);
    let split = fx.rifle_mod("split_chamber", 6, 5, M);
    let galv = fx.rifle_mod("galvanized_chamber", 6, 10, M);
    let delay = fx.rifle_mod("critical_delay", 4, 5, M);
    let point = fx.rifle_mod("point_strike", 4, 5, M);
    let caliber = fx.rifle_mod("heavy_caliber", 6, 10, M);
    let eb = fx.rifle_mod("electrified_barrel", 6, 5, N);
    let peb = fx.rifle_mod("primed_electrified_barrel", 6, 10, N);
    let sam = fx.wmod(
        "sniper_ammo_mutation",
        ModSlotType::Primary,
        &["Rifle"],
        2,
        5,
        Some(N),
    );
    let psam = fx.wmod(
        "primed_sniper_ammo_mutation",
        ModSlotType::Primary,
        &["Rifle"],
        2,
        10,
        Some(N),
    );
    fx.b.items[sam.idx()].kind = ItemKind::WeaponMod {
        exilus: true,
        augment_of: None,
    };
    for (a, b) in [
        (serration, amalgam),
        (galv, split),
        (delay, point),
        (peb, eb),
        (psam, sam),
    ] {
        fx.b.items[a.idx()].incompat.push(b);
        if a != peb {
            fx.b.items[b.idx()].incompat.push(a);
        }
    }
    let armaments = fx.item_id("Vigilante/PrimaryVigilanteArmamentsMod");
    let supplies = fx.item_id("Vigilante/PrimaryVigilanteSuppliesMod");
    let gd = fx.gd();
    let braton = fx.weapon_id("Rifle/BratonPrime");
    let pair = |a: ItemId, b: ItemId| {
        let mut bl = build(&gd, braton);
        bl.r#gen[0] = at_max(&gd, a);
        bl.r#gen[1] = at_max(&gd, b);
        keys(&check(&gd, &bl, &scenario(&gd)))
            .into_iter()
            .filter(|k| *k != "cap.exceeded")
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(pair(serration, amalgam), ["excl.pair"]);
    assert_eq!(pair(split, galv), ["excl.pair"]);
    assert_eq!(pair(delay, point), ["excl.pair"]);
    assert!(pair(caliber, serration).is_empty());
    assert!(pair(armaments, split).is_empty());
    assert_eq!(
        pair(eb, peb),
        ["excl.pair"],
        "listed by the Primed mod only"
    );
    assert_eq!(pair(serration, serration), ["dup.mod"]);
    let mut bl = build(&gd, braton);
    bl.exilus = at_max(&gd, supplies);
    assert_eq!(
        keys(&check_slot(&gd, &bl, SlotId::Gen(0), &pick(&gd, supplies))),
        ["dup.mod"]
    );
    bl.exilus = at_max(&gd, sam);
    assert_eq!(
        keys(&check_slot(&gd, &bl, SlotId::Gen(3), &pick(&gd, psam))),
        ["excl.pair"]
    );
    let riven = Riven {
        class: RivenClass::Rifle,
        traits: Default::default(),
        rank: None,
        polarity: None,
        drain: None,
        family: None,
    };
    let mut bl = build(&gd, braton);
    bl.r#gen[0] = Slot::Riven(riven.clone());
    let vs = check_slot(&gd, &bl, SlotId::Gen(1), &Pick::Riven(riven));
    let dup = vs
        .iter()
        .find(|v| v.key.as_str() == "dup.riven")
        .expect("dup.riven");
    assert_eq!(dup.severity, RuleSeverity::IllegalUnverified);
    // Warframe: Arcane Avenger twice; five identical Tauforged Violet shards.
    let avenger = fx.item_id("Defensive/CritChanceOnDamage");
    let violet = fx.item_id("wfd:shard/violet/primary_electricity");
    let mut bl = build(&gd, braton);
    bl.frame.arcanes = [Some((avenger, 5)), Some((avenger, 5))];
    bl.frame.shards = std::array::from_fn(|_| {
        Some(ShardPick {
            item: violet,
            tauforged: true,
        })
    });
    let vs = check(&gd, &bl, &scenario(&gd));
    assert_eq!(keys(&vs), ["dup.arcane"]);
}

fn set_count(gd: &wfd_data::GameData, b: &Build, set: u16) -> u8 {
    legality::set_counts(gd, b)
        .iter()
        .find(|(s, _)| s.0 == set)
        .map_or(0, |(_, n)| *n)
}

/// TV-09-09: set counting (E-9.40, E-9.41).
#[test]
fn tv_09_09_set_counting() {
    let mut fx = Fx::mini();
    // Gladiator's warframe pieces and the Mecha set (the fixture has three Gladiator mods and no Mecha).
    let mut glad_frame = Vec::new();
    for n in ["gladiator_aegis", "gladiator_finesse", "gladiator_resolve"] {
        let id = fx.frame_mod(n, 4, 5, V);
        fx.b.items[id.idx()].set = Some(SetId(0));
        fx.b.sets[0].members.push(id);
        glad_frame.push(id);
    }
    let mecha_set = SetId(fx.b.sets.len() as u16);
    let mut set = fx.b.sets[0].clone();
    set.id = mecha_set;
    set.unique_name = UniqueName::new("wfd:test/set/mecha");
    set.members.clear();
    set.bonus.clear();
    let empowered = fx.aura("mecha_empowered", -2, 5, M);
    let pulse = fx.frame_mod("mecha_pulse", 4, 5, M);
    // E-9.41 reads `Type` (the categories): Mecha Recharge `Kubrow`; Mecha Overdrive `Kubrow Claws`, a beast-claw mod
    // that PE files under MELEE. Tek Assault (`Kavat`) and Hunter Command (`Beast`) for the companion-kind cases.
    let mut companion = Vec::new();
    for (n, slot, ty) in [
        ("mecha_recharge", ModSlotType::Companion, "Kubrow"),
        ("mecha_overdrive", ModSlotType::Melee, "Kubrow Claws"),
    ] {
        companion.push(fx.wmod(n, slot, &[ty], 4, 5, Some(M)));
    }
    let tek_assault = fx.wmod(
        "tek_assault",
        ModSlotType::Companion,
        &["Kavat"],
        4,
        5,
        Some(M),
    );
    let hunter_command = fx.wmod(
        "hunter_command",
        ModSlotType::Companion,
        &["Beast"],
        4,
        5,
        Some(M),
    );
    for id in [tek_assault, hunter_command] {
        fx.b.items[id.idx()].set = Some(mecha_set);
    }
    for id in [empowered, pulse, companion[0], companion[1]] {
        fx.b.items[id.idx()].set = Some(mecha_set);
        set.members.push(id);
    }
    set.noncounting = [empowered].into_iter().collect();
    fx.b.sets.push(set);
    let (eb, _) = exalted_blade(&mut fx);
    let gd = fx.gd();
    let it = |s: &str| fx.item_id(s);
    let vig = 5;
    let mut b = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    b.frame.exilus = at_max(&gd, it("WarframeVigilantePursuitMod"));
    b.frame.r#gen[0] = at_max(&gd, it("WarframeVigilanteVigorMod"));
    b.r#gen[0] = at_max(&gd, it("PrimaryVigilanteArmamentsMod"));
    b.r#gen[1] = at_max(&gd, it("PrimaryVigilanteOffenseMod"));
    b.r#gen[2] = at_max(&gd, it("PrimaryVigilanteFervorMod"));
    b.exilus = at_max(&gd, it("PrimaryVigilanteSuppliesMod"));
    b.companion_set_mods = [it("PrimaryVigilanteArmamentsMod")].into_iter().collect();
    b.companion_kind = CompanionKind::Sentinel;
    assert_eq!(set_count(&gd, &b, vig), 6);
    assert!(
        !has(&check(&gd, &b, &scenario(&gd)), "set.companion"),
        "a robotic-weapon piece on a sentinel"
    );
    let mut no_robotic = b.clone();
    no_robotic.companion_set_mods.clear();
    assert_eq!(set_count(&gd, &no_robotic, vig), 6);
    let mut no_frame = no_robotic.clone();
    no_frame.frame = FrameLoadout::default();
    assert_eq!(set_count(&gd, &no_frame, vig), 4);
    let mut melee = build(&gd, fx.weapon_id("PrimeKatana/PrimeNikana"));
    melee.frame = b.frame.clone();
    assert_eq!(set_count(&gd, &melee, vig), 2, "the primary is holstered");
    let mut twice = no_robotic.clone();
    twice.r#gen[3] = at_max(&gd, it("PrimaryVigilanteArmamentsMod"));
    assert_eq!(set_count(&gd, &twice, vig), 6, "identities counted once");
    // Gladiator.
    let glad = |b: &mut Build, slots: &[(usize, ItemId)]| {
        for (i, m) in slots {
            b.r#gen[*i] = at_max(&gd, *m);
        }
    };
    let (might, rush, vice) = (
        it("MeleeGladiatorMightMod"),
        it("MeleeGladiatorRushMod"),
        it("MeleeGladiatorViceMod"),
    );
    let mut frame = FrameLoadout::default();
    for (i, m) in glad_frame.iter().enumerate() {
        frame.r#gen[i] = at_max(&gd, *m);
    }
    let mut m = build(&gd, fx.weapon_id("PrimeKatana/PrimeNikana"));
    glad(&mut m, &[(0, might), (1, vice), (2, rush)]);
    m.frame = frame.clone();
    assert_eq!(set_count(&gd, &m, 0), 6);
    let mut p = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    p.frame = frame.clone();
    assert_eq!(set_count(&gd, &p, 0), 3);
    let mut two_frame = FrameLoadout::default();
    two_frame.r#gen[0] = at_max(&gd, glad_frame[0]);
    two_frame.r#gen[1] = at_max(&gd, glad_frame[1]);
    let mut e = build(&gd, eb);
    glad(&mut e, &[(0, rush), (1, might)]);
    e.frame = two_frame.clone();
    assert_eq!(set_count(&gd, &e, 0), 4, "an Exalted Blade attack");
    let mut r = build(&gd, fx.weapon_id("PrimeKatana/PrimeNikana"));
    glad(&mut r, &[(0, vice)]);
    r.frame = two_frame;
    assert_eq!(set_count(&gd, &r, 0), 3, "a regular melee attack");
    let mut sac = build(&gd, fx.weapon_id("PrimeKatana/PrimeNikana"));
    glad(
        &mut sac,
        &[(0, it("MeleeSacrificeModA")), (1, it("MeleeSacrificeModB"))],
    );
    assert_eq!(set_count(&gd, &sac, 3), 2);
    // Mecha: Mecha Empowered does not count; declared pieces need the right companion.
    let mut mb = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    mb.frame.auras[0] = at_max(&gd, empowered);
    mb.frame.r#gen[0] = at_max(&gd, pulse);
    assert_eq!(set_count(&gd, &mb, mecha_set.0), 1);
    mb.companion_set_mods = companion.iter().copied().collect();
    mb.companion_kind = CompanionKind::Kubrow;
    assert_eq!(set_count(&gd, &mb, mecha_set.0), 3);
    assert!(!has(&check(&gd, &mb, &scenario(&gd)), "set.companion"));
    mb.companion_kind = CompanionKind::Sentinel;
    assert!(
        has(&check(&gd, &mb, &scenario(&gd)), "set.companion"),
        "Kubrow mods on a sentinel"
    );
    mb.companion_kind = CompanionKind::Predasite;
    assert!(
        !has(&check(&gd, &mb, &scenario(&gd)), "set.companion"),
        "the Kubrow class node covers the Predasite"
    );
    assert_eq!(set_count(&gd, &mb, mecha_set.0), 3);
    mb.companion_kind = CompanionKind::None;
    assert!(has(&check(&gd, &mb, &scenario(&gd)), "set.companion"));
    // E-9.41 companion kinds: one declared piece each.
    let declared = |piece: ItemId, k: CompanionKind| {
        let mut x = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
        x.companion_set_mods = [piece].into_iter().collect();
        x.companion_kind = k;
        !has(&check(&gd, &x, &scenario(&gd)), "set.companion")
    };
    let armaments = it("PrimaryVigilanteArmamentsMod");
    assert!(
        declared(armaments, CompanionKind::Moa),
        "MOAs use robotic weapons"
    );
    assert!(
        !declared(armaments, CompanionKind::Hound),
        "a hound's weapons are melee"
    );
    assert!(declared(tek_assault, CompanionKind::Vulpaphyla));
    assert!(!declared(tek_assault, CompanionKind::Kubrow));
    assert!(
        !declared(hunter_command, CompanionKind::Sentinel),
        "Hunter mods are not for sentinels"
    );
    assert!(declared(hunter_command, CompanionKind::Kavat));
    assert!(!declared(hunter_command, CompanionKind::Moa));
    for k in [
        CompanionKind::Sentinel,
        CompanionKind::Kubrow,
        CompanionKind::Kavat,
        CompanionKind::Predasite,
        CompanionKind::Vulpaphyla,
        CompanionKind::Moa,
        CompanionKind::Hound,
        CompanionKind::None,
    ] {
        assert!(
            !declared(might, k),
            "Gladiator Might (a melee weapon mod) as {k:?}"
        );
    }
}

/// The riven traits of TV-09-10 and TV-09-11 (b of 04 §8.3 as the vectors give them).
fn add_riven_traits(fx: &mut Fx) {
    use RivenColumn::*;
    use RivenUnit::*;
    let heat_template = EffectDef::new(
        Target::Element(ElemSel::Type(DamageType::HEA)),
        ValueExpr::Const(0.0),
    );
    let cold_template = EffectDef::new(
        Target::Element(ElemSel::Type(DamageType::COL)),
        ValueExpr::Const(0.0),
    );
    let toxin_template = EffectDef::new(
        Target::Element(ElemSel::Type(DamageType::TOX)),
        ValueExpr::Const(0.0),
    );
    let mut defs = vec![
        trait_def(
            "critical_chance",
            Percent,
            &[
                (Rifle, 0.016666),
                (Shotgun, 0.01),
                (Pistol, 0.016666),
                (Archgun, 0.0111),
                (Melee, 0.02),
            ],
        ),
        trait_def(
            "multishot",
            Percent,
            &[
                (Rifle, 0.01),
                (Shotgun, 0.0133),
                (Pistol, 0.0133),
                (Archgun, 0.0067),
            ],
        ),
        trait_def(
            "damage",
            Percent,
            &[
                (Rifle, 0.0183333),
                (Shotgun, 0.0183),
                (Pistol, 0.0244),
                (Archgun, 0.0111),
            ],
        ),
        trait_def("melee_damage", Percent, &[(Melee, 0.0183)]),
        trait_def(
            "damage_to_grineer",
            FactionMultiplier,
            &[(Rifle, 0.005), (Melee, 0.005)],
        ),
        trait_def("weapon_recoil", Percent, &[(Rifle, -0.01)]),
        trait_def("zoom", Percent, &[(Rifle, 0.006666)]),
        trait_def("impact", Percent, &[(Rifle, 0.013333)]),
        trait_def("chance_to_gain_combo_count", Percent, &[(Melee, -0.01165)]),
        trait_def("initial_combo", Absolute, &[(Melee, 0.27224)]),
        trait_def("heat", Percent, &[(Rifle, 0.01), (Melee, 0.01)]),
        trait_def("cold", Percent, &[(Rifle, 0.01), (Melee, 0.01)]),
        trait_def("toxin", Percent, &[(Rifle, 0.01), (Melee, 0.01)]),
        trait_def("viral", Percent, &[(Rifle, 0.01), (Melee, 0.01)]),
        trait_def("corrosive", Percent, &[(Rifle, 0.01), (Melee, 0.01)]),
        trait_def("weak_point_damage", Percent, &[(Rifle, 0.025)]),
        trait_def("ammo_efficiency", Percent, &[(Rifle, -0.005)]),
        trait_def("parry_angle", Percent, &[(Melee, 0.009)]),
    ];
    for d in &mut defs {
        match &*d.id {
            "melee_damage" | "heat" | "cold" | "toxin" => d.sign = RivenSign::PositiveOnly,
            "chance_to_gain_combo_count" => d.sign = RivenSign::NegativeOnly,
            "initial_combo" => d.sign = RivenSign::PositiveOnlyUnverified,
            _ => {}
        }
        match &*d.id {
            "heat" => d.template = Some(heat_template.clone()),
            "cold" => d.template = Some(cold_template.clone()),
            "toxin" => d.template = Some(toxin_template.clone()),
            "impact" => {
                d.template = Some(EffectDef::new(
                    Target::Stat(StatKey::Phys(Ips::IMP)),
                    ValueExpr::Const(0.0),
                ))
            }
            "viral" | "corrosive" | "weak_point_damage" | "ammo_efficiency" | "parry_angle" => {
                d.spliced = true
            }
            _ => {}
        }
        if &*d.id == "parry_angle" {
            d.classes = [RivenClass::Melee, RivenClass::Zaw].into_iter().collect();
        }
        if matches!(&*d.id, "weak_point_damage" | "ammo_efficiency") {
            d.classes = [
                RivenClass::Rifle,
                RivenClass::Shotgun,
                RivenClass::Pistol,
                RivenClass::Kitgun,
                RivenClass::Archgun,
            ]
            .into_iter()
            .collect();
        }
    }
    fx.b.rules
        .riven_traits
        .retain(|t| !defs.iter().any(|d| d.id == t.id));
    fx.b.rules.riven_traits.extend(defs);
}

fn riven(class: RivenClass, rank: u8, traits: &[(&str, f64)]) -> Riven {
    Riven {
        class,
        traits: traits
            .iter()
            .map(|(t, v)| RivenTrait {
                trait_id: (*t).into(),
                value: *v,
            })
            .collect(),
        rank: Some(rank),
        polarity: Some(V),
        drain: Some(10),
        family: None,
    }
}

fn close_range(got: &legality::TraitRange, lo: f64, hi: f64) {
    let r = got
        .range
        .as_ref()
        .unwrap_or_else(|| panic!("{} has no range: {got:?}", got.trait_id));
    let ok = |a: f64, b: f64| (a - b).abs() <= 1e-6 + 6e-6 * b.abs();
    assert!(
        ok(r.min, lo) && ok(r.max, hi),
        "{}: [{}, {}] vs [{lo}, {hi}]",
        got.trait_id,
        r.min,
        r.max
    );
}

/// The riven-rule violations of a riven in `gen0` of a build of `w`.
fn riven_violations(gd: &wfd_data::GameData, w: WeaponId, r: &Riven) -> Vec<Violation> {
    check_slot(gd, &build(gd, w), SlotId::Gen(0), &Pick::Riven(r.clone()))
}

/// TV-09-10: riven value ranges (E-9.53 to E-9.56; 04 E-4.18 in binary32).
#[test]
fn tv_09_10_riven_value_ranges() {
    let mut fx = Fx::mini();
    add_riven_traits(&mut fx);
    let deconstructor = fx.weapon("PrimeKatana/PrimeNikana", "deconstructor", |w, _| {
        w.slot = WeaponSlot::Companion;
        w.riven_class = Some(RivenClass::Companion);
        w.riven_family = Some("Deconstructor".into());
    });
    let gd = fx.gd();
    let braton = fx.weapon_id("Rifle/BratonPrime");
    let nikana = fx.weapon_id("PrimeKatana/PrimeNikana");
    let catchmoon = fx.weapon_id("SUModularSecondaryBarrelAPart");
    let rifle = RivenClass::Rifle;
    let r = riven(
        rifle,
        8,
        &[
            ("critical_chance", 2.20),
            ("multishot", 1.30),
            ("damage", -0.95),
        ],
    );
    let rs = legality::riven_range(&gd, braton, &r);
    close_range(&rs[0], 2.004670, 2.450152);
    close_range(&rs[1], 1.202850, 1.470150);
    close_range(&rs[2], -1.078108, -0.882088);
    assert_eq!(
        rs.iter().map(|t| t.role).collect::<Vec<_>>(),
        [
            Some(TraitRole::Positive),
            Some(TraitRole::Positive),
            Some(TraitRole::Negative)
        ]
    );
    assert!(riven_violations(&gd, braton, &r).is_empty());
    for (ms, legal) in [(1.471, true), (1.472, false), (1.50, false)] {
        let r = riven(
            rifle,
            8,
            &[
                ("critical_chance", 2.20),
                ("multishot", ms),
                ("damage", -0.95),
            ],
        );
        assert_eq!(
            !has(&riven_violations(&gd, braton, &r), "riven.range"),
            legal,
            "multishot {ms}"
        );
    }
    let r0 = riven(
        rifle,
        0,
        &[
            ("critical_chance", 0.25),
            ("multishot", 0.13),
            ("damage", -0.10),
        ],
    );
    close_range(
        &legality::riven_range(&gd, braton, &r0)[0],
        0.222741,
        0.272239,
    );
    let f = riven(
        rifle,
        8,
        &[("damage_to_grineer", 0.53), ("critical_chance", 1.8)],
    );
    close_range(&legality::riven_range(&gd, braton, &f)[0], 0.48114, 0.58806);
    assert!(riven_violations(&gd, braton, &f).is_empty());
    let fneg = riven(
        rifle,
        8,
        &[
            ("critical_chance", 2.2),
            ("multishot", 1.3),
            ("damage_to_grineer", -0.25),
        ],
    );
    close_range(
        &legality::riven_range(&gd, braton, &fneg)[2],
        -0.29403,
        -0.24057,
    );
    let wp = riven(
        rifle,
        8,
        &[
            ("weak_point_damage", 3.2),
            ("multishot", 1.3),
            ("damage", -0.95),
        ],
    );
    close_range(
        &legality::riven_range(&gd, braton, &wp)[0],
        3.007125,
        3.675375,
    );
    let recoil = riven(
        rifle,
        8,
        &[
            ("weapon_recoil", -1.30),
            ("multishot", 1.3),
            ("damage", -0.95),
        ],
    );
    let rr = legality::riven_range(&gd, braton, &recoil);
    assert_eq!(rr[0].role, Some(TraitRole::Positive));
    close_range(&rr[0], -1.47015, -1.20285);
    assert!(riven_violations(&gd, braton, &recoil).is_empty());
    let ammo = riven(
        rifle,
        8,
        &[
            ("ammo_efficiency", -0.65),
            ("multishot", 1.3),
            ("damage", -0.95),
        ],
    );
    let ar = legality::riven_range(&gd, braton, &ammo);
    assert_eq!(ar[0].role, Some(TraitRole::Positive));
    close_range(&ar[0], -0.735075, -0.601425);
    assert!(riven_violations(&gd, braton, &ammo).is_empty());
    let melee = RivenClass::Melee;
    let combo = riven(
        melee,
        8,
        &[
            ("critical_chance", 2.6),
            ("melee_damage", 2.4),
            ("chance_to_gain_combo_count", 0.60),
        ],
    );
    let cr = legality::riven_range(&gd, nikana, &combo);
    assert_eq!(cr[2].role, Some(TraitRole::Negative));
    close_range(&cr[2], 0.560528, 0.685090);
    assert!(riven_violations(&gd, nikana, &combo).is_empty());
    let combo_pos = riven(
        melee,
        8,
        &[
            ("critical_chance", 2.6),
            ("melee_damage", 2.4),
            ("chance_to_gain_combo_count", -0.60),
        ],
    );
    assert!(
        has(&riven_violations(&gd, nikana, &combo_pos), "riven.trait"),
        "T3"
    );
    let spliced = riven(
        rifle,
        8,
        &[
            ("viral", 1.0),
            ("critical_chance", 1.70),
            ("multishot", 1.0),
            ("zoom", -0.50),
        ],
    );
    let sr = legality::riven_range(&gd, braton, &spliced);
    close_range(&sr[0], 0.91125, 1.11375);
    close_range(&sr[1], 1.518689, 1.856176);
    close_range(&sr[2], 0.91125, 1.11375);
    close_range(&sr[3], -0.593941, -0.485951);
    assert!(riven_violations(&gd, braton, &spliced).is_empty());
    let kit = riven(
        RivenClass::Kitgun,
        8,
        &[
            ("damage", 1.95),
            ("critical_chance", 1.4),
            ("multishot", 1.0),
        ],
    );
    let kr = legality::riven_range(&gd, catchmoon, &kit);
    close_range(&kr[0], 1.77876, 2.17404);
    assert!(riven_violations(&gd, catchmoon, &kit).is_empty());
    let kit5 = riven(
        RivenClass::Kitgun,
        5,
        &[
            ("damage", 1.3),
            ("critical_chance", 1.0),
            ("multishot", 0.7),
        ],
    );
    close_range(
        &legality::riven_range(&gd, catchmoon, &kit5)[0],
        1.18584,
        1.44936,
    );
    let mcc = riven(melee, 8, &[("critical_chance", 2.0), ("melee_damage", 1.8)]);
    close_range(
        &legality::riven_range(&gd, nikana, &mcc)[0],
        1.92456,
        2.35224,
    );
    let dcc = riven(
        RivenClass::Companion,
        8,
        &[("critical_chance", 2.0), ("melee_damage", 1.8)],
    );
    close_range(
        &legality::riven_range(&gd, deconstructor, &dcc)[0],
        1.92456,
        2.35224,
    );
    assert!(riven_violations(&gd, deconstructor, &dcc).is_empty());
    let md = riven(
        melee,
        8,
        &[
            ("melee_damage", 2.4),
            ("critical_chance", 2.0),
            ("chance_to_gain_combo_count", 0.6),
        ],
    );
    close_range(
        &legality::riven_range(&gd, nikana, &md)[0],
        2.201215,
        2.690374,
    );
    let ic = riven(
        melee,
        8,
        &[
            ("initial_combo", 22.0),
            ("critical_chance", 1.5),
            ("melee_damage", 1.4),
        ],
    );
    close_range(
        &legality::riven_range(&gd, nikana, &ic)[0],
        19.8463,
        24.2566,
    );
    let icn = riven(
        melee,
        8,
        &[
            ("critical_chance", 2.6),
            ("melee_damage", 2.4),
            ("initial_combo", -14.0),
        ],
    );
    let ir = legality::riven_range(&gd, nikana, &icn);
    assert_eq!(ir[2].role, Some(TraitRole::Negative));
    assert_eq!(ir[2].range, None, "a trait that failed T3 has no range");
    let vs = riven_violations(&gd, nikana, &icn);
    let t3 = vs
        .iter()
        .find(|v| v.key.as_str() == "riven.trait")
        .expect("T3");
    assert_eq!(t3.severity, RuleSeverity::IllegalUnverified);
}

/// TV-09-11: riven structure (E-9.50 to E-9.55).
#[test]
fn tv_09_11_riven_structure() {
    let mut fx = Fx::mini();
    add_riven_traits(&mut fx);
    let fam = |fx: &mut Fx, name: &str, base: &str, class: Option<RivenClass>, family: &str| {
        let family = family.to_owned();
        fx.weapon(base, name, move |w, _| {
            w.riven_class = class;
            w.riven_family = Some(family.into());
        })
    };
    let rifle = Some(RivenClass::Rifle);
    let melee = Some(RivenClass::Melee);
    let mk1 = fam(&mut fx, "mk1_braton", "Rifle/BratonPrime", rifle, "Braton");
    let vandal = fam(
        &mut fx,
        "braton_vandal",
        "Rifle/BratonPrime",
        rifle,
        "Braton",
    );
    let mutalist = fam(
        &mut fx,
        "mutalist_cernos",
        "Bows/HuntingBow",
        rifle,
        "Mutalist Cernos",
    );
    let catch_p = fam(
        &mut fx,
        "catchmoon_primary",
        "SUModularSecondaryBarrelAPart",
        Some(RivenClass::Kitgun),
        "Catchmoon",
    );
    let dss1 = fam(
        &mut fx,
        "dark_split_sword_dual",
        "PrimeKatana/PrimeNikana",
        melee,
        "Dark Split-Sword",
    );
    let dss2 = fam(
        &mut fx,
        "dark_split_sword_heavy",
        "PrimeKatana/PrimeNikana",
        melee,
        "Dark Split-Sword",
    );
    let nunchasa = fam(&mut fx, "nunchasa", "Rifle/BratonPrime", rifle, "Nunchasa");
    let (eb, _) = exalted_blade(&mut fx);
    let garuda = fam(
        &mut fx,
        "garuda_talons",
        "PrimeKatana/PrimeNikana",
        None,
        "Garuda Talons",
    );
    let arquebex = fx.weapon("Rifle/BratonPrime", "arquebex", |w, _| {
        w.slot = WeaponSlot::ArchGun;
        w.class = WeaponClass::ArchGun;
        w.traits = WeaponTraits::NECRAMECH;
        w.riven_class = None;
    });
    let deconstructor = fx.weapon("PrimeKatana/PrimeNikana", "deconstructor", |w, _| {
        w.slot = WeaponSlot::Companion;
        w.riven_class = Some(RivenClass::Companion);
        w.riven_family = Some("Deconstructor".into());
    });
    let gd = fx.gd();
    let braton = fx.weapon_id("Rifle/BratonPrime");
    let catchmoon = fx.weapon_id("SUModularSecondaryBarrelAPart");
    let nikana = fx.weapon_id("PrimeKatana/PrimeNikana");
    let rv = |w: WeaponId, r: &Riven| {
        keys(&riven_violations(&gd, w, r))
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let base = riven(
        RivenClass::Rifle,
        8,
        &[
            ("critical_chance", 2.20),
            ("multishot", 1.30),
            ("damage", -0.95),
        ],
    );
    let with_family = |r: &Riven, f: &str| Riven {
        family: Some(f.into()),
        ..r.clone()
    };
    let bound = with_family(&base, "Braton");
    for w in [braton, mk1, vandal] {
        assert!(rv(w, &bound).is_empty(), "{w:?}");
    }
    assert_eq!(
        rv(mutalist, &with_family(&base, "Cernos")),
        ["riven.binding"]
    );
    let shotgun = Riven {
        class: RivenClass::Shotgun,
        ..base.clone()
    };
    assert!(rv(braton, &shotgun).contains(&"riven.binding".to_owned()));
    let kit = with_family(
        &riven(
            RivenClass::Kitgun,
            8,
            &[
                ("damage", 1.95),
                ("critical_chance", 1.4),
                ("multishot", 1.0),
            ],
        ),
        "Catchmoon",
    );
    assert!(rv(catch_p, &kit).is_empty());
    assert!(rv(catchmoon, &kit).is_empty());
    let mel = riven(
        RivenClass::Melee,
        8,
        &[
            ("critical_chance", 2.6),
            ("melee_damage", 2.4),
            ("chance_to_gain_combo_count", 0.6),
        ],
    );
    assert!(rv(dss1, &with_family(&mel, "Dark Split-Sword")).is_empty());
    assert!(rv(dss2, &with_family(&mel, "Dark Split-Sword")).is_empty());
    assert!(rv(nunchasa, &with_family(&base, "Nunchasa")).is_empty());
    for w in [eb, garuda] {
        assert!(rv(w, &mel).contains(&"riven.binding".to_owned()), "{w:?}");
    }
    assert!(rv(arquebex, &base).contains(&"riven.binding".to_owned()));
    let comp = riven(
        RivenClass::Companion,
        8,
        &[
            ("critical_chance", 2.6),
            ("melee_damage", 2.4),
            ("chance_to_gain_combo_count", 0.6),
        ],
    );
    assert!(rv(deconstructor, &comp).is_empty());
    let four = riven(
        RivenClass::Rifle,
        8,
        &[
            ("critical_chance", 1.5),
            ("multishot", 1.0),
            ("damage", 1.2),
            ("zoom", 0.5),
        ],
    );
    assert_eq!(rv(braton, &four), ["riven.layout"]);
    let two_neg = riven(
        RivenClass::Rifle,
        8,
        &[
            ("critical_chance", 2.0),
            ("multishot", 1.2),
            ("damage", -0.9),
            ("zoom", -0.5),
        ],
    );
    assert_eq!(rv(braton, &two_neg), ["riven.layout"]);
    let spliced = riven(
        RivenClass::Rifle,
        8,
        &[
            ("viral", 1.0),
            ("critical_chance", 1.70),
            ("multishot", 1.0),
            ("zoom", -0.50),
        ],
    );
    assert!(rv(braton, &spliced).is_empty());
    let heat_neg = riven(
        RivenClass::Rifle,
        8,
        &[
            ("critical_chance", 2.2),
            ("multishot", 1.3),
            ("heat", -0.40),
        ],
    );
    assert_eq!(rv(braton, &heat_neg), ["riven.trait"]);
    let md_neg = riven(
        RivenClass::Melee,
        8,
        &[
            ("critical_chance", 2.0),
            ("heat", 1.2),
            ("melee_damage", -1.00),
        ],
    );
    assert!(rv(nikana, &md_neg).contains(&"riven.trait".to_owned()));
    assert!(
        rv(braton, &base).is_empty(),
        "Damage −95 % on a gun (T4, UNVERIFIED)"
    );
    let ms_melee = riven(
        RivenClass::Melee,
        8,
        &[("critical_chance", 2.0), ("multishot", 1.0)],
    );
    assert!(
        rv(nikana, &ms_melee).contains(&"riven.trait".to_owned()),
        "T2"
    );
    let two_splices = riven(
        RivenClass::Rifle,
        8,
        &[("viral", 1.0), ("corrosive", 1.0), ("critical_chance", 1.7)],
    );
    assert!(
        rv(braton, &two_splices).contains(&"riven.trait".to_owned()),
        "T5"
    );
    let parry = riven(
        RivenClass::Rifle,
        8,
        &[("parry_angle", 1.0), ("critical_chance", 2.0)],
    );
    assert!(rv(braton, &parry).contains(&"riven.trait".to_owned()), "T2");
    let viral_ct = riven(
        RivenClass::Rifle,
        8,
        &[("viral", 0.82), ("cold", 0.82), ("toxin", 0.82)],
    );
    assert!(
        rv(braton, &viral_ct).is_empty(),
        "{:?}",
        rv(braton, &viral_ct)
    );
    let impact = riven(
        RivenClass::Rifle,
        8,
        &[("impact", 1.8), ("critical_chance", 2.2), ("damage", -0.95)],
    );
    let vs = riven_violations(&gd, braton, &impact);
    assert_eq!(keys(&vs), ["riven.physical"]);
    assert_eq!(vs[0].severity, RuleSeverity::Warning);
}

/// TV-09-12: valence (E-9.70, E-9.71).
#[test]
fn tv_09_12_valence() {
    for (a, b, want) in [
        (520, 400, 572),
        (528, 250, 600),
        (527, 527, 579),
        (480, 300, 528),
        (437, 437, 480),
    ] {
        assert_eq!(fuse_valence(a, b), want, "({a}, {b})");
    }
    let steps = |mut v: u16| {
        let mut n = 0;
        while v != 600 {
            v = fuse_valence(v, v);
            n += 1;
        }
        n
    };
    for (start, n) in [
        (528, 1),
        (480, 2),
        (437, 3),
        (398, 4),
        (362, 5),
        (330, 6),
        (300, 7),
        (273, 8),
        (250, 9),
        (436, 4),
        (272, 9),
    ] {
        assert_eq!(steps(start), n, "{start}");
    }
    let mut fx = Fx::mini();
    let ghoulsaw = fx.weapon("PrimeKatana/PrimeNikana", "kuva_ghoulsaw", |w, _| {
        w.traits = WeaponTraits::KUVA
    });
    let hek = fx.weapon("Karak/KuvaKarak", "kuva_hek", |_, _| {});
    let hema = fx.weapon("Karak/KuvaKarak", "coda_hema", |w, _| {
        w.traits = WeaponTraits::CODA
    });
    let gd = fx.gd();
    let v = |w: WeaponId, v10: Option<u16>| {
        let mut b = build(&gd, w);
        b.variant.progenitor = v10.map(|v10| ProgenitorPick {
            element: DamageType::TOX,
            v10,
        });
        check(&gd, &b, &scenario(&gd))
            .into_iter()
            .filter(|x| x.key.as_str().starts_with("valence."))
            .map(|x| (x.key.as_str().to_owned(), x.severity))
            .collect::<Vec<_>>()
    };
    for ok in [250, 579, 600] {
        assert!(v(hek, Some(ok)).is_empty(), "{ok}");
    }
    for bad in [249, 580, 595, 601] {
        assert_eq!(
            v(hek, Some(bad)),
            [("valence.value".to_owned(), RuleSeverity::Illegal)],
            "{bad}"
        );
    }
    assert!(
        v(ghoulsaw, Some(500)).is_empty(),
        "Kuva Ghoulsaw accepts a valence"
    );
    assert_eq!(
        v(fx.weapon_id("Rifle/BratonPrime"), Some(500)),
        [("valence.weapon".to_owned(), RuleSeverity::Illegal)]
    );
    assert_eq!(
        v(hema, Some(585)),
        [("valence.value".to_owned(), RuleSeverity::IllegalUnverified)]
    );
    assert!(v(hema, Some(600)).is_empty());
    assert_eq!(
        v(hek, None),
        [("valence.unset".to_owned(), RuleSeverity::Warning)]
    );
    let mut b = build(&gd, hek);
    b.variant.progenitor = Some(ProgenitorPick {
        element: DamageType::VIR,
        v10: 600,
    });
    assert!(has(&check(&gd, &b, &scenario(&gd)), "valence.element"));
}

/// TV-09-13: Archon shards (E-9.31).
#[test]
fn tv_09_13_archon_shards() {
    let mut fx = Fx::mini();
    let mk = |fx: &mut Fx, path: &str, color: ShardColor| {
        let id = fx.item("wfd:shard/violet/primary_electricity", path, |it, _| {
            it.kind = ItemKind::Shard {
                color,
                tauforged_factor: 1.5,
            };
        });
        fx.b.items[id.idx()].unique_name = UniqueName::new(format!("wfd:shard/{path}"));
        let key = fx.b.items[id.idx()].key;
        fx.b.stable_keys
            .iter_mut()
            .find(|(k, _)| *k == key)
            .unwrap()
            .1 = UniqueName::new(format!("wfd:shard/{path}"));
        id
    };
    let crimson = mk(&mut fx, "crimson/ability_strength", ShardColor::Crimson);
    let azure = mk(&mut fx, "azure/health", ShardColor::Azure);
    let amber = mk(&mut fx, "amber/casting_speed", ShardColor::Amber);
    let wrong = mk(&mut fx, "crimson/primary_status_chance", ShardColor::Azure);
    let gd = fx.gd();
    let violet = fx.item_id("wfd:shard/violet/primary_electricity");
    let emerald = fx.item_id("wfd:shard/emerald/corrosive_stack");
    let mut b = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    let s = |item, tauforged| Some(ShardPick { item, tauforged });
    b.frame.shards = [
        s(violet, true),
        s(violet, true),
        s(crimson, false),
        s(azure, true),
        s(amber, false),
    ];
    assert!(check(&gd, &b, &scenario(&gd)).is_empty());
    assert_eq!(shard_cav(&gd, &b), 4);
    let six = check_slot(
        &gd,
        &b,
        SlotId::Shard(5),
        &Pick::Shard {
            item: violet,
            tauforged: false,
        },
    );
    assert_eq!(keys(&six), ["shard.count"]);
    let bad = check_slot(
        &gd,
        &b,
        SlotId::Shard(0),
        &Pick::Shard {
            item: wrong,
            tauforged: false,
        },
    );
    assert_eq!(keys(&bad), ["shard.bonus"]);
    b.frame.shards = std::array::from_fn(|_| s(emerald, false));
    assert!(check(&gd, &b, &scenario(&gd)).is_empty(), "repeats allowed");
    assert_eq!(shard_cav(&gd, &b), 0);
}

fn buff(gd: &wfd_data::GameData, item: ItemId, self_cast: bool) -> BuffInstance {
    let _ = gd;
    BuffInstance {
        item,
        params: Default::default(),
        caster: if self_cast {
            Caster::SelfCast
        } else {
            Caster::ally()
        },
    }
}

fn helminth_keys(gd: &wfd_data::GameData, b: &Build, buffs: &[BuffInstance]) -> Vec<String> {
    let mut s = scenario(gd);
    s.buffs = buffs.iter().cloned().collect();
    check(gd, b, &s)
        .into_iter()
        .filter(|v| v.key.as_str().starts_with("helminth."))
        .map(|v| v.key.as_str().to_owned())
        .collect()
}

/// TV-09-14: Helminth (E-9.32).
#[test]
fn tv_09_14_helminth() {
    let mut fx = Fx::mini();
    let vex = fx.item("wfd:buff/roar", "vex_armor", |it, _| {
        it.kind = ItemKind::Buff {
            group: BuffGroup::Ability,
            toggle: None,
            strength_scaled: false,
            duration_scaled: false,
            default_caster: CasterKind::SelfCast,
            subsumable: false,
            inspiration_key: None,
            ability_source: true,
        };
    });
    let gallery = fx.item("wfd:buff/roar", "shooting_gallery", |it, _| {
        it.kind = ItemKind::Buff {
            group: BuffGroup::Ability,
            toggle: None,
            strength_scaled: false,
            duration_scaled: false,
            default_caster: CasterKind::SelfCast,
            subsumable: false,
            inspiration_key: None,
            ability_source: true,
        };
    });
    let rhino = fx.frame_id("Rhino/Rhino");
    let frame_copy = |fx: &mut Fx, name: &str, f: &dyn Fn(&mut Frame)| {
        let mut fr = fx.b.frames[rhino.idx()].clone();
        let un = UniqueName::new(format!("wfd:test/frame/{name}"));
        fr.id = FrameId(fx.b.frames.len() as u16);
        fr.key = StableKey(fx.b.stable_keys.iter().map(|(k, _)| k.0).max().unwrap() + 1);
        fx.b.stable_keys.push((fr.key, un.clone()));
        fr.name = NameKey(un.0.clone());
        fr.unique_name = un;
        f(&mut fr);
        let id = fr.id;
        fx.b.frames.push(fr);
        id
    };
    let chroma = frame_copy(&mut fx, "chroma", &|f| {
        f.helminth_host = Some(vex);
        f.abilities[2].self_buff = Some(vex);
    });
    let mesa = frame_copy(&mut fx, "mesa", &|f| {
        f.helminth_host = None;
        f.abilities[1] = FrameAbility {
            name: NameKey::new("Shatter Shield"),
            self_buff: None,
        };
        f.abilities[2] = FrameAbility {
            name: NameKey::new("Shooting Gallery"),
            self_buff: Some(gallery),
        };
    });
    let gd = fx.gd();
    let roar = fx.item_id("wfd:buff/roar");
    let eclipse = fx.item_id("wfd:buff/eclipse");
    let xata = fx.item_id("wfd:buff/xatas_whisper");
    let toxic_lash = fx.item_id("wfd:buff/toxic_lash");
    let saryn = fx.frame_id("Saryn/Saryn");
    let with = |frame: Option<FrameId>, sub: ItemId, replaced: Option<&str>| {
        let mut b = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
        b.frame.frame = frame;
        b.frame.subsumed = Some(Subsumed {
            ability: sub,
            replaced: replaced.map(Into::into),
        });
        b
    };
    // (a) Rhino, subsumed Eclipse, native Roar self-cast.
    assert_eq!(
        helminth_keys(
            &gd,
            &with(Some(rhino), eclipse, None),
            &[buff(&gd, roar, true)]
        ),
        ["helminth.host"]
    );
    // (b) Saryn, subsumed Roar, native Toxic Lash, both self-cast.
    let b = with(Some(saryn), roar, None);
    assert!(
        helminth_keys(
            &gd,
            &b,
            &[buff(&gd, roar, true), buff(&gd, toxic_lash, true)]
        )
        .is_empty()
    );
    // (c) Chroma, subsumed Roar, an ally-cast Vex Armor.
    assert!(
        helminth_keys(
            &gd,
            &with(Some(chroma), roar, None),
            &[buff(&gd, vex, false)]
        )
        .is_empty()
    );
    // (d) two subsumed abilities: a second `subsumed` entry of the document.
    let mut input: CalcInput = serde_json::from_str(
        &std::fs::read_to_string(mini_dir().join("../scenarios/braton_prime_lancer_l100_sp.json"))
            .unwrap(),
    )
    .unwrap();
    for k in [eclipse, xata] {
        input.build.slots.push(SlotEntry {
            slot: SlotId::Subsumed,
            content: SlotContent::Subsumed {
                ability: gd.bundle().items[k.idx()].key,
                replaced: None,
            },
        });
    }
    let (r, _) = gd.resolve(&input).unwrap();
    assert!(has(&r.violations, "helminth.count"));
    // (e) Mesa, subsumed Xata's Whisper replacing Shatter Shield, native Shooting Gallery.
    let b = with(Some(mesa), xata, Some("Shatter Shield"));
    assert!(helminth_keys(&gd, &b, &[buff(&gd, xata, true), buff(&gd, gallery, true)]).is_empty());
    let b = with(Some(mesa), xata, Some("Shooting Gallery"));
    assert_eq!(
        helminth_keys(&gd, &b, &[buff(&gd, xata, true), buff(&gd, gallery, true)]),
        ["helminth.replaced"]
    );
    // H2 on a host frame with an unrestricted subsumed ability: Rhino, subsumed Nourish replacing Roar while Roar is
    // self-cast. H3 does not apply (Nourish is not in R), so H2 must report the replaced self-cast buff.
    let nourish = fx.item_id("wfd:buff/nourish");
    let b = with(Some(rhino), nourish, Some("Roar"));
    assert_eq!(
        helminth_keys(&gd, &b, &[buff(&gd, roar, true)]),
        ["helminth.replaced"]
    );
    // The same with Eclipse (in R): H3 reports it, and H2 does not report the same host buff a second time.
    let b = with(Some(rhino), eclipse, Some("Roar"));
    assert_eq!(
        helminth_keys(&gd, &b, &[buff(&gd, roar, true)]),
        ["helminth.host"]
    );
    // (f) frame identity unset: only H1 and H5.
    assert!(helminth_keys(&gd, &with(None, eclipse, None), &[buff(&gd, roar, true)]).is_empty());
    // (g) Rhino, subsumed Eclipse, T-13 Roar at its default caster (ally), then self.
    let b = with(Some(rhino), eclipse, None);
    let default_caster = match gd.bundle().items[roar.idx()].kind {
        ItemKind::Buff { default_caster, .. } => default_caster,
        _ => unreachable!(),
    };
    assert_eq!(default_caster, CasterKind::Ally);
    assert!(helminth_keys(&gd, &b, &[buff(&gd, roar, false)]).is_empty());
    assert_eq!(
        helminth_keys(&gd, &b, &[buff(&gd, roar, true)]),
        ["helminth.host"]
    );
    // Two self-cast restricted buffs on a frame that is no host: the Helminth slot would need both (H1).
    let mut b = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    b.frame.frame = Some(saryn);
    assert_eq!(
        helminth_keys(&gd, &b, &[buff(&gd, eclipse, true), buff(&gd, xata, true)]),
        ["helminth.count"]
    );
}

/// TV-09-15: Incarnon (E-9.60).
#[test]
fn tv_09_15_incarnon() {
    let mut fx = Fx::mini();
    let mk1 = fx.weapon("Pistol/AutoPistol", "mk1_furis", |w, _| {
        if let Some(inc) = &mut w.incarnon {
            inc.variant = "mk1_furis".into();
        }
    });
    let afuris = fx.weapon("Pistol/AutoPistol", "afuris", |w, _| w.incarnon = None);
    let laetum = fx.weapon("Pistol/AutoPistol", "laetum", |w, _| {
        if let Some(inc) = &mut w.incarnon {
            inc.native = true;
            inc.tiers[4] = inc.tiers[3].clone();
        }
    });
    let gd = fx.gd();
    let furis = fx.weapon_id("Pistol/AutoPistol");
    let inc = |w: WeaponId, choices: [Option<u8>; 4], genesis: bool| {
        let mut b = build(&gd, w);
        b.incarnon = choices;
        b.genesis_installed = genesis;
        check(&gd, &b, &scenario(&gd))
            .into_iter()
            .filter(|v| v.key.as_str().starts_with("incarnon."))
            .map(|v| v.key.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    let three = [Some(0), Some(1), Some(2), None];
    assert!(inc(furis, three, true).is_empty());
    assert_eq!(
        inc(furis, [Some(0), Some(1), Some(2), Some(0)], true),
        ["incarnon.tier"],
        "T = 4"
    );
    assert!(inc(mk1, three, true).is_empty());
    assert_eq!(
        inc(afuris, [Some(0), None, None, None], false),
        ["incarnon.line"]
    );
    assert_eq!(
        inc(furis, [Some(0), None, None, None], false),
        ["incarnon.form"]
    );
    assert!(
        inc(laetum, [Some(0), Some(1), Some(2), Some(0)], false).is_empty(),
        "native: T = 5"
    );
    // Two perks for inc2: a second `inc2` entry of a document is malformed (one perk per evolution).
    let input = CalcInput {
        v: DOC_VERSION,
        build: BuildDoc {
            slots: vec![
                SlotEntry {
                    slot: SlotId::Inc(2),
                    content: SlotContent::Perk { index: 0 },
                },
                SlotEntry {
                    slot: SlotId::Inc(2),
                    content: SlotContent::Perk { index: 1 },
                },
            ],
            ..BuildDoc::of_weapon(gd.bundle().weapons[furis.idx()].key)
        },
        scenario: ScenarioDoc::against(EnemySetup::new(gd.bundle().enemies[0].key, 100)),
        x: Default::default(),
    };
    let issues = gd.resolve(&input).unwrap_err();
    assert_eq!(issues[0].key.as_str(), "doc.slot_duplicate");
}

/// TV-09-16: arcane slots (E-9.30, E-9.30a).
#[test]
fn tv_09_16_arcane_slots() {
    let mut fx = Fx::mini();
    let imperator = fx.weapon("Rifle/BratonPrime", "imperator", |w, _| {
        w.slot = WeaponSlot::ArchGun;
        w.class = WeaponClass::ArchGun;
        w.riven_class = Some(RivenClass::Archgun);
    });
    let robotic = fx.weapon("Rifle/BratonPrime", "sentinel_rifle", |w, _| {
        w.slot = WeaponSlot::Companion
    });
    let arquebex = fx.weapon("Rifle/BratonPrime", "arquebex", |w, _| {
        w.slot = WeaponSlot::ArchGun;
        w.class = WeaponClass::ArchGun;
        w.traits = WeaponTraits::NECRAMECH;
    });
    let whipclaw = fx.weapon("PrimeKatana/PrimeNikana", "whipclaw", |w, fx| {
        w.slot = WeaponSlot::Exalted;
        w.class = WeaponClass::ExaltedMelee;
        w.traits = WeaponTraits::EXALTED | WeaponTraits::PSEUDO_EXALTED;
        w.compat_tags = fx
            .tags(&["POWER_WEAPON", "POWER_WEAPON_LITE", "NO_FINISHER"])
            .into_iter()
            .collect();
    });
    let regulators = gun(
        &mut fx,
        "regulators",
        WeaponSlot::Exalted,
        WeaponClass::ExaltedRanged,
        &["Pistol"],
        &["POWER_WEAPON", "NO_AIM"],
        &[Trigger::Auto],
    );
    let garuda = fx.weapon("PrimeKatana/PrimeNikana", "garuda_talons", |w, _| {
        w.riven_class = None
    });
    let (eb, _) = exalted_blade(&mut fx);
    let pax = fx.arcane("pax_charge", ArcaneClass::Kitgun, 3, &[]);
    let exodia = fx.arcane("exodia_contagion", ArcaneClass::Zaw, 3, &[]);
    let crescendo = fx.arcane("melee_crescendo", ArcaneClass::Melee, 5, &["NO_FINISHER"]);
    let gd = fx.gd();
    let merciless = fx.item_id("Offensive/PrimaryDamageOnNoMelee");
    let shiver = fx.item_id("SecondaryExtraDamagePerFreezeStack");
    let sec_merciless = fx.item_id("Offensive/OverguardSteal");
    let duplicate = fx.item_id("Offensive/ReplayLightCritHits");
    let arc = |w: WeaponId, slots: [Option<(ItemId, u8)>; 2]| {
        let mut b = build(&gd, w);
        b.arcanes = slots;
        keys(&check(&gd, &b, &scenario(&gd)))
            .into_iter()
            .filter(|k| !k.starts_with("valence") && *k != "cap.exceeded")
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert!(arc(imperator, [Some((merciless, 5)), Some((shiver, 5))]).is_empty());
    assert_eq!(arc(imperator, [Some((shiver, 5)), None]), ["arcane.family"]);
    assert_eq!(
        arc(
            fx.weapon_id("Rifle/BratonPrime"),
            [None, Some((merciless, 5))]
        ),
        ["slot.count"]
    );
    let catchmoon = fx.weapon_id("SUModularSecondaryBarrelAPart");
    assert!(arc(catchmoon, [Some((sec_merciless, 5)), Some((pax, 3))]).is_empty());
    assert_eq!(
        arc(catchmoon, [Some((sec_merciless, 5)), Some((exodia, 3))]),
        ["arcane.family"]
    );
    assert_eq!(arc(robotic, [Some((merciless, 5)), None]), ["slot.count"]);
    assert!(arc(eb, [Some((crescendo, 5)), None]).is_empty());
    assert_eq!(arc(whipclaw, [Some((crescendo, 5)), None]), ["arcane.gate"]);
    assert!(arc(garuda, [Some((duplicate, 5)), None]).is_empty());
    assert!(arc(regulators, [Some((sec_merciless, 5)), None]).is_empty());
    assert_eq!(arc(arquebex, [Some((merciless, 5)), None]), ["slot.count"]);
    assert_eq!(
        arc(
            fx.weapon_id("Rifle/BratonPrime"),
            [Some((merciless, 6)), None]
        ),
        ["rank.range"]
    );
    assert_eq!(arc(catchmoon, [None, Some((pax, 4))]), ["rank.range"]);
    // Warframe: Arcane Avenger + Arcane Fury.
    let mut b = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    b.frame.arcanes = [
        Some((fx.item_id("Defensive/CritChanceOnDamage"), 5)),
        Some((fx.item_id("StrengthAndCritDamageWhenInvisible"), 5)),
    ];
    assert!(check(&gd, &b, &scenario(&gd)).is_empty());
}

/// TV-09-17: Umbra polarities, mode `current` and warframe capacity (E-9.14 to E-9.20).
#[test]
fn tv_09_17_umbra_current_and_warframe() {
    let mut fx = Fx::mini();
    let skiajati = fx.weapon("PrimeKatana/PrimeNikana", "skiajati", |w, _| {
        w.polarities = [UMB, UMB].into_iter().collect();
        w.stance_polarity = Some(M);
    });
    let melee = |fx: &mut Fx, n: &str, d: i8, r: u8| {
        fx.wmod(n, ModSlotType::Melee, &["Melee"], d, r, Some(M))
    };
    let ski_mods = [
        fx.item_id("Sacrifice/MeleeSacrificeModA"),
        fx.item_id("Sacrifice/MeleeSacrificeModB"),
        melee(&mut fx, "primed_reach", 4, 10),
        melee(&mut fx, "blood_rush", 4, 10),
        fx.item_id("Melee/WeaponDamageIfVictimProcActive"),
        melee(&mut fx, "weeping_wounds", 4, 5),
        fx.item_id("Gladiator/MeleeGladiatorMightMod"),
        melee(&mut fx, "primed_fury", 4, 10),
    ];
    let rubico = fx.weapon("FiveShotSniper/FiveShotSniper", "rubico_prime", |w, _| {
        w.polarities = [M, M].into_iter().collect();
        w.exilus_polarity = Some(N);
    });
    let rub_mods = [
        fx.rifle_mod("serration", 4, 10, M),
        fx.rifle_mod("split_chamber", 10, 5, M),
        fx.rifle_mod("point_strike", 4, 5, M),
        fx.rifle_mod("vital_sense", 4, 5, M),
        fx.rifle_mod("hellfire", 6, 5, N),
        fx.rifle_mod("primed_chamber", 4, 3, M),
    ];
    let sam = fx.rifle_mod("sniper_ammo_mutation", 2, 5, N);
    fx.b.items[sam.idx()].kind = ItemKind::WeaponMod {
        exilus: true,
        augment_of: None,
    };
    let umbra_rifle = fx.rifle_mod("umbra_rifle_mod", 6, 10, UMB);
    let umbra_melee = fx.wmod(
        "umbra_melee_mod",
        ModSlotType::Melee,
        &["Melee"],
        6,
        10,
        Some(UMB),
    );
    let plain_melee = fx.weapon("PrimeKatana/PrimeNikana", "plain_melee", |w, _| {
        w.polarities = Default::default()
    });
    let jade_mods = [
        fx.frame_mod("streamline", 4, 5, N),
        fx.frame_mod("continuity", 2, 5, M),
        fx.frame_mod("flow", 4, 5, N),
        fx.frame_mod("umbral_vitality", 6, 10, UMB),
        fx.frame_mod("umbral_intensify", 6, 10, UMB),
        fx.frame_mod("mecha_pulse", 4, 5, M),
        fx.frame_mod("stretch", 4, 5, N),
        fx.frame_mod("redirection", 2, 10, V),
    ];
    let cp = fx.aura("corrosive_projection", -2, 5, N);
    let steel_charge = fx.aura("steel_charge", -4, 5, M);
    let gd = fx.gd();
    // (a) Skiajati.
    let mut b = build(&gd, skiajati);
    for (i, m) in ski_mods.iter().enumerate() {
        b.r#gen[i] = at_max(&gd, *m);
    }
    b.stance = Some(StanceId(0));
    let r = min_forma(&gd, &b, CapacityMode::AnyForma);
    assert_eq!((r.forma, r.umbra_forma, r.used), (Some(3), Some(0), 60));
    assert_eq!(
        cap_exceeded(&gd, &b, CapacityMode::Current),
        Some(81.0),
        "U with 0 Forma"
    );
    // (b), (c) Vinquibus: per-slot charges of an Umbra mod and of Serration.
    let steel = cost(16, Some(UMB));
    assert_eq!(
        [
            slot_charge(steel, Some(ANY)),
            slot_charge(steel, Some(M)),
            slot_charge(steel, None),
            slot_charge(steel, Some(UMB))
        ],
        [20, 20, 16, 8]
    );
    let serr = cost(14, Some(M));
    assert_eq!(
        [
            slot_charge(serr, Some(UMB)),
            slot_charge(serr, Some(ANY)),
            slot_charge(serr, Some(M))
        ],
        [18, 7, 7]
    );
    // Umbra Forma halves an Umbra mod only on a melee weapon (or a warframe); a primary's Forma gives none.
    let mut p = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    p.r#gen[0] = at_max(&gd, umbra_rifle);
    p.item.capacity_override = Some(10);
    assert_eq!(min_forma(&gd, &p, CapacityMode::AnyForma).forma, None);
    let mut m = build(&gd, plain_melee);
    m.r#gen[0] = at_max(&gd, umbra_melee);
    m.item.capacity_override = Some(10);
    let r = min_forma(&gd, &m, CapacityMode::AnyForma);
    assert_eq!((r.forma, r.umbra_forma, r.used), (Some(0), Some(1), 8));
    let r = min_forma_with(
        &gd,
        &m,
        CapacityMode::AnyForma,
        FormaTypes::all() - FormaTypes::UMBRA,
    );
    assert_eq!(r.forma, None, "without Umbra Forma (T-35)");
    // (d) Rubico Prime.
    let mut b = build(&gd, rubico);
    for (i, m) in rub_mods.iter().enumerate() {
        b.r#gen[i] = at_max(&gd, *m);
    }
    b.exilus = at_max(&gd, sam);
    assert_eq!(cap_exceeded(&gd, &b, CapacityMode::Current), None);
    let r = min_forma(&gd, &b, CapacityMode::Current);
    assert_eq!((r.forma, r.used), (Some(0), 55));
    // (e) Jade, frame_complete.
    let jade = fx.frame_id("Choir/Choir");
    let mut b = build(&gd, fx.weapon_id("Rifle/BratonPrime"));
    b.frame.frame = Some(jade);
    b.frame.frame_complete = true;
    for (i, m) in jade_mods.iter().enumerate() {
        b.frame.r#gen[i] = at_max(&gd, *m);
    }
    b.frame.auras = [at_max(&gd, cp), at_max(&gd, steel_charge)];
    let frame_exceeded = |b: &Build, mode: CapacityMode| {
        check(&gd, b, &scenario_mode(&gd, mode))
            .iter()
            .find(|v| v.key.as_str() == "cap.exceeded" && !v.slots.is_empty())
            .map(|v| arg(v, "used"))
    };
    assert_eq!(frame_exceeded(&b, CapacityMode::Current), Some(62.0));
    let w = min_forma(&gd, &b, CapacityMode::AnyForma).warframe.unwrap();
    assert_eq!(
        (w.capacity, w.forma, w.umbra_forma, w.used),
        (60, Some(1), Some(0), 51)
    );
    assert_eq!(frame_exceeded(&b, CapacityMode::AnyForma), None);
    // (f) the auras swapped.
    b.frame.auras = [at_max(&gd, steel_charge), at_max(&gd, cp)];
    assert_eq!(frame_exceeded(&b, CapacityMode::Current), None);
    let w = min_forma(&gd, &b, CapacityMode::AnyForma).warframe.unwrap();
    assert_eq!((w.forma, w.used), (Some(0), 60));
    // (g) frame_complete false: no warframe check.
    b.frame.auras = [at_max(&gd, cp), at_max(&gd, steel_charge)];
    b.frame.frame_complete = false;
    assert_eq!(frame_exceeded(&b, CapacityMode::Current), None);
    assert_eq!(min_forma(&gd, &b, CapacityMode::AnyForma).warframe, None);
}

/// TV-09-18: riven drain defaults (E-9.59, E-9.14).
#[test]
fn tv_09_18_riven_drain_defaults() {
    let mut fx = Fx::mini();
    let mods = braton_mods(&mut fx);
    let gd = fx.gd();
    let braton = fx.weapon_id("Rifle/BratonPrime");
    let b = build(&gd, braton);
    // (a) a riven whose card shows drain 13 at rank 5 (entered at rank 8 with drain 16: ξ0 = 8).
    let entered = Riven {
        rank: Some(5),
        drain: Some(13),
        polarity: Some(M),
        ..riven(RivenClass::Rifle, 5, &[])
    };
    let c = slot_cost(&gd, &b, SlotId::Gen(0), &Pick::Riven(entered)).unwrap();
    assert_eq!(
        (c.drain, slot_charge(c, Some(M)), slot_charge(c, Some(N))),
        (13, 7, 16)
    );
    // (b) imported: no drain, no polarity, rank 8.
    let imported = Riven {
        rank: None,
        drain: None,
        polarity: None,
        ..riven(RivenClass::Rifle, 8, &[])
    };
    let c = slot_cost(&gd, &b, SlotId::Gen(0), &Pick::Riven(imported.clone())).unwrap();
    assert_eq!(
        c,
        SlotCost {
            drain: 18,
            polarity: PickPolarity::Unknown,
            default_drain: true
        }
    );
    assert_eq!(
        [
            slot_charge(c, None),
            slot_charge(c, Some(M)),
            slot_charge(c, Some(ANY))
        ],
        [18, 23, 23]
    );
    let mut one = b.clone();
    one.r#gen[0] = Slot::Riven(imported.clone());
    one.item.capacity_override = Some(17);
    assert_eq!(
        min_forma(&gd, &one, CapacityMode::AnyForma).forma,
        None,
        "a Forma gives none (18), never 9"
    );
    // (c) TV-09-02 (a) with Hunter Munitions replaced by that riven.
    let mut full = b.clone();
    for (i, m) in mods.iter().enumerate().take(7) {
        full.r#gen[i] = at_max(&gd, *m);
    }
    full.r#gen[7] = Slot::Riven(imported);
    assert_eq!(cap_exceeded(&gd, &full, CapacityMode::Current), Some(102.0));
    for mode in [CapacityMode::AnyForma, CapacityMode::Budget(8)] {
        assert!(cap_exceeded(&gd, &full, mode).is_some(), "{mode:?}");
    }
    assert_eq!(cap_exceeded(&gd, &full, CapacityMode::Ignore), None);
    let r = min_forma(&gd, &full, CapacityMode::AnyForma);
    assert_eq!((r.forma, r.used), (None, 62));
    assert_eq!(
        r.riven_defaults,
        [wfd_model::api::RivenDefault {
            slot: SlotId::Gen(7),
            drain: true,
            polarity: true
        }]
    );
}
