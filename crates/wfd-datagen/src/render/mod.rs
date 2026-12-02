//! Canonical English renderer of effects (pipeline.md §6.3, §7 "Rank scaling"): renders an effect value at a rank the
//! way WFCD `levelStats` writes it ("+165% Damage", "x1.55 Damage to Grineer", "+90% Toxin"), for the rank checks,
//! `curate render` and `REPORT.md`. Owner: T19.
//!
//! The wording follows the 04 §5.1 stat lines of `rules/stat_lines.toml`; a target without a stat-line wording renders
//! as its registry name. The UI renders effects through `wfd_model::message::effect_messages` instead (no English in
//! the server, I-8).

use wfd_model::message::{scope_text, value_at};
use wfd_model::{
    Cond, DamageType, EffectDef, ElemSel, FactionSel, Per, StatKey, Target, ValueExpr,
};

/// How a value is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Written {
    /// "+16.5%": the model fraction × 100.
    Percent,
    /// "x1.55": 1 + the model bonus.
    Multiplier,
    /// "+1.2": as is.
    Absolute,
}

/// A number with at most one decimal, trailing zeros dropped (`DS:wfcd` §3.4: WFCD rounds to 1 decimal).
pub fn format_number(x: f64) -> String {
    format_decimals(x, 1)
}

/// A number with at most `d` decimals, trailing zeros dropped ("x1.05" multipliers take 2).
pub fn format_decimals(x: f64, d: i32) -> String {
    let f = 10f64.powi(d);
    let r = (x * f).round() / f;
    let s = format!("{r:.*}", d.max(0) as usize);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        s
    }
}

/// The written form of a model value.
pub fn written(v: f64, w: Written) -> f64 {
    match w {
        Written::Percent => v * 100.0,
        Written::Multiplier => 1.0 + v,
        Written::Absolute => v,
    }
}

fn dt_name(t: DamageType) -> &'static str {
    match t {
        DamageType::IMP => "Impact",
        DamageType::PUN => "Puncture",
        DamageType::SLA => "Slash",
        DamageType::HEA => "Heat",
        DamageType::COL => "Cold",
        DamageType::ELE => "Electricity",
        DamageType::TOX => "Toxin",
        DamageType::BLA => "Blast",
        DamageType::RAD => "Radiation",
        DamageType::GAS => "Gas",
        DamageType::MAG => "Magnetic",
        DamageType::VIR => "Viral",
        DamageType::COR => "Corrosive",
        _ => "True",
    }
}

/// The stat-line label and written form of a registry slot (04 §5.1 wording); `None` = no stat-line wording.
pub fn stat_label(k: StatKey) -> Option<(&'static str, Written)> {
    use StatKey as S;
    use wfd_model::DisplayStat as D;
    Some(match k {
        S::BaseDmg => ("Damage", Written::Percent),
        S::Phys(i) => (dt_name(i.damage_type()), Written::Percent),
        S::ElemNc(e) => (dt_name(e.damage_type()), Written::Percent),
        S::CcRel => ("Critical Chance", Written::Percent),
        S::CdRel => ("Critical Damage", Written::Percent),
        S::Multishot => ("Multishot", Written::Percent),
        S::ScRel => ("Status Chance", Written::Percent),
        S::StatusDur => ("Status Duration", Written::Percent),
        S::StatusDmg => ("Status Damage", Written::Percent),
        S::WpDmg => ("Weak Point Damage", Written::Percent),
        S::HsMult => ("to Headshot Multiplier", Written::Percent),
        S::FireRate => ("Fire Rate", Written::Percent),
        S::ChargeRate => ("Charge Rate", Written::Percent),
        S::AttackSpeed => ("Attack Speed", Written::Percent),
        S::ReloadSpeed => ("Reload Speed", Written::Percent),
        S::Magazine => ("Magazine Capacity", Written::Percent),
        S::MagazineFlat => ("Magazine Capacity", Written::Absolute),
        S::AmmoEff => ("Ammo Efficiency", Written::Percent),
        S::ProjectileSpeed => ("Projectile Speed", Written::Percent),
        S::Radius => ("Blast Radius", Written::Percent),
        S::ComboDurFlat => ("Combo Duration", Written::Absolute),
        S::ComboDur => ("Combo Duration", Written::Percent),
        S::InitialCombo => ("Initial Combo", Written::Absolute),
        S::ComboAcc => ("Additional Combo Count Chance", Written::Percent),
        S::HeavyEff => ("Heavy Attack Efficiency", Written::Percent),
        S::WindUp => ("Heavy Attack Wind Up Speed", Written::Percent),
        S::CoPerStatus => (
            "Damage per Status Type affecting the target",
            Written::Percent,
        ),
        S::TennokaiWindow => ("s Tennokai opportunity window", Written::Absolute),
        S::Display(D::PunchThrough) => ("Punch Through", Written::Absolute),
        S::Display(D::Recoil) => ("Weapon Recoil", Written::Percent),
        S::Display(D::Accuracy) => ("Accuracy", Written::Percent),
        S::Display(D::Zoom) => ("Zoom", Written::Percent),
        S::Display(D::AmmoMax) => ("Ammo Maximum", Written::Percent),
        S::Display(D::Range) => ("Range", Written::Absolute),
        _ => return None,
    })
}

/// The written form of an effect's value (percent unless the target is written otherwise).
pub fn written_form(e: &EffectDef) -> Written {
    match &e.target {
        Target::Stat(k) => stat_label(*k).map_or(Written::Absolute, |(_, w)| w),
        Target::Faction(_) => Written::Multiplier,
        Target::Element(_) | Target::Mult(_) | Target::VulnAdd | Target::Mechanic(_) => {
            Written::Percent
        }
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// The English line of an effect with value `v` (model units), without its conditions: "+165% Damage",
/// "x1.55 Damage to Grineer", "+90% Toxin" ("(x2 for …)" factors are appended).
pub fn render_line(e: &EffectDef, v: f64) -> String {
    let w = written_form(e);
    let n = written(v, w);
    let signed = |unit: &str| {
        let sign = if n < 0.0 { "-" } else { "+" };
        format!("{sign}{}{unit}", format_number(n.abs()))
    };
    let mut s = match &e.target {
        Target::Stat(k) => match stat_label(*k) {
            Some((label, Written::Percent)) => format!("{} {label}", signed("%")),
            Some((label, _)) if *k == StatKey::ComboDurFlat => format!("{} {label}", signed("s")),
            Some((label, _)) => format!("{} {label}", signed("")),
            None => format!("{} {}", signed(""), k.name()),
        },
        Target::Element(ElemSel::Type(t)) => format!("{} {}", signed("%"), dt_name(*t)),
        Target::Element(ElemSel::TargetWeakness) => {
            format!("{} damage matching the target's weakness", signed("%"))
        }
        Target::Element(ElemSel::Param(p)) => format!("{} {p}", signed("%")),
        Target::Faction(f) => {
            let who = match f {
                FactionSel::Any => "any faction".to_owned(),
                FactionSel::Of(v) => v
                    .iter()
                    .map(|s| capitalise(s))
                    .collect::<Vec<_>>()
                    .join(", "),
            };
            format!("x{} Damage to {who}", format_decimals(n, 2))
        }
        Target::Mult(g) => format!("{} {g} multiplier", signed("%")),
        Target::VulnAdd => format!("{} vulnerability", signed("%")),
        Target::Mechanic(m) => format!("{} {:?}", signed("%"), m.kind()),
    };
    for f in &e.scope_factor {
        s.push_str(&format!(
            " (x{} for {})",
            format_number(f.factor),
            scope_text(&f.when)
        ));
    }
    s
}

fn json_name<T: serde::Serialize>(x: &T) -> String {
    match serde_json::to_value(x) {
        Ok(serde_json::Value::String(s)) => s,
        Ok(v) => v.to_string(),
        Err(_) => String::new(),
    }
}

/// The canonical English rendering of an effect at rank `rank` of `max_rank` (09 E-9.13), with its condition and
/// scalars as trailing clauses; `None` when the value is not a number at that rank (a parameter, per-variant values).
pub fn render_effect(e: &EffectDef, rank: u8, max_rank: u8) -> Option<String> {
    let v = value_at(&e.value, rank, max_rank)?;
    let mut s = render_line(e, v);
    match &e.when {
        Cond::Always => {}
        Cond::Trigger { trigger, .. } => s.push_str(&format!(" ({})", json_name(trigger))),
        other => s.push_str(&format!(" (when {})", json_name(other))),
    }
    for p in &e.per {
        let name = match p {
            Per::Stack => "stack".to_owned(),
            other => json_name(other),
        };
        s.push_str(&format!(" per {name}"));
    }
    if let Some(st) = &e.stacks {
        s.push_str(&format!(
            " (max {} stacks, {} s)",
            st.max,
            format_number(st.duration)
        ));
    }
    let scope = scope_text(&e.scope);
    if !scope.is_empty() {
        s.push_str(&format!(" [{scope}]"));
    }
    Some(s)
}

/// `true` when the written number `w` (as the upstream text prints it, unsigned) equals the model value `v` within
/// one display unit of WFCD's 1-decimal display (`DS:wfcd` §3.4; 09 §5.3 "within one display unit", which covers DE's
/// rounding and truncation): |written(v)| and |w| differ by at most 0.1 (plus float slack).
pub fn matches_written(v: f64, form: Written, w: f64) -> bool {
    matches_written_dec(v, form, w, 1)
}

/// [`matches_written`] for a number written with `decimals` decimals: within one display unit (09 §5.3), ±1 for an
/// integer, ±0.1 for one decimal.
pub fn matches_written_dec(v: f64, form: Written, w: f64, decimals: u8) -> bool {
    let tol = display_unit(decimals);
    (written(v, form).abs() - w.abs()).abs() <= tol + 1e-9
}

/// One display unit of a number written with `decimals` decimals (`10^-decimals`): the tolerance of 09 §5.3 for a
/// proportional series against its displayed rank values.
pub fn display_unit(decimals: u8) -> f64 {
    10f64.powi(-i32::from(decimals))
}

/// The value expression's maximum-rank number, if any.
pub fn max_value(v: &ValueExpr) -> Option<f64> {
    match v {
        ValueExpr::Const(x) => Some(*x),
        ValueExpr::Ranked { max, .. } => Some(*max),
        ValueExpr::Linear { base, .. } => max_value(base),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wfd_model::{Binding, RankCurve};

    fn ranked(t: Target, max: f64) -> EffectDef {
        EffectDef::new(
            t,
            ValueExpr::Ranked {
                max,
                rank: RankCurve::Linear,
                bind: Some(Binding("n1%".into())),
            },
        )
    }

    /// The WFCD wording at every rank: Serration rank 0 "+15% Damage", rank 10 "+165% Damage"; Primed Bane of
    /// Grineer "x1.05" … "x1.55"; Galvanized Aptitude's 80 % over 11 ranks "+7.3%".
    #[test]
    fn render_matches_wfcd_wording() {
        let e = ranked(Target::Stat(StatKey::BaseDmg), 1.65);
        assert_eq!(render_effect(&e, 0, 10).unwrap(), "+15% Damage");
        assert_eq!(render_effect(&e, 10, 10).unwrap(), "+165% Damage");
        let b = ranked(
            Target::Faction(FactionSel::Of(["grineer".into()].into_iter().collect())),
            0.55,
        );
        assert_eq!(render_effect(&b, 0, 10).unwrap(), "x1.05 Damage to Grineer");
        assert_eq!(
            render_effect(&b, 10, 10).unwrap(),
            "x1.55 Damage to Grineer"
        );
        let g = ranked(Target::Stat(StatKey::ScRel), 0.80);
        assert_eq!(render_effect(&g, 0, 10).unwrap(), "+7.3% Status Chance");
        let t = ranked(Target::Element(ElemSel::Type(DamageType::TOX)), 0.90);
        assert_eq!(render_effect(&t, 5, 5).unwrap(), "+90% Toxin");
        assert!(matches_written(0.0727, Written::Percent, 7.3));
        assert!(!matches_written(0.08, Written::Percent, 7.3));
        assert_eq!(format_number(1.2), "1.2");
        assert_eq!(format_number(-55.0), "-55");
    }
}
