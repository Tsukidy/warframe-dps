//! Element combination (01 §4.10-§4.11; domain-model.md §13) and the [`ElementSolver`] of the optimizer
//! (optimizer.md §5.1). Owner: T06.
//!
//! Each element contribution holds a position [`OrderKey`] (01 §4.10.1: main slots 0-7, exilus 8, weapon arcane and
//! Incarnon perk slots 9 with their sub-index, warframe arcanes 10 with the HCET sub-index, the innate group, then
//! non-combining additions); [`combine`] consumes the contributions sorted by key and returns the final elemental
//! sums with the combinations formed (slot order, riven bottom-up, innate group HCET, non-combining added after,
//! 01 §4.11). A contribution holds its position only while it is active with a value > 0 (EC-01-53).

use smallvec::SmallVec;
use wfd_model::{DamageType, DamageVec, ElemOrder};

use crate::stats::ElemEntry;

/// `OrderKey::class_rank` of the weapon arcane and Incarnon perk slots (01 §4.10.1 position 9; the slot layouts'
/// `SlotDef.element_order`).
pub const POS_ARCANE_PERK: u8 = 9;
/// `OrderKey::class_rank` of warframe-arcane elements (01 §4.10.1 position 10, OQ-119; Theorem Demulcent).
pub const POS_WARFRAME_ARCANE: u8 = 10;
/// `OrderKey::class_rank` of the innate group (01 §4.10.1 position 11, §4.10.2): the primaries with B'_p > 0 (value 0:
/// their base is E-1's B'_p, not an element bonus) and the Violet shard Electricity (value = its bonus).
pub const POS_INNATE: u8 = 11;
/// `OrderKey::class_rank` of the non-combining additions (01 §4.10.3): added to their type after the combination.
pub const POS_NON_COMBINING: u8 = 12;

/// Position of an element contribution (domain-model.md §13), ordered lexicographically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OrderKey {
    /// Position class: the slot position 0-9 of 01 §4.10.1, 10 for warframe arcanes, then the innate group, then
    /// non-combining additions (the classes after 10 are T06's constants).
    pub class_rank: u8,
    /// Slot index within the class (riven: its slot).
    pub slot_index: u8,
    /// Sub-index (E-1.8): riven lines bottom-up; at position 9 the weapon arcane slot `arcane<n>` takes n and the
    /// Incarnon perk slot `inc<t>` takes t (2-5), so no two slots tie (01 §4.10.1 position 9, a Decision, UNVERIFIED;
    /// domain-model.md §13; contract review T03b-R2, NEW-CR-3); HCET index of a warframe-arcane element.
    pub sub_index: u8,
}

/// One positioned element contribution: (position, type, value in model units).
pub type OrderedElem = (OrderKey, DamageType, f64);

/// The result of 01 §4.11: the elemental part `E_t` of E-2 per final type, and which secondary elements formed from
/// which primaries.
#[derive(Debug, Clone, PartialEq)]
pub struct ElemOutcome {
    /// `E_t` of E-2 per final type (combining and non-combining contributions; innate bases are E-1's B'_t), without
    /// the `target_weakness` entries (`weakness`).
    pub sums: DamageVec,
    /// Secondary elements formed, in formation order.
    pub combined: SmallVec<[Combination; 3]>,
    /// `elem_dot_sum[t]` of 01 E-1.15: Σ of the entries with `dot_scaling` per type, every class, whether or not
    /// E-1.8 combined them (03 §9.3); E^dot_s of 00 E-13 and E^dot_all,e of 00 E-14 read it. Addition, contract review
    /// DC-11.
    pub elem_dot: DamageVec,
    /// Σ of the non-combining `target_weakness` entries (Sentient Incision, 01 §4.10.4): the composition adds it to
    /// the weakness element of the target layer (Table 4.10-A; `resolve::TargetWeakness::element`), none when that
    /// is `None`. Addition, contract review ENG-4.
    pub weakness: f64,
    /// The positioned constant entries `sums` and `combined` were combined from (01 §4.10.1; the attack's innate
    /// primaries as innate-group entries of value 0, no `target_weakness` entry), filled by L2 so that L3 can
    /// recombine them with the active entries of `gated` for each gate state (01 E-1.14; [`ElemOutcome::recombine`]).
    /// Empty on an outcome that [`combine`] or the [`ElementSolver`] built directly. Addition (CONTRACTS.md T13b, T06
    /// request 1).
    pub entries: SmallVec<[OrderedElem; 8]>,
    /// The combining element entries whose value is gated by a dynamic condition (01 E-1.14: a class (b) effect under
    /// `simulated`, a class (c)/(u) effect with u_e < 1, a simulated threshold predicate), at their positions. They are
    /// **not** in `sums`, `combined` or `elem_dot`, which hold the outcome with every gate off; L3 recombines per gate
    /// assignment (`resolve::point`, engine.md §7.4). Addition (CONTRACTS.md T13b, T06 request 1).
    pub gated: SmallVec<[GatedElem; 1]>,
}

impl Default for ElemOutcome {
    fn default() -> Self {
        ElemOutcome {
            sums: [0.0; wfd_model::N_DT],
            combined: SmallVec::new(),
            elem_dot: [0.0; wfd_model::N_DT],
            weakness: 0.0,
            entries: SmallVec::new(),
            gated: SmallVec::new(),
        }
    }
}

/// One gated combining element entry of [`ElemOutcome::gated`] (01 E-1.14; CONTRACTS.md T13b).
#[derive(Debug, Clone, PartialEq)]
pub struct GatedElem {
    /// The condition ids (`CompiledScenario.conditions`, ascending) the value is gated by: the entry is active while
    /// every one of them is on (a `CondKind::Stacks` condition at its stack count, a `Switch` or `Target` condition
    /// true).
    pub conds: SmallVec<[u16; 2]>,
    /// The positioned entry; its value is per unit of the gate (per stack of a stacking condition, the full value of
    /// a switch or predicate).
    pub elem: OrderedElem,
    /// `dot_scaling` of the entry (E-1.15): while active it adds its value to `elem_dot` of its type.
    pub dot_scaling: bool,
}

impl ElemOutcome {
    /// The outcome of one gate state (01 E-1.14, E-1.8 to E-1.9): [`combine`] over `entries` and the gated entries
    /// that `active` turns on, each at `value · factor` (`active` returns `None` for an inactive entry, else the factor
    /// of its gate: the stack count, or 1). An inactive entry holds no position (EC-01-53). `elem_dot` adds the active
    /// `dot_scaling` values, `weakness` is kept; the result has neither `entries` nor gated entries (L3 needs neither,
    /// and no heap allocation is made for up to 16 entries). Without gated entries the outcome is returned unchanged
    /// (cloned). T13b.
    pub fn recombine(&self, mut active: impl FnMut(&GatedElem) -> Option<f64>) -> ElemOutcome {
        if self.gated.is_empty() {
            return self.clone();
        }
        let mut all: SmallVec<[OrderedElem; 16]> = self.entries.iter().copied().collect();
        let mut dot = self.elem_dot;
        for g in &self.gated {
            if let Some(f) = active(g) {
                let (key, ty, v) = g.elem;
                let v = v * f;
                all.push((key, ty, v));
                if g.dot_scaling {
                    dot[ty.index()] += v;
                }
            }
        }
        let mut out = combine(&all);
        out.elem_dot = dot;
        out.weakness = self.weakness;
        out
    }
}

/// One combination of two primaries into a secondary element (01 §4.11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Combination {
    /// The secondary element.
    pub result: DamageType,
    /// The two primaries, in the order they met.
    pub from: [DamageType; 2],
}

/// 01 §4.11: combine positioned contributions (sorted by key) into the final elemental outcome (`sums`,
/// `combined`). `elem_dot` and `weakness` do not depend on the order: L2 fills them from the `ElemEntry` flags
/// (`dot_scaling`, `weakness`) and passes no `target_weakness` entry here; `combine` leaves them 0. T06.
///
/// E-1.8 as written: the combining contributions (positions 0-10) with a value > 0 enter `Cset` in key order (an entry
/// with value ≤ 0 holds no position and adds nothing, 01 §4.10.1, EC-01-53); each adds its value to ê of its element
/// and appends the element to the sequence at its first occurrence. Innate-group entries (class [`POS_INNATE`]) make
/// their element a member of IG and add their value to ê (the Violet shard Electricity; a base primary has value 0);
/// the members missing from the sequence are appended in HCET order. The sequence pairs in order (01 §4.11 COMBINE),
/// an odd leftover stays a primary, and `sums` holds `E_t = Σ_{p ∈ Grp_t} ê_p + η_t` (E-1.9) with η_t the
/// non-combining entries (class [`POS_NON_COMBINING`], or any entry whose type is not a primary element). Entries
/// are sorted here (stably) by key, so equal keys keep their input order.
pub fn combine(entries: &[OrderedElem]) -> ElemOutcome {
    let mut order: SmallVec<[usize; 16]> = (0..entries.len()).collect();
    order.sort_by_key(|&i| entries[i].0);
    let mut e_hat = [0.0; wfd_model::N_DT];
    let mut innate = [false; 4];
    let mut seq: SmallVec<[DamageType; 4]> = SmallVec::new();
    let mut out = ElemOutcome::default();
    for &i in &order {
        let (key, ty, value) = entries[i];
        let primary = hcet_index(ty);
        match primary {
            Some(p) if key.class_rank < POS_NON_COMBINING => {
                if key.class_rank == POS_INNATE {
                    innate[p] = true;
                    e_hat[ty.index()] += value;
                } else if value > 0.0 {
                    e_hat[ty.index()] += value;
                    if !seq.contains(&ty) {
                        seq.push(ty);
                    }
                }
            }
            _ => out.sums[ty.index()] += value,
        }
    }
    for (p, ty) in DamageType::PRIMARY_ELEMENTS.iter().enumerate() {
        if innate[p] && !seq.contains(ty) {
            seq.push(*ty);
        }
    }
    for pair in seq.chunks(2) {
        match *pair {
            [a, b] => {
                // Two distinct primaries always combine (00 §2.2).
                let result = DamageType::combine(a, b).unwrap_or(a);
                out.sums[result.index()] += e_hat[a.index()] + e_hat[b.index()];
                out.combined.push(Combination {
                    result,
                    from: [a, b],
                });
            }
            [a] => out.sums[a.index()] += e_hat[a.index()],
            _ => {}
        }
    }
    out
}

/// HCET index of a primary element (HEA 0, COL 1, ELE 2, TOX 3; 01 §4.10.2), `None` for every other type.
pub fn hcet_index(t: DamageType) -> Option<usize> {
    DamageType::PRIMARY_ELEMENTS.iter().position(|p| *p == t)
}

/// The final type an innate primary `p` ends in for an outcome (01 E-1.9: its base share joins its group): the
/// secondary of the combination that holds it, else `p` itself.
pub fn final_type(out: &ElemOutcome, p: DamageType) -> DamageType {
    out.combined
        .iter()
        .find(|c| c.from.contains(&p))
        .map(|c| c.result)
        .unwrap_or(p)
}

/// One candidate's element contributions for [`ElementSolver::outcomes`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElemCandidate<'a> {
    /// The caller's identifier of the candidate.
    pub id: u16,
    /// Its element contributions.
    pub entries: &'a [ElemEntry],
}

/// Which free slot realizes an outcome for one candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SlotAssignment {
    /// The candidate's identifier ([`ElemCandidate::id`]).
    pub candidate: u16,
    /// The slot position (an [`OrderKey`] of `slots`).
    pub slot: OrderKey,
}

/// Every distinct element outcome an unordered set of element sources can reach (engine.md §3, optimizer.md §5.1).
#[derive(Debug, Clone, Copy, Default)]
pub struct ElementSolver;

impl ElementSolver {
    /// Every distinct outcome of placing the candidates of `set` into the free slot positions `slots`, with the
    /// already positioned contributions `fixed` (exilus, arcanes, innate, non-combining), and one slot assignment
    /// realizing each (at most 3 outcomes for 3-4 base elements). T06.
    ///
    /// Candidates are placed injectively (one candidate per slot, |set| ≤ |slots|), every assignment is combined with
    /// [`combine`] and the outcomes are deduplicated by the set of formed combinations and the sums (bit equality;
    /// the order in which two primaries met does not matter), in the order of
    /// the first assignment that reaches each (lexicographic in the candidates' slots). A candidate's `Slot` entries
    /// take the slot's position with sub-index 0 and their `line` as `slot_index`; `Riven` entries take the slot's
    /// position with the bottom-up sub-index of E-1.8 (k − 1 − i over its k primary-element lines); entries of any
    /// other order keep their class position ([`order_key`] with no slot). Candidates without a combining entry are
    /// placed after the others in the remaining slots, so they never multiply the enumeration. With fewer slots than
    /// candidates the result is empty.
    pub fn outcomes(
        fixed: &[OrderedElem],
        set: &[ElemCandidate<'_>],
        slots: &[OrderKey],
    ) -> SmallVec<[(ElemOutcome, Vec<SlotAssignment>); 3]> {
        let mut out: SmallVec<[(ElemOutcome, Vec<SlotAssignment>); 3]> = SmallVec::new();
        if set.len() > slots.len() {
            return out;
        }
        let (active, passive): (Vec<&ElemCandidate>, Vec<&ElemCandidate>) =
            set.iter().partition(|c| c.entries.iter().any(is_combining));
        let mut sorted_slots: Vec<OrderKey> = slots.to_vec();
        sorted_slots.sort();
        let mut used = vec![false; sorted_slots.len()];
        let mut chosen: Vec<usize> = Vec::with_capacity(active.len());
        let mut seen: Vec<(SmallVec<[Combination; 3]>, [u64; wfd_model::N_DT])> = Vec::new();
        place(
            fixed,
            &active,
            &passive,
            &sorted_slots,
            &mut used,
            &mut chosen,
            &mut seen,
            &mut out,
        );
        out
    }
}

/// Whether an entry takes part in the pairing (a combining primary, 01 §4.10.1).
fn is_combining(e: &ElemEntry) -> bool {
    !e.weakness
        && hcet_index(e.ty).is_some()
        && matches!(e.order, ElemOrder::Slot | ElemOrder::Riven)
}

#[allow(clippy::too_many_arguments)]
fn place(
    fixed: &[OrderedElem],
    active: &[&ElemCandidate<'_>],
    passive: &[&ElemCandidate<'_>],
    slots: &[OrderKey],
    used: &mut Vec<bool>,
    chosen: &mut Vec<usize>,
    seen: &mut Vec<(SmallVec<[Combination; 3]>, [u64; wfd_model::N_DT])>,
    out: &mut SmallVec<[(ElemOutcome, Vec<SlotAssignment>); 3]>,
) {
    if chosen.len() < active.len() {
        for s in 0..slots.len() {
            if used[s] {
                continue;
            }
            used[s] = true;
            chosen.push(s);
            place(fixed, active, passive, slots, used, chosen, seen, out);
            chosen.pop();
            used[s] = false;
        }
        return;
    }
    let mut entries: Vec<OrderedElem> = fixed.to_vec();
    let mut assignment: Vec<SlotAssignment> = Vec::with_capacity(active.len() + passive.len());
    for (c, &s) in active.iter().zip(chosen.iter()) {
        positioned(c.entries, Some(slots[s]), &mut entries);
        assignment.push(SlotAssignment {
            candidate: c.id,
            slot: slots[s],
        });
    }
    let mut free = (0..slots.len()).filter(|s| !used[*s]);
    for c in passive {
        let s = free.next().map(|s| slots[s]);
        positioned(c.entries, s, &mut entries);
        if let Some(slot) = s {
            assignment.push(SlotAssignment {
                candidate: c.id,
                slot,
            });
        }
    }
    let mut o = combine(&entries);
    for c in active.iter().chain(passive.iter()) {
        for e in c.entries.iter() {
            let v = crate::stats::fixed_to_f64(e.value);
            if e.dot_scaling {
                o.elem_dot[e.ty.index()] += v;
            }
            if e.weakness {
                o.weakness += v;
            }
        }
    }
    let mut bits = [0u64; wfd_model::N_DT];
    for (b, x) in bits.iter_mut().zip(o.sums.iter()) {
        *b = x.to_bits();
    }
    // The order in which two primaries met does not change the damage: compare the formed types as a set.
    let mut formed = o.combined.clone();
    for c in &mut formed {
        c.from.sort();
    }
    formed.sort_by_key(|c| (c.result, c.from));
    if seen.iter().any(|(c, b)| *c == formed && *b == bits) {
        return;
    }
    seen.push((formed, bits));
    out.push((o, assignment));
}

/// Appends the positioned form of a candidate's entries placed in `slot` (`None` = no slot: class positions only).
fn positioned(entries: &[ElemEntry], slot: Option<OrderKey>, out: &mut Vec<OrderedElem>) {
    let rows = entries
        .iter()
        .filter(|e| e.order == ElemOrder::Riven && hcet_index(e.ty).is_some())
        .count();
    let mut row = 0usize;
    for e in entries {
        if e.weakness {
            continue;
        }
        let mut sub = 0u8;
        if e.order == ElemOrder::Riven && hcet_index(e.ty).is_some() {
            sub = u8::try_from(rows - 1 - row).unwrap_or(u8::MAX);
            row += 1;
        }
        let key = order_key(e, slot, sub);
        out.push((key, e.ty, crate::stats::fixed_to_f64(e.value)));
    }
}

/// The position of one element entry (domain-model.md §13): `Slot` and `Riven` entries at `slot` (the slot's
/// `element_order` and sub-index; `line` as `slot_index` for `Slot` entries, the bottom-up `sub` for riven lines),
/// warframe-arcane entries at [`POS_WARFRAME_ARCANE`] with the HCET sub-index, `Innate` entries in the innate group and
/// every non-primary or `NonCombining` entry with the non-combining additions. A `Slot` or `Riven` entry without a slot
/// (a context source such as a buff) is non-combining.
pub fn order_key(e: &ElemEntry, slot: Option<OrderKey>, riven_sub: u8) -> OrderKey {
    let nc = OrderKey {
        class_rank: POS_NON_COMBINING,
        slot_index: 0,
        sub_index: 0,
    };
    let Some(h) = hcet_index(e.ty) else {
        return nc;
    };
    match e.order {
        ElemOrder::NonCombining => nc,
        ElemOrder::Innate => OrderKey {
            class_rank: POS_INNATE,
            slot_index: 0,
            sub_index: h as u8,
        },
        ElemOrder::WarframeArcane => OrderKey {
            class_rank: POS_WARFRAME_ARCANE,
            slot_index: 0,
            sub_index: h as u8,
        },
        ElemOrder::Slot => match slot {
            Some(k) => OrderKey {
                class_rank: k.class_rank,
                slot_index: e.line,
                sub_index: k.sub_index,
            },
            None => nc,
        },
        ElemOrder::Riven => match slot {
            Some(k) => OrderKey {
                class_rank: k.class_rank,
                slot_index: k.slot_index,
                sub_index: riven_sub,
            },
            None => nc,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_keys_sort_by_class_then_slot_then_sub() {
        let k = |c, s, u| OrderKey {
            class_rank: c,
            slot_index: s,
            sub_index: u,
        };
        let mut v = vec![k(10, 0, 1), k(9, 0, 3), k(0, 7, 0), k(0, 2, 0), k(9, 0, 0)];
        v.sort();
        assert_eq!(
            v,
            vec![k(0, 2, 0), k(0, 7, 0), k(9, 0, 0), k(9, 0, 3), k(10, 0, 1)]
        );
    }

    #[test]
    fn heat_then_cold_combine_to_blast() {
        let key = OrderKey {
            class_rank: 0,
            slot_index: 0,
            sub_index: 0,
        };
        let key2 = OrderKey {
            class_rank: 0,
            slot_index: 1,
            sub_index: 0,
        };
        let out = combine(&[(key, DamageType::HEA, 0.9), (key2, DamageType::COL, 0.9)]);
        assert_eq!(out.combined.len(), 1);
        assert_eq!(out.combined[0].result, DamageType::BLA);
        assert!((out.sums[DamageType::BLA.index()] - 1.8).abs() < 1e-12);
    }

    // ---- 01 §8 test vectors (E-1.8 element outcomes; q checked through E-1.9/E-1.10 with the base shares) ----

    use wfd_model::DamageType as T;

    fn key(pos: u8, sub: u8) -> OrderKey {
        OrderKey {
            class_rank: pos,
            slot_index: 0,
            sub_index: sub,
        }
    }

    fn slot(pos: u8, t: T, v: f64) -> OrderedElem {
        (key(pos, 0), t, v)
    }

    fn innate(t: T, v: f64) -> OrderedElem {
        (
            key(POS_INNATE, hcet_index(t).map(|i| i as u8).unwrap_or(0)),
            t,
            v,
        )
    }

    fn nc(t: T, v: f64) -> OrderedElem {
        (key(POS_NON_COMBINING, 0), t, v)
    }

    /// A riven's primary-element rows (display order) at slot position `pos`, bottom-up (E-1.8: sub = k − 1 − i).
    fn riven(pos: u8, rows: &[(T, f64)]) -> Vec<OrderedElem> {
        let k = rows.len();
        rows.iter()
            .enumerate()
            .map(|(i, (t, v))| (key(pos, (k - 1 - i) as u8), *t, *v))
            .collect()
    }

    /// q_t (/32) of 01 E-1.9, E-1.10 for a base vector, physical bonuses and an outcome: every primary of the base
    /// joins the final type of its group, other base types stay.
    fn q32(base: &[(T, f64)], phys: [f64; 3], out: &ElemOutcome) -> Vec<(T, i64)> {
        let total: f64 = base.iter().map(|(_, v)| v).sum();
        let mut r = out.sums;
        for (t, v) in base {
            let share = v / total;
            match T::IPS.iter().position(|p| p == t) {
                Some(i) => r[t.index()] += share * (1.0 + phys[i]),
                None if hcet_index(*t).is_some() => r[final_type(out, *t).index()] += share,
                None => r[t.index()] += share,
            }
        }
        let mut q: Vec<(T, i64)> = Vec::new();
        for t in T::ALL {
            let x = r[t.index()];
            let k = (x.abs() * 32.0 + 0.5).floor() as i64 * if x < 0.0 { -1 } else { 1 };
            if k != 0 {
                q.push((*t, k));
            }
        }
        q
    }

    fn types(out: &ElemOutcome) -> Vec<T> {
        out.combined.iter().map(|c| c.result).collect()
    }

    #[test]
    fn tv_01_01_braton_prime_cor() {
        let base = [(T::IMP, 1.75), (T::PUN, 12.25), (T::SLA, 21.0)];
        let out = combine(&[slot(4, T::TOX, 0.9), slot(5, T::ELE, 0.9)]);
        assert_eq!(types(&out), vec![T::COR]);
        assert_eq!(out.combined[0].from, [T::TOX, T::ELE]);
        assert_eq!(
            q32(&base, [0.0; 3], &out),
            vec![(T::IMP, 2), (T::PUN, 11), (T::SLA, 19), (T::COR, 58)]
        );
    }

    #[test]
    fn tv_01_07_two_innate_primaries_and_violet() {
        // Tenet Glaxion COL 34, valence HEA v 0.60 (V_HEA 20.4, B' 54.4); Infected Clip slot 0; Tauforged Violet 0.60.
        let base = [(T::COL, 34.0), (T::HEA, 20.4)];
        let with = combine(&[
            slot(0, T::TOX, 0.9),
            innate(T::COL, 0.0),
            innate(T::HEA, 0.0),
            innate(T::ELE, 0.6),
        ]);
        assert_eq!(types(&with), vec![T::GAS, T::MAG]);
        assert_eq!(
            q32(&base, [0.0; 3], &with),
            vec![(T::GAS, 41), (T::MAG, 39)]
        );
        let without = combine(&[
            slot(0, T::TOX, 0.9),
            innate(T::COL, 0.0),
            innate(T::HEA, 0.0),
        ]);
        assert_eq!(
            q32(&base, [0.0; 3], &without),
            vec![(T::COL, 20), (T::GAS, 41)]
        );
        let none = combine(&[innate(T::COL, 0.0), innate(T::HEA, 0.0)]);
        assert_eq!(q32(&base, [0.0; 3], &none), vec![(T::BLA, 32)]);
    }

    #[test]
    fn tv_01_08_riven_bottom_up() {
        let base = [(T::IMP, 1.75), (T::PUN, 12.25), (T::SLA, 21.0)];
        let rv = [(T::ELE, 1.0), (T::COL, 0.8)];
        // (a) Hellfire slot 0, riven slot 1 → [HEA, COL, ELE] → BLA 54, ELE 32; Σq 118.
        let mut a = vec![slot(0, T::HEA, 0.9)];
        a.extend(riven(1, &rv));
        let a = combine(&a);
        let qa = q32(&base, [0.0; 3], &a);
        assert!(
            qa.contains(&(T::BLA, 54)) && qa.contains(&(T::ELE, 32)),
            "{qa:?}"
        );
        assert_eq!(qa.iter().map(|x| x.1).sum::<i64>(), 118);
        // (b) riven slot 0, Hellfire slot 1 → [COL, ELE, HEA] → MAG 58, HEA 29; Σq 119.
        let mut bv = riven(0, &rv);
        bv.push(slot(1, T::HEA, 0.9));
        let bo = combine(&bv);
        let qb = q32(&base, [0.0; 3], &bo);
        assert!(
            qb.contains(&(T::MAG, 58)) && qb.contains(&(T::HEA, 29)),
            "{qb:?}"
        );
        assert_eq!(qb.iter().map(|x| x.1).sum::<i64>(), 119);
        // (c) riven alone → MAG 58.
        assert!(q32(&base, [0.0; 3], &combine(&riven(0, &rv))).contains(&(T::MAG, 58)));
        // Tenet Detron (RAD 26, ELE valence): riven [TOX] → COR + innate RAD; riven [HEA, COL, TOX] slot 0 + Convulsion
        // slot 1 → [TOX, COL, HEA, ELE] → VIR + RAD.
        let mut d = riven(0, &[(T::TOX, 0.9)]);
        d.push(innate(T::ELE, 0.0));
        assert_eq!(types(&combine(&d)), vec![T::COR]);
        let mut e = riven(0, &[(T::HEA, 0.6), (T::COL, 0.6), (T::TOX, 0.6)]);
        e.push(slot(1, T::ELE, 0.9));
        e.push(innate(T::ELE, 0.0));
        let eo = combine(&e);
        assert_eq!(types(&eo), vec![T::VIR, T::RAD]);
        assert_eq!(eo.combined[0].from, [T::TOX, T::COL]);
    }

    #[test]
    fn tv_01_09_amprex_innate_pulled_forward() {
        let base = [(T::ELE, 22.0)];
        let a = combine(&[
            slot(0, T::ELE, 0.9),
            slot(1, T::HEA, 0.9),
            slot(2, T::COL, 0.9),
            innate(T::ELE, 0.0),
        ]);
        assert_eq!(q32(&base, [0.0; 3], &a), vec![(T::COL, 29), (T::RAD, 90)]);
        let b = combine(&[
            slot(0, T::HEA, 0.9),
            slot(1, T::COL, 0.9),
            innate(T::ELE, 0.0),
        ]);
        assert_eq!(q32(&base, [0.0; 3], &b), vec![(T::ELE, 32), (T::BLA, 58)]);
        let c = combine(&[slot(0, T::HEA, 0.9), innate(T::ELE, 0.0)]);
        assert_eq!(q32(&base, [0.0; 3], &c), vec![(T::RAD, 61)]);
        let d = combine(&[
            slot(0, T::COL, 0.9),
            slot(1, T::TOX, 0.9),
            slot(2, T::HEA, 0.9),
            innate(T::ELE, 0.0),
        ]);
        assert_eq!(types(&d), vec![T::VIR, T::RAD]);
    }

    #[test]
    fn tv_01_10_exilus_after_slot_7() {
        let base = [(T::IMP, 1.75), (T::PUN, 12.25), (T::SLA, 21.0)];
        let out = combine(&[
            slot(0, T::HEA, 0.9),
            slot(7, T::TOX, 0.9),
            slot(8, T::COL, 0.9),
        ]);
        let q = q32(&base, [0.0; 3], &out);
        assert!(
            q.contains(&(T::GAS, 58)) && q.contains(&(T::COL, 29)),
            "{q:?}"
        );
        assert_eq!(q.iter().map(|x| x.1).sum::<i64>(), 119);
    }

    #[test]
    fn tv_01_11_first_occurrence_fixes_the_position() {
        let base = [(T::IMP, 1.75), (T::PUN, 12.25), (T::SLA, 21.0)];
        let out = combine(&[
            slot(0, T::TOX, 0.9),
            slot(1, T::HEA, 0.6),
            slot(2, T::COL, 0.9),
            slot(3, T::HEA, 0.9),
        ]);
        let q = q32(&base, [0.0; 3], &out);
        assert!((out.sums[T::GAS.index()] - 2.4).abs() < 1e-12);
        assert!(
            q.contains(&(T::GAS, 77)) && q.contains(&(T::COL, 29)),
            "{q:?}"
        );
        assert_eq!(q.iter().map(|x| x.1).sum::<i64>(), 138);
    }

    #[test]
    fn tv_01_19_non_combining_stay_separate() {
        let base = [(T::IMP, 100.0)];
        let a = combine(&[slot(0, T::TOX, 0.9), nc(T::COR, 1.1)]);
        assert_eq!(
            q32(&base, [0.0; 3], &a),
            vec![(T::IMP, 32), (T::TOX, 29), (T::COR, 35)]
        );
        let b = combine(&[slot(0, T::HEA, 0.9), nc(T::RAD, 1.1)]);
        assert_eq!(
            q32(&base, [0.0; 3], &b),
            vec![(T::IMP, 32), (T::HEA, 29), (T::RAD, 35)]
        );
        let c = combine(&[slot(0, T::TOX, 0.9), nc(T::VIR, 0.975)]);
        assert_eq!(
            q32(&base, [0.0; 3], &c),
            vec![(T::IMP, 32), (T::TOX, 29), (T::VIR, 31)]
        );
        let d = combine(&[slot(0, T::TOX, 0.9), nc(T::ELE, 0.5)]);
        assert_eq!(
            q32(&base, [0.0; 3], &d),
            vec![(T::IMP, 32), (T::ELE, 16), (T::TOX, 29)]
        );
        assert!(d.combined.is_empty(), "no Corrosive");
    }

    #[test]
    fn tv_01_21_reactive_storm_element_part() {
        // Desert Wind IMP 250 with Fever Strike: TOX stays a primary (29/32); the converted Impact is E-1.9's
        // non-combining weakness conversion (T13), never an innate element (the inspiration-style GAS 61/32 is rejected).
        let base = [(T::IMP, 250.0)];
        let out = combine(&[slot(0, T::TOX, 0.9)]);
        assert!(out.combined.is_empty());
        assert!(q32(&base, [1.65, 0.0, 0.0], &out).contains(&(T::TOX, 29)));
    }

    #[test]
    fn tv_01_23_hcet_priority_table() {
        // Rows: bonus X + modded Y → innate W = Heat / Cold / Electricity / Toxin (rendered `Tenet_Detron.parsed.html`).
        let table: [(T, T, [&str; 4]); 12] = [
            (T::HEA, T::COL, ["BLA", "BLA", "BLA+ELE", "BLA+TOX"]),
            (T::HEA, T::ELE, ["RAD", "RAD+COL", "RAD", "RAD+TOX"]),
            (T::HEA, T::TOX, ["GAS", "GAS+COL", "GAS+ELE", "GAS"]),
            (T::COL, T::HEA, ["BLA", "BLA", "BLA+ELE", "BLA+TOX"]),
            (T::COL, T::ELE, ["RAD+COL", "MAG", "MAG", "MAG+TOX"]),
            (T::COL, T::TOX, ["GAS+COL", "VIR", "VIR+ELE", "VIR"]),
            (T::ELE, T::HEA, ["RAD", "BLA+ELE", "RAD", "RAD+TOX"]),
            (T::ELE, T::COL, ["BLA+ELE", "MAG", "MAG", "MAG+TOX"]),
            (T::ELE, T::TOX, ["GAS+ELE", "VIR+ELE", "COR", "COR"]),
            (T::TOX, T::HEA, ["GAS", "BLA+TOX", "RAD+TOX", "GAS"]),
            (T::TOX, T::COL, ["BLA+TOX", "VIR", "MAG+TOX", "VIR"]),
            (T::TOX, T::ELE, ["RAD+TOX", "MAG+TOX", "COR", "COR"]),
        ];
        let mut cases = 0;
        for (x, y, cells) in table {
            for (w, cell) in T::PRIMARY_ELEMENTS.iter().zip(cells) {
                let out = combine(&[slot(0, y, 0.9), innate(x, 0.0), innate(*w, 0.0)]);
                let mut got: Vec<T> = types(&out);
                for p in [y, x, *w] {
                    if !out.combined.iter().any(|c| c.from.contains(&p)) && !got.contains(&p) {
                        got.push(p);
                    }
                }
                let mut want: Vec<T> = cell.split('+').map(|s| s.parse().expect("type")).collect();
                got.sort();
                want.sort();
                assert_eq!(got, want, "X {x:?} + Y {y:?} → W {w:?}");
                cases += 1;
            }
        }
        assert_eq!(cases, 48);
    }

    #[test]
    fn elements_inactive_or_zero_entries_hold_no_position() {
        // EC-01-53: a combining entry with value 0 holds no position (TV-01-28 (b): Proton Snap inactive).
        let out = combine(&[
            slot(0, T::TOX, 0.0),
            slot(1, T::COL, 0.9),
            slot(2, T::HEA, 0.9),
        ]);
        assert_eq!(types(&out), vec![T::BLA]);
    }

    #[test]
    fn elements_recombine_per_gate_state() {
        // TV-01-28 element part (01 E-1.14, T13b): constant COL slot 1, HEA slot 2; Toxin 1.0 slot 0 gated. On:
        // [TOX, COL, HEA] → VIR + HEA; off: the Toxin holds no position → BLA. `elem_dot` adds the active value.
        let mut el = combine(&[slot(1, T::COL, 0.9), slot(2, T::HEA, 0.9)]);
        el.entries = smallvec::smallvec![slot(1, T::COL, 0.9), slot(2, T::HEA, 0.9)];
        el.gated.push(GatedElem {
            conds: smallvec::smallvec![0],
            elem: slot(0, T::TOX, 1.0),
            dot_scaling: true,
        });
        let on = el.recombine(|_| Some(1.0));
        assert_eq!(types(&on), vec![T::VIR]);
        assert!((on.sums[T::VIR.index()] - 1.9).abs() < 1e-12);
        assert!((on.sums[T::HEA.index()] - 0.9).abs() < 1e-12);
        assert!((on.elem_dot[T::TOX.index()] - 1.0).abs() < 1e-12);
        assert!(on.gated.is_empty() && on.entries.is_empty());
        let off = el.recombine(|_| None);
        assert_eq!(types(&off), vec![T::BLA]);
        assert!(off.elem_dot[T::TOX.index()].abs() < 1e-15);
        // A gate factor (a stacking condition at 2 stacks of 0.5).
        let mut el2 = el.clone();
        el2.gated[0].elem.2 = 0.5;
        let two = el2.recombine(|_| Some(2.0));
        assert!((two.sums[T::VIR.index()] - 1.9).abs() < 1e-12);
    }

    #[test]
    fn elements_solver_finds_every_distinct_outcome() {
        // Three primaries (HEA, COL, TOX mods) into three free main slots: the pairings are BLA+TOX, GAS+COL, VIR+HEA.
        let e = |t: T| ElemEntry {
            order: ElemOrder::Slot,
            line: 0,
            ty: t,
            weakness: false,
            dot_scaling: true,
            value: 900_000_000,
        };
        let (h, c, t) = ([e(T::HEA)], [e(T::COL)], [e(T::TOX)]);
        let set = [
            ElemCandidate { id: 0, entries: &h },
            ElemCandidate { id: 1, entries: &c },
            ElemCandidate { id: 2, entries: &t },
        ];
        let slots = [key(0, 0), key(1, 0), key(2, 0)];
        let out = ElementSolver::outcomes(&[], &set, &slots);
        let mut kinds: Vec<Vec<T>> = out.iter().map(|(o, _)| types(o)).collect();
        kinds.sort();
        assert_eq!(kinds, vec![vec![T::BLA], vec![T::GAS], vec![T::VIR]]);
        for (o, assign) in &out {
            assert_eq!(assign.len(), 3);
            assert!((o.elem_dot[T::HEA.index()] - 0.9).abs() < 1e-12);
        }
        assert!(ElementSolver::outcomes(&[], &set, &slots[..2]).is_empty());
    }
}
