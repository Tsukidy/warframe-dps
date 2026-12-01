//! Capacity, polarity and minimum Forma (09 §5.2, §6, E-9.12, E-9.14-E-9.20, E-9.59): the per-pick inputs, the per-slot
//! charge and the exact minimum-Forma DP over the polarity multiset, shared by the calculator's report and the
//! optimizer's leaf check (AD-24; contract review API-13).

use super::ctx::{WeaponCtx, is_exalted};
use super::{CapacityModel, PickPolarity, SlotCost};
use crate::GameData;
use smallvec::SmallVec;
use std::collections::BTreeMap;
use wfd_model::api::{CapacityReport, ItemCapacity, RivenDefault};
use wfd_model::{Build, CapacityMode, FormaTypes, Item, Pick, Polarity, Riven, Slot, SlotId};

/// 09 E-9.12: ξ(r) = baseDrain + r for baseDrain ≥ 0, baseDrain − r otherwise.
pub(crate) fn mod_drain(base: i8, r: u8) -> i16 {
    let (base, r) = (i16::from(base), i16::from(r));
    if base >= 0 { base + r } else { base - r }
}

fn item_polarity(it: &Item) -> PickPolarity {
    match it.polarity {
        Some(p) => PickPolarity::Polarized(p),
        None => PickPolarity::Unpolarized,
    }
}

/// The capacity inputs of a mod at rank r (E-9.12).
pub(crate) fn mod_cost(it: &Item, r: u8) -> SlotCost {
    SlotCost {
        drain: mod_drain(it.base_drain, r),
        polarity: item_polarity(it),
        default_drain: false,
    }
}

/// 09 E-9.59 at the evaluated rank `r`: ξ0 = d_u − r_u (the card's drain at its rank), ξ(r) = ξ0 + r; without a
/// drain ξ(R_riven) = `default_drain_at_max` (18), so ξ0 = 10; without a polarity, `unknown`.
pub(crate) fn riven_cost_at(gd: &GameData, riven: &Riven, r: u8) -> SlotCost {
    let f = &gd.bundle().rules.riven_formula;
    let r_u = riven.rank.unwrap_or(f.max_rank);
    let (xi0, default_drain) = match riven.drain {
        Some(d) => (i16::from(d) - i16::from(r_u), false),
        None => (
            i16::from(f.default_drain_at_max) - i16::from(f.max_rank),
            true,
        ),
    };
    SlotCost {
        drain: xi0 + i16::from(r),
        polarity: match riven.polarity {
            Some(p) => PickPolarity::Polarized(p),
            None => PickPolarity::Unknown,
        },
        default_drain,
    }
}

/// A riven evaluated at its own rank.
pub(crate) fn riven_cost(gd: &GameData, riven: &Riven) -> SlotCost {
    let r = riven
        .rank
        .unwrap_or(gd.bundle().rules.riven_formula.max_rank);
    riven_cost_at(gd, riven, r)
}

/// The rank a stance item is evaluated at: X-STANCE (the weapon's fixed exalted stance) is fixed at 3 (09 §2.3), any
/// other stance at `rank` (`None` = its maximum rank).
pub(crate) fn stance_rank(gd: &GameData, b: &Build, it: &Item, rank: Option<u8>) -> u8 {
    let fixed = gd
        .bundle()
        .weapons
        .get(b.weapon.idx())
        .and_then(|w| w.melee.as_ref())
        .and_then(|m| m.fixed_stance)
        .and_then(|s| gd.bundle().stances.get(s.idx()))
        .is_some_and(|s| s.item == it.id);
    if fixed {
        3
    } else {
        rank.unwrap_or(it.max_rank)
    }
}

/// See [`super::slot_cost`].
pub(crate) fn slot_cost(gd: &GameData, b: &Build, slot: SlotId, pick: &Pick) -> Option<SlotCost> {
    if !slot.is_valid() {
        return None;
    }
    let items = &gd.bundle().items;
    match (slot, pick) {
        (SlotId::Gen(_) | SlotId::Exilus, Pick::Mod { item, rank, .. })
        | (SlotId::FGen(_) | SlotId::FExilus, Pick::FrameMod { item, rank })
        | (SlotId::Aura(_), Pick::Aura { item, rank }) => {
            items.get(item.idx()).map(|it| mod_cost(it, *rank))
        }
        (SlotId::Gen(_), Pick::Riven(r)) => Some(riven_cost(gd, r)),
        (SlotId::Stance, Pick::Stance { item, .. }) => {
            let it = items.get(item.idx())?;
            let current = b
                .stance
                .and_then(|s| gd.bundle().stances.get(s.idx()))
                .is_some_and(|s| s.item == *item);
            let rank = stance_rank(gd, b, it, if current { b.stance_rank } else { None });
            Some(mod_cost(it, rank))
        }
        _ => None,
    }
}

/// See [`super::slot_charge`].
pub(crate) fn slot_charge(cost: SlotCost, slot: Option<Polarity>) -> i16 {
    if cost.drain >= 0 {
        // E-9.14.
        let d = cost.drain;
        let Some(sp) = slot else {
            return d;
        };
        let matching = match cost.polarity {
            PickPolarity::Polarized(p) => p == sp || (sp == Polarity::Any && p != Polarity::Umbra),
            PickPolarity::Unpolarized => sp == Polarity::Any,
            PickPolarity::Unknown => false,
        };
        if matching {
            (d + 1) / 2
        } else {
            // floor(1.25·d + 0.5) = floor((5d + 2) / 4) for d ≥ 0 (Decision, UNVERIFIED, OQ-901).
            (5 * d + 2) / 4
        }
    } else {
        // E-9.15: b = −ξ(r) > 0; the slot charges −β.
        let b = -cost.drain;
        let beta = match slot {
            None => b,
            Some(sp) => {
                let matching = sp == Polarity::Any
                    || matches!(cost.polarity, PickPolarity::Polarized(p) if p == sp);
                if matching {
                    2 * b
                } else {
                    // floor(0.8·b) (Decision, UNVERIFIED, OQ-902).
                    (4 * b) / 5
                }
            }
        };
        -beta
    }
}

/// See [`SlotCost::min_charge`].
pub(crate) fn min_charge(cost: &SlotCost) -> i16 {
    if cost.drain >= 0 {
        match cost.polarity {
            PickPolarity::Unknown => cost.drain,
            _ => (cost.drain + 1) / 2,
        }
    } else {
        2 * cost.drain
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Minimum Forma (E-9.19)
// ---------------------------------------------------------------------------------------------------------------

/// Polarity values of a slot as an index: 0 = none, then the eight polarities.
const N_POL: usize = 9;
const POLS: [Polarity; 8] = [
    Polarity::Madurai,
    Polarity::Vazarin,
    Polarity::Naramon,
    Polarity::Zenurik,
    Polarity::Unairu,
    Polarity::Penjaga,
    Polarity::Umbra,
    Polarity::Any,
];

fn pol_index(p: Option<Polarity>) -> usize {
    match p {
        None => 0,
        Some(p) => 1 + POLS.iter().position(|x| *x == p).unwrap_or(7),
    }
}

fn pol_of(i: usize) -> Option<Polarity> {
    if i == 0 { None } else { Some(POLS[i - 1]) }
}

/// What a Forma can do to one slot for one pick: the polarity it gets and the kind of Forma spent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormaKind {
    Regular,
    Umbra,
}

/// The allowed Forma of an item (09 §6.1 table; T-35 Forma types).
#[derive(Debug, Clone, Copy)]
pub(crate) struct FormaRules {
    pub types: FormaTypes,
    /// Umbra Forma may be applied to the item (warframes, melee weapons).
    pub umbra_item: bool,
}

impl FormaRules {
    /// The Forma options of a slot for `cost` (E-9.19 "forma" with the Forma types of 09 §6.1 and T-35): every target
    /// an allowed Forma can give the slot; the DP keeps the cheapest. `special`: the Forma that gives ANY on this
    /// slot when it is the stance (`STANCE`) or an aura (`AURA`) slot, `None` for a general or exilus slot.
    /// - Forma: the mod's standard polarity (M, N, V, Z, U, P), or none;
    /// - Umbra Forma: UMB for an Umbra mod, on an item that allows it, not on the stance or aura slot;
    /// - ANY: Omni Forma on any slot but the stance slot, Stance or Aura Forma on its own slot; for every mod ANY
    ///   matches (E-9.14, E-9.15, T04-7: polarized non-Umbra mods and unpolarized mods);
    /// - a riven of unknown polarity can only be Forma'd to none (E-9.59).
    fn options(
        &self,
        cost: SlotCost,
        special: Option<FormaTypes>,
    ) -> SmallVec<[(Option<Polarity>, FormaKind); 3]> {
        let t = self.types;
        let forma = t.contains(FormaTypes::FORMA);
        let mut v = SmallVec::new();
        match cost.polarity {
            PickPolarity::Polarized(Polarity::Umbra) => {
                if self.umbra_item && t.contains(FormaTypes::UMBRA) && special.is_none() {
                    v.push((Some(Polarity::Umbra), FormaKind::Umbra));
                }
            }
            PickPolarity::Polarized(p) if p != Polarity::Any && forma => {
                v.push((Some(p), FormaKind::Regular));
            }
            _ => {}
        }
        let any_matches = !matches!(
            cost.polarity,
            PickPolarity::Unknown | PickPolarity::Polarized(Polarity::Umbra)
        );
        if any_matches {
            let omni = t.contains(FormaTypes::OMNI) && special != Some(FormaTypes::STANCE);
            let own = special.is_some_and(|sp| t.contains(sp));
            if omni || own {
                v.push((Some(Polarity::Any), FormaKind::Regular));
            }
        }
        if forma {
            v.push((None, FormaKind::Regular));
        }
        v
    }
}

/// Min U per (regular Forma, Umbra Forma) over every layout (E-9.19).
type Frontier = BTreeMap<(u8, u8), i32>;

fn add_opt(map: &mut Frontier, key: (u8, u8), u: i32) {
    map.entry(key).and_modify(|v| *v = (*v).min(u)).or_insert(u);
}

/// The DP of E-9.19 over the free slots (`counts`: number of slots per polarity value) and the mods assigned to them
/// (positions free, E-9.20). Without `forma` only the keep option exists (mode `current` over the build's layout).
fn assign(counts: [u8; N_POL], mods: &[SlotCost], forma: Option<&FormaRules>) -> Frontier {
    // State: remaining slots per polarity value; value: Frontier.
    let mut states: BTreeMap<[u8; N_POL], Frontier> = BTreeMap::new();
    states.insert(counts, Frontier::from([((0, 0), 0)]));
    for cost in mods {
        let mut next: BTreeMap<[u8; N_POL], Frontier> = BTreeMap::new();
        for (state, front) in &states {
            for c in 0..N_POL {
                if state[c] == 0 {
                    continue;
                }
                let mut rest = *state;
                rest[c] -= 1;
                let p = pol_of(c);
                let mut options: SmallVec<[(i32, Option<FormaKind>); 4]> = SmallVec::new();
                options.push((i32::from(slot_charge(*cost, p)), None));
                if let Some(rules) = forma {
                    for (target, kind) in rules.options(*cost, None) {
                        if target != p {
                            options.push((i32::from(slot_charge(*cost, target)), Some(kind)));
                        }
                    }
                }
                let entry = next.entry(rest).or_default();
                for ((reg, umb), u) in front {
                    for (charge, kind) in &options {
                        let key = match kind {
                            None => (*reg, *umb),
                            Some(FormaKind::Regular) => (reg + 1, *umb),
                            Some(FormaKind::Umbra) => (*reg, umb + 1),
                        };
                        add_opt(entry, key, u + charge);
                    }
                }
            }
        }
        states = next;
    }
    let mut out = Frontier::new();
    for front in states.values() {
        for (k, u) in front {
            add_opt(&mut out, *k, *u);
        }
    }
    out
}

/// The options of a fixed slot (weapon exilus and stance, warframe aura): keep its polarity, or Forma it.
fn fixed_slot(
    cost: SlotCost,
    innate: Option<Polarity>,
    forma: Option<&FormaRules>,
    special: Option<FormaTypes>,
) -> Vec<(i32, (u8, u8))> {
    let mut v = vec![(i32::from(slot_charge(cost, innate)), (0, 0))];
    if let Some(rules) = forma {
        for (target, kind) in rules.options(cost, special) {
            if target != innate {
                let k = match kind {
                    FormaKind::Regular => (1, 0),
                    FormaKind::Umbra => (0, 1),
                };
                v.push((i32::from(slot_charge(cost, target)), k));
            }
        }
    }
    v
}

fn combine(front: Frontier, opts: &[(i32, (u8, u8))]) -> Frontier {
    let mut out = Frontier::new();
    for ((reg, umb), u) in front {
        for (c, (r2, u2)) in opts {
            add_opt(&mut out, (reg + r2, umb + u2), u + c);
        }
    }
    out
}

/// The selection of E-9.19: N_forma* = min Forma over the layouts with U ≤ C_cap, ties by the smaller U; without one,
/// the smallest U of any layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Best {
    pub used: i32,
    /// (regular, Umbra) Forma of the minimum-Forma layout; `None` when no layout fits.
    pub forma: Option<(u8, u8)>,
}

fn select(front: &Frontier, cap: i32) -> Best {
    let feasible = front
        .iter()
        .filter(|(_, u)| **u <= cap)
        .min_by_key(|((r, m), u)| (u16::from(*r) + u16::from(*m), **u, *m));
    match feasible {
        Some((k, u)) => Best {
            used: *u,
            forma: Some(*k),
        },
        None => Best {
            used: front.values().copied().min().unwrap_or(0),
            forma: None,
        },
    }
}

/// A slot whose position is fixed (weapon exilus and stance, warframe aura; E-9.20): the pick's inputs, the slot's
/// innate and current polarity, the special Forma that gives ANY there, and whether only "keep" exists (an exalted
/// stance slot).
pub(crate) type FixedSlot = (
    SlotCost,
    Option<Polarity>,
    Option<Polarity>,
    Option<FormaTypes>,
    bool,
);

/// One item's capacity problem: free slots (polarity multisets, innate and current), fixed slots and the capacity.
#[derive(Debug, Clone)]
pub(crate) struct ItemProblem {
    pub cap: i32,
    pub innate: [u8; N_POL],
    pub current: [u8; N_POL],
    /// Fixed slots: cost, innate polarity, current polarity, the special Forma that gives ANY there, keep only.
    pub fixed: Vec<FixedSlot>,
    /// Mods already known to go into the free slots (the warframe's general and exilus mods).
    pub mods: Vec<SlotCost>,
    pub forma: FormaRules,
}

/// The outcome of one item: the minimum-Forma layout and the best U of the current layout.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ItemOutcome {
    pub best: Best,
    /// Min U over the assignments of the build's own layout (mode `current`, no Forma).
    pub current_used: i32,
    /// Min U per (regular, Umbra) Forma over every layout from the innate polarities.
    frontier: Frontier,
}

impl ItemProblem {
    pub fn solve(&self, extra: &[SlotCost]) -> ItemOutcome {
        let mut mods = self.mods.clone();
        mods.extend_from_slice(extra);
        // Each fixed slot: keep, or Forma; the current layout keeps every slot as the build has it.
        let mut front = assign(self.innate, &mods, Some(&self.forma));
        let mut cur = assign(self.current, &mods, None);
        for (cost, innate, current, special, keep_only) in &self.fixed {
            let forma = if *keep_only { None } else { Some(&self.forma) };
            front = combine(front, &fixed_slot(*cost, *innate, forma, *special));
            cur = combine(cur, &fixed_slot(*cost, *current, None, None));
        }
        ItemOutcome {
            best: select(&front, self.cap),
            current_used: cur.values().copied().min().unwrap_or(0),
            frontier: front,
        }
    }

    /// Whether the outcome breaks E-9.18 under `mode`, and the U the violation names: the current layout's (mode
    /// `current`), the smallest U of any layout (`any_forma`), the smallest U with at most N Forma (`budget(N)`).
    pub fn exceeded(&self, o: &ItemOutcome, mode: CapacityMode) -> Option<i32> {
        match mode {
            CapacityMode::Ignore => None,
            CapacityMode::Current => (o.current_used > self.cap).then_some(o.current_used),
            CapacityMode::AnyForma => o.best.forma.is_none().then_some(o.best.used),
            CapacityMode::Budget(n) => match o.best.forma {
                Some((r, m)) if u16::from(r) + u16::from(m) <= u16::from(n) => None,
                _ => Some(
                    o.frontier
                        .iter()
                        .filter(|((r, m), _)| u16::from(*r) + u16::from(*m) <= u16::from(n))
                        .map(|(_, u)| *u)
                        .min()
                        .unwrap_or(o.best.used),
                ),
            },
        }
    }
}

fn counts(pols: impl IntoIterator<Item = Option<Polarity>>) -> [u8; N_POL] {
    let mut c = [0u8; N_POL];
    for p in pols {
        c[pol_index(p)] += 1;
    }
    c
}

/// The polarity of a slot in the build's layout: the document's entry (`None` = Forma'd to none), else innate.
fn current_pol(
    map: &std::collections::BTreeMap<SlotId, Option<Polarity>>,
    id: SlotId,
    innate: Option<Polarity>,
) -> Option<Polarity> {
    match map.get(&id) {
        Some(p) => *p,
        None => innate,
    }
}

/// The weapon problem of a build without its general-slot mods (09 E-9.16, E-9.17 weapon form, E-9.19).
pub(crate) fn weapon_problem(gd: &GameData, b: &Build, forma: FormaTypes) -> Option<ItemProblem> {
    let cx = WeaponCtx::new(gd, b)?;
    let w = cx.w;
    let catalyst = b.item.catalyst || is_exalted(w);
    let cap = match b.item.capacity_override {
        Some(c) => i32::from(c),
        None => i32::from(b.item.rank) * if catalyst { 2 } else { 1 },
    };
    let innate_at = |i: u8| w.polarities.get(usize::from(i)).copied();
    let innate = counts((0..8).map(innate_at));
    let current =
        counts((0..8).map(|i| current_pol(&b.item.polarities, SlotId::Gen(i), innate_at(i))));
    let mut fixed = Vec::new();
    if cx.slot_def(SlotId::Exilus).is_some()
        && let Slot::Mod { item, rank, .. } = &b.exilus
        && let Some(it) = gd.bundle().items.get(item.idx())
    {
        let cost = mod_cost(it, *rank);
        let cur = current_pol(&b.item.polarities, SlotId::Exilus, w.exilus_polarity);
        fixed.push((cost, w.exilus_polarity, cur, None, false));
    }
    // A stance_fixed weapon always holds its fixed stance (09 E-9.15, E-9.19), whether or not the build names it.
    let fixed_stance = cx
        .stance_fixed
        .then(|| w.melee.as_ref().and_then(|m| m.fixed_stance))
        .flatten();
    if cx.slot_def(SlotId::Stance).is_some()
        && let Some(st) = b
            .stance
            .or(fixed_stance)
            .and_then(|s| gd.bundle().stances.get(s.idx()))
        && let Some(it) = gd.bundle().items.get(st.item.idx())
    {
        let cost = mod_cost(it, stance_rank(gd, b, it, b.stance_rank));
        let cur = if cx.stance_fixed {
            w.stance_polarity
        } else {
            current_pol(&b.item.polarities, SlotId::Stance, w.stance_polarity)
        };
        fixed.push((
            cost,
            w.stance_polarity,
            cur,
            Some(FormaTypes::STANCE),
            cx.stance_fixed,
        ));
    }
    Some(ItemProblem {
        cap,
        innate,
        current,
        fixed,
        mods: Vec::new(),
        forma: FormaRules {
            types: forma,
            umbra_item: cx.umbra_item(),
        },
    })
}

/// The weapon's general-slot picks with their capacity inputs.
pub(crate) fn weapon_mains(gd: &GameData, b: &Build) -> Vec<(SlotId, SlotCost)> {
    let mut v = Vec::new();
    for (i, s) in b.r#gen.iter().enumerate() {
        let id = SlotId::Gen(i as u8);
        let cost = match s {
            Slot::Empty => None,
            Slot::Mod { item, rank, .. } => gd
                .bundle()
                .items
                .get(item.idx())
                .map(|it| mod_cost(it, *rank)),
            Slot::Riven(r) => Some(riven_cost(gd, r)),
        };
        if let Some(c) = cost {
            v.push((id, c));
        }
    }
    v
}

/// The warframe problem (09 E-9.17 warframe form, E-9.20: the exilus slot joins the general multiset; the auras keep
/// their polarities). C_cap = 30 · (1 + reactor) (09 E-9.16: warframe MaxRank 30).
pub(crate) fn frame_problem(gd: &GameData, b: &Build, forma: FormaTypes) -> ItemProblem {
    let fl = &b.frame;
    let frame = fl.frame.and_then(|f| gd.bundle().frames.get(f.idx()));
    let innate_gen = |i: u8| frame.and_then(|f| f.polarities.get(usize::from(i)).copied());
    let innate_ex = frame.and_then(|f| f.exilus_polarity);
    let innate = counts((0..8).map(innate_gen).chain(std::iter::once(innate_ex)));
    let current = counts(
        (0..8)
            .map(|i| current_pol(&fl.polarities, SlotId::FGen(i), innate_gen(i)))
            .chain(std::iter::once(current_pol(
                &fl.polarities,
                SlotId::FExilus,
                innate_ex,
            ))),
    );
    let mut mods = Vec::new();
    for s in fl.r#gen.iter().chain(std::iter::once(&fl.exilus)) {
        if let Slot::Mod { item, rank, .. } = s
            && let Some(it) = gd.bundle().items.get(item.idx())
        {
            mods.push(mod_cost(it, *rank));
        }
    }
    let mut fixed = Vec::new();
    for (i, s) in fl.auras.iter().enumerate() {
        if let Slot::Mod { item, rank, .. } = s
            && let Some(it) = gd.bundle().items.get(item.idx())
        {
            let innate = frame.and_then(|f| f.aura_polarities.get(i).copied());
            let cur = current_pol(&fl.polarities, SlotId::Aura(i as u8), innate);
            fixed.push((
                mod_cost(it, *rank),
                innate,
                cur,
                Some(FormaTypes::AURA),
                false,
            ));
        }
    }
    ItemProblem {
        cap: 30 * if fl.reactor { 2 } else { 1 },
        innate,
        current,
        fixed,
        mods,
        forma: FormaRules {
            types: forma,
            umbra_item: true,
        },
    }
}

impl<'a> CapacityModel<'a> {
    pub(crate) fn build(
        gd: &'a GameData,
        context: &'a Build,
        mode: CapacityMode,
        forma: FormaTypes,
    ) -> CapacityModel<'a> {
        let weapon = weapon_problem(gd, context, forma);
        let frame = context.frame.frame_complete.then(|| {
            let p = frame_problem(gd, context, forma);
            let o = p.solve(&[]);
            ItemCapacity {
                used: o.best.used,
                capacity: p.cap,
                forma: o.best.forma.map(|f| f.0),
                umbra_forma: o.best.forma.map(|f| f.1),
            }
        });
        let rank = context.item.rank;
        let forma_applied_min = (rank > 30).then(|| (rank - 30).div_ceil(2));
        CapacityModel {
            gd,
            context,
            mode,
            weapon,
            frame,
            forma_applied_min,
        }
    }

    pub(crate) fn outcome(&self, mains: &[(SlotId, SlotCost)]) -> Option<ItemOutcome> {
        let extra: Vec<SlotCost> = mains.iter().map(|(_, c)| *c).collect();
        self.weapon.as_ref().map(|p| p.solve(&extra))
    }

    pub(crate) fn report_of(&self, mains: &[(SlotId, SlotCost)]) -> CapacityReport {
        let _ = (self.gd, self.context);
        let o = self.outcome(mains);
        let o = o.as_ref();
        let riven_defaults = mains
            .iter()
            .filter(|(_, c)| c.default_drain || c.polarity == PickPolarity::Unknown)
            .map(|(slot, c)| RivenDefault {
                slot: *slot,
                drain: c.default_drain,
                polarity: c.polarity == PickPolarity::Unknown,
            })
            .collect();
        CapacityReport {
            used: o.map_or(0, |o| o.best.used),
            capacity: self.weapon.as_ref().map_or(0, |p| p.cap),
            forma: o.and_then(|o| o.best.forma.map(|f| f.0)),
            umbra_forma: o.and_then(|o| o.best.forma.map(|f| f.1)),
            mode: self.mode,
            forma_applied_min: self.forma_applied_min,
            warframe: self.frame.clone(),
            riven_defaults,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(d: i16, p: Option<Polarity>) -> SlotCost {
        SlotCost {
            drain: d,
            polarity: p.map_or(PickPolarity::Unpolarized, PickPolarity::Polarized),
            default_drain: false,
        }
    }

    /// TV-09-02 (a): Braton Prime, no innate polarities, C_cap 60: N_forma* = 6, U = 57.
    #[test]
    fn tv_09_02_a_min_forma() {
        use Polarity::*;
        let mods = [
            c(14, Some(Madurai)),
            c(16, Some(Madurai)),
            c(14, Some(Madurai)),
            c(9, Some(Madurai)),
            c(9, Some(Madurai)),
            c(11, Some(Naramon)),
            c(11, Some(Naramon)),
            c(9, Some(Madurai)),
        ];
        let p = ItemProblem {
            cap: 60,
            innate: counts([None; 8]),
            current: counts([None; 8]),
            fixed: Vec::new(),
            mods: Vec::new(),
            forma: FormaRules {
                types: FormaTypes::all(),
                umbra_item: false,
            },
        };
        let o = p.solve(&mods);
        assert_eq!(
            o.best,
            Best {
                used: 57,
                forma: Some((6, 0))
            }
        );
        assert_eq!(o.current_used, 93);
        assert_eq!(p.exceeded(&o, CapacityMode::Budget(5)), Some(61));
        assert_eq!(p.exceeded(&o, CapacityMode::Budget(6)), None);
    }

    fn problem(types: FormaTypes, fixed: Vec<FixedSlot>, cap: i32) -> ItemProblem {
        ItemProblem {
            cap,
            innate: counts([None; 8]),
            current: counts([None; 8]),
            fixed,
            mods: Vec::new(),
            forma: FormaRules {
                types,
                umbra_item: false,
            },
        }
    }

    /// 09 §6.1: Omni Forma gives ANY on any slot but the stance slot, so an unpolarized mod (matching in ANY, E-9.14,
    /// T04-7) costs ceil(d/2) with one Forma; with Forma alone it can only be Forma'd to none (cost d).
    #[test]
    fn unpolarized_mod_omni_forma() {
        let p = problem(FormaTypes::all(), Vec::new(), 60);
        assert_eq!(
            p.solve(&[c(15, None)]).best,
            Best {
                used: 15,
                forma: Some((0, 0))
            }
        );
        // Capacity 10: only the Omni Forma layout (ceil(15/2) = 8) fits.
        let p = problem(FormaTypes::all(), Vec::new(), 10);
        assert_eq!(
            p.solve(&[c(15, None)]).best,
            Best {
                used: 8,
                forma: Some((1, 0))
            }
        );
        let p = problem(FormaTypes::FORMA, Vec::new(), 10);
        assert_eq!(p.solve(&[c(15, None)]).best.forma, None);
        // A riven of unknown polarity: none only, even with Omni Forma (E-9.59).
        let unknown = SlotCost {
            drain: 15,
            polarity: PickPolarity::Unknown,
            default_drain: false,
        };
        let p = problem(FormaTypes::all(), Vec::new(), 10);
        assert_eq!(p.solve(&[unknown]).best.forma, None);
    }

    /// 09 §6.1: Omni Forma gives ANY on an aura slot when neither Forma nor Aura Forma is allowed; Stance and Aura
    /// Forma give ANY to an unpolarized stance or aura mod (β = 2b, E-9.15); Omni Forma never reaches the stance slot.
    #[test]
    fn special_slot_any() {
        let v = Some(Polarity::Vazarin);
        // Madurai aura (b = 7) in a Vazarin aura slot, Omni Forma only: keep gives floor(0.8·7) = 5, ANY gives 14.
        let aura = (
            c(-7, Some(Polarity::Madurai)),
            v,
            v,
            Some(FormaTypes::AURA),
            false,
        );
        let p = problem(FormaTypes::OMNI, vec![aura], -10);
        assert_eq!(
            p.solve(&[]).best,
            Best {
                used: -14,
                forma: Some((1, 0))
            }
        );
        // Unpolarized aura in a Vazarin slot: Aura Forma → ANY gives 2b.
        let aura = (c(-7, None), v, v, Some(FormaTypes::AURA), false);
        let p = problem(FormaTypes::AURA, vec![aura], -10);
        assert_eq!(p.solve(&[]).best.used, -14);
        // Unpolarized stance (b = 5) in a Vazarin stance slot: Stance Forma gives 2b; Omni Forma does not apply there.
        let st = (c(-5, None), v, v, Some(FormaTypes::STANCE), false);
        let p = problem(FormaTypes::STANCE, vec![st], -10);
        assert_eq!(p.solve(&[]).best.used, -10);
        let p = problem(FormaTypes::OMNI, vec![st], -10);
        assert_eq!(
            p.solve(&[]).best,
            Best {
                used: -4,
                forma: None
            }
        );
    }

    /// E-9.59: ξ0 = d_u − r_u, ξ(r) = ξ0 + r (TV-09-18 (a): drain 16 at rank 8 evaluated at rank 5 is 13).
    #[test]
    fn riven_drain_at_another_rank() {
        let base = SlotCost {
            drain: 13,
            polarity: PickPolarity::Polarized(Polarity::Madurai),
            default_drain: false,
        };
        assert_eq!(slot_charge(base, Some(Polarity::Madurai)), 7);
        assert_eq!(slot_charge(base, Some(Polarity::Naramon)), 16);
    }
}
