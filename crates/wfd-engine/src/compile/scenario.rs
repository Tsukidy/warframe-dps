//! L0: the compiled scenario (engine.md §3): enemy scaling, faction relations, caps, the T-02 mode and overrides, slot
//! allocation (`mech.<n>`, `mult.<n>`), buffs, custom stats, weapon and attack passives, the melee tables and plans,
//! the monotone slot classes and the mechanic ids of the scenario. Built by `Engine::compile_scenario`. Owner: T06.

use smallvec::SmallVec;
use wfd_model::{
    AttackIdx, AttackRoles, Build, Bundle, CompatFlags, CondOverride, ConditionMode, EffectKey,
    FactionId, MechanicKind, Monotone, MultGroupId, N_ST, N_STATS, Scenario, SetId, SlotDef,
    StrengthMode, Toggles, Weapon,
};

use crate::assemble::AssembledWeapon;
use crate::compile::conditions::CompiledCondition;
use crate::compile::lower::{Env, Strength, Tables};
use crate::compile::melee::CompiledMelee;
use crate::compile::monotone::Reader;
use crate::enemy::ScaledEnemy;
use crate::error::EngineError;
use crate::ev::ObjectiveSpec;
use crate::mc::keys::MechIdTable;
use crate::state::StateVarTable;
use crate::stats::SparseContrib;

/// A scenario compiled for one weapon (engine.md §3).
#[derive(Debug, Clone)]
pub struct CompiledScenario {
    /// Kitgun/zaw parts applied, progenitor V_t, exalted Strength factor (01 E-1, E-1.1).
    pub weapon: AssembledWeapon,
    /// Pools per layer, A0, φ_t, caps, immunities, parts, DR, attenuation (05).
    pub enemy: ScaledEnemy,
    /// Target faction with its bane relations resolved (01 §4.15).
    pub faction: FactionId,
    /// The scenario's toggles (00 §6.1).
    pub toggles: Toggles,
    /// T-02 mode.
    pub mode: ConditionMode,
    /// Per-effect condition overrides (domain-model.md §9.4).
    pub overrides: CompiledOverrides,
    /// E-7.0b combo tables for the equipped stance, the [`crate::MeleePlan`] per melee attack, specials (07).
    pub melee: Option<CompiledMelee>,
    /// Compatibility flags of the profile (empty in the game profile, engine.md §10).
    pub profile: CompatFlags,
    /// Buffs, custom stats, weapon and attack passives, zoom, toggles that are stats, frame passives: one merged
    /// contribution per build attack k ([`CompiledScenario::build_attacks`] order), which L2 adds to `sv[k]` (T06).
    pub fixed: SmallVec<[SparseContrib; 2]>,
    /// Which state variables exist in this scenario.
    pub state_vars: StateVarTable,
    /// Per-scenario monotonicity: declared class downgraded by readers (`compile::monotone`, domain-model.md §10).
    pub slot_class: [Monotone; N_STATS],
    /// Readers held by candidates: the optimizer's coupled candidates (optimizer.md §3).
    pub readers: SmallVec<[Reader; 4]>,
    /// Every MC mechanic id of the scenario, FNV-1a hashed, checked distinct (engine.md §8.2).
    pub mech_ids: MechIdTable,
    /// Allocation of the `mech.<n>` slots.
    pub mech_slots: MechSlotTable,
    /// Allocation of the `mult.<n>` slots from `Rules.mult_groups` (domain-model.md §14).
    pub mult_slots: MultSlotTable,
    /// Attacks and weights for the optimizer.
    pub objective: Option<ObjectiveSpec>,
    /// t_win (T-01, s).
    pub window: f64,
    /// t_ttk_max (s; `EvalSettings.ttk_horizon_s`, default 60, 08 §4.4, §7.3): the end of pass L (E-8.20), the
    /// T_end of EV TTK and its extrapolation (E-8.21), the bands of E-8.26. Addition, contract review ENG-15 (it
    /// cannot be recovered from `horizon` when t_win > t_ttk_max).
    pub ttk_max: f64,
    /// Schedule horizon max(t_win, t_ttk_max) (s; 07 E-7.30, 08 E-8.21).
    pub horizon: f64,
    /// The scenario's condition table (`compile::conditions`): one entry per condition that stays dynamic, indexed by
    /// the condition id of `StateVar::CondStacks`, `StateVar::Switch`, `GateSet::ids` and the MC condition events.
    /// Addition, contract review ENG-2.
    pub conditions: Vec<CompiledCondition>,
    /// T-41 pellet hit fraction f_a per attack, indexed by `AttackIdx` (1 for an attack without an entry; 06 E-6.24,
    /// 08 E-8.2, E-8.17). Addition to engine.md §3 (CONTRACTS.md T02a).
    pub hit_fraction: SmallVec<[f64; 8]>,
    /// T-43 external stacks N_ext,s per status, T-06 folded in (`Toggles::external_stacks`), 0 for a type the
    /// target is immune to (03 §6.3, 08 `n_ext`). Addition to engine.md §3 (CONTRACTS.md T02a).
    pub external: [u8; N_ST],
    /// The scenario's Eximus switch (T-23 `EnemyInstance.eximus`, 05 §7): the static gate of `target = "eximus"`
    /// (Eximus Advantage, 04 §5.3), which L1 evaluates for every pick. Addition (CONTRACTS.md T06).
    pub eximus: bool,
    /// The readers held by the scenario's fixed sources (`fixed`): they downgrade their slots for the whole search
    /// (domain-model.md §10), so [`crate::compile::monotone_classes`] applies them to every pool. Addition
    /// (CONTRACTS.md T06).
    pub fixed_readers: SmallVec<[Reader; 2]>,
    /// The set bonuses lowered at L0 (`Per::SetPiece` = N_S known) for every (set, count) the allocation covers
    /// (the build's counts in the calculator; every count of every set with a member in the pool with an objective):
    /// L2 adds the bonus of each of the build's counts (`compile::build::finalize`) without lowering it again.
    /// Addition (CONTRACTS.md T06, review fixes).
    pub set_bonuses: Vec<SetBonus>,
    /// The weapon's slot layout followed by the warframe's (`Rules.slot_layouts`, 09 E-9.1): the element positions
    /// of 01 §4.10.1 and the `SourceIndex` order at L2. Addition (CONTRACTS.md T06, review fixes).
    pub slot_layout: Vec<SlotDef>,
    /// The weak-spot sources of the scenario's buffs (02 E-2.10, T-32; T06 request 4, carried to T13): one entry per
    /// `Spot`-stage effect with a `spot` field (`EffectDef.spot`), its `mult.<n>` slot, the location L_σ and the node
    /// count ν_σ read from the buff's params (the item's defaults when the pick leaves them out). L3 reads them in
    /// M_son = Π_σ s_σ^(ν_σ·spot_σ); a spot group without an entry takes the T-32 defaults (`hit_part`, ν = 1).
    /// Addition (CONTRACTS.md T13, review fixes).
    pub spots: SmallVec<[SpotParams; 2]>,
}

/// One weak-spot source of T-32 (02 E-2.10; `CompiledScenario.spots`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpotParams {
    /// The `mult.<n>` slot of the source's `Spot`-stage group.
    pub slot: wfd_model::MultSlot,
    /// L_σ = `torso` (the body part; reaches radial instances); `false` = `hit_part` (the T-03 part), the default.
    pub torso: bool,
    /// ν_σ ≥ 1, the exponent of s_σ (Sonar's node count; 1 without a `nodes` param, Detect Vulnerability).
    pub nodes: f64,
}

/// One set bonus at one count, lowered (`CompiledScenario.set_bonuses`).
#[derive(Debug, Clone, PartialEq)]
pub struct SetBonus {
    /// The set.
    pub set: SetId,
    /// N_S.
    pub count: u8,
    /// One contribution per build attack.
    pub per_attack: SmallVec<[SparseContrib; 2]>,
    /// The first effect without a carrier (L2 fails with it when the build has this count).
    pub unsupported: Option<EffectKey>,
}

impl CompiledScenario {
    /// The build attacks of the scenario, the `CompiledBuild.attacks` of every build compiled in it: the objective's
    /// attacks (`ObjectiveSpec::attacks`, unit order) with an objective, else every attack of the weapon in
    /// `AttackIdx` order (the calculator). With an objective whose attacks are all Incarnon-form attacks of a weapon
    /// with a magazine, the weapon's first normal-form attack is appended last: the reference attack whose modded
    /// magazine `Per::Resolved { stat = magazine_normal_form }` reads (06 E-6.6; Plated Round), which the evaluators
    /// do not evaluate (no objective unit names it). `fixed[k]` and every `CompiledItem.per_attack[k]` follow this
    /// order.
    pub fn build_attacks(&self) -> SmallVec<[AttackIdx; 2]> {
        build_attacks(&self.weapon.weapon, self.objective.as_ref())
    }

    /// The lowering environment of this scenario over `b` (L1, L2).
    pub(crate) fn env<'a>(&'a self, b: &'a Bundle, attacks: &'a [AttackIdx]) -> Env<'a> {
        Env {
            b,
            weapon: &self.weapon.weapon,
            attacks,
            toggles: &self.toggles,
            mode: self.mode,
            overrides: &self.overrides,
            enemy: &self.enemy,
            eximus: self.eximus,
            mult_slots: &self.mult_slots,
            self_strength: self_strength(&self.toggles),
        }
    }

    /// The tables a raw contribution resolves against.
    pub(crate) fn tables(&self) -> Tables<'_> {
        Tables {
            conditions: &self.conditions,
            mech: &self.mech_slots,
        }
    }
}

/// The build attacks of a weapon (see [`CompiledScenario::build_attacks`]).
pub fn build_attacks(w: &Weapon, objective: Option<&ObjectiveSpec>) -> SmallVec<[AttackIdx; 2]> {
    match objective {
        Some(o) => {
            let mut v: SmallVec<[AttackIdx; 2]> = o.attacks().into_iter().collect();
            let form = |a: &AttackIdx| {
                w.attacks
                    .get(a.idx())
                    .is_some_and(|x| x.roles.contains(AttackRoles::INCARNON_FORM))
            };
            if w.magazine.is_some()
                && !v.is_empty()
                && v.iter().all(form)
                && let Some(i) = w
                    .attacks
                    .iter()
                    .position(|x| !x.roles.contains(AttackRoles::INCARNON_FORM))
                && let Ok(i) = u8::try_from(i)
            {
                v.push(AttackIdx(i));
            }
            v
        }
        None => (0..w.attacks.len())
            .filter_map(|i| u8::try_from(i).ok().map(AttackIdx))
            .collect(),
    }
}

/// The build's own Strength (04 E-4.10, T-33): T-20 under `manual`, 1 + the build's sources under `derive` (L2).
pub(crate) fn self_strength(t: &Toggles) -> Strength {
    match t.strength_mode {
        StrengthMode::Manual => Strength::Known(t.strength),
        StrengthMode::Derive => Strength::Build,
    }
}

/// Condition overrides of the scenario (domain-model.md §9.4), in canonical (key) order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CompiledOverrides {
    /// (effect, override).
    pub entries: Vec<(EffectKey, CondOverride)>,
}

/// Allocation of the `mech.<n>` magnitude slots: one per distinct mechanic signature (domain-model.md §10:
/// `(mechanic kind, event, status, exclusive group)`) of the sources of the allocation rule of `compile::conditions`
/// (fixed sources; the build's picks, or with an objective every bundle item legal in some position of the build's
/// search (the weapon's slots, Incarnon tiers and modular parts, plus the build frame's mods, aura, arcanes and
/// shards, by 09 legality), at every rank the optimizer may pick; contract review ENG-R8, P3-1). More than `N_MECH`
/// (16) distinct signatures fail L0 with `EngineError::MissingData { what: "mech.<n> slots" }` (raising `N_MECH` is a
/// CONTRACTS.md entry); T19's `effect-smoke` checks that every weapon of the real bundle fits, frame positions
/// included.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MechSlotTable {
    /// Slot n's signature.
    pub signatures: SmallVec<[MechSignature; 16]>,
    /// The `xh.<k>` slots of the `extra_hit` mechanics (p_xh by extra-hit kind, E-14): slot k's signature, at most 8
    /// (`XhSlot::N`; more fail L0 with `EngineError::MissingData { what: "xh.<k> slots" }`). Addition (CONTRACTS.md
    /// T06): the registry row has 8 slots and nothing allocated them.
    pub xh: SmallVec<[MechSignature; 8]>,
}

/// The signature that shares one `mech.<n>` slot: the mechanic kind and its parameters.
///
/// domain-model.md §10 defines one slot per distinct (kind, event, status, exclusive group); T06 keys a slot by the
/// kind and **every** parameter (`compile::lower::signature`), so two effects share a slot only when their mechanics
/// are identical (two `proc_on_event` rows of one exclusive group with different events or chance rules, Hunter
/// Munitions and Internal Bleeding, get two slots, which the per-instance group combination `1 − Π(1 − p_i)` needs).
/// The deviation from §10 is recorded for T41 (CONTRACTS.md T06).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MechSignature {
    /// The mechanic kind.
    pub kind: MechanicKind,
    /// The compact JSON (`serde_json`) of the mechanic with its parameters resolved (item parameters applied, e.g.
    /// Chromatic Blade's element): every field of the kind's parameter record.
    pub key: Box<str>,
}

/// Allocation of the `mult.<n>` slots: slot n holds the members of one multiplier group (domain-model.md §14).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MultSlotTable {
    /// Slot n's group.
    pub groups: Vec<MultGroupId>,
}

// ---------------------------------------------------------------------------------------------------------------
// L0
// ---------------------------------------------------------------------------------------------------------------

/// L0 with the weapon already assembled and the enemy already scaled: `Engine::compile_scenario` is
/// `assemble` (T13) + `scale_enemy` (T07) + this + [`compile_melee`] (T08b's tables and plans). The steps:
///
/// 1. the toggles, the T-02 mode, the overrides (key order) and the build attacks ([`build_attacks`]);
/// 2. the `mult.<n>` slots, one per `Rules.mult_groups` row in table order (domain-model.md §14);
/// 3. the allocation of the condition table and of the `mech.<n>` / `xh.<k>` slots over the sources of the
///    allocation rule (`compile::conditions` module doc; [`crate::compile::sources::allocation_pool`], filtered by 09
///    legality): every condition and signature the lowering of those sources names, in source order (items in id
///    order, ranks ascending, effects in order; a set member whose contribution depends on its set's count at every
///    count); more than `N_MECH` (16) mechanic signatures or 8 extra-hit kinds fail with `EngineError::MissingData`;
/// 4. the fixed sources (buffs with the 05 §13.1 ability gate, custom stats, weapon and attack passives, the zoom
///    level, frame passives) lowered into `fixed[k]`, one merged contribution per build attack k, and the set bonuses
///    of the allocation's counts (`set_bonuses`);
/// 5. the T-41 hit fractions, the T-43 external stacks (T-06 folded in, 0 on immune types), t_win, t_ttk_max and the
///    horizon (08 §4.4, §7.3);
/// 6. the MC mechanic ids (engine.md §8.2): the fixed list and every condition's `"eff/<key>"` (and
///    `"eff/<key>/phase"` for a switch), checked for FNV-1a collisions;
/// 7. the monotone slot classes and the coupled readers ([`crate::compile::monotone_classes`]) over the allocation
///    pool compiled at L1, and the state variables of every dynamic term (coefficients and the variables of static
///    terms) in canonical order.
///
/// A fixed source with a construct the contributions cannot carry fails with `EngineError::UnsupportedMechanic`.
pub fn compile_with(
    b: &Bundle,
    build: &Build,
    scenario: &Scenario,
    objective: Option<&ObjectiveSpec>,
    weapon: AssembledWeapon,
    enemy: ScaledEnemy,
) -> Result<CompiledScenario, EngineError> {
    crate::compile::sources::compile_scenario(b, build, scenario, objective, weapon, enemy)
}

/// The melee part of L0 (07 E-7.0b, §8.1, E-7.31; T08b's functions): the combo tables of the equipped stance and the
/// plan of every melee build attack. `None` for a weapon without melee data.
pub fn compile_melee(b: &Bundle, cs: &mut CompiledScenario, build: &Build) {
    let Some(md) = cs.weapon.weapon.melee.clone() else {
        cs.melee = None;
        return;
    };
    let w = cs.weapon.weapon.clone();
    let tables = crate::compile::melee::resolve_combo_refs(b, &w, build.stance);
    let mut plans = SmallVec::new();
    for a in cs.build_attacks() {
        if let Some(atk) = w.attacks.get(a.idx()) {
            let sel = crate::compile::melee::plan_selection(&cs.toggles, &atk.key, atk);
            let plan = crate::compile::melee::melee_plan(&sel, atk, &cs.toggles, build.combo, &md);
            plans.push((a, plan));
        }
    }
    cs.melee = Some(CompiledMelee { tables, plans });
}
