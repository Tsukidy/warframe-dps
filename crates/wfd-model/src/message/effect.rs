//! Keys of effect rendering (area `effect`): the parts of an effect, a set bonus and a scope as [`Message`]s, for the
//! detail views of the data routes (server-api.md §5: `effects_text`, `SetView.bonus_text`, `EffectView.scope_text`;
//! frontend.md §8). Designed by T19 (manager ruling T04-R2, CONTRACTS.md "2026-12-01 · Manager · Rulings on wave 1"
//! and "T19"); T35 fills the catalogue fields with [`effect_messages`] and the frontend renders them through its ICU
//! catalogue (`frontend/src/i18n/en/server.json`).
//!
//! The English data renderer of the pipeline (`wfd_datagen::render`, the WFCD `levelStats` wording that the rank check
//! compares) is the other renderer of an effect; this one carries no English: every argument is a registry name, a
//! DSL name or a number in model units (a fraction stays a fraction; the frontend formats it).

use super::{Message, message_keys};
use crate::effect::{Cond, EffectDef, ElemSel, FactionSel, Per, Scope, Target, TypeSel, ValueExpr};

message_keys! {
    /// Keys of effect, set-bonus and scope rendering (area `effect`).
    pub enum EffectKey, area = "effect" {
        /// A stat-registry slot changes by `value` (model units: 0.165 is +16.5 %); `stat` is the slot name
        /// (`"cc_rel"`, `"forced.SLA"`).
        Stat = "effect.stat" [stat, value],
        /// An element (`HEA` … or `target_weakness`, `param:<key>`) is added with `value`.
        Element = "effect.element" [element, value],
        /// Bonus damage against the factions `factions` (comma-separated slugs, or `any`).
        Faction = "effect.faction" [factions, value],
        /// A member of the multiplier group `group` (domain-model.md §14).
        Mult = "effect.mult" [group, value],
        /// A mechanic of the closed set of domain-model.md §11.2 with magnitude `value`.
        Mechanic = "effect.mechanic" [mechanic, value],
        /// The additive vulnerability group on the types `types` and layers `layers` (05 E-5.19).
        Vuln = "effect.vuln" [types, layers, value],
        /// The value is a user parameter (`param`): buffs and custom stats.
        Param = "effect.param" [param],
        /// Condition clause: `condition` is the DSL form (`on_kill`, `target.has_status`, `shot.first_of_magazine` …).
        When = "effect.when" [condition],
        /// Scalar clause: the value is multiplied by `scalar` (`stack`, `distinct_status`, `combo_tier` …).
        Per = "effect.per" [scalar],
        /// Stack clause: up to `max` stacks lasting `duration` s (0 = no expiry).
        Stacks = "effect.stacks" [max, duration],
        /// Scope clause: `scope` is a compact description of the static applicability (`slots=melee;roles=heavy`).
        Scope = "effect.scope" [scope],
        /// Sub-scope factor: ×`factor` inside `scope` ("x2 for Bows").
        ScopeFactor = "effect.scope_factor" [scope, factor],
        /// Set bonus at `pieces` equipped pieces (`SetView.bonus_text`).
        SetBonus = "effect.set_bonus" [pieces],
    }
}

/// The value of `v` at rank `rank` of an item whose maximum rank is `max_rank` (09 E-9.13), when it is a number;
/// `None` for a parameter, per-variant or scalar-indexed value.
pub fn value_at(v: &ValueExpr, rank: u8, max_rank: u8) -> Option<f64> {
    match v {
        ValueExpr::Const(x) => Some(*x),
        ValueExpr::Ranked {
            max, rank: curve, ..
        } => Some(curve.value(*max, rank, max_rank)),
        ValueExpr::Linear { base, .. } => value_at(base, rank, max_rank),
        ValueExpr::Variants { .. } | ValueExpr::Param(_) | ValueExpr::TableBy { .. } => None,
    }
}

fn dsl<T: serde::Serialize>(x: &T) -> String {
    match serde_json::to_value(x) {
        Ok(serde_json::Value::String(s)) => s,
        Ok(v) => v.to_string(),
        Err(_) => String::new(),
    }
}

/// A compact description of a scope (`slots=melee;roles=heavy`), empty for the default scope.
pub fn scope_text(s: &Scope) -> String {
    if s.is_any() {
        return String::new();
    }
    let mut parts: Vec<String> = Vec::new();
    let w = &s.weapon;
    let list = |k: &str, v: Vec<String>, parts: &mut Vec<String>| {
        if !v.is_empty() {
            parts.push(format!("{k}={}", v.join(",")));
        }
    };
    list("slots", w.slots.iter().map(dsl).collect(), &mut parts);
    list("classes", w.classes.iter().map(dsl).collect(), &mut parts);
    list(
        "melee_classes",
        w.melee_classes.iter().map(dsl).collect(),
        &mut parts,
    );
    list(
        "categories",
        w.categories.iter().map(|c| c.to_string()).collect(),
        &mut parts,
    );
    list(
        "tags",
        w.tags.iter().map(|c| c.to_string()).collect(),
        &mut parts,
    );
    list("traits", w.traits.names(), &mut parts);
    list("none_traits", w.none_traits.names(), &mut parts);
    list(
        "weapons",
        w.weapons.iter().map(|u| u.to_string()).collect(),
        &mut parts,
    );
    list("roles", s.attacks.any_of.names(), &mut parts);
    list("not_roles", s.attacks.none_of.names(), &mut parts);
    list(
        "triggers",
        s.attacks.triggers.iter().map(dsl).collect(),
        &mut parts,
    );
    if s.hit != crate::effect::HitFilter::default() {
        parts.push(format!("hit={}", dsl(&s.hit)));
    }
    if s.form != crate::effect::FormSel::Any {
        parts.push(format!("form={}", dsl(&s.form)));
    }
    if s.layers != crate::enums::LayerSet::default() {
        parts.push(format!("layers={}", dsl(&s.layers)));
    }
    parts.join(";")
}

fn cond_text(c: &Cond) -> String {
    dsl(c)
}

/// The messages of one effect at rank `rank` of `max_rank`: the target with its value first, then the clauses
/// (condition, scalars, stacks, scope, sub-scope factors), each its own [`Message`] so the frontend can join them.
/// The value argument is omitted when it is not a number at that rank ([`value_at`]); a parameter value adds an
/// [`EffectKey::Param`] message instead.
pub fn effect_messages(e: &EffectDef, rank: u8, max_rank: u8) -> Vec<Message> {
    let v = value_at(&e.value, rank, max_rank);
    let with_value = |m: Message| match v {
        Some(x) => m.arg("value", x),
        None => m,
    };
    let mut out = Vec::new();
    let head = match &e.target {
        Target::Stat(k) => EffectKey::Stat.message().arg("stat", k.name()),
        Target::VulnAdd => {
            let (types, layers) = e.vuln.as_ref().map_or((String::new(), String::new()), |m| {
                let t = match &m.types {
                    TypeSel::Set(s) => s
                        .iter_types()
                        .map(|t| t.name().to_owned())
                        .collect::<Vec<_>>()
                        .join(","),
                    TypeSel::Param(p) => format!("param:{p}"),
                };
                (t, dsl(&m.layers))
            });
            EffectKey::Vuln
                .message()
                .arg("types", types)
                .arg("layers", layers)
        }
        Target::Element(s) => EffectKey::Element.message().arg(
            "element",
            match s {
                ElemSel::Type(t) => t.name().to_owned(),
                ElemSel::TargetWeakness => "target_weakness".to_owned(),
                ElemSel::Param(p) => format!("param:{p}"),
            },
        ),
        Target::Faction(f) => EffectKey::Faction.message().arg(
            "factions",
            match f {
                FactionSel::Any => "any".to_owned(),
                FactionSel::Of(v) => v
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            },
        ),
        Target::Mult(g) => EffectKey::Mult.message().arg("group", g.to_string()),
        Target::Mechanic(m) => EffectKey::Mechanic
            .message()
            .arg("mechanic", dsl(&m.kind())),
    };
    out.push(with_value(head));
    if let ValueExpr::Param(p) = &e.value {
        out.push(EffectKey::Param.message().arg("param", p.to_string()));
    }
    if !e.when.is_always() {
        out.push(
            EffectKey::When
                .message()
                .arg("condition", cond_text(&e.when)),
        );
    }
    for p in &e.per {
        let s = match p {
            Per::Stack => "stack".to_owned(),
            other => dsl(other),
        };
        out.push(EffectKey::Per.message().arg("scalar", s));
    }
    if let Some(st) = &e.stacks {
        out.push(
            EffectKey::Stacks
                .message()
                .arg("max", f64::from(st.max))
                .arg("duration", st.duration),
        );
    }
    let scope = scope_text(&e.scope);
    if !scope.is_empty() {
        out.push(EffectKey::Scope.message().arg("scope", scope));
    }
    for f in &e.scope_factor {
        out.push(
            EffectKey::ScopeFactor
                .message()
                .arg("scope", scope_text(&f.when))
                .arg("factor", f.factor),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::{RankCurve, ScopeFactor, WeaponFilter};
    use crate::enums::WeaponClass;
    use crate::message::MsgArg;
    use crate::stats::StatKey;

    /// Serration at rank 4 of 10: the stat message with the linear value (09 E-9.13), no clause.
    #[test]
    fn stat_effect_at_a_rank() {
        let e = EffectDef::new(
            Target::Stat(StatKey::BaseDmg),
            ValueExpr::Ranked {
                max: 1.65,
                rank: RankCurve::Linear,
                bind: None,
            },
        );
        let m = effect_messages(&e, 4, 10);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].key.as_str(), "effect.stat");
        assert_eq!(m[0].get("stat"), Some(&MsgArg::Str("base_dmg".into())));
        let Some(MsgArg::Num(v)) = m[0].get("value") else {
            panic!("value")
        };
        assert!((v - 0.75).abs() < 1e-12);
    }

    /// Speed Trigger: the "(x2 for Bows)" factor is its own clause with the sub-scope.
    #[test]
    fn scope_factor_clause() {
        let mut e = EffectDef::new(Target::Stat(StatKey::FireRate), ValueExpr::Const(0.6));
        let when = Scope {
            weapon: WeaponFilter {
                classes: [WeaponClass::Bow].into_iter().collect(),
                ..WeaponFilter::default()
            },
            ..Scope::default()
        };
        e.scope_factor.push(ScopeFactor { when, factor: 2.0 });
        let m = effect_messages(&e, 5, 5);
        assert_eq!(m.len(), 2);
        assert_eq!(m[1].key.as_str(), "effect.scope_factor");
        assert_eq!(m[1].get("scope"), Some(&MsgArg::Str("classes=bow".into())));
    }

    /// Every key of the area has an English string in the frontend's server catalogue (I-8).
    #[test]
    fn keys_have_english_strings() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../frontend/src/i18n/en/server.json");
        let text = std::fs::read_to_string(&path).expect("server.json");
        let v: serde_json::Value = serde_json::from_str(&text).expect("json");
        for k in EffectKey::ALL {
            assert!(
                v.get(k.as_str()).is_some(),
                "{} has no English string",
                k.as_str()
            );
        }
    }
}
