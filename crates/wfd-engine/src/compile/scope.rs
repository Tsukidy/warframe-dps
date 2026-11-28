//! Scope resolution per attack and hit kind (domain-model.md §11.1 `Scope`: weapon filter, roles, form, hit filter,
//! body part, pellet, outcome gates; `ScopeFactor`), used by L1. Owner: T06.
//!
//! Every part of a scope that is static for one attack of one scenario is resolved here (04 §4.3: gates are never
//! assumed and apply in every mode):
//!
//! - the weapon filter (slots, classes, melee classes, categories and tags by their `Rules` names, traits, none-traits,
//!   the exalted filter, uniqueNames) against the assembled weapon;
//! - the role filter (any of, none of, fire-mode trigger class) and the form (normal or Incarnon form, by the
//!   attack's `incarnon_form` role) against the attack;
//! - the hit filter's instance kind (direct or radial, by the attack's `radial` role), body part (T-03: the evaluated
//!   part of a direct instance, the body part of a radial one, 02 E-2.10; the scaled enemy's parts when the enemy
//!   side has chosen them, else the T-03 toggle) and minimum distance (T-27, strictly greater, 04 §3.2).
//!
//! What varies per instance inside one attack (a hit-outcome gate, instance flags such as `tennokai`, `pellet =
//! extra_only`, kinds that are only DoT ticks or extra hits) and a layer-limited scope on a target other than a
//! vulnerability are [`ScopeRes::Unsupported`]: the compiled contributions have no per-instance carrier for them
//! (CONTRACTS.md T06).

use wfd_model::{
    Attack, AttackIdx, AttackRoles, BodyPartSel, ExaltedSel, FormSel, HitKind, HitLocation,
    LayerSet, PelletSel, Scope, WeaponTraits,
};

use crate::compile::lower::Env;

/// The result of resolving a scope for one attack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeRes {
    /// The effect applies to the attack.
    Yes,
    /// It does not.
    No,
    /// A per-instance part without a carrier (module doc).
    Unsupported(&'static str),
}

/// Whether `scope` applies to attack `a` (`attack`) of the scenario's weapon. A layer-limited scope is accepted
/// when `vuln_target` (the vulnerability rows apply their own layer mask).
pub fn applies(env: &Env<'_>, scope: &Scope, attack: &Attack, a: AttackIdx) -> ScopeRes {
    applies_with(env, scope, attack, a, false)
}

/// [`applies`] with the layer rule of vulnerability targets (`vuln_add`, 05 E-5.19): their layers are the mask ∩
/// the scope's layers, so a layer-limited scope is not unsupported there.
pub fn applies_with(
    env: &Env<'_>,
    scope: &Scope,
    attack: &Attack,
    a: AttackIdx,
    vuln_target: bool,
) -> ScopeRes {
    let _ = a;
    if !weapon_ok(env, scope) {
        return ScopeRes::No;
    }
    let r = &scope.attacks;
    if !r.any_of.is_empty() && !attack.roles.intersects(r.any_of) {
        return ScopeRes::No;
    }
    if attack.roles.intersects(r.none_of) {
        return ScopeRes::No;
    }
    if !r.triggers.is_empty() && !r.triggers.contains(&attack.fire.trigger) {
        return ScopeRes::No;
    }
    let incarnon = attack.roles.contains(AttackRoles::INCARNON_FORM);
    match scope.form {
        FormSel::Normal if incarnon => return ScopeRes::No,
        FormSel::Incarnon if !incarnon => return ScopeRes::No,
        _ => {}
    }
    let h = &scope.hit;
    let radial = attack.roles.contains(AttackRoles::RADIAL);
    if !h.kinds.is_empty() {
        let own = if radial {
            HitKind::Radial
        } else {
            HitKind::Direct
        };
        if !h.kinds.contains(&own) {
            return if h
                .kinds
                .iter()
                .any(|k| matches!(k, HitKind::DotTick | HitKind::ExtraHit))
            {
                ScopeRes::Unsupported("hit kinds limited to DoT ticks or extra hits")
            } else {
                ScopeRes::No
            };
        }
    }
    if h.outcome.is_some() {
        return ScopeRes::Unsupported("hit-outcome gate");
    }
    if !h.flags.is_empty() {
        return ScopeRes::Unsupported("instance-flag gate");
    }
    if h.pellet == PelletSel::ExtraOnly {
        return ScopeRes::Unsupported("extra-pellet filter");
    }
    if let Some(d) = h.min_distance {
        // T-27: strictly greater (04 §3.2 "d > 15 m").
        if env.toggles.distance_m <= d {
            return ScopeRes::No;
        }
    }
    if !h.body_part.is_empty() {
        let (head, weak, body) = part_of(env, radial);
        let hit = h.body_part.iter().any(|p| match p {
            BodyPartSel::Head => head,
            BodyPartSel::WeakPoint => weak,
            BodyPartSel::Body => body,
        });
        if !hit {
            return ScopeRes::No;
        }
    }
    if !vuln_target && scope.layers != LayerSet::all() {
        return ScopeRes::Unsupported("layer-limited scope");
    }
    ScopeRes::Yes
}

/// (headshot, weak point, body) of the evaluated part of an instance of the attack (02 E-2.4, E-2.10): a radial
/// instance is a body hit; a direct instance hits the T-03 part (the scaled enemy's chosen part when known).
fn part_of(env: &Env<'_>, radial: bool) -> (bool, bool, bool) {
    if radial {
        return (false, false, true);
    }
    if let Some(p) = env.enemy.parts.first() {
        return (p.headshot, p.weak_point, !p.headshot && !p.non_body);
    }
    match &env.toggles.hit_location {
        HitLocation::Body => (false, false, true),
        HitLocation::Head => (true, true, false),
        HitLocation::WeakPoint => (false, true, false),
        HitLocation::Part(_) => (false, false, false),
    }
}

fn weapon_ok(env: &Env<'_>, scope: &Scope) -> bool {
    let w = env.weapon;
    let f = &scope.weapon;
    if !f.slots.is_empty() && !f.slots.contains(&w.slot) {
        return false;
    }
    if !f.classes.is_empty() && !f.classes.contains(&w.class) {
        return false;
    }
    if !f.melee_classes.is_empty() {
        match &w.melee {
            Some(m) if f.melee_classes.contains(&m.class) => {}
            _ => return false,
        }
    }
    if !f.categories.is_empty() {
        let rules = &env.b.rules;
        let any = f.categories.iter().any(|name| {
            rules
                .categories
                .iter()
                .find(|c| &c.name == name)
                .is_some_and(|c| w.categories.contains(wfd_model::CategorySet::bit(c.bit)))
        });
        if !any {
            return false;
        }
    }
    if !f.tags.is_empty() {
        let rules = &env.b.rules;
        let any = f.tags.iter().any(|name| {
            rules
                .tags
                .iter()
                .find(|t| &t.name == name)
                .is_some_and(|t| w.compat_tags.contains(&t.id))
        });
        if !any {
            return false;
        }
    }
    if !w.traits.contains(f.traits) {
        return false;
    }
    if w.traits.intersects(f.none_traits) {
        return false;
    }
    let exalted = w.traits.contains(WeaponTraits::EXALTED);
    match f.exalted {
        ExaltedSel::Never if exalted => return false,
        ExaltedSel::Only if !exalted => return false,
        _ => {}
    }
    if !f.weapons.is_empty() && !f.weapons.contains(&w.unique_name) {
        return false;
    }
    true
}
