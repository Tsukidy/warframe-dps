//! Buffs (04 §4.4: caster, Strength and Duration of 04 E-4.10, T-13 … T-19, T-33, T-37) into `CompiledScenario.fixed`.
//!
//! The 05 §13.1 ability gate is applied here, when the buff is lowered in the scenario context (the item lowering of
//! domain-model.md §18 and §12.2, which knows the enemy; contract review M-3, DC-16): a buff
//! whose `ItemKind::Buff.ability_source` is true contributes no target-side debuff against an enemy with
//! `EnemyFlags::ABILITY_DEBUFF_IMMUNE` (Eidolons, Archons in Archon Hunts, Entropic Eximus): its `vuln_add` effects,
//! its `mult` groups of stage `target_vuln` and its armor strips (`strip_ability`, `strip_ability_sf`, `strip_points`) are dropped; its
//! other effects stay. Mods, arcanes, auras, focus and companions are never gated (`strip_aura`, `strip_companion`).
//! Owner: T06.

use wfd_model::{Bundle, Caster, ItemKind, Scenario, Toggles};

use crate::compile::lower::{Source, SrcKind, Strength};

/// The caster Strength and Duration of a buff (04 E-4.10, T-33, T-37): a self-cast buff takes the build's Strength
/// (T-20 under `manual`, the build's sources under `derive`) and T-33's Ability Duration; an ally caster its own.
pub fn caster_of(caster: &Caster, toggles: &Toggles) -> (Strength, f64) {
    match caster {
        Caster::SelfCast => (
            crate::compile::scenario::self_strength(toggles),
            toggles.ability_duration,
        ),
        Caster::Ally { strength, duration } => (Strength::Known(*strength), *duration),
    }
}

/// The scenario's buffs as sources (class (u), 04 §4.1), in scenario order. The 05 §13.1 gate is applied by the
/// lowering (it reads `ItemKind::Buff.ability_source` and the scaled enemy's flags). A buff whose item is missing or
/// not a buff is skipped (the document layer reports it).
pub fn buff_sources<'b>(b: &'b Bundle, scenario: &Scenario) -> Vec<Source<'b>> {
    let mut out = Vec::new();
    for bi in &scenario.buffs {
        let Some(item) = b.items.get(bi.item.idx()) else {
            continue;
        };
        if !matches!(item.kind, ItemKind::Buff { .. }) {
            continue;
        }
        let (strength, duration) = caster_of(&bi.caster, &scenario.toggles);
        let mut s = Source::new(
            SrcKind::Buff,
            item.id,
            item.unique_name.clone(),
            &item.effects,
        );
        s.record = Some(item);
        s.rank = item.max_rank;
        s.max_rank = item.max_rank;
        s.params = bi.params.iter().cloned().collect();
        s.strength = strength;
        s.duration = duration;
        out.push(s);
    }
    out
}

/// The weak-spot sources of the scenario's buffs (02 E-2.10, T-32; `CompiledScenario.spots`; T06 request 4, carried
/// to T13): every effect of a buff item with a `spot` field (`EffectDef.spot`) on a `Spot`-stage group that has a
/// `mult.<n>` slot. L_σ is the buff's `location` param (`"torso"`, else `hit_part`), ν_σ its `nodes` param (a number
/// ≥ 1; 1 without one); a param the pick leaves out takes the item's default (`ParamSpec.default`).
pub fn spot_params(
    b: &Bundle,
    scenario: &Scenario,
    mult_slots: &crate::compile::scenario::MultSlotTable,
) -> smallvec::SmallVec<[crate::compile::scenario::SpotParams; 2]> {
    use wfd_model::{MultSlot, MultStage, ParamKey, ParamValue, Target};
    let mut out = smallvec::SmallVec::new();
    for bi in &scenario.buffs {
        let Some(item) = b.items.get(bi.item.idx()) else {
            continue;
        };
        if !matches!(item.kind, ItemKind::Buff { .. }) {
            continue;
        }
        let param = |k: &ParamKey| -> Option<&ParamValue> {
            bi.params
                .iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v)
                .or_else(|| item.params.iter().find(|p| &p.key == k).map(|p| &p.default))
        };
        for eff in &item.effects {
            let (Some(spot), Target::Mult(g)) = (&eff.spot, &eff.target) else {
                continue;
            };
            let Some(gi) = b
                .rules
                .mult_groups
                .iter()
                .position(|d| *d.id == **g && d.stage == MultStage::Spot)
            else {
                continue;
            };
            let Some(slot) = mult_slots
                .groups
                .iter()
                .position(|x| x.idx() == gi)
                .and_then(|n| u8::try_from(n).ok())
                .and_then(MultSlot::new)
            else {
                continue;
            };
            let torso =
                matches!(param(&spot.location), Some(ParamValue::Choice(c)) if &**c == "torso");
            let nodes = match spot.nodes.as_ref().and_then(&param) {
                Some(ParamValue::Num(n)) if n.is_finite() => n.max(1.0),
                _ => 1.0,
            };
            out.push(crate::compile::scenario::SpotParams { slot, torso, nodes });
        }
    }
    out
}
