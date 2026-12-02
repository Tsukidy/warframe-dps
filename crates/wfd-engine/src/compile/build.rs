//! L2: a whole build (engine.md §3): Σ contributions ([`BuildSum`]) + finalizers ([`finalize`]: set bonuses of the
//! build's counts, set-piece counts, shard counts, Strength, `Per::Resolved` terms in stage order with cycle
//! rejection), element order (domain-model.md §13). Locks (`lock_multishot`, `lock_fire_rate`) are applied at L3.
//! Built by `Engine::compile_build` ([`compile_build`], a wrapper over L1 + [`BuildSum`] + [`finalize`]); the
//! optimizer adds the picks it compiled once to a [`BuildSum`] and finalizes it (incremental, no lowering). Owner:
//! T06.

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, AttackRoles, Build, Bundle, ConvFrom, DamageType, EffectKey, ElemOrder, ElemSel,
    EquipmentClass, Mechanic, Per, Pick, ResolvedCurve, ResolvedStat, SlotDef, SlotId, StatKey,
    Weapon, WeaponSlot, WeaponTraits,
};

use crate::compile::lower::{self, StaticCtx};
use crate::compile::monotone::ReadQuantity;
use crate::compile::pick::{CompiledItem, compile_pick_ranked};
use crate::compile::scenario::{CompiledScenario, SetBonus};
use crate::compile::sources;
use crate::elements::{ElemOutcome, GatedElem, OrderKey, OrderedElem};
use crate::error::EngineError;
use crate::ev::BuildPoint;
use crate::ev::kernel::MAX_COND_VARS;
use crate::stats::{
    Coeff, EffectRef, ElemEntry, ElemGated, ElemStatic, MechSet, SourceIndex, SparseContrib,
    StatVec, StaticTerm, VulnFold, fixed_to_f64, to_fixed,
};

/// A build compiled in a scenario (engine.md §3).
///
/// Every per-attack part is indexed by the build attack k: `attacks[k]` is the attack of `sv[k]`, `elements[k]`,
/// `coeffs[k]` and `mechanics[k]`. The build attacks are the scenario's objective attacks
/// (`ObjectiveSpec::attacks`, in that order) when it has an objective, else every attack of the weapon in
/// `AttackIdx` order (the calculator). Element contributions, dynamic terms and mechanics are scoped per attack like
/// the constants (`CompiledItem.per_attack`; 01 Table 4.10-B and E-1.13: Sentient Incision and Chromatic Blade skip
/// the slams; heavy-only, slide-only and Tennokai-only terms; `counter_bonus.applies_to`), so one attack is never
/// evaluated with another's element outcome or mechanics (contract review ENG-7).
#[derive(Debug, Clone, PartialEq)]
pub struct CompiledBuild {
    /// The build attacks (addition, contract review ENG-7).
    pub attacks: SmallVec<[AttackIdx; 2]>,
    /// One stat vector per build attack.
    pub sv: SmallVec<[StatVec; 2]>,
    /// The element outcome (01 §4.11) per build attack.
    pub elements: SmallVec<[ElemOutcome; 2]>,
    /// Dynamic terms per build attack.
    pub coeffs: SmallVec<[SmallVec<[Coeff; 4]>; 2]>,
    /// Mechanic instances per build attack.
    pub mechanics: SmallVec<[MechSet; 2]>,
    /// The ids of the build's dynamic conditions (`CompiledScenario.conditions`), ascending: the union of the
    /// `SparseContrib.conditions` of every contribution, scenario-fixed sources included. Position p is the index of
    /// the per-condition arrays of the EV state (`PointState.cond_stacks`, `.switch_on`); at most
    /// `ev::kernel::MAX_COND_VARS` (L2 rejects more with `EngineError::UnsupportedMechanic`). Addition, contract
    /// review ENG-2.
    pub conditions: SmallVec<[u16; 4]>,
    /// Effect sources per slot, for traces and for T17's count of active CDM0+ entries (02 E-2.5; [`SourceIndex`]).
    /// L3 does not read it (contract review ENG-R1, pass 3).
    pub sources: SourceIndex,
}

impl CompiledBuild {
    /// The build as a borrowed [`BuildPoint`] (the form `Engine::resolve_point` and the optimizer's kernel read;
    /// contract review ENG-8).
    pub fn point(&self) -> BuildPoint<'_> {
        BuildPoint {
            attacks: &self.attacks,
            sv: &self.sv,
            elements: &self.elements,
            coeffs: &self.coeffs,
            mech: &self.mechanics,
            conditions: &self.conditions,
        }
    }

    /// The build attack index k of `attack`, if the build holds it.
    pub fn position(&self, attack: AttackIdx) -> Option<usize> {
        self.attacks.iter().position(|a| *a == attack)
    }
}

/// Where a compiled part sits in the build (L2 input): its slot, which gives the element position (domain-model.md
/// §13) and the `SourceIndex` order (ENG-19), and whether it is a riven (element lines bottom-up, E-1.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    /// The slot (`None`: a part without a slot position).
    pub slot: Option<SlotId>,
    /// The part is a riven.
    pub riven: bool,
}

/// One row of the `SourceIndex` before ordering: (`StatKey` index, layout position, effect, value in 10^-9 units).
pub type SourceRow = (u16, u16, EffectRef, i64);

/// The Σ of a build's contributions per build attack before the finalizers: the input of [`finalize`] (L2,
/// engine.md §3). [`BuildSum::new`] starts from the scenario's fixed contributions; [`BuildSum::add`] adds one
/// compiled pick (L1's [`CompiledItem`], the variant of the build's set count) at its slot, in O(size of the item):
/// constants into the stat vector (`StatVec::add`, `raise_max`), every other part appended with its position. The
/// optimizer keeps one per search node (clone the parent, add the candidate, finalize); nothing is lowered again.
/// Addition (CONTRACTS.md T06, review fixes).
#[derive(Debug, Clone, PartialEq)]
pub struct BuildSum {
    /// One sum per build attack (`CompiledScenario::build_attacks` order). Before [`finalize`] it holds neither the
    /// set bonuses nor the aura picks (those wait in `auras` until the build's aura strength is known): a consumer
    /// that reads a partial `BuildSum` (bounds, dominance, incremental scoring) adds `auras` itself, at the factor it
    /// assumes (CONTRACTS.md T13d, R-T13d-2).
    pub attacks: SmallVec<[AttackSum; 2]>,
    /// The ids of the dynamic conditions of the parts, ascending.
    pub conditions: SmallVec<[u16; 4]>,
    /// The per-effect constant rows of the parts (`SparseContrib::provenance` with the part's layout position).
    pub sources: Vec<SourceRow>,
    /// The first effect of a part that the contributions cannot carry: [`finalize`] fails with it.
    pub unsupported: Option<EffectKey>,
    /// The parts placed in an aura slot (`SlotId::Aura`), kept apart and **not** in `attacks`: [`finalize`] adds them
    /// scaled by the build's aura strength (04 E-4.11; [`aura_factor`]). Squad auras entered as buffs are part of the
    /// scenario's fixed contributions and are not scaled by the receiver's aura strength (a known gap, CONTRACTS.md
    /// T13d R-T13d-5). Addition (CONTRACTS.md T13d, T24-R4).
    pub auras: Vec<AuraPart>,
}

/// One aura pick's contribution, added at [`finalize`] (04 E-4.11). Addition (CONTRACTS.md T13d).
#[derive(Debug, Clone, PartialEq)]
pub struct AuraPart {
    /// The per-attack contribution as compiled at L1.
    pub per_attack: SmallVec<[SparseContrib; 2]>,
    /// The element position of the slot.
    pub key: Option<OrderKey>,
    /// The `SourceIndex` layout position of the slot.
    pub layout: u16,
}

/// The sum of one build attack's contributions (see [`BuildSum`]).
#[derive(Debug, Clone, PartialEq)]
pub struct AttackSum {
    /// Constant entries summed, `max` rows raised.
    pub sv: StatVec,
    /// Dynamic terms.
    pub coeffs: SmallVec<[Coeff; 4]>,
    /// Mechanic instances.
    pub mechanics: MechSet,
    /// Static terms with the layout position of their part.
    pub statics: Vec<(u16, StaticTerm)>,
    /// Element entries at their positions (01 §4.10.1).
    pub elements: Vec<(OrderKey, ElemEntry)>,
    /// Pending element values at their positions.
    pub elem_statics: Vec<(OrderKey, ElemStatic)>,
    /// Gated combining element values at their positions (01 E-1.14; T13b).
    pub gated_elements: Vec<(OrderKey, ElemGated)>,
    /// Members of parameter-typed `target_vuln` groups with the layout position of their part (R-T13-6; T13d).
    pub vuln_folds: Vec<(u16, VulnFold)>,
}

impl BuildSum {
    /// The sum of the scenario's fixed contributions (`CompiledScenario.fixed`), the root of every build.
    pub fn new(cs: &CompiledScenario) -> Self {
        let n = cs.build_attacks().len();
        let mut s = BuildSum {
            attacks: (0..n)
                .map(|_| AttackSum {
                    sv: StatVec::ZERO,
                    coeffs: SmallVec::new(),
                    mechanics: MechSet::default(),
                    statics: Vec::new(),
                    elements: Vec::new(),
                    elem_statics: Vec::new(),
                    gated_elements: Vec::new(),
                    vuln_folds: Vec::new(),
                })
                .collect(),
            conditions: SmallVec::new(),
            sources: Vec::new(),
            unsupported: None,
            auras: Vec::new(),
        };
        s.add_contribs(&cs.fixed, None, LAYOUT_FIXED, false);
        s
    }

    /// Adds one compiled pick at its placement: the contribution of the build's set count (`ctx`;
    /// [`CompiledItem::at_set_count`]), its unsupported construct remembered for [`finalize`].
    pub fn add(
        &mut self,
        cs: &CompiledScenario,
        place: Placement,
        item: &CompiledItem,
        ctx: &StaticCtx,
    ) {
        let n = item.set.and_then(|s| ctx.set_count(s)).unwrap_or(1);
        let (per_attack, unsupported) = item.at_set_count(n);
        if self.unsupported.is_none() {
            self.unsupported = unsupported.cloned();
        }
        let key = place.slot.and_then(|s| slot_key(&cs.slot_layout, s));
        let layout = place
            .slot
            .map(|s| layout_pos(&cs.slot_layout, s))
            .unwrap_or(LAYOUT_SET - 1);
        // 04 E-4.11: an aura's value depends on the build's aura strength, known once every pick is in (T13d).
        if matches!(place.slot, Some(SlotId::Aura(_))) {
            self.auras.push(AuraPart {
                per_attack: per_attack.iter().cloned().collect(),
                key,
                layout,
            });
            return;
        }
        self.add_contribs(per_attack, key, layout, place.riven);
    }

    /// Adds per-attack contributions at one position.
    pub fn add_contribs(
        &mut self,
        per_attack: &[SparseContrib],
        key: Option<OrderKey>,
        layout: u16,
        riven: bool,
    ) {
        for (a, c) in self.attacks.iter_mut().zip(per_attack.iter()) {
            a.sv.add(c);
            a.sv.raise_max(c);
            a.coeffs.extend(c.coeffs.iter().cloned());
            a.mechanics.insts.extend(c.mechanics.iter().cloned());
            a.statics
                .extend(c.statics.iter().cloned().map(|t| (layout, t)));
            a.vuln_folds
                .extend(c.vuln_folds.iter().cloned().map(|f| (layout, f)));
            // Riven lines bottom-up (E-1.8): the k combining primary lines of the riven, in line order, take the
            // sub-indices k − 1 … 0.
            let riven_rows: SmallVec<[u8; 4]> = if riven {
                let mut v: SmallVec<[u8; 4]> = c
                    .elements
                    .iter()
                    .chain(c.elem_statics.iter().map(|x| &x.entry))
                    .chain(c.gated_elements.iter().map(|x| &x.entry))
                    .filter(|e| riven_line(e))
                    .map(|e| e.line)
                    .collect();
                v.sort_unstable();
                v
            } else {
                SmallVec::new()
            };
            let sub = |e: &ElemEntry| -> u8 {
                if !riven || !riven_line(e) {
                    return 0;
                }
                let rank = riven_rows.iter().position(|l| *l == e.line).unwrap_or(0);
                u8::try_from(riven_rows.len() - 1 - rank).unwrap_or(0)
            };
            for e in &c.elements {
                a.elements
                    .push((crate::elements::order_key(e, key, sub(e)), *e));
            }
            for x in &c.elem_statics {
                a.elem_statics.push((
                    crate::elements::order_key(&x.entry, key, sub(&x.entry)),
                    x.clone(),
                ));
            }
            for x in &c.gated_elements {
                a.gated_elements.push((
                    crate::elements::order_key(&x.entry, key, sub(&x.entry)),
                    x.clone(),
                ));
            }
        }
        for c in per_attack {
            for &id in &c.conditions {
                push_sorted(&mut self.conditions, id);
            }
            for &(slot, e, v) in &c.provenance {
                self.sources.push((slot, layout, e, v));
            }
        }
    }
}

fn riven_line(e: &ElemEntry) -> bool {
    e.order == ElemOrder::Riven && crate::elements::hcet_index(e.ty).is_some()
}

fn push_sorted<A: smallvec::Array<Item = u16>>(v: &mut SmallVec<A>, id: u16) {
    if let Err(i) = v.binary_search(&id) {
        v.insert(i, id);
    }
}

/// L2 (engine.md §3): every pick of `build` compiled at L1 ([`compile_pick_ranked`], the stance at
/// `Build.stance_rank`), summed at its slot with the scenario's fixed contributions ([`BuildSum`]), then
/// [`finalize`] with the build's static context ([`StaticCtx::of`]: set counts, shard counts). A thin wrapper: the
/// optimizer calls [`BuildSum::add`] and [`finalize`] on picks it compiled once.
pub fn compile_build(
    b: &Bundle,
    cs: &CompiledScenario,
    build: &Build,
) -> Result<CompiledBuild, EngineError> {
    let ctx = StaticCtx::of(b, build);
    let mut sum = BuildSum::new(cs);
    for (slot, pick) in sources::build_picks(b, &cs.weapon.weapon, build) {
        let item = compile_pick_ranked(b, cs, &pick, build.stance_rank);
        let place = Placement {
            slot: Some(slot),
            riven: matches!(pick, Pick::Riven(_)),
        };
        sum.add(cs, place, &item, &ctx);
    }
    finalize(b, cs, &sum, &ctx)
}

/// The L2 finalizers (engine.md §3) on a build's sum: the set bonuses of the build's counts (`ctx.sets`; lowered at
/// L0, `CompiledScenario.set_bonuses`, or on demand for a count the allocation did not cover), then the pending
/// static scalars of stat terms and element values in three passes: (1) set pieces and shard counts; (2) the build's
/// Strength under T-33 `derive`, 1 + the `strength` slot after pass 1 (04 E-4.10; a pending term on the `strength`
/// slot or a dynamic term there is a cycle: `EngineError::UnsupportedMechanic`); (3) `Per::Resolved` terms in stage
/// order (a term is finalized once no other pending term feeds the stat it reads; an effect whose slot feeds the stat
/// its own scalar reads, or a ring of such terms, is a cycle). A finalized term without variables is a constant of its
/// slot (`max` rows raised), with variables a [`Coeff`]. The element outcome of each attack is 01 §4.11 over the
/// positioned entries (the attack's innate primaries in the innate group; E-1.15 `elem_dot` and the
/// `target_weakness` sum from the entry flags). More than `MAX_COND_VARS` active conditions, and any construct the
/// contributions cannot carry (`BuildSum::unsupported`), fail with `EngineError::UnsupportedMechanic`.
pub fn finalize(
    b: &Bundle,
    cs: &CompiledScenario,
    sum: &BuildSum,
    ctx: &StaticCtx,
) -> Result<CompiledBuild, EngineError> {
    if let Some(effect) = &sum.unsupported {
        return Err(EngineError::UnsupportedMechanic {
            effect: effect.clone(),
        });
    }
    let attacks = cs.build_attacks();
    // The set bonuses of the build's counts (lowered at L0; on demand outside the allocation).
    let mut bonuses: SmallVec<[std::borrow::Cow<'_, SetBonus>; 2]> = SmallVec::new();
    for &(set, count) in ctx.sets.iter().flatten() {
        let bonus = match cs
            .set_bonuses
            .iter()
            .find(|x| x.set == set && x.count == count)
        {
            Some(x) => std::borrow::Cow::Borrowed(x),
            None => std::borrow::Cow::Owned(sources::lower_set_bonus(b, cs, set, count)),
        };
        if let Some(effect) = &bonus.unsupported {
            return Err(EngineError::UnsupportedMechanic {
                effect: effect.clone(),
            });
        }
        if bonus
            .per_attack
            .iter()
            .any(|c| *c != SparseContrib::default())
        {
            bonuses.push(bonus);
        }
    }
    let with_bonuses;
    let sum: &BuildSum = if bonuses.is_empty() && sum.auras.is_empty() {
        sum
    } else {
        let mut s = sum.clone();
        for x in &bonuses {
            s.add_contribs(&x.per_attack, None, LAYOUT_SET, false);
        }
        // 04 E-4.11: the aura picks at the build's aura strength (T13d, T24-R4).
        let auras = std::mem::take(&mut s.auras);
        if !auras.is_empty() {
            let f = aura_strength(b, cs, &s)?;
            for part in &auras {
                let scaled: SmallVec<[SparseContrib; 2]> = part
                    .per_attack
                    .iter()
                    .enumerate()
                    .map(|(k, c)| {
                        let a = f.get(k).copied().unwrap_or(0.0);
                        if a == 0.0 {
                            c.clone()
                        } else {
                            scale_contrib(c, |slot| aura_factor(slot, a))
                        }
                    })
                    .collect();
                s.add_contribs(&scaled, part.key, part.layout, false);
            }
        }
        with_bonuses = s;
        &with_bonuses
    };

    let n = attacks.len();
    let mut sv: SmallVec<[StatVec; 2]> = SmallVec::new();
    let mut coeffs: SmallVec<[SmallVec<[Coeff; 4]>; 2]> = SmallVec::new();
    let mut mechanics: SmallVec<[MechSet; 2]> = SmallVec::new();
    // Element entries finalized here (the sum's own entries are read in place).
    let mut extra: Vec<Vec<(OrderKey, ElemEntry)>> = vec![Vec::new(); n];
    let mut pending: Vec<Pending> = Vec::new();
    for (k, a) in sum.attacks.iter().enumerate().take(n) {
        sv.push(a.sv);
        coeffs.push(a.coeffs.clone());
        mechanics.push(a.mechanics.clone());
        pending.extend(a.statics.iter().map(|(layout, t)| Pending {
            k,
            layout: *layout,
            what: PendingKind::Term(t.clone()),
        }));
        pending.extend(a.elem_statics.iter().map(|(key, x)| Pending {
            k,
            layout: LAYOUT_SET,
            what: PendingKind::Elem(*key, x.clone()),
        }));
    }
    let mut rows: Vec<SourceRow> = sum.sources.clone();
    let mut out = Finalized {
        sv: &mut sv,
        coeffs: &mut coeffs,
        elements: &mut extra,
        rows: &mut rows,
    };
    finalize_pending(b, cs, &attacks, ctx, &mut out, pending)?;
    // R-T13-6 (T13d): the parameter-typed `target_vuln` members once every additive vulnerability is final.
    for (k, a) in sum.attacks.iter().enumerate().take(n) {
        if !a.vuln_folds.is_empty() {
            fold_vuln(b, cs, k, &a.vuln_folds, &mut out)?;
        }
    }

    // Element outcome per attack (01 §4.11, E-1.15).
    let mut outcomes: SmallVec<[ElemOutcome; 2]> = SmallVec::new();
    for (k, a) in attacks.iter().enumerate() {
        let mut ordered: Vec<OrderedElem> = Vec::new();
        let mut dot = [0.0; wfd_model::N_DT];
        let mut weakness = 0.0;
        let own = sum
            .attacks
            .get(k)
            .map(|a| a.elements.as_slice())
            .unwrap_or(&[]);
        for (key, e) in own.iter().chain(extra[k].iter()) {
            let v = fixed_to_f64(e.value);
            if e.dot_scaling {
                dot[e.ty.index()] += v;
            }
            if e.weakness {
                weakness += v;
                continue;
            }
            ordered.push((*key, e.ty, v));
        }
        for p in innate_primaries(cs, *a, &mechanics[k]) {
            if let Some(h) = crate::elements::hcet_index(p) {
                ordered.push((
                    OrderKey {
                        class_rank: crate::elements::POS_INNATE,
                        slot_index: 0,
                        sub_index: h as u8,
                    },
                    p,
                    0.0,
                ));
            }
        }
        let mut o = crate::elements::combine(&ordered);
        o.elem_dot = dot;
        o.weakness = weakness;
        // 01 E-1.14 (T13b): the constant entries and the gated ones at their positions; `sums`, `combined` and
        // `elem_dot` above are the outcome with every gate off, L3 recombines per gate state.
        o.entries = ordered.into_iter().collect();
        if let Some(a) = sum.attacks.get(k) {
            o.gated = a
                .gated_elements
                .iter()
                .map(|(key, g)| GatedElem {
                    conds: g.conds.clone(),
                    elem: (*key, g.entry.ty, fixed_to_f64(g.entry.value)),
                    dot_scaling: g.entry.dot_scaling,
                })
                .collect();
        }
        outcomes.push(o);
    }

    let conditions = sum.conditions.clone();
    if conditions.len() > MAX_COND_VARS {
        let id = conditions[MAX_COND_VARS];
        let effect = cs
            .conditions
            .get(usize::from(id))
            .map(|c| c.key.clone())
            .unwrap_or_else(|| EffectKey("(condition)".into()));
        return Err(EngineError::UnsupportedMechanic { effect });
    }
    // SourceIndex order contract (ENG-19): slot, then slot-layout position, then effect; fixed sources last. The
    // index has no attack dimension: a row equal on every build attack is kept once.
    rows.sort_by_key(|r| (r.0, r.1, r.2.effect, r.2.item));
    rows.dedup();
    let sources = SourceIndex {
        entries: rows.into_iter().map(|r| (r.0, r.2, r.3)).collect(),
    };
    Ok(CompiledBuild {
        attacks,
        sv,
        elements: outcomes,
        coeffs,
        mechanics,
        conditions,
        sources,
    })
}

/// A pending static of the finalizers: a stat term or an element value of build attack `k`.
struct Pending {
    k: usize,
    layout: u16,
    what: PendingKind,
}

enum PendingKind {
    Term(StaticTerm),
    Elem(OrderKey, ElemStatic),
}

impl Pending {
    fn pers(&self) -> SmallVec<[&Per; 2]> {
        match &self.what {
            PendingKind::Term(t) => std::iter::once(&t.per).chain(t.more.iter()).collect(),
            PendingKind::Elem(_, x) => x.per.iter().collect(),
        }
    }

    /// The slot the term feeds (`None` for an element value: it feeds the element outcome, which no scalar reads).
    fn slot(&self) -> Option<u16> {
        match &self.what {
            PendingKind::Term(t) => Some(t.slot),
            PendingKind::Elem(..) => None,
        }
    }

    fn source(&self) -> EffectRef {
        match &self.what {
            PendingKind::Term(t) => t.source,
            PendingKind::Elem(_, x) => x.source,
        }
    }

    fn reads_strength(&self) -> bool {
        self.pers().iter().any(|p| matches!(p, Per::Strength))
    }

    fn reads_resolved(&self) -> bool {
        self.pers()
            .iter()
            .any(|p| matches!(p, Per::Resolved { .. }))
    }
}

/// The outputs the finalizers write.
struct Finalized<'a> {
    sv: &'a mut SmallVec<[StatVec; 2]>,
    coeffs: &'a mut SmallVec<[SmallVec<[Coeff; 4]>; 2]>,
    elements: &'a mut Vec<Vec<(OrderKey, ElemEntry)>>,
    rows: &'a mut Vec<SourceRow>,
}

fn finalize_pending(
    b: &Bundle,
    cs: &CompiledScenario,
    attacks: &[AttackIdx],
    ctx: &StaticCtx,
    out: &mut Finalized<'_>,
    pending: Vec<Pending>,
) -> Result<(), EngineError> {
    let strength_slot = StatKey::Strength.index() as u16;
    let unsupported = |p: &Pending| EngineError::UnsupportedMechanic {
        effect: effect_key(b, cs, p.source()),
    };
    // Pass 1: set pieces and shard counts.
    let (now, mut later): (Vec<Pending>, Vec<Pending>) = pending
        .into_iter()
        .partition(|p| !p.reads_strength() && !p.reads_resolved());
    for p in now {
        let mut f = 1.0;
        for per in p.pers() {
            f *= count_value(b, ctx, &p, per).ok_or_else(|| unsupported(&p))?;
        }
        apply(out, &p, f);
    }
    // Pass 2: the build's Strength (T-33 `derive`, 04 E-4.10): Str = 1 + Σ strength once that slot is final.
    for p in &later {
        if p.slot() == Some(strength_slot) {
            return Err(unsupported(p));
        }
    }
    let mut strength: SmallVec<[f64; 2]> = SmallVec::new();
    for (k, v) in out.sv.iter().enumerate() {
        let dynamic = out.coeffs[k].iter().any(|c| c.slot == strength_slot);
        if dynamic && let Some(p) = later.iter().find(|p| p.k == k && p.reads_strength()) {
            return Err(unsupported(p));
        }
        strength.push(1.0 + fixed_to_f64(v.raw(StatKey::Strength)));
    }
    let (now, rest): (Vec<Pending>, Vec<Pending>) =
        later.into_iter().partition(|p| !p.reads_resolved());
    later = rest;
    for p in now {
        let mut f = 1.0;
        for per in p.pers() {
            f *= match per {
                Per::Strength => strength[p.k],
                other => count_value(b, ctx, &p, other).ok_or_else(|| unsupported(&p))?,
            };
        }
        apply(out, &p, f);
    }
    // Pass 3: `Per::Resolved` in stage order with cycle rejection.
    let feeds = |p: &Pending, stat: ResolvedStat| -> bool {
        let fed = crate::compile::monotone::fed_slots(ReadQuantity::Resolved(stat));
        p.slot()
            .is_some_and(|s| fed.iter().any(|x| x.index() == usize::from(s)))
    };
    for p in &later {
        for per in p.pers() {
            if let Per::Resolved { stat, .. } = per
                && feeds(p, *stat)
            {
                return Err(unsupported(p));
            }
        }
    }
    while !later.is_empty() {
        let ready = later.iter().position(|p| {
            p.pers().iter().all(|per| match per {
                Per::Resolved { stat, .. } => !later.iter().any(|o| feeds(o, *stat)),
                _ => true,
            })
        });
        let Some(i) = ready else {
            return Err(unsupported(&later[0]));
        };
        let p = later.remove(i);
        let mut f = 1.0;
        for per in p.pers() {
            f *= match per {
                Per::Resolved { stat, curve } => {
                    let x = resolved_stat(cs, attacks, out.sv, p.k, *stat)
                        .ok_or_else(|| unsupported(&p))?;
                    match curve {
                        ResolvedCurve::Step { step } => {
                            if *step > 0.0 {
                                (x / step).floor()
                            } else {
                                0.0
                            }
                        }
                        ResolvedCurve::Pow { scale, exp } => libm::pow(scale * x, *exp),
                    }
                }
                Per::Strength => strength[p.k],
                other => count_value(b, ctx, &p, other).ok_or_else(|| unsupported(&p))?,
            };
        }
        apply(out, &p, f);
    }
    Ok(())
}

/// A finalized pending static: an element entry; a constant of its slot (`max` rows raised, the `SourceIndex` row
/// recorded); or, with variables, a coefficient (on a `max` row a gated override, `stats::Coeff`).
fn apply(out: &mut Finalized<'_>, p: &Pending, f: f64) {
    match &p.what {
        PendingKind::Elem(key, x) => {
            let v = to_fixed(x.value * f);
            if v != 0 {
                out.elements[p.k].push((
                    *key,
                    ElemEntry {
                        value: v,
                        ..x.entry
                    },
                ));
            }
        }
        PendingKind::Term(t) => {
            let value = t.value * f;
            if !t.vars.is_empty() {
                out.coeffs[p.k].push(Coeff {
                    slot: t.slot,
                    coef: value,
                    vars: t.vars.clone(),
                });
                return;
            }
            let v = to_fixed(value);
            let slot = usize::from(t.slot);
            let x = &mut out.sv[p.k].0[slot];
            if crate::stats::slot_aggregate(slot) == wfd_model::Aggregate::Max {
                *x = (*x).max(v);
            } else {
                *x = x.wrapping_add(v);
            }
            out.rows.push((t.slot, p.layout, t.source, v));
        }
    }
}

/// The value of a set-piece or shard-count scalar at L2 (`None` when the context does not know it).
fn count_value(b: &Bundle, ctx: &StaticCtx, p: &Pending, per: &Per) -> Option<f64> {
    match per {
        Per::SetPiece => {
            let set = b.items.get(p.source().item.idx()).and_then(|i| i.set);
            match set {
                Some(s) => ctx.set_count(s).map(f64::from),
                None => Some(0.0),
            }
        }
        Per::ShardCount(colors) => ctx.shard_count(colors),
        _ => None,
    }
}

/// Layout position of the set bonuses in the `SourceIndex` order (after every slot).
const LAYOUT_SET: u16 = u16::MAX - 1;
/// Layout position of the scenario's fixed sources (last, ENG-19).
const LAYOUT_FIXED: u16 = u16::MAX;

/// The equipment class of 09 E-9.1 whose slot layout the weapon uses.
fn equipment_class(w: &Weapon) -> EquipmentClass {
    let t = w.traits;
    match w.slot {
        WeaponSlot::Primary if t.contains(WeaponTraits::KITGUN) => EquipmentClass::KitgunPrimary,
        WeaponSlot::Primary => EquipmentClass::Primary,
        WeaponSlot::Secondary if t.contains(WeaponTraits::KITGUN) => {
            EquipmentClass::KitgunSecondary
        }
        WeaponSlot::Secondary => EquipmentClass::Secondary,
        WeaponSlot::Melee if t.contains(WeaponTraits::ZAW) => EquipmentClass::Zaw,
        WeaponSlot::Melee if t.contains(WeaponTraits::PSEUDO_EXALTED) => {
            EquipmentClass::PseudoExaltedMelee
        }
        WeaponSlot::Melee => EquipmentClass::Melee,
        WeaponSlot::ArchGun if t.contains(WeaponTraits::NECRAMECH) => EquipmentClass::Necramech,
        WeaponSlot::ArchGun => EquipmentClass::Archgun,
        WeaponSlot::ArchMelee => EquipmentClass::Archmelee,
        WeaponSlot::Exalted if w.class == wfd_model::WeaponClass::ExaltedMelee => {
            EquipmentClass::ExaltedMelee
        }
        WeaponSlot::Exalted => EquipmentClass::ExaltedRanged,
        WeaponSlot::Companion => EquipmentClass::Robotic,
    }
}

/// The weapon's slot layout (`Rules.slot_layouts`) followed by the warframe's (`CompiledScenario.slot_layout`).
pub(crate) fn weapon_layout(b: &Bundle, w: &Weapon) -> Vec<SlotDef> {
    let class = equipment_class(w);
    let mut out: Vec<SlotDef> = b
        .rules
        .slot_layouts
        .iter()
        .find(|l| l.class == class)
        .map(|l| l.slots.clone())
        .unwrap_or_default();
    if let Some(l) = b
        .rules
        .slot_layouts
        .iter()
        .find(|l| l.class == EquipmentClass::Warframe)
    {
        out.extend(l.slots.iter().cloned());
    }
    out
}

/// 01 §4.10.1 position of a slot: the slot's `element_order` (sub-index n of `arcane<n>`, t of `inc<t>`); without a
/// layout row the defaults of 01 §4.10.1 (main slots 0-7, exilus 8, arcanes and perks 9). `None` for a slot without
/// a combining position (warframe slots).
fn slot_key(layout: &[SlotDef], slot: SlotId) -> Option<OrderKey> {
    let sub = match slot {
        SlotId::Arcane(n) => n,
        SlotId::Inc(t) => t,
        _ => 0,
    };
    let pos = match layout.iter().find(|d| d.id == slot) {
        Some(d) => d.element_order?,
        None => match slot {
            SlotId::Gen(i) => i,
            SlotId::Exilus => 8,
            SlotId::Arcane(_) | SlotId::Inc(_) => crate::elements::POS_ARCANE_PERK,
            _ => return None,
        },
    };
    Some(OrderKey {
        class_rank: pos,
        slot_index: 0,
        sub_index: sub,
    })
}

fn layout_pos(layout: &[SlotDef], slot: SlotId) -> u16 {
    layout
        .iter()
        .position(|d| d.id == slot)
        .and_then(|i| u16::try_from(i).ok())
        .unwrap_or(LAYOUT_SET - 1)
}

/// The primaries with B'_p > 0 of an attack (01 §4.10.2): its own base types, a primary progenitor element (E-1.2),
/// and the target of a base conversion of the attack (`convert_damage` with a fixed type: Chromatic Blade, E-1.13)
/// when it converts a type the attack has. Reactive Storm (`to = target_weakness`) converts after the physical step
/// (E-1.9) and adds no innate member.
fn innate_primaries(
    cs: &CompiledScenario,
    a: AttackIdx,
    mech: &MechSet,
) -> SmallVec<[DamageType; 4]> {
    let mut out: SmallVec<[DamageType; 4]> = SmallVec::new();
    let Some(atk) = cs.weapon.weapon.attacks.get(a.idx()) else {
        return out;
    };
    for p in DamageType::PRIMARY_ELEMENTS {
        if atk.base[p.index()] > 0.0 {
            out.push(p);
        }
    }
    if let Some(pg) = cs.weapon.progenitor
        && pg.v > 0.0
        && !out.contains(&pg.element)
        && crate::elements::hcet_index(pg.element).is_some()
    {
        out.push(pg.element);
    }
    for m in &mech.insts {
        if let Mechanic::ConvertDamage(p) = &m.mechanic {
            let ElemSel::Type(t) = p.to else { continue };
            let any = match &p.from {
                ConvFrom::All => atk.base.iter().any(|x| *x > 0.0),
                ConvFrom::Types(s) => s.iter_types().any(|x| atk.base[x.index()] > 0.0),
            };
            if any
                && p.fraction > 0.0
                && crate::elements::hcet_index(t).is_some()
                && !out.contains(&t)
            {
                out.push(t);
            }
        }
    }
    out
}

/// A resolved stat read by `Per::Resolved` (L2, the stage order guarantees its sources are final): the modded
/// magazine of 06 E-6.6 (the attack's own, or the normal form's: the first attack without the Incarnon-form role,
/// which `CompiledScenario::build_attacks` keeps as a build attack), the modded AoE radius `radius × (1 + ΣRadius)`
/// (06 E-6.20) and B' (01 E-1.4: Σ_t B0_t·m_str + V_tot + X). `None` for the stats whose stage is later than L2 (CC,
/// CD, SC, multishot, timing stats): those need the resolve stage (T13) and are rejected by the caller.
fn resolved_stat(
    cs: &CompiledScenario,
    attacks: &[AttackIdx],
    sv: &[StatVec],
    k: usize,
    stat: ResolvedStat,
) -> Option<f64> {
    let w = &cs.weapon.weapon;
    let atk = w.attacks.get(attacks.get(k)?.idx())?;
    match stat {
        ResolvedStat::Magazine => Some(magazine(w, atk, &sv[k])?),
        ResolvedStat::MagazineNormalForm => {
            let k_normal = attacks.iter().position(|a| {
                w.attacks
                    .get(a.idx())
                    .is_some_and(|x| !x.roles.contains(AttackRoles::INCARNON_FORM))
            })?;
            let normal = w.attacks.get(attacks[k_normal].idx())?;
            magazine(w, normal, &sv[k_normal])
        }
        // 04 §3.1 (TV-04-15; the T18 engine note, T13c): a direct impact attack without a radius of its own (Acceltra's
        // Rocket Impact, a "X + AoE" row of the Primary Compression table) takes R_mod from its radial child (06 §9:
        // `Attack.parent`), the first child with a radius in the weapon's attack order: the child's modded radius
        // (04 §3.1: "R_mod is the attack's modded radius", and the page's radius is the explosion's), so the child's
        // own ΣRadius scales it (a radius effect filtered to AoE attacks reaches it). A child that is not a build
        // attack has no stat vector here; its unmodded radius is then scaled by this attack's ΣRadius.
        // An attack with neither a radius nor a radial child has no AoE: R_mod = 0, so a radius-scaled term (Primary
        // Compression's metres lost) is 0 there instead of rejecting the build (T13d, T23-R6: the arcane is legal on
        // every primary, 09 E-9.30, and the optimizer pool holds it for weapons without AoE too).
        ResolvedStat::Radius => match atk.radius {
            Some(r) => Some(r * (1.0 + fixed_to_f64(sv[k].raw(StatKey::Radius)))),
            None => match radial_child_radius(w, attacks[k]) {
                Some((c, r)) => {
                    let kc = attacks.iter().position(|a| *a == c).unwrap_or(k);
                    Some(r * (1.0 + fixed_to_f64(sv[kc].raw(StatKey::Radius))))
                }
                None => Some(0.0),
            },
        },
        ResolvedStat::BaseTotal => {
            let m = cs.weapon.m_str_of(atk);
            let b0: f64 = atk.base.iter().sum();
            let v = cs.weapon.progenitor.map(|p| p.v * b0).unwrap_or(0.0);
            let x = fixed_to_f64(sv[k].raw(StatKey::IncarnonFlat));
            Some(b0 * m + v + x)
        }
        _ => None,
    }
}

/// Σaura_strength per build attack (04 E-4.11; the registry row `aura_strength`, T13d): the constant of the sum's
/// stat vector. A dynamic or pending term on the row has no carrier (the scale is applied once, before the
/// finalizers): `EngineError::UnsupportedMechanic`.
fn aura_strength(
    b: &Bundle,
    cs: &CompiledScenario,
    sum: &BuildSum,
) -> Result<SmallVec<[f64; 2]>, EngineError> {
    let slot = StatKey::AuraStrength.index() as u16;
    let mut out = SmallVec::new();
    for a in &sum.attacks {
        if let Some((_, t)) = a.statics.iter().find(|(_, t)| t.slot == slot) {
            return Err(EngineError::UnsupportedMechanic {
                effect: effect_key(b, cs, t.source),
            });
        }
        if a.coeffs.iter().any(|c| c.slot == slot) {
            return Err(EngineError::UnsupportedMechanic {
                effect: EffectKey("aura_strength (dynamic)".into()),
            });
        }
        out.push(fixed_to_f64(a.sv.raw(StatKey::AuraStrength)));
    }
    Ok(out)
}

/// The factor of 04 E-4.11 on slot `slot` of the build's own aura at aura strength Σ = `a`: `(1 + Σ)²` for an aura
/// that buffs players (the wearer's aura strength and the receiver's effectiveness, both the build's own frame:
/// Steel Charge 0.60 → 0.7935 with Coaction Drift), `1 + Σ` for the enemy-debuff rows `strip_aura` and
/// `shield_strip_aura` (Corrosive Projection 0.18 → 0.207, 04 E-4.11, 05 E-5.10, E-5.16; EC-04-60).
pub fn aura_factor(slot: u16, a: f64) -> f64 {
    let debuff = [StatKey::StripAura, StatKey::ShieldStripAura]
        .iter()
        .any(|k| k.index() == usize::from(slot));
    if debuff {
        1.0 + a
    } else {
        (1.0 + a) * (1.0 + a)
    }
}

/// A contribution with every value multiplied by the factor of its slot (`f(slot)`; element values by the factor of
/// a player buff, `f(u16::MAX)`): constants, coefficients, static terms, element values and the provenance rows
/// (each slot's entry re-summed from its rows, so the rows still sum to it exactly). Mechanic parameters are
/// unchanged (their magnitudes are slot values).
fn scale_contrib(c: &SparseContrib, f: impl Fn(u16) -> f64) -> SparseContrib {
    let sc = |slot: u16, v: i64| to_fixed(fixed_to_f64(v) * f(slot));
    let fe = f(u16::MAX);
    let mut out = c.clone();
    for r in &mut out.provenance {
        r.2 = sc(r.0, r.2);
    }
    for e in &mut out.entries {
        let rows: Vec<i64> = c
            .provenance
            .iter()
            .filter(|r| r.0 == e.0)
            .map(|r| r.2)
            .collect();
        e.1 = if !rows.is_empty() && rows.iter().sum::<i64>() == e.1 {
            out.provenance
                .iter()
                .filter(|r| r.0 == e.0)
                .map(|r| r.2)
                .sum()
        } else {
            sc(e.0, e.1)
        };
    }
    for e in &mut out.max_entries {
        e.1 = sc(e.0, e.1);
    }
    for x in &mut out.coeffs {
        x.coef *= f(x.slot);
    }
    for x in &mut out.statics {
        x.value *= f(x.slot);
    }
    for x in &mut out.vuln_folds {
        x.coef *= f(x.slot);
    }
    for e in &mut out.elements {
        e.value = to_fixed(fixed_to_f64(e.value) * fe);
    }
    for x in &mut out.elem_statics {
        x.value *= fe;
    }
    for x in &mut out.gated_elements {
        x.entry.value = to_fixed(fixed_to_f64(x.entry.value) * fe);
    }
    out
}

/// R-T13-6 (T13d, T23-R10): the members of parameter-typed `target_vuln` groups of build attack `k` folded into their
/// additive slots: `(1 + Σadd)·x` per member, Σadd the slot's final constant (05 E-5.19; [`VulnFold`]). Two groups
/// on one slot would need their cross term, and a dynamic Σadd a product of variables: both have no carrier
/// (`EngineError::UnsupportedMechanic`).
fn fold_vuln(
    b: &Bundle,
    cs: &CompiledScenario,
    k: usize,
    folds: &[(u16, VulnFold)],
    out: &mut Finalized<'_>,
) -> Result<(), EngineError> {
    let unsupported = |f: &VulnFold| EngineError::UnsupportedMechanic {
        effect: effect_key(b, cs, f.source),
    };
    // Σadd of every folded slot before any fold lands in it.
    let base: SmallVec<[(u16, f64); 2]> = folds
        .iter()
        .map(|(_, f)| (f.slot, fixed_to_f64(out.sv[k].0[usize::from(f.slot)])))
        .collect();
    let dynamic: SmallVec<[u16; 2]> = out.coeffs[k].iter().map(|c| c.slot).collect();
    for (layout, f) in folds {
        if folds
            .iter()
            .any(|(_, g)| g.slot == f.slot && g.group != f.group)
            || dynamic.contains(&f.slot)
        {
            return Err(unsupported(f));
        }
        let add = base.iter().find(|(s, _)| *s == f.slot).map_or(0.0, |x| x.1);
        let coef = (1.0 + add) * f.coef;
        if f.vars.is_empty() {
            let v = to_fixed(coef);
            out.sv[k].0[usize::from(f.slot)] = out.sv[k].0[usize::from(f.slot)].wrapping_add(v);
            out.rows.push((f.slot, *layout, f.source, v));
        } else {
            out.coeffs[k].push(Coeff {
                slot: f.slot,
                coef,
                vars: f.vars.clone(),
            });
        }
    }
    Ok(())
}

/// The first radial child (06 §9, `Attack.parent == attack`) of `attack` that has a radius: its index and unmodded
/// radius.
fn radial_child_radius(w: &Weapon, attack: AttackIdx) -> Option<(AttackIdx, f64)> {
    w.attacks
        .iter()
        .enumerate()
        .filter(|(_, c)| c.parent == Some(attack))
        .find_map(|(i, c)| Some((AttackIdx(u8::try_from(i).ok()?), c.radius?)))
}

/// 06 E-6.6, the modded magazine of one attack for the L2 finalizer: T08a's [`crate::resolve::firing::modded_magazine`],
/// the one E-6.6 function of the engine (T06 request 9, ruling "2026-12-01 · Manager · Rulings on wave 1"; firing.rs
/// semantics: Mag_inc on Incarnon form attacks with the fallback of 06 E-6.14, 1 on bows and Epitaph-style weapons,
/// otherwise the equation on the weapon's assembled magazine; `Attack.magazine_override` is read on form attacks only).
/// `None` for a weapon without a magazine (melee, infinite ammo: Mag = ∞), whose reader the caller rejects.
pub(crate) fn magazine(w: &Weapon, atk: &wfd_model::Attack, sv: &StatVec) -> Option<f64> {
    let pct = fixed_to_f64(sv.raw(StatKey::Magazine));
    let flat = fixed_to_f64(sv.raw(StatKey::MagazineFlat));
    let mag = crate::resolve::firing::modded_magazine(w, atk, pct, flat);
    mag.is_finite().then_some(mag)
}

/// The key of an effect for error messages (`<unique name>#<effect id>`; pseudo sources by their kind).
fn effect_key(b: &Bundle, cs: &CompiledScenario, e: EffectRef) -> EffectKey {
    if let Some(item) = b.items.get(e.item.idx())
        && let Some(eff) = item.effects.get(usize::from(e.effect))
    {
        return EffectKey::of(
            &item.unique_name,
            &lower::effect_id(eff, usize::from(e.effect)),
        );
    }
    EffectKey::of(
        &cs.weapon.weapon.unique_name,
        &format!("source{}#e{}", e.item.0, e.effect),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_borrows_every_per_attack_part() {
        let cb = CompiledBuild {
            attacks: smallvec::smallvec![AttackIdx(0), AttackIdx(3)],
            sv: smallvec::smallvec![StatVec::ZERO, StatVec::ZERO],
            elements: smallvec::smallvec![ElemOutcome::default(), ElemOutcome::default()],
            coeffs: smallvec::smallvec![SmallVec::new(), SmallVec::new()],
            mechanics: smallvec::smallvec![MechSet::default(), MechSet::default()],
            conditions: smallvec::smallvec![2, 5],
            sources: SourceIndex::default(),
        };
        let x = cb.point();
        assert_eq!(x.attacks.len(), x.sv.len());
        assert_eq!(x.elements.len(), 2);
        assert_eq!(x.conditions, &[2, 5]);
        assert_eq!(cb.position(AttackIdx(3)), Some(1));
        assert_eq!(cb.position(AttackIdx(1)), None);
    }

    /// Riven lines bottom-up (01 E-1.8) count a gated combining line with the constant ones (T13b): lines 0 (ELE,
    /// constant), 1 (TOX, gated by condition 3) and 2 (COL, constant) of a riven in slot 5 take the sub-indices 2, 1
    /// and 0; a non-combining line (IMP, line 3) is not counted. The gated entry's condition joins the sum's list.
    #[test]
    fn riven_lines_bottom_up_count_gated_lines() {
        let entry = |line: u8, ty: DamageType| ElemEntry {
            order: ElemOrder::Riven,
            line,
            ty,
            weakness: false,
            dot_scaling: true,
            value: 1_000_000_000,
        };
        let mut s = BuildSum {
            attacks: smallvec::smallvec![AttackSum {
                sv: StatVec::ZERO,
                coeffs: SmallVec::new(),
                mechanics: MechSet::default(),
                statics: Vec::new(),
                elements: Vec::new(),
                elem_statics: Vec::new(),
                gated_elements: Vec::new(),
                vuln_folds: Vec::new(),
            }],
            conditions: SmallVec::new(),
            sources: Vec::new(),
            unsupported: None,
            auras: Vec::new(),
        };
        let c = SparseContrib {
            elements: smallvec::smallvec![
                entry(0, DamageType::ELE),
                entry(2, DamageType::COL),
                entry(3, DamageType::IMP)
            ],
            gated_elements: vec![ElemGated {
                entry: entry(1, DamageType::TOX),
                conds: smallvec::smallvec![3],
            }],
            conditions: smallvec::smallvec![3],
            ..Default::default()
        };
        let key = OrderKey {
            class_rank: 0,
            slot_index: 5,
            sub_index: 0,
        };
        s.add_contribs(std::slice::from_ref(&c), Some(key), 5, true);
        let a = &s.attacks[0];
        let sub_of = |ty: DamageType| -> u8 {
            a.elements
                .iter()
                .find(|(_, e)| e.ty == ty)
                .map(|(k, _)| k.sub_index)
                .expect("entry")
        };
        assert_eq!(sub_of(DamageType::ELE), 2);
        assert_eq!(sub_of(DamageType::COL), 0);
        assert_eq!(a.gated_elements.len(), 1);
        let (k, g) = &a.gated_elements[0];
        assert_eq!(
            (g.entry.ty, k.class_rank, k.slot_index, k.sub_index),
            (DamageType::TOX, 0, 5, 1)
        );
        assert_eq!(s.conditions.as_slice(), &[3]);
    }
}
