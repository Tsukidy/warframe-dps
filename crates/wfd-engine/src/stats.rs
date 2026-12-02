//! Stat vectors and compiled contributions (engine.md §3; domain-model.md §10, §18). Bucket sums are fixed point
//! (`i64` in 1e-9 units), so the order of items never changes a result (I-4) and adding or removing one item is an
//! exact delta (optimizer.md §5); [`StatVec::to_f64`] converts once at L3, applying each row's aggregate
//! (`sum`, `sum→(1+x)`, `sum→Π(1+x)`, `any`, clamps).
//!
//! **Rows with the `max` aggregate** (`cc_floor`, `external.*`; domain-model.md §10) are not sums, so they never
//! travel in [`SparseContrib::entries`] and [`StatVec::add`] / [`StatVec::sub`] never touch them: L1 puts their
//! values in [`SparseContrib::max_entries`], and the slot of a [`StatVec`] holds the maximum over the contributions
//! applied with [`StatVec::raise_max`] (L2 applies every contribution of the build, scenario-fixed sources included).
//! A maximum has no exact inverse: a caller that removes a contribution with `max_entries` (the optimizer's
//! incremental search, T32) recomputes those slots from the remaining contributions. `to_f64` reads them as stored.
//! Owner: T06.

use smallvec::SmallVec;
use wfd_model::{Aggregate, ElemOrder, ItemId, Mechanic, N_STATS, Per, StatKey};

use crate::state::StateVar;

/// Fixed-point scale of [`StatVec`] and [`SparseContrib`] entries: 1 = 10^9 units (domain-model.md §18).
pub const FIXED_SCALE: i64 = 1_000_000_000;

/// Words of a [`StatMask`].
pub const STAT_MASK_WORDS: usize = N_STATS.div_ceil(64);

/// Bucket sums of one attack, one slot per `StatKey` (fixed point, 10^-9 units). Copy-sized for incremental search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StatVec(pub [i64; N_STATS]);

impl StatVec {
    /// Every bucket empty.
    pub const ZERO: StatVec = StatVec([0; N_STATS]);

    /// The raw fixed-point sum of one slot.
    pub fn raw(&self, k: StatKey) -> i64 {
        self.0[k.index()]
    }

    /// Adds a contribution's constant entries [`SparseContrib::entries`] (exact, associative; never a `max` row).
    ///
    /// Fixed-point addition in `i64` is exact and order-independent (I-4). An overflow cannot happen with game values
    /// (|value| < 9.2·10^9 per slot); debug builds check it, release builds wrap, which keeps [`StatVec::sub`] the exact
    /// inverse even then.
    pub fn add(&mut self, c: &SparseContrib) {
        for &(slot, v) in &c.entries {
            let x = &mut self.0[usize::from(slot)];
            debug_assert!(x.checked_add(v).is_some(), "StatVec slot {slot} overflows");
            *x = x.wrapping_add(v);
        }
    }

    /// Removes a contribution's constant entries (the exact inverse of [`StatVec::add`]; `max` rows untouched).
    pub fn sub(&mut self, c: &SparseContrib) {
        for &(slot, v) in &c.entries {
            let x = &mut self.0[usize::from(slot)];
            debug_assert!(x.checked_sub(v).is_some(), "StatVec slot {slot} overflows");
            *x = x.wrapping_sub(v);
        }
    }

    /// Raises each `max` row named in [`SparseContrib::max_entries`] to at least the contribution's value
    /// (domain-model.md §10 aggregate `max`; the empty value is 0). Order-independent, not invertible.
    pub fn raise_max(&mut self, c: &SparseContrib) {
        for &(slot, v) in &c.max_entries {
            let x = &mut self.0[usize::from(slot)];
            *x = (*x).max(v);
        }
    }

    /// The f64 view at L3 with every row's aggregate applied (domain-model.md §10 `aggregate` column; `max` rows as
    /// stored by [`StatVec::raise_max`]). Per row aggregate ([`Aggregate`]):
    ///
    /// | Aggregate | `StatVecF` value of the slot |
    /// |---|---|
    /// | `sum`, `max` | the sum x (the maximum for `max` rows) |
    /// | `sum, clamp` | the sum x; the consuming stage applies its clamp (06 E-6.7 ammo efficiency ≤ 0.75, 07 heavy efficiency ≤ 0.9), so the bound lives with its equation |
    /// | `any` | 1 when the raw sum is nonzero, else 0 (locks) |
    /// | `sum→(1+x)` | the factor 1 + x |
    /// | `sum→Π(1+x)` | the factor 1 + x of the slot's group (one group per `mult.<n>` slot; the stage multiplies the groups of its stage, domain-model.md §14; a `Spot`-stage slot holds Σ s_σ of its sources, read as `get − 1`) |
    ///
    /// Dynamic terms ([`Coeff`]) are added to the sum x before the aggregate by the evaluators (L4).
    pub fn to_f64(&self) -> StatVecF {
        let mut out = [0.0; N_STATS];
        for (i, (o, &raw)) in out.iter_mut().zip(self.0.iter()).enumerate() {
            let x = fixed_to_f64(raw);
            *o = match ROW_AGGREGATE[i] {
                Aggregate::Sum | Aggregate::SumClamp | Aggregate::Max => x,
                Aggregate::Any => {
                    if raw != 0 {
                        1.0
                    } else {
                        0.0
                    }
                }
                Aggregate::SumFactor | Aggregate::SumProduct => 1.0 + x,
            };
        }
        StatVecF(out)
    }
}

/// The aggregate of every slot, in slot order (from `STAT_ROWS`).
static ROW_AGGREGATE: std::sync::LazyLock<[Aggregate; N_STATS]> = std::sync::LazyLock::new(|| {
    let mut out = [Aggregate::Sum; N_STATS];
    for row in wfd_model::STAT_ROWS.iter() {
        let start = usize::from(row.offset);
        for a in out.iter_mut().skip(start).take(usize::from(row.slots)) {
            *a = row.aggregate;
        }
    }
    out
});

/// The aggregate of a slot by dense index (domain-model.md §10).
pub fn slot_aggregate(slot: usize) -> Aggregate {
    ROW_AGGREGATE[slot]
}

/// A model value (fraction, factor, count) in the 10^-9 fixed-point units of [`StatVec`], rounded to the nearest unit
/// (domain-model.md §18: Serration 1.65 → 1_650_000_000).
pub fn to_fixed(x: f64) -> i64 {
    (x * FIXED_SCALE as f64).round() as i64
}

/// The model value of a fixed-point quantity (exact for every value [`to_fixed`] produced from a decimal with at most
/// nine fractional digits, up to the f64 rounding of the division).
pub fn fixed_to_f64(raw: i64) -> f64 {
    raw as f64 / FIXED_SCALE as f64
}

impl Default for StatVec {
    fn default() -> Self {
        StatVec::ZERO
    }
}

/// The f64 form of a [`StatVec`] after aggregation (what the stage functions read).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatVecF(pub [f64; N_STATS]);

impl StatVecF {
    /// The value of one slot.
    pub fn get(&self, k: StatKey) -> f64 {
        self.0[k.index()]
    }
}

/// A set of stat slots (dominance and relevance, optimizer.md §2; `CompiledItem.touched`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct StatMask(pub [u64; STAT_MASK_WORDS]);

impl StatMask {
    /// No slot.
    pub const EMPTY: StatMask = StatMask([0; STAT_MASK_WORDS]);

    /// Adds a slot.
    pub fn insert(&mut self, k: StatKey) {
        let i = k.index();
        self.0[i / 64] |= 1 << (i % 64);
    }

    /// Whether the set holds a slot.
    pub fn contains(&self, k: StatKey) -> bool {
        let i = k.index();
        self.0[i / 64] & (1 << (i % 64)) != 0
    }

    /// The union of two sets.
    pub fn union(&self, other: &StatMask) -> StatMask {
        let mut out = *self;
        for (a, b) in out.0.iter_mut().zip(other.0.iter()) {
            *a |= *b;
        }
        out
    }

    /// Whether no slot is set.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|w| *w == 0)
    }
}

/// Reference to one effect of one item, for traces and condition views (engine.md §11.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EffectRef {
    /// The item.
    pub item: ItemId,
    /// Index of the effect in `Item.effects`.
    pub effect: u16,
}

/// The compiled contribution of one item (or one fixed scenario source) to one attack (domain-model.md §18).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SparseContrib {
    /// Constants on summed rows: (`StatKey` index, value in 10^-9 units). Never a row whose aggregate is `max`.
    pub entries: SmallVec<[(u16, i64); 6]>,
    /// Constants on `max` rows (`cc_floor`, `external.*`): (`StatKey` index, value in 10^-9 units), applied with
    /// [`StatVec::raise_max`]. Addition to domain-model.md §18 (CONTRACTS.md T02a).
    pub max_entries: SmallVec<[(u16, i64); 1]>,
    /// Dynamic terms: value · Π state variables.
    pub coeffs: SmallVec<[Coeff; 2]>,
    /// Element contributions; their positions are fixed at L2 (domain-model.md §13).
    pub elements: SmallVec<[ElemEntry; 2]>,
    /// Parameters of mechanic kinds (magnitudes are in `entries`).
    pub mechanics: SmallVec<[MechanicInst; 1]>,
    /// Set-piece, shard-count, Strength and resolved-stat terms, finalized at L2.
    pub statics: SmallVec<[StaticTerm; 1]>,
    /// The ids of the dynamic conditions this contribution brings (`CompiledScenario.conditions`, ascending): L2
    /// unions them into `CompiledBuild.conditions`. Addition, contract review ENG-2.
    pub conditions: SmallVec<[u16; 1]>,
    /// The effects that produced the entries (traces).
    pub sources: SmallVec<[EffectRef; 4]>,
    /// Element contributions whose value needs a static scalar of the build: the shard count (the Violet shard's
    /// `0.30 + 0.10·N`, 01 §4.10.2), the set count, the build's Strength under T-33 `derive` (Fireball Frenzy, Thermal
    /// Transfer, Venom Dose, Smite Infusion: `value_e = listed_e·Str_e`, 04 E-4.10). An `ElemEntry` holds a number, so
    /// L2's finalizers turn each into one (`compile::build::finalize`). Addition (CONTRACTS.md T06, review fixes).
    pub elem_statics: Vec<ElemStatic>,
    /// The per-effect constant contributions behind `entries` and `max_entries`: (`StatKey` index, effect, value in
    /// 10^-9 units), one row per (slot, effect), so the rows of one slot sum to its entry (exact: both are sums of the
    /// same fixed-point terms). L2 turns them into [`SourceIndex`] rows (ENG-19). Addition (CONTRACTS.md T06, review
    /// fixes).
    pub provenance: SmallVec<[(u16, EffectRef, i64); 2]>,
    /// Combining element contributions whose value is gated by a dynamic condition (01 E-1.14: per-state element
    /// outcomes). Their positions are fixed at L2 like `elements`; L2 carries them into `ElemOutcome.gated` and L3
    /// recombines per gate assignment. Addition (CONTRACTS.md T13b, T06 request 1).
    pub gated_elements: Vec<ElemGated>,
    /// Members of `target_vuln` groups whose type is an item parameter (R-T13-6), folded by L2 into the additive slot
    /// of the chosen type ([`VulnFold`]). Addition (CONTRACTS.md T13d, T23-R10).
    pub vuln_folds: Vec<VulnFold>,
}

/// A member of a multiplicative `target_vuln` group (05 E-5.19) whose damage type is an item parameter (R-T13-6;
/// domain-model.md §17 "param type"): the `mult.<n>` slot and L3 hold one type set per group, so the member's factor
/// `1 + Σx` on `vuln[ℓ][t]` is carried as the term `(1 + Σadd_{ℓ,t})·x` of the additive slot `vuln_add.<ℓ>.<t>`, which
/// L2 (`compile::build::finalize`) completes once Σadd is final: `(1 + Σadd + (1 + Σadd)·Σx)·Π_other (1 + x_g)` is the
/// product of 05 E-5.19. Addition (CONTRACTS.md T13d, T23-R10).
#[derive(Debug, Clone, PartialEq)]
pub struct VulnFold {
    /// The multiplier group (`Rules.mult_groups` index): members of one group add inside one factor.
    pub group: u16,
    /// `StatKey` index of the `vuln_add.<ℓ>.<t>` slot of the chosen type.
    pub slot: u16,
    /// The member's value x (model units).
    pub coef: f64,
    /// State variables multiplied in (a class (b)/(c) condition, a per-instance gate).
    pub vars: SmallVec<[StateVar; 2]>,
    /// The effect it came from.
    pub source: EffectRef,
}

/// A combining element contribution gated by dynamic conditions (`SparseContrib::gated_elements`; 01 E-1.14).
#[derive(Debug, Clone, PartialEq)]
pub struct ElemGated {
    /// The entry; `value` is per unit of the gate (per stack of a stacking condition, else the full value).
    pub entry: ElemEntry,
    /// The condition ids (`CompiledScenario.conditions`, ascending, distinct) whose conjunction gates the value.
    pub conds: SmallVec<[u16; 2]>,
}

/// A pending element contribution (`SparseContrib::elem_statics`): the entry with its position fields resolved and a
/// value `value · Π per` that L2 finalizes (engine.md §3 "Finalizers").
#[derive(Debug, Clone, PartialEq)]
pub struct ElemStatic {
    /// The entry (order, line, type, flags); its `value` is 0 until L2 sets it.
    pub entry: ElemEntry,
    /// The value per unit of the static scalars (model units).
    pub value: f64,
    /// The static scalars (`SetPiece`, `ShardCount`, `Strength`, `Resolved`).
    pub per: SmallVec<[Per; 2]>,
    /// The effect it came from.
    pub source: EffectRef,
}

/// A dynamic term `coef · Π vars` on one slot (domain-model.md §12.2, §18).
///
/// On a row with the `max` aggregate (`cc_set`, `sc_set`, `cc_floor`, …; `stats::slot_aggregate`) a coefficient is a
/// **gated override**, not an addend: every variable is a 0/1 indicator there ([`StateVar::is_indicator`], or the
/// `CondStacks` of a single-stack condition), and the row's value is `max(sv, coef)` while every variable is 1, else
/// the stored value (the Gotva Prime and Sagek Prime passives under `simulated`: `cc_set` 3.0 while the
/// `on_any_status` stack is up, domain-model.md §16.13). L1 never emits a `max`-row coefficient on a count variable
/// (it is `EngineError::UnsupportedMechanic`). Addition to the contract (CONTRACTS.md T06, review fixes).
#[derive(Debug, Clone, PartialEq)]
pub struct Coeff {
    /// `StatKey` index of the slot.
    pub slot: u16,
    /// The coefficient (model units).
    pub coef: f64,
    /// The state variables multiplied in.
    pub vars: SmallVec<[StateVar; 2]>,
}

/// One element contribution: its ordering class, the resolved type and the value (domain-model.md §13, 01 §4.10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElemEntry {
    /// Ordering class (`Slot`, `Riven`, `WarframeArcane`, `Innate`, `NonCombining`).
    pub order: ElemOrder,
    /// Line index within the source (riven lines bottom-up, E-1.8 sub-index).
    pub line: u8,
    /// The element type, resolved for the scenario (selectors and item parameters applied at L1). An entry whose
    /// selector is `target_weakness` (01 §4.10.4) has `weakness` set and its type is chosen per target layer by the
    /// composition (Table 4.10-A; `ElemOutcome.weakness`), so `ty` is then a placeholder.
    pub ty: wfd_model::DamageType,
    /// The `target_weakness` selector (01 §4.10.4, Table 4.10-A): a non-combining entry whose type depends on the
    /// target layer. Addition, contract review ENG-4.
    pub weakness: bool,
    /// `dot_scaling` of 04 §4.2 resolved for the entry: `EffectDef.dot_scaling`, else the 03 §9.3 default (true,
    /// false for `target_weakness`): whether it enters `elem_dot_sum[t]` of 01 E-1.15 (`ElemOutcome.elem_dot`).
    /// Addition, contract review DC-11.
    pub dot_scaling: bool,
    /// Value in 10^-9 units.
    pub value: i64,
}

/// A mechanic kind with its parameters as compiled for one attack (domain-model.md §11.2).
#[derive(Debug, Clone, PartialEq)]
pub struct MechanicInst {
    /// The mechanic and its typed parameters.
    pub mechanic: Mechanic,
    /// `StatKey` index of its magnitude slot (`xh.<k>` or `mech.<n>`); `None` for kinds without a magnitude.
    pub slot: Option<u16>,
    /// The effect it came from.
    pub source: EffectRef,
    /// The pick's rank r and the item's maximum rank R (09 E-9.13), filled at L1 from the pick, for the per-rank rules
    /// a mechanic evaluates itself (`counter_bonus` `max_rank`, `reset_after_rank`; X-RANK Secondary Enervate below
    /// max rank). `None` = an unranked source, read at the maximum rank. Addition of T16 (request R-T14-2,
    /// CONTRACTS.md "Rulings on T14 and T13b").
    pub rank: Option<(u8, u8)>,
}

/// A static scalar term resolved by the L2 finalizers (engine.md §3): `value · per · Π more · Π vars` on one slot.
///
/// Without `vars` the finalized term is a constant entry of the slot; with `vars` it becomes a [`Coeff`] whose
/// coefficient is `value · per · Π more` (Gladiator's `cc_rel` per set piece × (M − 1), Plated Round's
/// `0.15·sqrt(5·Mag)` × the reloaded fraction). `more` and `vars` are additions (CONTRACTS.md T06): a term can carry
/// several static scalars and dynamic state variables, which the frozen single `per` could not.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticTerm {
    /// `StatKey` index of the slot.
    pub slot: u16,
    /// The static scalar (`SetPiece`, `ShardCount`, `Strength`, `Resolved`).
    pub per: Per,
    /// The value per unit of the scalar.
    pub value: f64,
    /// The effect it came from.
    pub source: EffectRef,
    /// Further static scalars multiplied in (resolved by the same finalizers). Addition (CONTRACTS.md T06).
    pub more: SmallVec<[Per; 1]>,
    /// Dynamic state variables multiplied in: the finalized term is a [`Coeff`] on them. Addition (CONTRACTS.md T06).
    pub vars: SmallVec<[StateVar; 2]>,
}

/// The mechanics of a compiled build (engine.md §3 `CompiledBuild.mechanics`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MechSet {
    /// Every mechanic instance, in canonical order (item order, then effect order).
    pub insts: SmallVec<[MechanicInst; 4]>,
}

/// Which effects contributed to which slots, for traces (engine.md §3 `CompiledBuild.sources`).
///
/// Order contract (contract review ENG-19, C-36): `entries` are sorted by slot, then by the source's position in the
/// slot layout (`Rules.slot_layouts` order, which puts the Incarnon perk slots `inc2` … `inc5` in ascending tier),
/// then by effect index; scenario-fixed sources (`CompiledScenario.fixed`) follow the build's entries of their slot.
/// That order is 02 E-2.5's "ascending Incarnon evolution tier" for the CDM0+ entries of `cd_base_add` (Incarnon
/// perks are the only CDM0+ source). L3 does not read them (it sees only a `BuildPoint`) and passes the slot's sum as
/// one entry, which is exact while at most one entry exists (02 E-2.5: the case with current data); T17 counts the
/// CDM0+ entries here and warns with `rule.unverified { row = "02 E-2.5" }` when a build has more than one (contract
/// review ENG-R1, pass 3).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SourceIndex {
    /// (`StatKey` index, effect, contribution in 10^-9 units).
    pub entries: Vec<(u16, EffectRef, i64)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_insert_contains_union() {
        let mut a = StatMask::EMPTY;
        assert!(a.is_empty());
        let k = StatKey::parse("forced.SLA").expect("registry key");
        a.insert(k);
        assert!(a.contains(k));
        let mut b = StatMask::EMPTY;
        let last = StatKey::parse("display.ammo_pickup").expect("registry key");
        b.insert(last);
        let u = a.union(&b);
        assert!(u.contains(k) && u.contains(last));
        assert_eq!(StatVec::default(), StatVec::ZERO);
    }

    #[test]
    fn max_rows_take_the_maximum_and_are_not_summed() {
        // domain-model.md §10: `cc_floor` aggregates by max. Two sources 2.0 and 1.5 give 2.0, not 3.5.
        let floor = StatKey::parse("cc_floor").expect("registry key").index() as u16;
        let a = SparseContrib {
            max_entries: smallvec::smallvec![(floor, 2 * FIXED_SCALE)],
            ..Default::default()
        };
        let b = SparseContrib {
            max_entries: smallvec::smallvec![(floor, 3 * FIXED_SCALE / 2)],
            ..Default::default()
        };
        let mut v = StatVec::ZERO;
        v.add(&a);
        v.add(&b);
        assert_eq!(v.0[usize::from(floor)], 0, "add never touches max rows");
        v.raise_max(&b);
        v.raise_max(&a);
        assert_eq!(v.0[usize::from(floor)], 2 * FIXED_SCALE);
        let f = v.to_f64();
        assert!((f.0[usize::from(floor)] - 2.0).abs() < 1e-12);
    }

    #[test]
    fn add_then_sub_is_exact() {
        let mut v = StatVec::ZERO;
        let c = SparseContrib {
            entries: smallvec::smallvec![(0, 123), (5, -7)],
            ..Default::default()
        };
        v.add(&c);
        v.sub(&c);
        assert_eq!(v, StatVec::ZERO);
    }
}
