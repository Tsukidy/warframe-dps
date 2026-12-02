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
//!   side has chosen them, else the T-03 toggle) and minimum distance (T-27, strictly greater, 04 §3.2; at the
//!   pick's rank with `min_distance_rank`, [`at_rank`], T13d);
//! - the melee-projectile bucket selector `hit.mproj_mode` against the attack's `co.mproj` (04 §3.4; T13d, T25-R10).
//!
//! What varies per instance inside one attack is a **per-instance gate**, never assumed and applied in every mode
//! (domain-model.md §12.1, §12.2 "gated per instance"): [`ScopeRes::Gated`] names the 0/1 state variables the terms
//! are multiplied by: a hit-outcome gate (`StateVar::Outcome`), instance flags such as `tennokai`
//! (`StateVar::InstanceFlag`), `pellet = extra_only` (`StateVar::ExtraPellet`), kinds limited to DoT ticks or extra
//! hits (`StateVar::HitKinds`) and a layer-limited scope on a target other than a vulnerability (`StateVar::Layers`;
//! the vulnerability rows apply their layer mask themselves). CONTRACTS.md T06 (review fixes).

use smallvec::SmallVec;
use wfd_model::{
    Attack, AttackIdx, AttackRoles, BodyPartSel, CritOutcome, ExaltedSel, FormSel, HitKind,
    HitLocation, LayerSet, PelletSel, ProcOutcome, Scope, WeaponTraits,
};

use crate::compile::lower::Env;
use crate::state::{StateVar, hit_kind_bit};

/// The result of resolving a scope for one attack.
#[derive(Debug, Clone, PartialEq)]
pub enum ScopeRes {
    /// The effect applies to every instance of the attack.
    Yes,
    /// It does not apply to the attack.
    No,
    /// It applies to the instances where every listed per-instance indicator is 1 (module doc).
    Gated(SmallVec<[StateVar; 2]>),
}

impl ScopeRes {
    /// The per-instance variables of the result (empty for `Yes`), `None` for `No`.
    pub fn vars(&self) -> Option<&[StateVar]> {
        match self {
            ScopeRes::Yes => Some(&[]),
            ScopeRes::No => None,
            ScopeRes::Gated(v) => Some(v),
        }
    }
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
    let mut gates: SmallVec<[StateVar; 2]> = SmallVec::new();
    if !h.kinds.is_empty() {
        let own = if radial {
            HitKind::Radial
        } else {
            HitKind::Direct
        };
        if !h.kinds.contains(&own) {
            // Only DoT ticks or extra hits of the attack (or nothing of it).
            let mask = h
                .kinds
                .iter()
                .filter(|k| matches!(k, HitKind::DotTick | HitKind::ExtraHit))
                .fold(0u8, |m, k| m | hit_kind_bit(*k));
            if mask == 0 {
                return ScopeRes::No;
            }
            gates.push(StateVar::HitKinds(mask));
        }
    }
    if let Some(o) = &h.outcome
        && (o.crit != CritOutcome::Any || o.status != ProcOutcome::Any)
    {
        gates.push(StateVar::Outcome {
            crit: o.crit,
            status: o.status,
        });
    }
    if !h.flags.is_empty() {
        gates.push(StateVar::InstanceFlag(h.flags));
    }
    if h.pellet == PelletSel::ExtraOnly {
        gates.push(StateVar::ExtraPellet);
    }
    if let Some(d) = h.min_distance {
        // T-27: strictly greater (04 §3.2 "d > 15 m").
        if env.toggles.distance_m <= d {
            return ScopeRes::No;
        }
    }
    // 04 §3.4: the attack's weapon-damage bucket rule (`mproj_mode`) is static per attack (T13d, T25-R10).
    if !h.mproj_mode.is_empty() && !h.mproj_mode.contains(&attack.co.mproj) {
        return ScopeRes::No;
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
        if scope.layers.is_empty() {
            return ScopeRes::No;
        }
        gates.push(StateVar::Layers(scope.layers));
    }
    if gates.is_empty() {
        ScopeRes::Yes
    } else {
        ScopeRes::Gated(gates)
    }
}

/// The scope of an effect at the pick's rank r of R (09 E-9.13): `hit.min_distance` evaluated by
/// `hit.min_distance_rank` ([`wfd_model::RankCurve::value`]; Spring-Loaded Broadhead `45 − 6·r` m, T29-R7), the rest
/// unchanged. Borrowed when the scope has no rank rule. Addition, CONTRACTS.md T13d.
pub fn at_rank(scope: &Scope, r: u8, max_rank: u8) -> std::borrow::Cow<'_, Scope> {
    match (&scope.hit.min_distance_rank, scope.hit.min_distance) {
        (Some(curve), Some(d)) => {
            let mut s = scope.clone();
            s.hit.min_distance = Some(curve.value(d, r, max_rank));
            s.hit.min_distance_rank = None;
            std::borrow::Cow::Owned(s)
        }
        _ => std::borrow::Cow::Borrowed(scope),
    }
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
