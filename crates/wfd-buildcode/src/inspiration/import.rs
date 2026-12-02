//! Link object → document (spec 09 §2.4; `I:feat` §15; the serialisation of `reCalc`, min.pretty.js@7bb6
//! L9676-9785, and its reader `restoreSettings`, L6685-6954). Every key of the link is either mapped or listed in
//! `report.unmapped`; nothing the link says is dropped silently.

use super::aliases::Aliases;
use super::names::{Names, SlotKind};
use super::table::{
    ABILITY_COMBO_STAT, BUFF_KEYS, CUSTOM_KEYS, riven_value_from_link, shift_decimal,
};
use crate::error::CodeError;
use serde_json::Value;
use std::collections::BTreeMap;
use wfd_model::api::{ImportReport, UnmappedField};
use wfd_model::message::{DocKey, ImportKey, Message};
use wfd_model::{
    BuffPick, BuildDoc, CalcInput, CoCountMode, CoStatusCount, ConditionMode, DOC_VERSION,
    DamageType, EnemySetup, Heavy, HitLocation, ItemKind, KitgunPicks, ModularPartKind, ParamKey,
    ParamValue, ProgenitorPick, Riven, RivenClass, RivenColumn, RivenTrait, ScenarioDoc,
    SlotContent, SlotEntry, SlotId, StableKey, Stealth, UniqueName, Weapon, ZawPicks,
};

/// Imports a decoded link object against a bundle.
pub fn import_object(
    link: &Value,
    b: &wfd_model::Bundle,
) -> Result<(CalcInput, ImportReport), CodeError> {
    let names = Names::new(b, Aliases::embedded());
    let mut imp = Importer {
        n: &names,
        report: ImportReport::default(),
        used: Vec::new(),
    };
    let doc = imp.run(link)?;
    Ok((doc, imp.report))
}

struct Importer<'n, 'a> {
    n: &'n Names<'a>,
    report: ImportReport,
    /// Every StableKey the document references (weapon, enemy, slot items, shards, buffs, modular parts), for `x`.
    used: Vec<StableKey>,
}

/// The text of a JSON value for the report: strings as they are, everything else as JSON.
fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// A link number: a JSON number or a numeric string (`l`, riven `v`, option values are strings in some links).
fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok().filter(|x| x.is_finite()),
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        _ => None,
    }
    .filter(|x| x.is_finite())
}

/// A link flag: `true`, `1` (the `sp` / `ex` form) or `"1"`.
fn flag(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        other => num(other).is_some_and(|x| x != 0.0),
    }
}

/// The `{is_set, val}` objects of `o.*`.
fn is_set(v: &Value) -> bool {
    v.get("is_set").is_some_and(flag)
}

impl Importer<'_, '_> {
    fn unmapped(&mut self, field: &str, value: &Value) {
        let value = text(value);
        self.report.warnings.push(
            Message::new(ImportKey::Unmapped)
                .arg("field", field)
                .arg("value", value.as_str()),
        );
        self.report.unmapped.push(UnmappedField {
            field: field.into(),
            value: value.into(),
        });
    }

    fn converted(&mut self, field: &str, from: &Value, to: f64) {
        self.report.converted.push(
            Message::new(ImportKey::Converted)
                .arg("field", field)
                .arg("from", text(from))
                .arg("to", to),
        );
    }

    fn default_applied(&mut self, field: &str, value: f64) {
        self.report.defaults_applied.push(
            Message::new(ImportKey::DefaultApplied)
                .arg("field", field)
                .arg("value", value),
        );
    }

    fn value_range(&mut self, field: &str, min: f64, max: f64) {
        self.report.warnings.push(
            Message::new(DocKey::ValueRange)
                .arg("field", field)
                .arg("min", min)
                .arg("max", max),
        );
    }

    /// `x` clamped to `[lo, hi]`, warning `doc.value_range` when the clamp changed it.
    fn clamp(&mut self, field: &str, x: f64, lo: f64, hi: f64) -> f64 {
        let c = x.clamp(lo, hi);
        if c != x {
            self.value_range(field, lo, hi);
        }
        c
    }

    fn run(&mut self, link: &Value) -> Result<CalcInput, CodeError> {
        let obj = link.as_object().ok_or(CodeError::Unrecognized)?;
        for (k, v) in obj {
            if !matches!(
                k.as_str(),
                "w" | "e" | "l" | "sp" | "ex" | "j" | "jv" | "z" | "k" | "m" | "o" | "p" | "r"
            ) {
                self.unmapped(k, v);
            }
        }

        // `w` and `e` are required: a document has a weapon and an enemy (09 §2.4 maps everything else).
        let null = Value::Null;
        let w_val = obj.get("w").unwrap_or(&null);
        let weapon = w_val.as_str().and_then(|w| self.n.weapon(w));
        let e_val = obj.get("e").unwrap_or(&null);
        let enemy = e_val.as_str().and_then(|e| self.n.enemy(e));
        let mut missing = Vec::new();
        if weapon.is_none() {
            missing.push(
                Message::new(ImportKey::Unmapped)
                    .arg("field", "w")
                    .arg("value", text(w_val)),
            );
        }
        if enemy.is_none() {
            missing.push(
                Message::new(ImportKey::Unmapped)
                    .arg("field", "e")
                    .arg("value", text(e_val)),
            );
        }
        let (Some(weapon), Some(enemy)) = (weapon, enemy) else {
            return Err(CodeError::Invalid(missing));
        };
        self.used.push(weapon.key);
        self.used.push(enemy.key);

        let level = self.level(obj.get("l"), enemy);
        let mut setup = EnemySetup::new(enemy.key, level);
        setup.steel_path = obj.get("sp").is_some_and(flag);
        setup.eximus = obj.get("ex").is_some_and(flag);
        let mut doc = CalcInput {
            v: DOC_VERSION,
            build: BuildDoc::of_weapon(weapon.key),
            scenario: ScenarioDoc::against(setup),
            x: BTreeMap::new(),
        };

        self.progenitor(obj, &mut doc);
        self.modular(obj, &mut doc);
        if let Some(m) = obj.get("m") {
            self.slots(m, obj.get("r"), weapon, &mut doc);
        } else if let Some(r) = obj.get("r")
            && r.as_object().is_some_and(|r| !r.is_empty())
        {
            // Riven rows without a "Riven" slot: the site shows the riven only in the popup.
            self.unmapped("r", r);
        }
        if let Some(o) = obj.get("o") {
            self.options(o, &mut doc);
        }
        if let Some(p) = obj.get("p") {
            self.custom(p, obj.get("o"), &mut doc);
        }

        for k in std::mem::take(&mut self.used) {
            if k.is_local()
                && let Some(u) = self.n.unique_name(k)
            {
                doc.x.insert(k, UniqueName::new(u));
            }
        }
        Ok(doc)
    }

    /// `l`: the level box (a string); empty = the enemy's level of the site (base level), clamped to 1 ..= 9999
    /// (`#setEnemyLvl` max, `I:feat` §7).
    fn level(&mut self, l: Option<&Value>, enemy: &wfd_model::Enemy) -> u16 {
        let default = enemy.spawn_level.unwrap_or(enemy.base_level).max(1);
        match l.and_then(num) {
            Some(x) => {
                let c = self.clamp("l", x.round(), 1.0, 9999.0);
                c as u16
            }
            None => {
                self.default_applied("l", f64::from(default));
                default
            }
        }
    }

    /// `j`, `jv` (T-24): one of the seven elements of the site's dropdown (`.pElement`, L7954-7985) and the fraction
    /// (default 0.6 when `jv` is absent, L6711), clamped to the T-24 range 0.25 ..= 0.60 (00 §6.1; the site's input
    /// has `min="25" max="60"`) with a `doc.value_range` warning; our value is in tenths of a percent. Legality of the
    /// value inside the range (09 E-9.70 V3) is the legality check's, not the import's.
    fn progenitor(&mut self, obj: &serde_json::Map<String, Value>, doc: &mut CalcInput) {
        let Some(j) = obj.get("j") else {
            if let Some(jv) = obj.get("jv") {
                self.unmapped("jv", jv);
            }
            return;
        };
        let Some(element) = j.as_str().and_then(element_of) else {
            self.unmapped("j", j);
            if let Some(jv) = obj.get("jv") {
                self.unmapped("jv", jv);
            }
            return;
        };
        let frac = match obj.get("jv") {
            Some(jv) => match num(jv) {
                Some(f) => {
                    let f = self.clamp("jv", f, 0.25, 0.6);
                    self.converted("jv", jv, (f * 1000.0).round());
                    f
                }
                None => {
                    self.unmapped("jv", jv);
                    return;
                }
            },
            None => {
                self.default_applied("jv", 600.0);
                0.6
            }
        };
        let v10 = (frac * 1000.0).round() as u16;
        doc.build.variant.progenitor = Some(ProgenitorPick { element, v10 });
    }

    /// `z.{g, l}` (zaw grip and link) and `k.{g, l}` (kitgun grip and loader), saved only when both are chosen.
    fn modular(&mut self, obj: &serde_json::Map<String, Value>, doc: &mut CalcInput) {
        if let Some(z) = obj.get("z") {
            let g = self.part(z, "z", "g", ModularPartKind::ZawGrip);
            let l = self.part(z, "z", "l", ModularPartKind::ZawLink);
            if let (Some(grip), Some(link)) = (g, l) {
                doc.build.variant.zaw = Some(ZawPicks { grip, link });
            }
        }
        if let Some(k) = obj.get("k") {
            let g = self.part(k, "k", "g", ModularPartKind::KitgunGrip);
            let l = self.part(k, "k", "l", ModularPartKind::KitgunLoader);
            if let (Some(grip), Some(loader)) = (g, l) {
                doc.build.variant.kitgun = Some(KitgunPicks { grip, loader });
            }
        }
    }

    fn part(
        &mut self,
        parent: &Value,
        pkey: &str,
        key: &str,
        kind: ModularPartKind,
    ) -> Option<StableKey> {
        let field = format!("{pkey}.{key}");
        let Some(v) = parent.get(key) else {
            self.unmapped(&field, &Value::Null);
            return None;
        };
        match v.as_str().and_then(|n| self.n.part(n, kind)) {
            Some((_, p)) => {
                self.used.push(p.key);
                Some(p.key)
            }
            None => {
                self.unmapped(&field, v);
                None
            }
        }
    }

    /// `m.<slot>` (09 §2.4 slot table) and the riven rows `r`.
    fn slots(&mut self, m: &Value, r: Option<&Value>, weapon: &Weapon, doc: &mut CalcInput) {
        let Some(m) = m.as_object() else {
            self.unmapped("m", m);
            return;
        };
        let mut entries: Vec<(u8, &Value)> = Vec::new();
        for (k, v) in m {
            match k.parse::<u8>() {
                Ok(i) if i <= 29 => entries.push((i, v)),
                _ => self.unmapped(&format!("m.{k}"), v),
            }
        }
        entries.sort_by_key(|(i, _)| *i);
        let mut riven_used = false;
        for (i, v) in entries {
            if is_empty_slot(v) {
                continue;
            }
            let field = format!("m.{i}");
            let content = match i {
                0..=7 if v.as_str() == Some("Riven") => {
                    if riven_used {
                        self.unmapped(&field, v);
                        continue;
                    }
                    riven_used = true;
                    match self.riven(r, weapon) {
                        Some(riven) => Some((SlotId::Gen(i), SlotContent::Riven(riven))),
                        None => {
                            self.unmapped(&field, v);
                            continue;
                        }
                    }
                }
                0..=7 => self
                    .item(v, SlotKind::WeaponMod)
                    .map(|c| (SlotId::Gen(i), c)),
                8 => self
                    .item(v, SlotKind::WeaponMod)
                    .map(|c| (SlotId::Exilus, c)),
                9 => self.item(v, SlotKind::Stance).map(|c| (SlotId::Stance, c)),
                10 | 28 => self
                    .item(v, SlotKind::WeaponArcane)
                    .map(|c| (SlotId::Arcane(0), c)),
                29 => self
                    .item(v, SlotKind::WeaponArcane)
                    .map(|c| (SlotId::Arcane(1), c)),
                11 | 12 => self
                    .item(v, SlotKind::FrameArcane)
                    .map(|c| (SlotId::FArcane(i - 11), c)),
                13..=16 => self
                    .item(v, SlotKind::FrameMod)
                    .map(|c| (SlotId::FGen(i - 13), c)),
                17 => self.item(v, SlotKind::Aura).map(|c| (SlotId::Aura(0), c)),
                18 => {
                    // Incarnon Form tile: no choice; the Genesis is installed by default on a weapon with an Incarnon
                    // line (09 §2.1, §2.4: the import never sets it to false and `None` already means installed).
                    if weapon.incarnon.is_none() {
                        self.unmapped(&field, v);
                    }
                    continue;
                }
                19..=22 => self.perk(i, v, weapon).map(|c| (SlotId::Inc(i - 17), c)),
                23..=27 => self.shard(v).map(|c| (SlotId::Shard(i - 23), c)),
                _ => None,
            };
            match content {
                Some((slot, content)) => {
                    if doc.build.slots.iter().any(|s| s.slot == slot) {
                        // `m.10` and `m.28` both fill `arcane0`: the second one has no place.
                        self.unmapped(&field, v);
                    } else {
                        doc.build.slots.push(SlotEntry { slot, content });
                    }
                }
                None => self.unmapped(&field, v),
            }
        }
        if !riven_used && let Some(r) = r.filter(|r| r.as_object().is_some_and(|o| !o.is_empty())) {
            self.unmapped("r", r);
        }
        doc.build.slots.sort_by_key(|s| s.slot);
    }

    fn item(&mut self, v: &Value, kind: SlotKind) -> Option<SlotContent> {
        let item = self.n.item(v.as_str()?, kind)?;
        self.used.push(item.key);
        Some(SlotContent::Item {
            item: item.key,
            rank: None,
            params: BTreeMap::new(),
        })
    }

    /// `{mId, pId}`: the evolution slot and the perk index of the site's list (L9701-9706, `showIncMod` L7574-7588).
    /// `mId` must name the slot it is in (the site writes `m[i] = {mId: i, …}`); a perk is referenced by its index, so
    /// its item key is not a document key (not in `x`).
    fn perk(&mut self, slot: u8, v: &Value, weapon: &Weapon) -> Option<SlotContent> {
        let inc = weapon.incarnon.as_ref()?;
        if v.get("mId").and_then(num) != Some(f64::from(slot)) {
            return None;
        }
        let p_id = v.get("pId").and_then(num)?;
        if p_id < 0.0 || p_id.fract() != 0.0 || p_id > 255.0 {
            return None;
        }
        let index = self
            .n
            .aliases
            .perk_index(weapon.unique_name.as_str(), slot, p_id as u8);
        let tier = usize::from(slot - 17); // 19 → evolution II
        let perks = inc.tiers.get(tier - 1)?;
        self.n.b.items.get(perks.get(usize::from(index))?.idx())?;
        Some(SlotContent::Perk { index })
    }

    fn shard(&mut self, v: &Value) -> Option<SlotContent> {
        let (item, tauforged) = self.n.shard(v.as_str()?)?;
        self.used.push(item.key);
        Some(SlotContent::Shard {
            item: item.key,
            tauforged,
        })
    }

    /// The riven of the rows `r.<1-4>` `{t, p, a, v}` (09 §2.4; L9754-9769): trait by the key `p` (a key two traits
    /// share, `base` or `speed`, takes the one of the riven's coefficient column), value `v` as typed, converted by
    /// 04 §8.2. A trait our catalogue says the class cannot roll is kept (09 §2.4; legality flags it, `riven.trait`).
    fn riven(&mut self, r: Option<&Value>, weapon: &Weapon) -> Option<Riven> {
        let class = weapon.riven_class?;
        let column = column_of(class, weapon);
        let mut riven = Riven {
            class,
            traits: arrayvec::ArrayVec::new(),
            rank: None,
            polarity: None,
            drain: None,
            family: None,
        };
        let Some(rows) = r.and_then(Value::as_object) else {
            return Some(riven);
        };
        let mut rows: Vec<(&String, &Value)> = rows.iter().collect();
        rows.sort_by_key(|(k, _)| k.parse::<u32>().unwrap_or(u32::MAX));
        for (k, row) in rows {
            let key = row.get("p").and_then(Value::as_str).unwrap_or("");
            let typed = row.get("v").cloned().unwrap_or(Value::Null);
            let Some(x) = num(&typed) else {
                self.unmapped(&format!("r.{k}.v"), &typed);
                continue;
            };
            if x == 0.0 {
                continue; // an empty row (the site writes only rows with a value, L9756)
            }
            if key.is_empty() {
                // A value without a trait: nothing to map it to.
                self.unmapped(&format!("r.{k}"), row);
                continue;
            }
            let defs: Vec<&wfd_model::RivenTraitDef> = self
                .n
                .b
                .rules
                .riven_traits
                .iter()
                .filter(|d| d.inspiration_key.as_deref() == Some(key))
                .collect();
            let Some(def) = defs
                .iter()
                .find(|d| d.coeff.contains_key(&column))
                .or(defs.first())
            else {
                self.unmapped(&format!("r.{k}.p"), &Value::String(key.into()));
                continue;
            };
            let value = riven_value_from_link(def, &text(&typed), x);
            if riven.traits.is_full() {
                self.unmapped(&format!("r.{k}"), row);
                continue;
            }
            self.converted(&format!("r.{k}.v"), &typed, value);
            riven.traits.push(RivenTrait {
                trait_id: def.id.clone(),
                value,
            });
        }
        Some(riven)
    }

    /// `o.*`: the options panel (`I:feat` §8; 00 §6.1 link keys). A `{is_set, val}` option that is set with `val = 0`
    /// was switched on without touching its input (the site copies input values only on a change, `I:feat` §15), so
    /// the input's shown default applies and is reported.
    fn options(&mut self, o: &Value, doc: &mut CalcInput) {
        let Some(o) = o.as_object() else {
            self.unmapped("o", o);
            return;
        };
        for (k, v) in o {
            let field = format!("o.{k}");
            match k.as_str() {
                "hs" => {
                    doc.scenario.toggles.hit_location = if flag(v) {
                        HitLocation::Head
                    } else {
                        HitLocation::Body
                    };
                }
                "s" => doc.scenario.toggles.stealth = flag(v).then(Stealth::default),
                "m" => {
                    doc.scenario.conditions.mode = if flag(v) {
                        ConditionMode::AllMax
                    } else {
                        ConditionMode::None
                    };
                }
                "h" => {
                    if flag(v) {
                        // The start combo of the heavy attack is not in the link (`I:feat` §8): the site's default.
                        doc.scenario.toggles.heavy = Some(Heavy::default());
                        self.default_applied(
                            "o.h.start_combo",
                            f64::from(Heavy::DEFAULT_START_COMBO),
                        );
                    }
                }
                "md" => doc.scenario.toggles.co_multiplicative = flag(v),
                "w" => doc.scenario.toggles.wp_cc_multiplicative = flag(v),
                "v" => {
                    if is_set(v) {
                        let n = v.get("stucks").and_then(num).unwrap_or(0.0);
                        let n = if n == 0.0 {
                            self.default_applied("o.v.stucks", 10.0);
                            10.0
                        } else {
                            self.clamp("o.v.stucks", n.round(), 1.0, 10.0)
                        };
                        doc.scenario.toggles.external_viral = Some(n as u8);
                    }
                }
                "d" => {
                    if is_set(v) {
                        let raw = v.get("val").cloned().unwrap_or(Value::Null);
                        let pct = num(&raw).unwrap_or(0.0);
                        let f = self.clamp("o.d.val", shift_decimal(pct, -2), 0.0, 0.99);
                        self.converted("o.d.val", &raw, f);
                        doc.scenario.toggles.armor_strip = f;
                    }
                }
                "ms" => {
                    if is_set(v) {
                        let n = v.get("val").and_then(num).unwrap_or(0.0);
                        let n = if n == 0.0 {
                            self.default_applied("o.ms.val", 1.0);
                            1.0
                        } else {
                            self.clamp("o.ms.val", n.round(), 1.0, 50.0)
                        };
                        doc.scenario.toggles.co_status_count = CoStatusCount {
                            mode: CoCountMode::Manual,
                            n: Some(n as u8),
                        };
                    }
                }
                "t" => match num(v) {
                    Some(s) => {
                        let s = self.clamp("o.t", s, 0.0, 10.0);
                        doc.scenario.toggles.strength = s;
                    }
                    None => self.unmapped(&field, v),
                },
                "sc" => {
                    if is_set(v) {
                        let m = v.get("val").and_then(num).unwrap_or(1.5);
                        let m = self.clamp("o.sc.val", m, 1.5, 100.0);
                        doc.scenario.toggles.sniper_combo = Some(m);
                    }
                }
                "ac" => {
                    if is_set(v) {
                        let m = v.get("val").and_then(num).unwrap_or(12.0);
                        let m = self.clamp("o.ac.val", round_half_away(m), 1.0, 12.0);
                        doc.scenario.toggles.ability_combo = Some(m as u8);
                    }
                }
                key if BUFF_KEYS.iter().any(|(b, _)| *b == key) => {} // below, in link order
                _ => self.unmapped(&field, v),
            }
        }
        // Buffs in the order `reCalc` writes them (`BUFF_KEYS`), whatever the object's member order.
        for (key, _) in BUFF_KEYS {
            if let Some(v) = o.get(key)
                && is_set(v)
            {
                self.buff(key, v, doc);
            }
        }
    }

    /// A buff option `o.r`, `o.z`, `o.x`, `o.l`, `o.n`, `o.j` (`{is_set, val %}`) or `o.g` (`{is_set}`): the buff
    /// item whose `inspiration_key` is the link key (T-13 … T-19). The value is final (T-13 … T-17 are not scaled by
    /// Strength, `BuffPick` doc); a value equal to the item's default is omitted (canonical form).
    fn buff(&mut self, key: &str, v: &Value, doc: &mut CalcInput) {
        let link_key = format!("o.{key}");
        let item = self.n.b.items.iter().find(|i| {
            matches!(&i.kind, ItemKind::Buff { inspiration_key: Some(k), .. } if **k == *link_key)
        });
        let Some(item) = item else {
            self.unmapped(&link_key, v);
            return;
        };
        self.used.push(item.key);
        let mut pick = BuffPick {
            buff: item.key,
            params: BTreeMap::new(),
            caster: None,
        };
        let has_value = BUFF_KEYS
            .iter()
            .find(|(b, _)| *b == key)
            .is_some_and(|(_, has)| *has);
        if has_value {
            let spec = item.params.iter().find(|p| p.key.as_str() == "value");
            let default = spec.and_then(|p| match p.default {
                ParamValue::Num(x) => Some(x),
                _ => None,
            });
            let raw = v.get("val").cloned().unwrap_or(Value::Null);
            let pct = num(&raw).unwrap_or(0.0);
            let value = if pct == 0.0 {
                let d = default.unwrap_or(0.0);
                self.default_applied(&format!("{link_key}.val"), d);
                d
            } else {
                let f = shift_decimal(pct, -2);
                self.converted(&format!("{link_key}.val"), &raw, f);
                f
            };
            if Some(value) != default {
                pick.params
                    .insert(ParamKey::new("value"), ParamValue::Num(value));
            }
        }
        doc.scenario.buffs.push(pick);
    }

    /// `p.*` custom stats (00 §6.3, `I:feat` §9), already in model units in the link (percent fields /100), except
    /// `p.l` (`absolute_status_chance`), which the link keeps in percent points and is divided by 100 here
    /// ([`PERCENT_POINT_STAT`](super::table::PERCENT_POINT_STAT), T25-R11). `0` is the popup's empty value. `p.u` (`abilityCombo`) is the T-11 value (M-18): it is written to
    /// `toggles.ability_combo`, converted as the `ScenarioDoc.custom` doc states (N-8), unless `o.ac` set T-11.
    fn custom(&mut self, p: &Value, o: Option<&Value>, doc: &mut CalcInput) {
        let Some(p) = p.as_object() else {
            self.unmapped("p", p);
            return;
        };
        for (k, v) in p {
            let field = format!("p.{k}");
            let Some((_, stat)) = CUSTOM_KEYS.iter().find(|(lk, _)| *lk == k.as_str()) else {
                self.unmapped(&field, v);
                continue;
            };
            let Some(x) = num(v) else {
                self.unmapped(&field, v);
                continue;
            };
            if x == 0.0 {
                continue;
            }
            if *stat == ABILITY_COMBO_STAT {
                if o.and_then(|o| o.get("ac")).is_some_and(is_set) {
                    // The toggle wins (M-18); the dropped value is reported.
                    self.unmapped(&field, v);
                    continue;
                }
                let r = round_half_away(x);
                let c = r.clamp(1.0, 12.0);
                if c != r {
                    self.value_range("custom.abilityCombo", 1.0, 12.0);
                }
                doc.scenario.toggles.ability_combo = Some(c as u8);
                continue;
            }
            let item = self.n.b.items.iter().find(|i| {
                matches!(&i.kind, ItemKind::CustomStat { inspiration_key }
                    if **inspiration_key == **stat || **inspiration_key == *field)
            });
            // `ScenarioDoc.custom` is keyed by the stat id, so the item's key is not a document key (not in `x`).
            match item {
                Some(_) => {
                    let x = if *stat == super::table::PERCENT_POINT_STAT {
                        // Percent points → fraction (T25-R11): `p.l = 50` is +0.50.
                        let f = shift_decimal(x, -2);
                        self.converted(&field, v, f);
                        f
                    } else {
                        x
                    };
                    doc.scenario.custom.insert((*stat).into(), x);
                }
                None => self.unmapped(&field, v),
            }
        }
    }
}

/// `0` (and `null`, `""`) is an empty slot (L9707).
fn is_empty_slot(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(s) => s.is_empty() || s == "0",
        Value::Bool(b) => !b,
        _ => false,
    }
}

/// `round` half away from zero (N-8).
fn round_half_away(x: f64) -> f64 {
    x.round()
}

/// The progenitor elements of the site's dropdown in its spelling (`.pElement` `data-type`, min.pretty.js@7bb6
/// L7954-7985): the seven of 00 §6.1 T-24 and 09 E-9.70 V2 (IMP, HEA, COL, ELE, TOX, MAG, RAD).
const PROGENITOR_ELEMENTS: [(&str, DamageType); 7] = [
    ("toxin", DamageType::TOX),
    ("cold", DamageType::COL),
    ("heat", DamageType::HEA),
    ("magnetic", DamageType::MAG),
    ("electricity", DamageType::ELE),
    ("radiation", DamageType::RAD),
    ("impact", DamageType::IMP),
];

/// The progenitor element of a link `j` (case-insensitive); `None` for any other damage type.
pub fn element_of(s: &str) -> Option<DamageType> {
    let s = s.to_ascii_lowercase();
    PROGENITOR_ELEMENTS
        .iter()
        .find(|(n, _)| *n == s)
        .map(|(_, t)| *t)
}

/// A progenitor element in the site's spelling (inverse of [`element_of`]); `None` for a type T-24 does not offer.
pub fn element_name(t: DamageType) -> Option<&'static str> {
    PROGENITOR_ELEMENTS
        .iter()
        .find(|(_, d)| *d == t)
        .map(|(n, _)| *n)
}

/// The coefficient column of a riven class (04 §8.3; 09 E-9.50: Kitgun → Pistol, Zaw → Melee, Companion → the column
/// of the weapon class, here melee for melee weapons and rifle otherwise).
pub fn column_of(class: RivenClass, weapon: &Weapon) -> RivenColumn {
    match class {
        RivenClass::Rifle => RivenColumn::Rifle,
        RivenClass::Shotgun => RivenColumn::Shotgun,
        RivenClass::Pistol | RivenClass::Kitgun => RivenColumn::Pistol,
        RivenClass::Melee | RivenClass::Zaw => RivenColumn::Melee,
        RivenClass::Archgun => RivenColumn::Archgun,
        RivenClass::Companion if weapon.melee.is_some() => RivenColumn::Melee,
        RivenClass::Companion => RivenColumn::Rifle,
    }
}
