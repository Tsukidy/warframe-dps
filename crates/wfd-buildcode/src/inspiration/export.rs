//! Document → link object (the inverse of `import.rs`, for the oracle harness T36). The object is written in the
//! member order of `reCalc` (min.pretty.js@7bb6 L9676-9770): `w e l sp ex [j jv] [z] [k] m o p r`, every `m` slot
//! `0` … `29` (0 = empty), every `o` option and every `p` key, as the site writes them. Whatever the link cannot
//! carry is [`CodeError::ExportUnsupported`] naming the document field; a key the bundle does not have is
//! [`CodeError::Invalid`] with `doc.key_unknown`.

use super::aliases::Aliases;
use super::names::Names;
use super::table::{BUFF_KEYS, CUSTOM_KEYS, RIVEN_LINK, riven_value_to_link, shift_decimal};
use crate::error::CodeError;
use serde_json::{Value, json};
use wfd_model::message::{DocKey, Message};
use wfd_model::{
    Bundle, CalcInput, CoCountMode, ConditionMode, EnemySetup, EvalSettings, Heavy, HitLocation,
    Item, ItemKind, ParamValue, Profile, Riven, SlotContent, SlotId, StableKey, Toggles,
    WarframeDoc, WeaponItemDoc,
};

/// An ordered JSON object (the site's member order).
enum J {
    Obj(Vec<(String, J)>),
    V(Value),
}

fn write(j: &J, out: &mut String) {
    match j {
        J::V(v) => out.push_str(&v.to_string()),
        J::Obj(members) => {
            out.push('{');
            for (i, (k, v)) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String(k.clone()).to_string());
                out.push(':');
                write(v, out);
            }
            out.push('}');
        }
    }
}

fn unsupported(feature: impl Into<Box<str>>) -> CodeError {
    CodeError::ExportUnsupported {
        feature: feature.into(),
    }
}

fn unknown(what: &str, k: StableKey) -> CodeError {
    CodeError::Invalid(vec![
        Message::new(DocKey::KeyUnknown)
            .arg("what", what)
            .arg("key", k.0),
    ])
}

/// The link object of a document, as JSON text.
pub fn export_object(input: &CalcInput, b: &Bundle) -> Result<String, CodeError> {
    let n = Names::new(b, Aliases::embedded());
    let ex = Exporter { n: &n, input };
    let j = ex.run()?;
    let mut out = String::new();
    write(&j, &mut out);
    Ok(out)
}

struct Exporter<'n, 'a> {
    n: &'n Names<'a>,
    input: &'n CalcInput,
}

impl<'a> Exporter<'_, 'a> {
    /// The uniqueName a document key stands for: its `x` entry, else the bundle's key table.
    fn un(&self, k: StableKey) -> Option<&str> {
        match self.input.x.get(&k) {
            Some(u) => Some(u.as_str()),
            None => self.n.unique_name(k),
        }
    }

    fn item(&self, k: StableKey) -> Result<&'a Item, CodeError> {
        let un = self.un(k).ok_or_else(|| unknown("item", k))?;
        self.n
            .b
            .items
            .iter()
            .find(|i| i.unique_name.as_str() == un)
            .ok_or_else(|| unknown("item", k))
    }

    fn run(&self) -> Result<J, CodeError> {
        let doc = self.input;
        let b = &doc.build;
        let s = &doc.scenario;
        let wun = self
            .un(b.weapon)
            .ok_or_else(|| unknown("weapon", b.weapon))?;
        let weapon = self
            .n
            .b
            .weapons
            .iter()
            .find(|w| w.unique_name.as_str() == wun)
            .ok_or_else(|| unknown("weapon", b.weapon))?;
        let eun = self
            .un(s.enemy.enemy)
            .ok_or_else(|| unknown("enemy", s.enemy.enemy))?;
        let enemy = self
            .n
            .b
            .enemies
            .iter()
            .find(|e| e.unique_name.as_str() == eun)
            .ok_or_else(|| unknown("enemy", s.enemy.enemy))?;

        // ---- what the link has no field for ----
        let wi = &b.weapon_item;
        if wi.rank.is_some_and(|r| r != weapon.max_rank) {
            return Err(unsupported("build.weapon_item.rank"));
        }
        let wi_rest = WeaponItemDoc {
            rank: None,
            genesis_installed: None,
            ..wi.clone()
        };
        if !wi_rest.is_default() {
            return Err(unsupported("build.weapon_item"));
        }
        // The site always lists the Incarnon-form attack (09 §2.1): an Incarnon weapon without its Genesis is not
        // expressible.
        if weapon.incarnon.is_some() && wi.genesis_installed == Some(false) {
            return Err(unsupported("build.weapon_item.genesis_installed"));
        }
        if b.stance_combo.is_some() {
            return Err(unsupported("build.stance_combo"));
        }
        if b.warframe != WarframeDoc::default() {
            return Err(unsupported("build.warframe"));
        }
        if !b.companion_set_mods.is_empty() || !b.companion_kind.is_none() {
            return Err(unsupported("build.companion_set_mods"));
        }
        let e = &s.enemy;
        let plain = EnemySetup {
            enemy: e.enemy,
            level: e.level,
            steel_path: e.steel_path,
            eximus: e.eximus,
            ..EnemySetup::new(e.enemy, e.level)
        };
        if *e != plain {
            return Err(unsupported("scenario.enemy"));
        }
        // The level box takes 1 ..= 9999 (`#setEnemyLvl`, `I:feat` §7); the import clamps to it.
        if !(1..=9999).contains(&e.level) {
            return Err(unsupported("scenario.enemy.level"));
        }
        if !s.conditions.overrides.is_empty() || s.conditions.mode == ConditionMode::Simulated {
            return Err(unsupported("scenario.conditions"));
        }
        // `eval` and `profile` are evaluation settings, not link content: the site's queue settings are not in the link
        // either (`I:feat` §15), and the oracle harness sets them on its side.
        let _: (&EvalSettings, &Profile) = (&s.eval, &s.profile);
        self.check_toggles(&s.toggles)?;

        let mut top: Vec<(String, J)> = Vec::new();
        let wname = self
            .n
            .link_name(&self.n.aliases.weapons, wun, None, &weapon.name)
            .ok_or_else(|| unsupported("build.weapon"))?;
        let ename = self
            .n
            .link_name(&self.n.aliases.enemies, eun, None, &enemy.name)
            .ok_or_else(|| unsupported("scenario.enemy.enemy"))?;
        top.push(("w".into(), J::V(json!(wname))));
        top.push(("e".into(), J::V(json!(ename))));
        top.push(("l".into(), J::V(json!(e.level.to_string()))));
        top.push(("sp".into(), J::V(json!(u8::from(e.steel_path)))));
        top.push(("ex".into(), J::V(json!(u8::from(e.eximus)))));
        if let Some(p) = &b.variant.progenitor {
            // Seven elements and 0.25 ..= 0.60 (00 §6.1 T-24; the import maps anything else elsewhere).
            let j = super::import::element_name(p.element)
                .filter(|_| (250..=600).contains(&p.v10))
                .ok_or_else(|| unsupported("build.variant.progenitor"))?;
            top.push(("j".into(), J::V(json!(j))));
            top.push(("jv".into(), J::V(json!(f64::from(p.v10) / 1000.0))));
        }
        if let Some(z) = &b.variant.zaw {
            top.push((
                "z".into(),
                J::Obj(vec![
                    (
                        "l".into(),
                        J::V(json!(self.part_name(z.link, "build.variant.zaw")?)),
                    ),
                    (
                        "g".into(),
                        J::V(json!(self.part_name(z.grip, "build.variant.zaw")?)),
                    ),
                ]),
            ));
        }
        if let Some(k) = &b.variant.kitgun {
            top.push((
                "k".into(),
                J::Obj(vec![
                    (
                        "l".into(),
                        J::V(json!(self.part_name(k.loader, "build.variant.kitgun")?)),
                    ),
                    (
                        "g".into(),
                        J::V(json!(self.part_name(k.grip, "build.variant.kitgun")?)),
                    ),
                ]),
            ));
        }

        // ---- m and r ----
        let mut m: Vec<Value> = vec![json!(0); 30];
        let mut rows: Vec<(String, J)> = Vec::new();
        let archgun = weapon.slot == wfd_model::WeaponSlot::ArchGun;
        if weapon.incarnon.is_some() && wi.genesis_installed != Some(false) {
            m[18] = json!({ "mId": 18, "pId": 0 });
        }
        for entry in &b.slots {
            let field = format!("build.slots.{}", entry.slot);
            let pos: usize = match entry.slot {
                SlotId::Gen(i) => usize::from(i),
                SlotId::Exilus => 8,
                SlotId::Stance => 9,
                SlotId::Arcane(0) if archgun => 28,
                SlotId::Arcane(0) => 10,
                SlotId::Arcane(1) if archgun => 29,
                SlotId::FArcane(i) => 11 + usize::from(i),
                SlotId::FGen(i) if i < 4 => 13 + usize::from(i),
                SlotId::Aura(0) => 17,
                SlotId::Inc(t) => 17 + usize::from(t),
                SlotId::Shard(i) => 23 + usize::from(i),
                _ => return Err(unsupported(field)),
            };
            if m[pos] != json!(0) && pos != 18 {
                return Err(unsupported(field));
            }
            m[pos] = match &entry.content {
                SlotContent::Item { item, rank, params } => {
                    let it = self.item(*item)?;
                    if rank.is_some_and(|r| r != it.max_rank) {
                        return Err(unsupported(format!("{field}.rank")));
                    }
                    if !params.is_empty() {
                        return Err(unsupported(format!("{field}.params")));
                    }
                    let name = self
                        .n
                        .link_name(
                            &self.n.aliases.items,
                            it.unique_name.as_str(),
                            it.inspiration_name.as_deref(),
                            &it.name,
                        )
                        .ok_or_else(|| unsupported(field.clone()))?;
                    json!(name)
                }
                SlotContent::Riven(r) if matches!(entry.slot, SlotId::Gen(_)) => {
                    if !rows.is_empty() {
                        return Err(unsupported(field));
                    }
                    rows = self.riven_rows(r, &field)?;
                    json!("Riven")
                }
                SlotContent::Perk { index } if matches!(entry.slot, SlotId::Inc(_)) => {
                    let SlotId::Inc(t) = entry.slot else {
                        unreachable!()
                    };
                    let slot = 17 + t;
                    let p_id = self
                        .n
                        .aliases
                        .p_id(weapon.unique_name.as_str(), slot, *index);
                    json!({ "mId": slot, "pId": p_id })
                }
                SlotContent::Shard { item, tauforged }
                    if matches!(entry.slot, SlotId::Shard(_)) =>
                {
                    let it = self.item(*item)?;
                    let name = self
                        .n
                        .shard_name(it, *tauforged)
                        .ok_or_else(|| unsupported(field.clone()))?;
                    json!(name)
                }
                _ => return Err(unsupported(field)),
            };
        }
        let m_obj: Vec<(String, J)> = m
            .into_iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), J::V(v)))
            .collect();
        top.push(("m".into(), J::Obj(m_obj)));

        top.push(("o".into(), self.options()?));
        top.push(("p".into(), self.custom()?));
        top.push(("r".into(), J::Obj(rows)));
        Ok(J::Obj(top))
    }

    fn part_name(&self, k: StableKey, field: &str) -> Result<String, CodeError> {
        let un = self.un(k).ok_or_else(|| unknown("part", k))?;
        let (_, p) = self
            .n
            .b
            .stable_keys
            .iter()
            .find(|(_, u)| u.as_str() == un)
            .and_then(|(key, _)| self.n.part_by_key(*key))
            .ok_or_else(|| unknown("part", k))?;
        self.n
            .link_name(&self.n.aliases.parts, un, None, &p.name)
            .ok_or_else(|| unsupported(field.to_owned()))
    }

    fn riven_rows(&self, r: &Riven, field: &str) -> Result<Vec<(String, J)>, CodeError> {
        if r.rank.is_some() || r.polarity.is_some() || r.drain.is_some() || r.family.is_some() {
            return Err(unsupported(format!("{field}.riven")));
        }
        let mut rows = Vec::new();
        for (i, t) in r.traits.iter().enumerate() {
            if t.value == 0.0 {
                // The site writes only rows with a value (L9756); the import skips a 0 row.
                return Err(unsupported(format!("{field}.riven.{}", t.trait_id)));
            }
            let def = self
                .n
                .b
                .rules
                .riven_traits
                .iter()
                .find(|d| d.id == t.trait_id)
                .ok_or_else(|| unsupported(format!("{field}.riven.{}", t.trait_id)))?;
            let key = def
                .inspiration_key
                .as_deref()
                .ok_or_else(|| unsupported(format!("{field}.riven.{}", t.trait_id)))?;
            let (label, addt) = RIVEN_LINK
                .iter()
                .find(|(k, _, _)| *k == key)
                .map_or((key, ""), |(_, l, a)| (*l, *a));
            rows.push((
                (i + 1).to_string(),
                J::Obj(vec![
                    ("t".into(), J::V(json!(label))),
                    ("p".into(), J::V(json!(key))),
                    ("a".into(), J::V(json!(addt))),
                    ("v".into(), J::V(json!(riven_value_to_link(def, t.value)))),
                ]),
            ));
        }
        Ok(rows)
    }

    /// Every toggle the link has no field for must have its default.
    fn check_toggles(&self, t: &Toggles) -> Result<(), CodeError> {
        let mut rest = t.clone();
        // The mapped fields (o.*): reset them to their defaults after checking the forms the link can carry.
        match &t.hit_location {
            HitLocation::Body | HitLocation::Head => {}
            _ => return Err(unsupported("scenario.toggles.hit_location")),
        }
        if t.stealth.as_ref().is_some_and(|s| s.rank.is_some()) {
            return Err(unsupported("scenario.toggles.stealth"));
        }
        if t.heavy.as_ref().is_some_and(|h| *h != Heavy::default()) {
            return Err(unsupported("scenario.toggles.heavy"));
        }
        let cs = &t.co_status_count;
        if cs.mode == CoCountMode::WeaponTypes
            || (cs.mode == CoCountMode::Expected && cs.n.is_some())
            || (cs.mode == CoCountMode::Manual && !cs.n.is_some_and(|n| (1..=50).contains(&n)))
        {
            return Err(unsupported("scenario.toggles.co_status_count"));
        }
        // Values the import would read back as something else: `o.v.stucks` 0 is the site's untouched input (→ 10),
        // and every option value outside the range the import clamps to (CONTRACTS.md T10).
        if t.external_viral.is_some_and(|n| !(1..=10).contains(&n)) {
            return Err(unsupported("scenario.toggles.external_viral"));
        }
        if !(0.0..=0.99).contains(&t.armor_strip) {
            return Err(unsupported("scenario.toggles.armor_strip"));
        }
        if !(0.0..=10.0).contains(&t.strength) {
            return Err(unsupported("scenario.toggles.strength"));
        }
        if t.sniper_combo.is_some_and(|m| !(1.5..=100.0).contains(&m)) {
            return Err(unsupported("scenario.toggles.sniper_combo"));
        }
        if t.ability_combo.is_some_and(|n| !(1..=12).contains(&n)) {
            return Err(unsupported("scenario.toggles.ability_combo"));
        }
        let d = Toggles::default();
        rest.hit_location = d.hit_location.clone();
        rest.stealth = None;
        rest.heavy = None;
        rest.co_multiplicative = d.co_multiplicative;
        rest.wp_cc_multiplicative = d.wp_cc_multiplicative;
        rest.external_viral = None;
        rest.armor_strip = d.armor_strip;
        rest.co_status_count = d.co_status_count.clone();
        rest.strength = d.strength;
        rest.sniper_combo = None;
        rest.ability_combo = None;
        if rest != d {
            let field = first_difference(&rest, &d);
            return Err(unsupported(format!("scenario.toggles.{field}")));
        }
        Ok(())
    }

    fn options(&self) -> Result<J, CodeError> {
        let s = &self.input.scenario;
        let t = &s.toggles;
        let mut o: Vec<(String, J)> = vec![
            (
                "hs".into(),
                J::V(json!(t.hit_location == HitLocation::Head)),
            ),
            ("s".into(), J::V(json!(t.stealth.is_some()))),
            (
                "m".into(),
                J::V(json!(s.conditions.mode == ConditionMode::AllMax)),
            ),
            ("h".into(), J::V(json!(t.heavy.is_some()))),
            ("md".into(), J::V(json!(t.co_multiplicative))),
            ("w".into(), J::V(json!(t.wp_cc_multiplicative))),
            (
                "v".into(),
                J::V(json!({
                    "is_set": t.external_viral.is_some(),
                    "stucks": t.external_viral.unwrap_or(0),
                })),
            ),
        ];
        // Buffs: one per option key, each an item with that `inspiration_key`.
        let mut buffs: Vec<(&str, f64, bool)> = Vec::new(); // (key, value %, set)
        for pick in &s.buffs {
            let it = self.item(pick.buff)?;
            let ItemKind::Buff {
                inspiration_key: Some(lk),
                default_caster,
                ..
            } = &it.kind
            else {
                return Err(unsupported(format!("scenario.buffs.{}", it.unique_name)));
            };
            let key = lk.strip_prefix("o.").unwrap_or(lk);
            let Some((key, has_value)) = BUFF_KEYS.iter().find(|(k, _)| *k == key).copied() else {
                return Err(unsupported(format!("scenario.buffs.{}", it.unique_name)));
            };
            if buffs.iter().any(|(k, _, _)| *k == key) {
                return Err(unsupported(format!("scenario.buffs.{}", it.unique_name)));
            }
            if pick
                .caster
                .as_ref()
                .is_some_and(|c| *c != default_caster.caster())
            {
                return Err(unsupported(format!(
                    "scenario.buffs.{}.caster",
                    it.unique_name
                )));
            }
            if pick.params.keys().any(|k| k.as_str() != "value") {
                return Err(unsupported(format!(
                    "scenario.buffs.{}.params",
                    it.unique_name
                )));
            }
            let value = if has_value {
                let default = it
                    .params
                    .iter()
                    .find(|p| p.key.as_str() == "value")
                    .and_then(|p| match p.default {
                        ParamValue::Num(x) => Some(x),
                        _ => None,
                    })
                    .unwrap_or(0.0);
                let v = match pick.params.get(&wfd_model::ParamKey::new("value")) {
                    Some(ParamValue::Num(x)) => *x,
                    Some(_) => {
                        return Err(unsupported(format!(
                            "scenario.buffs.{}.params",
                            it.unique_name
                        )));
                    }
                    None => default,
                };
                let pct = shift_decimal(v, 2);
                if pct == 0.0 && default != 0.0 {
                    // `val = 0` is the site's untouched input: the import reads it as the item's default.
                    return Err(unsupported(format!(
                        "scenario.buffs.{}.value",
                        it.unique_name
                    )));
                }
                pct
            } else {
                0.0
            };
            buffs.push((key, value, true));
        }
        let buff = |key: &str| buffs.iter().find(|(k, _, _)| *k == key);
        for key in ["r", "z", "x", "l", "n", "j"] {
            let (val, set) = buff(key).map_or((0.0, false), |(_, v, s)| (*v, *s));
            o.push((key.into(), J::V(json!({ "is_set": set, "val": val }))));
        }
        o.push((
            "d".into(),
            J::V(json!({ "is_set": t.armor_strip != 0.0, "val": shift_decimal(t.armor_strip, 2) })),
        ));
        let ms = t.co_status_count.mode == CoCountMode::Manual;
        o.push((
            "ms".into(),
            J::V(json!({ "is_set": ms, "val": if ms { t.co_status_count.n.unwrap_or(1) } else { 0 } })),
        ));
        o.push(("g".into(), J::V(json!({ "is_set": buff("g").is_some() }))));
        o.push(("t".into(), J::V(json!(t.strength))));
        o.push((
            "sc".into(),
            J::V(
                json!({ "is_set": t.sniper_combo.is_some(), "val": t.sniper_combo.unwrap_or(1.5) }),
            ),
        ));
        o.push((
            "ac".into(),
            J::V(json!({ "is_set": t.ability_combo.is_some(), "val": t.ability_combo.unwrap_or(12) })),
        ));
        Ok(J::Obj(o))
    }

    fn custom(&self) -> Result<J, CodeError> {
        let custom = &self.input.scenario.custom;
        for (k, v) in custom {
            // A stat without a link key; a 0 (the popup's empty value, read back as absent); `abilityCombo`, which
            // the import writes to T-11 (M-18; `GameData::resolve` has already moved it there).
            if !CUSTOM_KEYS.iter().any(|(_, stat)| **stat == **k)
                || *v == 0.0
                || **k == *super::table::ABILITY_COMBO_STAT
            {
                return Err(unsupported(format!("scenario.custom.{k}")));
            }
        }
        let p = CUSTOM_KEYS
            .iter()
            .map(|(lk, stat)| {
                let v = custom.get(*stat).copied().unwrap_or(0.0);
                // `p.l` is in percent points in the link (T25-R11; the inverse of the import).
                let v = if **stat == *super::table::PERCENT_POINT_STAT {
                    shift_decimal(v, 2)
                } else {
                    v
                };
                ((*lk).to_owned(), J::V(json!(v)))
            })
            .collect();
        Ok(J::Obj(p))
    }
}

/// The name of the first `Toggles` field that differs (for the error).
fn first_difference(a: &Toggles, b: &Toggles) -> String {
    let (Ok(Value::Object(a)), Ok(Value::Object(b))) =
        (serde_json::to_value(a), serde_json::to_value(b))
    else {
        return "?".into();
    };
    a.iter()
        .find(|(k, v)| b.get(*k) != Some(v))
        .map_or_else(|| "?".into(), |(k, _)| k.clone())
}
