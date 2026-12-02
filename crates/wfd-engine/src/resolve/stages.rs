//! Stage-registry adapters of T13's stages without a frozen function (engine.md §14, the C-21 rule; R-T09-5):
//! `crit_factor` (02 E-2.8), `faction` (01 E-1.12) and `zaw_assemble` (07 E-7.42). Each reads a JSON object with
//! the conventions of `stage_registry.rs` (an unknown field is `BadInput`) and calls the engine function. Owner: T13.

use serde_json::{Map, Value, json};
use wfd_model::{DamageType, FactionSel, MeleeClass, ModularPart, ModularPartKind, ZawHand};

use crate::resolve::crit::{crit_factor, crit_tiers};
use crate::stage_registry::{R, StageError, bad, bool_or, num, num_or, only, str_field};

fn u8_or(v: &Value, k: &str, d: u8) -> R<u8> {
    match v.get(k) {
        Some(Value::Null) | None => Ok(d),
        Some(x) => x
            .as_u64()
            .and_then(|n| u8::try_from(n).ok())
            .ok_or_else(|| bad(format!("{k}: expected an integer 0-255"))),
    }
}

/// `crit_factor` (02 E-2.8; R-T09-5): `{ cc, p_vig, tier_add, cdm, h, sdb }` → `{ c: { "<k>": c_k }, ec }`, with
/// `c_k = 1 + sdb + k·(h·CDM − 1)` for every tier k from 0 to the highest tier of the instance's distribution (02
/// E-2.7, at least 1) and `ec = E[c] = c_0 + E[k]·(h·CDM − 1)`. Defaults: `p_vig` 0, `tier_add` 0, `h` 1, `sdb` 0.
pub fn stage_crit_factor(v: &Value) -> R<Value> {
    only(
        v,
        "crit_factor",
        &["cc", "p_vig", "tier_add", "cdm", "h", "sdb"],
    )?;
    let d = crit_tiers(
        num(v, "cc")?,
        num_or(v, "p_vig", 0.0)?,
        u8_or(v, "tier_add", 0)?,
    );
    let cdm = num(v, "cdm")?;
    let h = num_or(v, "h", 1.0)?;
    let sdb = num_or(v, "sdb", 0.0)?;
    let top = (0u32..)
        .zip(d.p.iter())
        .filter(|(_, p)| **p > 0.0)
        .map(|(j, _)| d.base + j)
        .max()
        .unwrap_or(d.base)
        .max(1);
    let mut c = Map::new();
    for k in 0..=top {
        c.insert(k.to_string(), json!(crit_factor(k, cdm, h, sdb)));
    }
    Ok(json!({ "c": c, "ec": d.expected_factor(cdm, h, sdb) }))
}

/// `faction` (01 E-1.12): `{ target: "<slug>", bane_of: ["<slug>", …], sources: [ { value, faction: "any" |
/// ["<slug>", …] } ] }` → `{ f }`. `bane_of` is the target's row of `Rules.factions` (01 Tables 4.15-B, 4.15-C;
/// `data/curated/rules/factions.toml`); without it the adapter reads the target's row from the `$ctx` rules (the mini
/// fixture has six factions).
pub fn stage_faction(v: &Value) -> R<Value> {
    only(v, "faction", &["target", "bane_of", "sources"])?;
    let target = str_field(v, "target")?;
    let bane: Vec<String> = match v.get("bane_of") {
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| {
                x.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| bad("bane_of: a list of faction slugs"))
            })
            .collect::<R<_>>()?,
        Some(_) => return Err(bad("bane_of: a list of faction slugs")),
        None => {
            let (rules, _) = crate::stage_registry::ctx_parts(v)?;
            crate::resolve::weapon_mult::bane_of(&rules, target)
                .ok_or_else(|| {
                    StageError::Rejected(format!("no faction {target:?} in the rules").into())
                })?
                .into_iter()
                .map(str::to_owned)
                .collect()
        }
    };
    let list = v
        .get("sources")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("missing list field \"sources\""))?;
    let mut sources = Vec::with_capacity(list.len());
    for s in list {
        only(s, "source", &["value", "faction"])?;
        let sel = match s.get("faction") {
            Some(Value::String(k)) if k == "any" => FactionSel::Any,
            Some(Value::Array(a)) => FactionSel::Of(
                a.iter()
                    .map(|x| {
                        x.as_str()
                            .map(Box::from)
                            .ok_or_else(|| bad("faction: \"any\" or a list of slugs"))
                    })
                    .collect::<R<_>>()?,
            ),
            _ => return Err(bad("faction: \"any\" or a list of slugs")),
        };
        sources.push((num(s, "value")?, sel));
    }
    let refs: Vec<&str> = bane.iter().map(String::as_str).collect();
    Ok(json!({ "f": crate::resolve::weapon_mult::faction_bucket(&refs, &sources) }))
}

/// `zaw_assemble` (07 E-7.42): `{ strike: { damage: { type: value }, multi_base: [one-handed, two-handed],
/// cc, cd, sc, speed, plague_split }, grip: { damage, speed, hand: "one_handed" | "two_handed" }, link: { damage,
/// speed, cc, sc } }` (the `Module:Modular/data` values of the parts) → `{ b_zaw, base: { type: B0_t }, fr_src,
/// fr_w60, cc0, cdm0, sc0, hand }`, where `fr_w60` = 60·FR_w with FR_w the E-7.1 snap of FR_src (zaw tolerance).
pub fn stage_zaw_assemble(v: &Value) -> R<Value> {
    only(v, "zaw_assemble", &["strike", "grip", "link"])?;
    let s = v
        .get("strike")
        .ok_or_else(|| bad("missing field \"strike\""))?;
    let g = v.get("grip").ok_or_else(|| bad("missing field \"grip\""))?;
    let l = v.get("link").ok_or_else(|| bad("missing field \"link\""))?;
    only(
        s,
        "strike",
        &[
            "damage",
            "multi_base",
            "cc",
            "cd",
            "sc",
            "speed",
            "plague_split",
        ],
    )?;
    only(g, "grip", &["damage", "speed", "hand"])?;
    only(l, "link", &["damage", "speed", "cc", "sc"])?;
    let mut damage = [0.0; wfd_model::N_DT];
    let dm = s
        .get("damage")
        .and_then(Value::as_object)
        .ok_or_else(|| bad("strike.damage: an object { type: value }"))?;
    for (t, x) in dm {
        let ty: DamageType = t
            .parse()
            .map_err(|_| bad(format!("strike.damage: unknown type {t}")))?;
        damage[ty.index()] = crate::stage_registry::as_num(x, t)?;
    }
    let mb = s
        .get("multi_base")
        .and_then(Value::as_array)
        .filter(|a| a.len() == 2)
        .ok_or_else(|| bad("strike.multi_base: [one-handed, two-handed]"))?;
    let multi = |i: usize| -> R<wfd_model::ZawMulti> {
        Ok(wfd_model::ZawMulti {
            base: crate::stage_registry::as_num(&mb[i], "multi_base")?,
            leap: crate::spec_constants::ZAW_LEAP,
            slide: 1.0,
            wall: 1.0,
        })
    };
    let strike = wfd_model::ZawStrike {
        key: Default::default(),
        unique_name: Default::default(),
        name: Default::default(),
        damage,
        class: [MeleeClass::Dagger, MeleeClass::Dagger],
        multi: [multi(0)?, multi(1)?],
        cc: num_or(s, "cc", 0.0)?,
        cd: num_or(s, "cd", 0.0)?,
        sc: num_or(s, "sc", 0.0)?,
        speed: num_or(s, "speed", 0.0)?,
        plague_split: bool_or(s, "plague_split", false)?,
        image: None,
    };
    let hand = match g
        .get("hand")
        .and_then(Value::as_str)
        .unwrap_or("one_handed")
    {
        "one_handed" => ZawHand::OneHanded,
        "two_handed" => ZawHand::TwoHanded,
        h => return Err(bad(format!("grip.hand: unknown {h:?}"))),
    };
    let part = |p: &Value, kind: ModularPartKind, hand: Option<ZawHand>| -> R<ModularPart> {
        Ok(ModularPart {
            key: Default::default(),
            unique_name: Default::default(),
            name: Default::default(),
            kind,
            slot: None,
            hand,
            damage: num_or(p, "damage", 0.0)?,
            speed: num_or(p, "speed", 0.0)?,
            cc: num_or(p, "cc", 0.0)?,
            cd: 0.0,
            sc: num_or(p, "sc", 0.0)?,
            reload: None,
            magazine_tier: None,
            image: None,
        })
    };
    let grip = part(g, ModularPartKind::ZawGrip, Some(hand))?;
    let link = part(l, ModularPartKind::ZawLink, None)?;
    let z = crate::assemble::zaw_assemble(&strike, &grip, &link);
    let fr_w =
        crate::resolve::melee::snap_base_speed(z.fr_src, crate::spec_constants::MELEE_FR_TOL_WIKI);
    let mut base = Map::new();
    for t in DamageType::ALL {
        let x = z.base[t.index()];
        if x != 0.0 {
            base.insert(t.name().to_owned(), json!(x));
        }
    }
    Ok(json!({
        "b_zaw": z.b_zaw,
        "base": base,
        "fr_src": z.fr_src,
        "fr_w60": fr_w * crate::spec_constants::MELEE_FR_GRID,
        "cc0": z.cc0,
        "cdm0": z.cdm0,
        "sc0": z.sc0,
        "hand": match z.hand {
            ZawHand::OneHanded => "one_handed",
            ZawHand::TwoHanded => "two_handed",
        },
    }))
}
