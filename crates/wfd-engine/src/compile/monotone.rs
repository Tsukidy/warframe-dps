//! Per-scenario slot classes (engine.md §3; domain-model.md §10; optimizer.md §4). The declared class of a stat row
//! holds only while nothing reads the slot's quantity in a non-monotone way: this module collects every *reader* of
//! the scenario and of the candidate pool and downgrades the slots feeding the read quantity to `Unknown`, unless the
//! reader is monotone (upward-closed predicate and non-negative gated value). Data-independent code in one function;
//! one fixture per reader kind (`tests/monotone_readers.rs`, T15c; testing.md §2.3). Owner: T06.

use smallvec::SmallVec;
use wfd_model::{
    AttackPred, Cond, CounterReset, CritOutcome, EffectDef, Mechanic, Monotone, N_STATS,
    OutcomeFilter, Per, ProcEvent, ProcOutcome, ResolvedCurve, ResolvedStat, StatKey, StatusType,
    Target, TargetPred, TierCond, TriggerId,
};

use crate::compile::pick::CompiledItem;
use crate::compile::scenario::CompiledScenario;
use crate::stats::EffectRef;

/// A trigger, gate, condition, mechanic parameter or `per` scalar that reads an outcome a slot feeds
/// (domain-model.md §10 reader table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Reader {
    /// The quantity read.
    pub reads: ReadQuantity,
    /// Upward-closed predicate in the read quantity and non-negative gated value: causes no downgrade.
    pub monotone: bool,
    /// The effect that reads.
    pub source: EffectRef,
}

/// The quantities a reader can read (domain-model.md §10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadQuantity {
    /// The crit-tier outcome of an instance (downgrades `cc_*`, `tier_raise`; and `cd_*` when `crit_damage`).
    CritTier {
        /// The reader also reads crit damage.
        crit_damage: bool,
    },
    /// The proc outcome of an instance (downgrades `sc_*`, `status_dur`, `forced.*`).
    ProcOutcome,
    /// Schedule marks: first or last shot, reload, reloaded fraction (downgrades `magazine`, `magazine_flat`,
    /// `ammo_eff`, `fire_rate`, `reload_speed`, `charge_rate`).
    ScheduleMark,
    /// A resolved stat through `Per::Resolved` or `Cond::Attack`, or the final CC through a nonzero `cd_base_cond`
    /// (Prelude of Might: CDM0c while CC < θ_P, 02 E-2.5; contract review ENG-R7) (downgrades the slots that feed it).
    Resolved(ResolvedStat),
}

/// The slot classes of a scenario given the candidate pool, and the readers held by candidates (the optimizer's
/// coupled candidates). Readers held by `cs.fixed` downgrade for the whole search (domain-model.md §10). T06.
///
/// The classes start from the declared class of every registry row; each non-monotone reader of the scenario's fixed
/// sources (`CompiledScenario.fixed_readers`) and of the pool's items downgrades the slots that feed its quantity
/// ([`fed_slots`]) to `Unknown` (a `None` slot stays `None`). The returned readers are the pool's non-monotone ones,
/// deduplicated, in pool order: in the optimizer's branch that includes none of their holders the slots keep `Inc`
/// (call this again with that branch's pool).
pub fn monotone_classes(
    cs: &CompiledScenario,
    pool: &[CompiledItem],
) -> ([Monotone; N_STATS], SmallVec<[Reader; 4]>) {
    let mut classes = declared_classes();
    let mut held: SmallVec<[Reader; 4]> = SmallVec::new();
    for r in &cs.fixed_readers {
        if !r.monotone {
            downgrade(&mut classes, r.reads);
        }
    }
    for item in pool {
        for r in &item.readers {
            if !r.monotone {
                downgrade(&mut classes, r.reads);
                if !held.contains(r) {
                    held.push(*r);
                }
            }
        }
    }
    (classes, held)
}

/// The declared class of every slot (the registry, domain-model.md §10).
pub fn declared_classes() -> [Monotone; N_STATS] {
    let mut out = [Monotone::None; N_STATS];
    for row in wfd_model::STAT_ROWS.iter() {
        let start = usize::from(row.offset);
        for c in out.iter_mut().skip(start).take(usize::from(row.slots)) {
            *c = row.monotone;
        }
    }
    out
}

fn downgrade(classes: &mut [Monotone; N_STATS], q: ReadQuantity) {
    for k in fed_slots(q) {
        let c = &mut classes[k.index()];
        if *c != Monotone::None {
            *c = Monotone::Unknown;
        }
    }
}

/// The slots that feed a read quantity (domain-model.md §10 table, "Slots downgraded").
pub fn fed_slots(q: ReadQuantity) -> Vec<StatKey> {
    use StatKey::*;
    let cc = [CcBaseAdd, CcRel, CcAbs, CcFloor, CcFinalMul, CcSet];
    let cd = [
        CdBaseAdd,
        CdBaseCond,
        CdBaseCondThr,
        CdRel,
        CdAbs,
        CdFieldMul,
        DoughtyRank,
    ];
    let sc = [ScBaseAdd, ScRel, ScAbs, ScMul, ScSet];
    let mut out: Vec<StatKey> = Vec::new();
    match q {
        ReadQuantity::CritTier { crit_damage } => {
            out.extend(cc);
            out.push(TierRaise);
            if crit_damage {
                out.extend(cd);
            }
        }
        ReadQuantity::ProcOutcome => {
            out.extend(sc);
            out.push(StatusDur);
            for s in StatusType::ALL {
                out.push(StatusDurType(*s));
                out.push(Forced(*s));
            }
        }
        ReadQuantity::ScheduleMark => {
            out.extend([
                Magazine,
                MagazineFlat,
                AmmoEff,
                FireRate,
                ReloadSpeed,
                ChargeRate,
                // ΠM_fr feeds the fire rate like `fire_rate` (06 E-6.2; row of CONTRACTS.md "T19").
                FireMult,
            ]);
        }
        ReadQuantity::Resolved(stat) => match stat {
            ResolvedStat::Cc => {
                out.extend(cc);
            }
            ResolvedStat::Cd => out.extend(cd),
            ResolvedStat::Sc => out.extend(sc),
            ResolvedStat::ScOf(_) => {
                out.extend(sc);
                for s in StatusType::ALL {
                    out.push(Forced(*s));
                }
            }
            ResolvedStat::Multishot => out.extend([Multishot, MultishotBaseAdd]),
            ResolvedStat::FireRate => out.push(FireRate),
            ResolvedStat::Magazine | ResolvedStat::MagazineNormalForm => {
                out.extend([Magazine, MagazineFlat]);
            }
            ResolvedStat::ReloadTime => out.push(ReloadSpeed),
            ResolvedStat::AttackSpeed => out.push(AttackSpeed),
            ResolvedStat::ComboDuration => out.extend([ComboDur, ComboDurFlat]),
            ResolvedStat::InitialCombo => out.push(InitialCombo),
            ResolvedStat::BaseTotal => out.push(IncarnonFlat),
            ResolvedStat::Radius => out.push(Radius),
        },
    }
    out
}

/// Whether a resolved-stat curve is non-decreasing on x ≥ 0 (domain-model.md §10: a monotone `Per::Resolved`).
fn curve_nondecreasing(c: &ResolvedCurve) -> bool {
    match c {
        ResolvedCurve::Step { step } => *step > 0.0,
        ResolvedCurve::Pow { scale, exp } => *scale >= 0.0 && *exp >= 0.0,
    }
}

/// The readers one effect holds as compiled (domain-model.md §10 reader table). `dynamic` = the effect stays dynamic
/// in this scenario (a class (b) trigger under `simulated`, a simulated predicate, a schedule term): a trigger or a
/// predicate read only then reads an outcome; static scalars, `cd_base_cond` and mechanics read in every mode.
/// `nonneg` = every value the reader gates is non-negative (the second half of the monotone rule).
pub fn effect_readers(
    eff: &EffectDef,
    source: EffectRef,
    dynamic: bool,
    nonneg: bool,
    out: &mut SmallVec<[Reader; 1]>,
) {
    let mut push = |reads: ReadQuantity, monotone: bool| {
        let r = Reader {
            reads,
            monotone: monotone && nonneg,
            source,
        };
        if !out.contains(&r) {
            out.push(r);
        }
    };
    let tier = ReadQuantity::CritTier { crit_damage: false };
    let mut conds: Vec<&Cond> = vec![&eff.when];
    if let Some(g) = eff.stacks.as_ref().and_then(|s| s.gain_on.as_ref()) {
        conds.push(g);
    }
    let mut stack: Vec<&Cond> = conds;
    while let Some(c) = stack.pop() {
        match c {
            Cond::All(v) | Cond::Any(v) => stack.extend(v.iter()),
            Cond::Trigger { trigger, .. } if dynamic => match trigger {
                TriggerId::OnTier1Crit => push(tier, false),
                TriggerId::OnPlainHit => {
                    push(tier, false);
                    push(ReadQuantity::ProcOutcome, false);
                }
                TriggerId::OnCrit | TriggerId::OnBigCrit => push(tier, true),
                TriggerId::OnStatus(_) | TriggerId::OnAnyStatus => {
                    push(ReadQuantity::ProcOutcome, true)
                }
                TriggerId::OnReload
                | TriggerId::OnReloadFromEmpty
                | TriggerId::FirstShot
                | TriggerId::LastShot => push(ReadQuantity::ScheduleMark, false),
                _ => {}
            },
            Cond::Shot(_) => push(ReadQuantity::ScheduleMark, false),
            Cond::Target(TargetPred::DistinctBelow(_)) if dynamic => {
                push(ReadQuantity::ProcOutcome, false)
            }
            Cond::Target(TargetPred::HasStatus(_) | TargetPred::StatusCountAtLeast(_))
                if dynamic =>
            {
                push(ReadQuantity::ProcOutcome, true)
            }
            Cond::Attack(AttackPred::StatBelow { stat, .. }) => {
                push(ReadQuantity::Resolved(*stat), false)
            }
            Cond::Attack(AttackPred::StatAtLeast { stat, .. }) => {
                push(ReadQuantity::Resolved(*stat), true)
            }
            _ => {}
        }
    }
    // Hit-outcome gates (domain-model.md §10: they read the instance's crit tier and procs) in every mode: the gate is
    // per instance whatever T-02 says (§12.2).
    let gates = std::iter::once(&eff.scope)
        .chain(eff.scope_factor.iter().map(|f| &f.when))
        .filter_map(|sc| sc.hit.outcome.as_ref());
    for o in gates {
        outcome_readers(o, &mut push);
    }
    for p in &eff.per {
        match p {
            Per::Resolved { stat, curve } => {
                push(ReadQuantity::Resolved(*stat), curve_nondecreasing(curve))
            }
            Per::ReloadedFraction if dynamic => push(ReadQuantity::ScheduleMark, false),
            _ => {}
        }
    }
    match &eff.target {
        // Prelude of Might: CDM0c while the final CC is below θ_P (02 E-2.5; contract review ENG-R7).
        Target::Stat(StatKey::CdBaseCond) => push(ReadQuantity::Resolved(ResolvedStat::Cc), false),
        Target::Mechanic(m) => match m {
            Mechanic::RepeatHit(p) => push(tier, tier_upward(&p.on)),
            Mechanic::RandomMultiplier(p) => push(tier, tier_upward(&p.on)),
            Mechanic::ProcOnEvent(p) => {
                match p.on {
                    ProcEvent::CritInstance => push(tier, true),
                    ProcEvent::Tier1Crit => push(tier, false),
                    ProcEvent::Proc => push(ReadQuantity::ProcOutcome, true),
                    ProcEvent::Hit => {}
                }
                if !p.chance_if.is_empty() {
                    push(ReadQuantity::Resolved(ResolvedStat::FireRate), false);
                }
            }
            Mechanic::CounterBonus(p) => match p.reset_on {
                Some(CounterReset::CritTierAtLeast(_)) => push(tier, false),
                Some(CounterReset::Reload) => push(ReadQuantity::ScheduleMark, false),
                _ => {}
            },
            Mechanic::ProcAfterTicks(_)
            | Mechanic::StackPresentStatuses(_)
            | Mechanic::FlatDamageOnProc(_) => push(ReadQuantity::ProcOutcome, true),
            Mechanic::ExtraHit(_) | Mechanic::ConvertDamage(_) | Mechanic::SpawnAttack(_) => {}
        },
        _ => {}
    }
}

/// The readers of one hit-outcome gate: the crit-tier part is upward-closed only as `at_least(k ≥ 1)`; the proc part
/// only as `some` (domain-model.md §10 "upward-closed predicate").
fn outcome_readers(o: &OutcomeFilter, push: &mut impl FnMut(ReadQuantity, bool)) {
    match o.crit {
        CritOutcome::Any => {}
        CritOutcome::AtLeast(k) => push(ReadQuantity::CritTier { crit_damage: false }, k >= 1),
        CritOutcome::None | CritOutcome::Exactly(_) => {
            push(ReadQuantity::CritTier { crit_damage: false }, false)
        }
    }
    match o.status {
        ProcOutcome::Any => {}
        ProcOutcome::Some => push(ReadQuantity::ProcOutcome, true),
        ProcOutcome::None => push(ReadQuantity::ProcOutcome, false),
    }
}

/// A tier condition that is upward-closed (k ≥ m with m ≥ 1).
fn tier_upward(t: &TierCond) -> bool {
    matches!(t, TierCond::CritTierAtLeast(k) if *k >= 1)
}

#[cfg(test)]
mod tests {
    //! One fixture per reader kind of domain-model.md §10 (the property tests with score counterexamples are T15c's
    //! `tests/monotone_readers.rs`).

    use super::*;
    use crate::compile::testkit::{build, cs, mini, scenario, weapon};
    use wfd_model::{ConditionMode, Pick};

    fn classes_with(
        mode: ConditionMode,
        w: &str,
        suffix: &str,
    ) -> ([Monotone; N_STATS], SmallVec<[Reader; 4]>) {
        let b = mini();
        let wp = weapon(&b, w);
        let it = crate::compile::testkit::item(&b, suffix);
        let pick = Pick::Mod {
            item: it.id,
            rank: it.max_rank,
            params: SmallVec::new(),
        };
        let mut bd = build(wp);
        crate::compile::testkit::put(&mut bd, 0, it.id, it.max_rank);
        let enemy = b.enemies[0].unique_name.as_str().to_owned();
        let c = cs(&b, &bd, &scenario(&b, &enemy, mode));
        let item = crate::compile::pick::compile_pick(&b, &c, &pick);
        // The branch without the reader keeps the declared classes.
        let (bare, none) = monotone_classes(&c, &[]);
        assert_eq!(bare, declared_classes());
        assert!(none.is_empty());
        monotone_classes(&c, std::slice::from_ref(&item))
    }

    fn class(c: &[Monotone; N_STATS], k: StatKey) -> Monotone {
        c[k.index()]
    }

    #[test]
    fn compile_monotone_crit_tier_readers_downgrade_cc() {
        // Devouring Attrition (random_multiplier on tier 0) and Melee Duplicate (repeat_hit on tier 1): non-monotone.
        for (w, item) in [
            ("Rifle/BratonPrime", "phenmor/devouring_attrition"),
            (
                "Swords/PrimeKatana/PrimeNikana",
                "Offensive/ReplayLightCritHits",
            ),
        ] {
            let (c, readers) = classes_with(ConditionMode::AllMax, w, item);
            assert_eq!(class(&c, StatKey::CcRel), Monotone::Unknown, "{item}");
            assert_eq!(class(&c, StatKey::TierRaise), Monotone::Unknown, "{item}");
            assert_eq!(
                class(&c, StatKey::CdRel),
                Monotone::Inc,
                "{item}: crit damage not read"
            );
            assert_eq!(readers.len(), 1);
            assert!(!readers[0].monotone);
        }
        // Hunter Munitions (on crit instances, non-negative chance) is monotone: no downgrade.
        let (c, readers) = classes_with(
            ConditionMode::AllMax,
            "Rifle/BratonPrime",
            "Hunter/PrimaryHunterMunitionsMod",
        );
        assert_eq!(class(&c, StatKey::CcRel), Monotone::Inc);
        assert!(readers.is_empty());
    }

    #[test]
    fn compile_monotone_proc_outcome_readers_downgrade_sc() {
        // Overwhelming Attrition (`on_plain_hit`) reads tiers and procs only when it is dynamic (simulated).
        let (c, _) = classes_with(
            ConditionMode::Simulated,
            "Rifle/BratonPrime",
            "laetum/overwhelming_attrition",
        );
        assert_eq!(class(&c, StatKey::ScRel), Monotone::Unknown);
        assert_eq!(class(&c, StatKey::StatusDur), Monotone::Unknown);
        assert_eq!(class(&c, StatKey::CcAbs), Monotone::Unknown);
        let (c, _) = classes_with(
            ConditionMode::AllMax,
            "Rifle/BratonPrime",
            "laetum/overwhelming_attrition",
        );
        assert_eq!(
            class(&c, StatKey::ScRel),
            Monotone::Inc,
            "a constant under all_max reads nothing"
        );
        // A `distinct_below` predicate (Spiteful Defilement) under simulated.
        let (c, _) = classes_with(
            ConditionMode::Simulated,
            "Rifle/BratonPrime",
            "phenmor/spiteful_defilement",
        );
        assert_eq!(class(&c, StatKey::ScAbs), Monotone::Unknown);
    }

    #[test]
    fn compile_monotone_schedule_mark_readers_downgrade_timing() {
        // Primed Chamber (first shot of a magazine): a larger magazine means fewer first shots.
        let (c, readers) = classes_with(
            ConditionMode::AllMax,
            "Rifle/BratonPrime",
            "Rifle/EventSniperReloadDamageMod",
        );
        for k in [
            StatKey::Magazine,
            StatKey::MagazineFlat,
            StatKey::AmmoEff,
            StatKey::FireRate,
            StatKey::ReloadSpeed,
            StatKey::ChargeRate,
        ] {
            assert_eq!(class(&c, k), Monotone::Unknown, "{k}");
        }
        assert_eq!(class(&c, StatKey::BaseDmg), Monotone::Inc);
        assert_eq!(readers[0].reads, ReadQuantity::ScheduleMark);
    }

    #[test]
    fn compile_monotone_resolved_readers() {
        // Prelude of Might: CDM0c while CC < θ_P reads the final CC (ENG-R7): non-monotone.
        let (c, readers) = classes_with(
            ConditionMode::AllMax,
            "Pistol/AutoPistol",
            "furis/prelude_of_might",
        );
        assert_eq!(class(&c, StatKey::CcRel), Monotone::Unknown);
        assert_eq!(readers[0].reads, ReadQuantity::Resolved(ResolvedStat::Cc));
        // Plated Round: `Per::Resolved` with a non-decreasing curve is monotone; its reloaded fraction under simulated is
        // a schedule mark (non-monotone).
        let b = mini();
        let it = crate::compile::testkit::item(&b, "Offensive/PrimaryDamagePerAmmoOnReload");
        let mut out: SmallVec<[Reader; 1]> = SmallVec::new();
        let r = EffectRef {
            item: it.id,
            effect: 0,
        };
        effect_readers(&it.effects[0], r, false, true, &mut out);
        assert_eq!(out.len(), 1);
        assert!(out[0].monotone);
        assert_eq!(
            out[0].reads,
            ReadQuantity::Resolved(ResolvedStat::MagazineNormalForm)
        );
        out.clear();
        effect_readers(&it.effects[0], r, true, true, &mut out);
        assert!(
            out.iter()
                .any(|x| x.reads == ReadQuantity::ScheduleMark && !x.monotone)
        );
        assert_eq!(
            fed_slots(ReadQuantity::Resolved(ResolvedStat::MagazineNormalForm)),
            vec![StatKey::Magazine, StatKey::MagazineFlat]
        );
    }

    #[test]
    fn compile_monotone_l0_applies_the_build_pool() {
        // The calculator's L0 classes include the readers of the build's own picks.
        let b = mini();
        let w = weapon(&b, "Rifle/BratonPrime");
        let it = crate::compile::testkit::item(&b, "phenmor/devouring_attrition");
        let mut bd = build(w);
        crate::compile::testkit::put(&mut bd, 0, it.id, 0);
        let enemy = b.enemies[0].unique_name.as_str().to_owned();
        let c = cs(&b, &bd, &scenario(&b, &enemy, ConditionMode::AllMax));
        assert_eq!(c.slot_class[StatKey::CcRel.index()], Monotone::Unknown);
        assert_eq!(c.readers.len(), 1);
    }
}
