//! L2: a whole build (engine.md §3): Σ contributions + finalizers (set-piece counts, shard counts, Strength,
//! `Per::Resolved` terms in stage order with cycle rejection), element order (domain-model.md §13). Locks
//! (`lock_multishot`, `lock_fire_rate`) are applied at L3. Built by `Engine::compile_build`. Owner: T06.

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, AttackRoles, Build, Bundle, ConvFrom, DamageType, EffectKey, ElemOrder, ElemSel,
    EquipmentClass, ItemId, Mechanic, Per, Pick, ResolvedCurve, ResolvedStat, SlotDef, SlotId,
    StatKey, Weapon, WeaponSlot, WeaponTraits,
};

use crate::compile::lower::{self, StaticCtx};
use crate::compile::monotone::ReadQuantity;
use crate::compile::pick::compile_pick_ctx;
use crate::compile::scenario::CompiledScenario;
use crate::compile::{sets, shards, sources};
use crate::elements::{ElemOutcome, OrderKey, OrderedElem};
use crate::error::EngineError;
use crate::ev::BuildPoint;
use crate::ev::kernel::MAX_COND_VARS;
use crate::spec_constants::ARITH_EPS;
use crate::stats::{
    Coeff, EffectRef, MechSet, SourceIndex, SparseContrib, StatVec, StaticTerm, fixed_to_f64,
    to_fixed,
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

/// L2 (engine.md §3): every pick of `build` lowered with the build's static context (set pieces, shard counts),
/// the scenario's fixed contributions (`cs.fixed[k]`) and the set bonuses summed per build attack, then the
/// finalizers: the build's Strength under T-33 `derive` (1 + the build's `strength` sources, 04 E-4.10), `Per::SetPiece`
/// and `Per::ShardCount` terms, and `Per::Resolved` terms in stage order (a term is finalized once no other pending
/// term feeds the stat it reads; an effect whose slot feeds the stat its own scalar reads, or a ring of such terms, is
/// a cycle: `EngineError::UnsupportedMechanic`). The element outcome of each attack is 01 §4.11 over the positioned
/// entries (slot order from `Rules.slot_layouts`, riven lines bottom-up, the attack's innate primaries in the innate
/// group, E-1.15 `elem_dot` and the `target_weakness` sum from the entry flags). More than `MAX_COND_VARS` active
/// conditions, and any construct the contributions cannot carry, fail with `EngineError::UnsupportedMechanic`.
pub fn compile_build(
    b: &Bundle,
    cs: &CompiledScenario,
    build: &Build,
) -> Result<CompiledBuild, EngineError> {
    let attacks = cs.build_attacks();
    let w = &cs.weapon.weapon;
    let counts = sets::counts(b, build);
    let ctx = StaticCtx {
        sets: counts.clone(),
        shards: shards::shard_counts(b, build),
        strength: None,
    };
    let layout = weapon_layout(b, w);
    let mut parts: Vec<Part> = Vec::new();
    let mut unsupported: Vec<(EffectKey, &'static str)> = Vec::new();
    for (slot, pick) in sources::build_picks(b, w, build) {
        let set = pick_item(&pick)
            .and_then(|id| b.items.get(id.idx()))
            .and_then(|i| i.set);
        let scale = sets::member_scale(b, set, &counts);
        let (item, missing) = compile_pick_ctx(b, cs, &pick, Some(&ctx), scale);
        unsupported.extend(missing);
        let riven = matches!(pick, Pick::Riven(_));
        parts.push(Part {
            key: slot_key(&layout, slot),
            layout: layout_pos(&layout, slot),
            riven,
            c: item.per_attack,
        });
    }
    {
        let env = cs.env(b, &attacks);
        for src in sets::bonus_sources(b, &counts) {
            let mut c: SmallVec<[SparseContrib; 2]> = SmallVec::new();
            for raw in lower::lower_source(&env, &src, Some(&ctx)) {
                let (x, missing) = lower::finish(&raw, cs.tables());
                unsupported.extend(missing);
                c.push(x);
            }
            parts.push(Part {
                key: None,
                layout: LAYOUT_SET,
                riven: false,
                c,
            });
        }
    }
    parts.push(Part {
        key: None,
        layout: LAYOUT_FIXED,
        riven: false,
        c: cs.fixed.clone(),
    });
    if let Some((effect, _)) = unsupported.into_iter().next() {
        return Err(EngineError::UnsupportedMechanic { effect });
    }

    let n = attacks.len();
    let mut sv: SmallVec<[StatVec; 2]> = SmallVec::from_elem(StatVec::ZERO, n);
    let mut coeffs: SmallVec<[SmallVec<[Coeff; 4]>; 2]> = SmallVec::from_elem(SmallVec::new(), n);
    let mut mechanics: SmallVec<[MechSet; 2]> = SmallVec::from_elem(MechSet::default(), n);
    let mut pending: Vec<(usize, StaticTerm)> = Vec::new();
    let mut conditions: SmallVec<[u16; 4]> = SmallVec::new();
    let mut sources = SourceIndex::default();
    for part in &parts {
        for (k, c) in part.c.iter().enumerate().take(n) {
            sv[k].add(c);
            sv[k].raise_max(c);
            coeffs[k].extend(c.coeffs.iter().cloned());
            mechanics[k].insts.extend(c.mechanics.iter().cloned());
            pending.extend(c.statics.iter().cloned().map(|t| (k, t)));
            for &id in &c.conditions {
                if let Err(i) = conditions.binary_search(&id) {
                    conditions.insert(i, id);
                }
            }
            if let Some(src) = c.sources.first() {
                for &(slot, v) in c.entries.iter().chain(c.max_entries.iter()) {
                    sources.entries.push((slot, *src, v));
                    let _ = part.layout;
                }
            }
        }
    }
    // SourceIndex order contract (ENG-19): slot, then slot-layout position, then effect; fixed sources last.
    let order_of = |e: &(u16, EffectRef, i64)| -> u16 {
        parts
            .iter()
            .find(|p| p.c.iter().any(|c| c.sources.first() == Some(&e.1)))
            .map(|p| p.layout)
            .unwrap_or(LAYOUT_FIXED)
    };
    type Keyed = (u16, u16, u16, (u16, EffectRef, i64));
    let mut keyed: Vec<Keyed> = sources
        .entries
        .iter()
        .map(|e| (e.0, order_of(e), e.1.effect, *e))
        .collect();
    keyed.sort_by_key(|x| (x.0, x.1, x.2));
    keyed.dedup_by_key(|x| x.3);
    sources.entries = keyed.into_iter().map(|x| x.3).collect();

    // Finalizers.
    finalize(b, cs, &attacks, &ctx, &mut sv, &mut coeffs, pending)?;

    // Element outcome per attack (01 §4.11, E-1.15).
    let mut elements: SmallVec<[ElemOutcome; 2]> = SmallVec::new();
    for (k, a) in attacks.iter().enumerate() {
        let mut ordered: Vec<OrderedElem> = Vec::new();
        let mut dot = [0.0; wfd_model::N_DT];
        let mut weakness = 0.0;
        for part in &parts {
            let Some(c) = part.c.get(k) else { continue };
            let rows = c
                .elements
                .iter()
                .filter(|e| {
                    e.order == ElemOrder::Riven && crate::elements::hcet_index(e.ty).is_some()
                })
                .count();
            let mut row = 0usize;
            let mut riven_lines: SmallVec<[(u8, usize); 4]> = c
                .elements
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    e.order == ElemOrder::Riven && crate::elements::hcet_index(e.ty).is_some()
                })
                .map(|(i, e)| (e.line, i))
                .collect();
            riven_lines.sort();
            for (i, e) in c.elements.iter().enumerate() {
                let v = fixed_to_f64(e.value);
                if e.dot_scaling {
                    dot[e.ty.index()] += v;
                }
                if e.weakness {
                    weakness += v;
                    continue;
                }
                let mut sub = 0u8;
                if part.riven
                    && e.order == ElemOrder::Riven
                    && crate::elements::hcet_index(e.ty).is_some()
                {
                    let rank = riven_lines.iter().position(|(_, j)| *j == i).unwrap_or(row);
                    sub = u8::try_from(rows - 1 - rank).unwrap_or(0);
                    row += 1;
                }
                ordered.push((crate::elements::order_key(e, part.key, sub), e.ty, v));
            }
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
        let mut out = crate::elements::combine(&ordered);
        out.elem_dot = dot;
        out.weakness = weakness;
        elements.push(out);
    }

    if conditions.len() > MAX_COND_VARS {
        let id = conditions[MAX_COND_VARS];
        let effect = cs
            .conditions
            .get(usize::from(id))
            .map(|c| c.key.clone())
            .unwrap_or_else(|| EffectKey("(condition)".into()));
        return Err(EngineError::UnsupportedMechanic { effect });
    }
    Ok(CompiledBuild {
        attacks,
        sv,
        elements,
        coeffs,
        mechanics,
        conditions,
        sources,
    })
}

/// Layout position of the set bonuses in the `SourceIndex` order (after every slot).
const LAYOUT_SET: u16 = u16::MAX - 1;
/// Layout position of the scenario's fixed sources (last, ENG-19).
const LAYOUT_FIXED: u16 = u16::MAX;

/// One contribution of the build: a pick in a slot, the set bonuses or the scenario's fixed sources.
struct Part {
    /// The element position of the slot (`None`: no slot position).
    key: Option<OrderKey>,
    /// Position of the slot in the layout (`SourceIndex` order).
    layout: u16,
    /// A riven (element lines bottom-up).
    riven: bool,
    /// Per build attack.
    c: SmallVec<[SparseContrib; 2]>,
}

fn pick_item(p: &Pick) -> Option<ItemId> {
    match p {
        Pick::Mod { item, .. }
        | Pick::Arcane { item, .. }
        | Pick::FrameMod { item, .. }
        | Pick::Aura { item, .. }
        | Pick::Shard { item, .. }
        | Pick::Stance { item, .. } => Some(*item),
        _ => None,
    }
}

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

/// The weapon's slot layout (`Rules.slot_layouts`) followed by the warframe's.
fn weapon_layout(b: &Bundle, w: &Weapon) -> Vec<SlotDef> {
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

/// The L2 finalizers (engine.md §3): static scalars resolved, constants added to the stat vector, terms with
/// variables turned into coefficients.
fn finalize(
    b: &Bundle,
    cs: &CompiledScenario,
    attacks: &[AttackIdx],
    ctx: &StaticCtx,
    sv: &mut [StatVec],
    coeffs: &mut [SmallVec<[Coeff; 4]>],
    pending: Vec<(usize, StaticTerm)>,
) -> Result<(), EngineError> {
    let mut later: Vec<(usize, StaticTerm)> = Vec::new();
    // Pass 1: every term without `Per::Resolved`.
    for (k, t) in pending {
        if term_pers(&t).any(|p| matches!(p, Per::Resolved { .. })) {
            later.push((k, t));
            continue;
        }
        let mut f = t.value;
        for p in term_pers(&t) {
            f *= static_value(b, cs, ctx, &sv[k], &t, p)?;
        }
        apply(&mut sv[k], &mut coeffs[k], &t, f);
    }
    // Pass 2: `Per::Resolved` in stage order with cycle rejection.
    for (_, t) in &later {
        for p in term_pers(t) {
            if let Per::Resolved { stat, .. } = p {
                let fed = crate::compile::monotone::fed_slots(ReadQuantity::Resolved(*stat));
                if fed.iter().any(|s| s.index() == usize::from(t.slot)) {
                    return Err(EngineError::UnsupportedMechanic {
                        effect: effect_key(b, cs, t.source),
                    });
                }
            }
        }
    }
    while !later.is_empty() {
        let ready = later.iter().position(|(_, t)| {
            term_pers(t).all(|p| match p {
                Per::Resolved { stat, .. } => {
                    let fed = crate::compile::monotone::fed_slots(ReadQuantity::Resolved(*stat));
                    !later
                        .iter()
                        .any(|(_, o)| fed.iter().any(|s| s.index() == usize::from(o.slot)))
                }
                _ => true,
            })
        });
        let Some(i) = ready else {
            let t = &later[0].1;
            return Err(EngineError::UnsupportedMechanic {
                effect: effect_key(b, cs, t.source),
            });
        };
        let (k, t) = later.remove(i);
        let mut f = t.value;
        for p in term_pers(&t) {
            f *= match p {
                Per::Resolved { stat, curve } => {
                    let x = resolved_stat(cs, attacks, sv, k, *stat).ok_or_else(|| {
                        EngineError::UnsupportedMechanic {
                            effect: effect_key(b, cs, t.source),
                        }
                    })?;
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
                other => static_value(b, cs, ctx, &sv[k], &t, other)?,
            };
        }
        apply(&mut sv[k], &mut coeffs[k], &t, f);
    }
    Ok(())
}

fn term_pers(t: &StaticTerm) -> impl Iterator<Item = &Per> {
    std::iter::once(&t.per).chain(t.more.iter())
}

fn apply(sv: &mut StatVec, coeffs: &mut SmallVec<[Coeff; 4]>, t: &StaticTerm, f: f64) {
    if t.vars.is_empty() {
        let c = SparseContrib {
            entries: SmallVec::from_elem((t.slot, to_fixed(f)), 1),
            ..SparseContrib::default()
        };
        sv.add(&c);
    } else {
        coeffs.push(Coeff {
            slot: t.slot,
            coef: f,
            vars: t.vars.clone(),
        });
    }
}

/// The value of a static scalar at L2 (`Per::Resolved` excluded).
fn static_value(
    b: &Bundle,
    cs: &CompiledScenario,
    ctx: &StaticCtx,
    sv: &StatVec,
    t: &StaticTerm,
    p: &Per,
) -> Result<f64, EngineError> {
    Ok(match p {
        Per::SetPiece => {
            let set = b.items.get(t.source.item.idx()).and_then(|i| i.set);
            set.map(|s| f64::from(ctx.set_count(s))).unwrap_or(0.0)
        }
        Per::ShardCount(colors) => colors
            .iter()
            .map(|c| f64::from(ctx.shards[lower::shard_index(*c)]))
            .sum(),
        // T-33 `derive`: 1 + the build's Strength sources (04 §4.4, E-4.10); T-20 under `manual`.
        Per::Strength => match crate::compile::scenario::self_strength(&cs.toggles) {
            lower::Strength::Known(s) => s,
            lower::Strength::Build => 1.0 + fixed_to_f64(sv.raw(StatKey::Strength)),
        },
        Per::AbilityDuration => cs.toggles.ability_duration,
        Per::CompressionEff(_) | Per::Resolved { .. } => {
            return Err(EngineError::UnsupportedMechanic {
                effect: effect_key(b, cs, t.source),
            });
        }
        _ => {
            return Err(EngineError::UnsupportedMechanic {
                effect: effect_key(b, cs, t.source),
            });
        }
    })
}

/// A resolved stat read by `Per::Resolved` (L2, the stage order guarantees its sources are final): the modded
/// magazine of 06 E-6.6 (the attack's own, or the normal form's: the first build attack without the Incarnon-form
/// role), the modded AoE radius `radius × (1 + ΣRadius)` (06 E-6.20) and B' (01 E-1.4: Σ_t B0_t·m_str + V_tot + X).
/// `None` for the stats whose stage is later than L2 (CC, CD, SC, multishot, timing stats): those need the resolve
/// stage (T13) and are rejected by the caller.
fn resolved_stat(
    cs: &CompiledScenario,
    attacks: &[AttackIdx],
    sv: &[StatVec],
    k: usize,
    stat: ResolvedStat,
) -> Option<f64> {
    let w = &cs.weapon.weapon;
    let atk = w.attacks.get(attacks.get(k)?.idx())?;
    let mag = |m0: f64, v: &StatVec| -> f64 {
        let pct = fixed_to_f64(v.raw(StatKey::Magazine));
        let flat = fixed_to_f64(v.raw(StatKey::MagazineFlat));
        // 06 E-6.6: Mag = max(1, floor(Mag0·(1 + ΣMag) + 0.5 + 1e-9) + Mag+).
        ((m0 * (1.0 + pct) + 0.5 + ARITH_EPS).floor() + flat).max(1.0)
    };
    match stat {
        ResolvedStat::Magazine => {
            let m0 = atk
                .magazine_override
                .or(w.magazine.as_ref().map(|m| m.size))?;
            Some(mag(m0, &sv[k]))
        }
        ResolvedStat::MagazineNormalForm => {
            let m0 = w.magazine.as_ref().map(|m| m.size)?;
            let normal = attacks.iter().position(|a| {
                w.attacks
                    .get(a.idx())
                    .is_some_and(|x| !x.roles.contains(AttackRoles::INCARNON_FORM))
            });
            Some(mag(m0, &sv[normal.unwrap_or(k)]))
        }
        ResolvedStat::Radius => atk
            .radius
            .map(|r| r * (1.0 + fixed_to_f64(sv[k].raw(StatKey::Radius)))),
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
}
