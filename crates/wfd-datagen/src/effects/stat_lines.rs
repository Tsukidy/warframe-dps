//! Tier 1: the stat-line importer (pipeline.md §6.2). `data/curated/rules/stat_lines.toml` holds the stat-line →
//! bucket table of 04 §5.1 as anchored patterns; an item whose every line maps gets `status = "auto"` and its effects
//! with the rank values of the upstream rank texts (09 E-9.13 linear curve when they agree, else a table).

use super::text::{BindConv, BindingToken, is_header, normalise_lines, number_tokens};
use crate::DatagenError;
use crate::render::display_unit;
use regex::Regex;
use wfd_model::curated::{StatLineUnit, StatLinesFile};
use wfd_model::{
    Binding, EffectDef, EffectStatus, Monotone, RankCurve, ScopeFactor, Target, ValueExpr,
};

/// One compiled `[[line]]` rule.
#[derive(Debug, Clone)]
pub struct LineRule {
    /// The rule id (`"damage"`, `"faction_grineer"`).
    pub id: Box<str>,
    re: Regex,
    /// How the written value converts.
    pub unit: StatLineUnit,
    /// The effect without value; `None` = no damage effect (mapped silently).
    pub template: Option<EffectDef>,
}

#[derive(Debug, Clone)]
struct Suffix {
    re: Regex,
    factor: ScopeFactor,
}

/// The compiled tier-1 table.
#[derive(Debug, Clone, Default)]
pub struct StatLines {
    /// The rules in file order (the first match wins).
    pub rules: Vec<LineRule>,
    suffixes: Vec<Suffix>,
}

/// What one normalised line maps to.
#[derive(Debug, Clone, PartialEq)]
pub enum LineMap {
    /// A rule with a template: `value` in model units (signed), `written` the number as written (unsigned) and its
    /// byte offset in the line (for the binding token), `decimals` the decimals it is written with, the suffix
    /// factors.
    Effect {
        rule: usize,
        value: f64,
        written: Option<(f64, usize)>,
        decimals: u8,
        factors: Vec<ScopeFactor>,
    },
    /// A rule without template: no damage effect.
    NoEffect { rule: usize },
    /// A condition header ("On Kill:").
    Header,
    /// No rule matches.
    Unmapped,
}

/// The tier-1 result of one item.
#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    /// The effects (ids `e0`, `e1` …), values ranked with bindings into `text`.
    pub effects: Vec<EffectDef>,
    /// `auto`, or `no_damage_effect` when every effect is a weapon-panel stat (or there is none).
    pub status: EffectStatus,
}

/// Why an item is not imported: the lines that do not map, and the conditional lines with an effect (04 §5.3: never
/// applied as unconditional).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NotImported {
    /// Lines no rule matches.
    pub unmapped: Vec<String>,
    /// Lines after a condition header that map to an effect.
    pub conditional: Vec<String>,
}

fn unit_value(unit: StatLineUnit, v: f64) -> f64 {
    match unit {
        StatLineUnit::Percent => v / 100.0,
        StatLineUnit::Multiplier => v - 1.0,
        StatLineUnit::Absolute => v,
    }
}

fn written_of(unit: StatLineUnit, model: f64) -> f64 {
    match unit {
        StatLineUnit::Percent => model * 100.0,
        StatLineUnit::Multiplier => model + 1.0,
        StatLineUnit::Absolute => model,
    }
}

/// `true` when an effect has a damage effect: anything but a weapon-panel (`display`) stat (domain-model.md §10).
pub fn has_damage_effect(e: &EffectDef) -> bool {
    !matches!(&e.target, Target::Stat(k) if k.meta().monotone == Monotone::None)
}

impl StatLines {
    /// Compiles the rules; a bad pattern is a schema error of the file.
    pub fn compile(f: &StatLinesFile) -> Result<StatLines, DatagenError> {
        let bad = |what: &str, e: regex::Error| DatagenError::Validation {
            report: Box::new({
                let mut r = crate::Report::default();
                r.error(
                    wfd_model::message::DataKey::CheckSchema
                        .message()
                        .arg("file", "rules/stat_lines.toml")
                        .arg("detail", format!("{what}: {e}")),
                );
                r
            }),
        };
        let mut rules = Vec::new();
        for l in &f.line {
            let re = Regex::new(&l.pattern).map_err(|e| bad(&l.id, e))?;
            rules.push(LineRule {
                id: l.id.clone(),
                re,
                unit: l.unit,
                template: l.template.clone(),
            });
        }
        let mut suffixes = Vec::new();
        for s in &f.suffix {
            suffixes.push(Suffix {
                re: Regex::new(&s.pattern).map_err(|e| bad(&s.pattern, e))?,
                factor: s.scope_factor.clone(),
            });
        }
        Ok(StatLines { rules, suffixes })
    }

    /// The rule a normalised line maps to (`None` for a header or an unmapped line).
    pub fn rule_of(&self, line: &str) -> Option<&LineRule> {
        match self.map_line(line) {
            LineMap::Effect { rule, .. } | LineMap::NoEffect { rule } => self.rules.get(rule),
            LineMap::Header | LineMap::Unmapped => None,
        }
    }

    /// Maps one normalised line.
    pub fn map_line(&self, line: &str) -> LineMap {
        if is_header(line) {
            return LineMap::Header;
        }
        let mut body = line;
        let mut factors: Vec<ScopeFactor> = Vec::new();
        for s in &self.suffixes {
            if let Some(m) = s.re.find(body) {
                body = &body[..m.start()];
                factors.push(s.factor.clone());
            }
        }
        for (i, r) in self.rules.iter().enumerate() {
            let Some(c) = r.re.captures(body) else {
                continue;
            };
            if r.template.is_none() {
                return LineMap::NoEffect { rule: i };
            }
            let (value, written) = match c.name("v") {
                Some(m) => {
                    let Ok(v) = m.as_str().parse::<f64>() else {
                        return LineMap::Unmapped;
                    };
                    let digits = m.as_str().trim_start_matches(['+', '-']);
                    let off = m.start() + (m.as_str().len() - digits.len());
                    (unit_value(r.unit, v), Some((v.abs(), off)))
                }
                None => (1.0, None),
            };
            let decimals = c
                .name("v")
                .and_then(|m| m.as_str().split_once('.'))
                .map_or(0, |(_, d)| d.len().min(9) as u8);
            return LineMap::Effect {
                rule: i,
                value,
                written,
                decimals,
                factors,
            };
        }
        LineMap::Unmapped
    }

    /// Imports an item from its rank texts (`ranks[r]` = the text at rank r, the last one at the maximum rank R =
    /// `ranks.len() − 1`; a single text is the maximum rank only). The bindings index the numbers of the last text,
    /// which the caller stores as the item's upstream text. `set_member`: the item belongs to a mod set, whose bonus is
    /// its damage effect, so a text without own effects is not imported (it stays `unmodelled`).
    pub fn import(
        &self,
        ranks: &[String],
        max_rank: u8,
        set_member: bool,
    ) -> Result<Imported, NotImported> {
        let Some(top) = ranks.last() else {
            return Err(NotImported::default());
        };
        let lines = normalise_lines(top);
        let mut fail = NotImported::default();
        let mut maps = Vec::with_capacity(lines.len());
        let mut conditional = false;
        for l in &lines {
            let m = self.map_line(l);
            match &m {
                LineMap::Header => conditional = true,
                LineMap::Unmapped => fail.unmapped.push(l.clone()),
                LineMap::Effect { rule, .. } if conditional => {
                    let damage = self.rules[*rule]
                        .template
                        .as_ref()
                        .is_some_and(has_damage_effect);
                    if damage {
                        fail.conditional.push(l.clone());
                    }
                }
                _ => {}
            }
            maps.push(m);
        }
        if !fail.unmapped.is_empty() || !fail.conditional.is_empty() {
            return Err(fail);
        }
        // The rank texts: per-rank values when every rank has the same number of lines.
        let per_rank: Option<Vec<Vec<LineMap>>> =
            (ranks.len() == usize::from(max_rank) + 1 && ranks.len() > 1).then(|| {
                ranks
                    .iter()
                    .map(|t| {
                        normalise_lines(t)
                            .iter()
                            .map(|l| self.map_line(l))
                            .collect()
                    })
                    .collect()
            });
        let mut effects = Vec::new();
        let mut tokens_before = 0usize;
        for (li, (line, m)) in lines.iter().zip(&maps).enumerate() {
            let toks = number_tokens(line);
            let skip_conditional = maps[..li].contains(&LineMap::Header);
            if let LineMap::Effect {
                rule,
                value,
                written,
                factors,
                ..
            } = m
                && !skip_conditional
            {
                let r = &self.rules[*rule];
                let Some(template) = &r.template else {
                    continue;
                };
                let mut e = template.clone();
                e.id = format!("e{}", effects.len()).into();
                e.scope_factor.extend(factors.iter().cloned());
                e.value = match written {
                    None => ValueExpr::Const(*value),
                    Some((_, off)) => {
                        let k = tokens_before
                            + toks
                                .iter()
                                .position(|t| t.span.0 == *off)
                                .map_or(1, |p| p + 1);
                        let conv = match r.unit {
                            StatLineUnit::Percent => BindConv::Percent,
                            StatLineUnit::Multiplier => BindConv::Multiplier,
                            StatLineUnit::Absolute => BindConv::Raw,
                        };
                        let rank = per_rank.as_ref().map_or(RankCurve::Linear, |pr| {
                            rank_curve(*value, *rule, li, pr, r.unit, max_rank)
                        });
                        ValueExpr::Ranked {
                            max: *value,
                            rank,
                            bind: Some(Binding(BindingToken { k, conv }.render().into())),
                        }
                    }
                };
                effects.push(e);
            }
            tokens_before += toks.len();
        }
        let damage = effects.iter().any(has_damage_effect);
        if !damage && set_member {
            return Err(fail);
        }
        Ok(Imported {
            status: if damage {
                EffectStatus::Auto
            } else {
                EffectStatus::NoDamageEffect
            },
            effects,
        })
    }
}

/// The per-rank curve of the line at `li` (rule `rule`, maximum value `max`): `Linear` when every rank's written
/// value equals `max·(r + 1)/(R + 1)` within one display unit of the written number (09 §5.3: series that only look
/// irregular because DE rounds or truncates the display follow the E-9.13 default, "within one display unit"; ±1 for a
/// value written without decimals, ±0.1 with one: Primary Acuity's 254 for 254.5, Critical Delay's 16.6 for 16.67),
/// else the table of the written values, an X-RANK series (a rank without the line gives 0: a rank-gated line).
fn rank_curve(
    max: f64,
    rule: usize,
    li: usize,
    ranks: &[Vec<LineMap>],
    unit: StatLineUnit,
    max_rank: u8,
) -> RankCurve {
    let mut values = Vec::with_capacity(ranks.len());
    let mut linear = true;
    for (r, maps) in ranks.iter().enumerate() {
        let (v, dec) = match maps.get(li) {
            Some(LineMap::Effect {
                rule: q,
                value,
                decimals,
                ..
            }) if *q == rule => (*value, *decimals),
            _ => maps
                .iter()
                .find_map(|m| match m {
                    LineMap::Effect {
                        rule: q,
                        value,
                        decimals,
                        ..
                    } if *q == rule => Some((*value, *decimals)),
                    _ => None,
                })
                .unwrap_or((0.0, 1)),
        };
        let expect = RankCurve::Linear.value(max, r as u8, max_rank);
        let tol = display_unit(dec);
        if (written_of(unit, expect) - written_of(unit, v)).abs() > tol + 1e-9 {
            linear = false;
        }
        values.push(v);
    }
    if linear {
        RankCurve::Linear
    } else {
        RankCurve::Table(values)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use wfd_model::StatKey;

    pub(crate) fn committed() -> StatLines {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/curated/rules/stat_lines.toml");
        let text = std::fs::read_to_string(&path).unwrap();
        let f: StatLinesFile = wfd_model::curated::parse_toml(&path, &text).unwrap();
        StatLines::compile(&f).unwrap()
    }

    fn ranks(f: impl Fn(u32) -> String, n: u32) -> Vec<String> {
        (0..=n).map(f).collect()
    }

    /// 04 §5.1: "+165% Damage" → `base_dmg` 1.65, bound to n1%, linear over the ten ranks of Serration.
    #[test]
    fn effects_serration_linear() {
        let sl = committed();
        let r = ranks(|r| format!("+{}% Damage", 15 * (r + 1)), 10);
        let imp = sl.import(&r, 10, false).unwrap();
        assert_eq!(imp.status, EffectStatus::Auto);
        assert_eq!(imp.effects.len(), 1);
        let e = &imp.effects[0];
        assert_eq!(e.target, Target::Stat(StatKey::BaseDmg));
        assert_eq!(
            e.value,
            ValueExpr::Ranked {
                max: 1.65,
                rank: RankCurve::Linear,
                bind: Some(Binding("n1%".into()))
            }
        );
    }

    /// Primed Bane of Grineer: a multiplier line, `nKx`; Shred: "(x2 for Bows)" and a weapon-panel line.
    #[test]
    fn effects_multiplier_suffix_and_display() {
        let sl = committed();
        let imp = sl
            .import(&["x1.55 Damage to Grineer".into()], 10, false)
            .unwrap();
        let e = &imp.effects[0];
        assert!(
            matches!(&e.value, ValueExpr::Ranked { max, bind: Some(b), .. } if (max - 0.55).abs() < 1e-12 && &*b.0 == "n1x")
        );
        let imp = sl
            .import(
                &["+30% Fire Rate (x2 for Bows)\r\n+1.2 Punch Through".into()],
                5,
                false,
            )
            .unwrap();
        assert_eq!(imp.status, EffectStatus::Auto);
        assert_eq!(imp.effects.len(), 2);
        assert_eq!(imp.effects[0].scope_factor.len(), 1);
        assert_eq!(imp.effects[0].scope_factor[0].factor, 2.0);
        assert!(
            matches!(&imp.effects[1].value, ValueExpr::Ranked { bind: Some(b), .. } if &*b.0 == "n3")
        );
        let imp = sl.import(&["-55% Accuracy".into()], 5, false).unwrap();
        assert_eq!(imp.status, EffectStatus::NoDamageEffect);
    }

    /// 04 §5.3: a conditional line with an effect is never imported; a conditional line without damage effect is
    /// mapped silently (Twitch); an unknown line keeps the item `unmodelled`.
    #[test]
    fn effects_conditional_and_unmapped_lines() {
        let sl = committed();
        let err = sl
            .import(
                &["+80% Status Chance\r\nOn Kill:\r\n+40% Damage for 20s".into()],
                10,
                false,
            )
            .unwrap_err();
        assert_eq!(err.unmapped, ["+40% Damage for 20s"]);
        let err = sl
            .import(&["On Kill:\r\n+50% Reload Speed".into()], 3, false)
            .unwrap_err();
        assert_eq!(err.conditional, ["+50% Reload Speed"]);
        let ok = sl
            .import(
                &[
                    "On Equip: \\n<LOWER_IS_BETTER>-40% Weapon Recoil and +40% Accuracy for 8s"
                        .into(),
                ],
                3,
                false,
            )
            .unwrap();
        assert_eq!(ok.status, EffectStatus::NoDamageEffect);
        assert!(ok.effects.is_empty());
        assert!(sl.import(&["+1 'Truth'".into()], 3, true).is_err());
        assert!(
            sl.import(
                &["Grenades leave a burning patch on impact".into()],
                3,
                false
            )
            .is_err()
        );
    }

    /// Rank values that are not linear (an X-RANK row) become a table of the written values.
    #[test]
    fn effects_rank_table() {
        let sl = committed();
        let r: Vec<String> = ["+10% Damage", "+20% Damage", "+60% Damage"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let imp = sl.import(&r, 2, false).unwrap();
        assert!(
            matches!(&imp.effects[0].value, ValueExpr::Ranked { rank: RankCurve::Table(t), .. } if t == &[0.1, 0.2, 0.6])
        );
        // Within the 1-decimal rounding the curve stays linear (Galvanized Aptitude: 7.3, 14.5 … of 80 over 11 ranks).
        let r = ranks(
            |r| format!("+{:.1}% Status Chance", 80.0 * f64::from(r + 1) / 11.0),
            10,
        );
        let imp = sl.import(&r, 10, false).unwrap();
        assert!(matches!(
            &imp.effects[0].value,
            ValueExpr::Ranked {
                rank: RankCurve::Linear,
                ..
            }
        ));
    }

    /// 09 §5.3: a proportional series that only looks irregular because DE rounds or truncates the display follows
    /// the E-9.13 default ("within one display unit"). WFCD `levelStats` of Primary Acuity (254 for 350·8/11 = 254.5),
    /// Critical Delay (−16.6 % for −16.67 %) and Amalgam Serration (71 for 155·5/11 = 70.45).
    #[test]
    fn effects_display_rounding_stays_linear() {
        let sl = committed();
        let linear = |e: &EffectDef| {
            matches!(
                &e.value,
                ValueExpr::Ranked {
                    rank: RankCurve::Linear,
                    ..
                }
            )
        };
        let acuity: Vec<String> = [32, 64, 95, 127, 159, 191, 223, 254, 286, 318, 350]
            .iter()
            .map(|n| {
                format!(
                    "+{n}% Weak Point Damage\r\n+{n}% Weak Point Critical Chance. Multishot cannot be modified."
                )
            })
            .collect();
        let imp = sl.import(&acuity, 10, false).unwrap();
        assert_eq!(imp.effects.len(), 3);
        for e in &imp.effects[..2] {
            assert!(linear(e), "{e:?}");
        }
        let delay: Vec<String> = [
            ("33.3", "3.3"),
            ("66.7", "6.7"),
            ("100", "10"),
            ("133.3", "13.3"),
            ("166.7", "16.6"),
            ("200", "20"),
        ]
        .iter()
        .map(|(c, f)| format!("+{c}% Critical Chance\r\n-{f}% Fire Rate (x2 for Bows)"))
        .collect();
        let imp = sl.import(&delay, 5, false).unwrap();
        assert_eq!(imp.effects.len(), 2);
        assert!(imp.effects.iter().all(linear), "{:?}", imp.effects);
        let amalgam: Vec<String> = [14, 28, 42, 56, 71, 85, 99, 113, 127, 141, 155]
            .iter()
            .map(|n| format!("+{n}% Damage"))
            .collect();
        let imp = sl.import(&amalgam, 10, false).unwrap();
        assert!(linear(&imp.effects[0]));
        // More than one display unit off at one rank: an X-RANK table (Acuity's 254 written as 252).
        let mut off = acuity.clone();
        off[7] = off[7].replace("254", "252");
        let imp = sl.import(&off, 10, false).unwrap();
        assert!(matches!(
            &imp.effects[0].value,
            ValueExpr::Ranked {
                rank: RankCurve::Table(_),
                ..
            }
        ));
    }

    /// Acuity: two sentences in one line, the lock without a value.
    #[test]
    fn effects_lock_line() {
        let sl = committed();
        let imp = sl
            .import(
                &["+350% Weak Point Critical Chance. Multishot cannot be modified.".into()],
                5,
                false,
            )
            .unwrap();
        assert_eq!(imp.effects.len(), 2);
        assert_eq!(imp.effects[1].target, Target::Stat(StatKey::LockMultishot));
        assert_eq!(imp.effects[1].value, ValueExpr::Const(1.0));
    }
}
