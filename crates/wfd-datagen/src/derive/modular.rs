//! Modular parts (pipeline.md §5.3 "Modular parts"; 06 E-6.30, 07 E-7.42): kitgun chambers, grips and loaders, zaw
//! strikes, grips and links from `Module:Modular/data`, assembled at run time by `wfd-engine::assemble`. The module
//! carries no `InternalName` for parts: a part takes the Public Export uniqueName of the one modular part record of
//! that name (kitgun handles, clips, zaw handles, tips and links in `ExportWeapons`; a name join, reported, because the
//! wiki gives no other key), else the synthetic `wfd:modular/<group>/<slug>` (domain-model.md §2).

use super::names::{self, slugify};
use crate::Report;
use crate::wiki::{KitgunParts, WikiModular};
use std::collections::BTreeMap;
use wfd_model::message::DataKey;
use wfd_model::{
    ChamberGrip, DamageVec, KitgunChamber, MeleeClass, ModularPart, ModularPartKind, ModularTables,
    NameKey, StableKey, UniqueName, WeaponId, WeaponSlot, ZawHand, ZawMulti, ZawStrike,
};

fn damage(map: &BTreeMap<Box<str>, f64>) -> DamageVec {
    let mut d = [0.0; wfd_model::N_DT];
    for (k, v) in map {
        if let Some(t) = names::damage_type(k) {
            d[t.index()] += *v;
        }
    }
    d
}

/// Modular-part uniqueNames from the Public Export by name: name → uniqueNames of the PE weapon records under the
/// modular part paths.
pub fn pe_part_names(pe: &[crate::pe::PeWeapon]) -> BTreeMap<String, Vec<UniqueName>> {
    let mut out: BTreeMap<String, Vec<UniqueName>> = BTreeMap::new();
    for w in pe {
        let u = &*w.unique_name;
        let part = [
            "/Handle",
            "/Handles/",
            "/Clip",
            "/Clips/",
            "/Tip/",
            "/Tips/",
            "/Link/",
            "/Links/",
            "/Balance",
        ]
        .iter()
        .any(|p| u.contains(p));
        if part && !u.contains("PvPVariant") {
            out.entry(w.name.to_string())
                .or_default()
                .push(UniqueName::from(u));
        }
    }
    out
}

struct Namer<'a> {
    pe: &'a BTreeMap<String, Vec<UniqueName>>,
    names: Vec<(NameKey, Box<str>)>,
}

impl Namer<'_> {
    fn name(
        &mut self,
        group: &str,
        name: &str,
        path_hint: &str,
        report: &mut Report,
    ) -> UniqueName {
        let hit = self.pe.get(name).and_then(|v| {
            let filtered: Vec<&UniqueName> = v
                .iter()
                .filter(|u| u.as_str().contains(path_hint))
                .collect();
            if filtered.len() == 1 {
                Some(filtered[0].clone())
            } else if v.len() == 1 {
                Some(v[0].clone())
            } else {
                None
            }
        });
        let un = hit.unwrap_or_else(|| {
            report.warnings.push(
                DataKey::Correction
                    .message()
                    .arg("what", format!("modular part {group} {name}"))
                    .arg(
                        "detail",
                        "no unique Public Export record of that name: synthetic uniqueName",
                    ),
            );
            UniqueName::from(format!("wfd:modular/{group}/{}", slugify(name)).as_str())
        });
        self.names.push((NameKey::new(un.as_str()), name.into()));
        un
    }
}

/// The modular tables; `chamber_weapons` maps a chamber's (slot, name) to its weapon record, `textures` gives images.
pub fn derive_modular(
    m: &WikiModular,
    pe_parts: &BTreeMap<String, Vec<UniqueName>>,
    chamber_weapons: &BTreeMap<(WeaponSlot, String), (WeaponId, UniqueName)>,
    strike_weapons: &BTreeMap<String, UniqueName>,
    textures: &BTreeMap<UniqueName, Box<str>>,
    report: &mut Report,
) -> (ModularTables, Vec<(NameKey, Box<str>)>) {
    let mut namer = Namer {
        pe: pe_parts,
        names: Vec::new(),
    };
    let mut t = ModularTables::default();
    // Grips (per slot) and loaders (shared, deduplicated by uniqueName).
    let mut grip_index: BTreeMap<(WeaponSlot, String), u16> = BTreeMap::new();
    let kits: [(WeaponSlot, &KitgunParts, &str); 2] = [
        (WeaponSlot::Primary, &m.kitgun_primary, "kitgun_primary"),
        (
            WeaponSlot::Secondary,
            &m.kitgun_secondary,
            "kitgun_secondary",
        ),
    ];
    for (slot, k, group) in kits {
        for (key, g) in &k.grip {
            let name = g.name.as_deref().unwrap_or(key);
            let un = namer.name(&format!("{group}/grip"), name, "Handle", report);
            grip_index.insert((slot, key.to_string()), t.grips.len() as u16);
            t.grips.push(ModularPart {
                key: StableKey(0),
                image: textures.get(&un).cloned(),
                name: NameKey::new(un.as_str()),
                unique_name: un,
                kind: ModularPartKind::KitgunGrip,
                slot: Some(slot),
                hand: None,
                damage: 0.0,
                speed: 0.0,
                cc: 0.0,
                cd: 0.0,
                sc: 0.0,
                reload: None,
                magazine_tier: None,
            });
        }
    }
    for (_, k, group) in kits {
        for (key, l) in &k.loader {
            let name = l.name.as_deref().unwrap_or(key);
            let un = namer.name(&format!("{group}/loader"), name, "Clip", report);
            if t.loaders.iter().any(|x| x.unique_name == un) {
                namer.names.pop();
                continue;
            }
            t.loaders.push(ModularPart {
                key: StableKey(0),
                image: textures.get(&un).cloned(),
                name: NameKey::new(un.as_str()),
                unique_name: un,
                kind: ModularPartKind::KitgunLoader,
                slot: None,
                hand: None,
                damage: 0.0,
                speed: 0.0,
                cc: l.crit_chance.unwrap_or(0.0),
                cd: l.crit_multiplier.unwrap_or(0.0),
                sc: l.status_chance.unwrap_or(0.0),
                reload: l.reload,
                magazine_tier: l.magazine.clone(),
            });
        }
    }
    for (slot, k, _) in kits {
        for (key, c) in &k.chamber {
            let name = c.name.as_deref().unwrap_or(key);
            let Some((wid, un)) = chamber_weapons.get(&(slot, name.to_owned())) else {
                report.warning(
                    DataKey::CheckReferences
                        .message()
                        .arg("file", "Module:Modular/data")
                        .arg(
                            "id",
                            format!("kitgun chamber {name} ({slot:?}) has no weapon record"),
                        ),
                );
                continue;
            };
            let mut by_grip = Vec::new();
            for (gk, dmg) in &c.damage {
                let Some(gi) = grip_index.get(&(slot, gk.to_string())) else {
                    continue;
                };
                by_grip.push(ChamberGrip {
                    grip: *gi,
                    damage: damage(dmg),
                    fire_rate: c.fire_rate.get(gk).copied().unwrap_or(0.0),
                    charge_time: c.charge_time.get(gk).copied(),
                    range: c.range.as_ref().and_then(|r| match r {
                        serde_json::Value::Number(n) => n.as_f64(),
                        serde_json::Value::Object(o) => o.get(&**gk).and_then(|v| v.as_f64()),
                        _ => None,
                    }),
                });
            }
            t.chambers.push(KitgunChamber {
                key: StableKey(0),
                unique_name: un.clone(),
                name: NameKey::new(un.as_str()),
                slot,
                weapon: *wid,
                by_grip,
                magazine_by_tier: c.magazine.clone(),
                cc: c.crit_chance.unwrap_or(0.0),
                cd: c.crit_multiplier.unwrap_or(0.0),
                sc: c.status_chance.unwrap_or(0.0),
            });
        }
    }
    let class = |s: Option<&Box<str>>| {
        s.and_then(|c| MeleeClass::from_wiki(c))
            .unwrap_or(MeleeClass::Sword)
    };
    for (key, s) in &m.zaw.strike {
        let name = s.name.as_deref().unwrap_or(key);
        let Some(un) = strike_weapons.get(name).cloned() else {
            report.warning(
                DataKey::CheckReferences
                    .message()
                    .arg("file", "Module:Modular/data")
                    .arg("id", format!("zaw strike {name} has no weapon record")),
            );
            continue;
        };
        let multi = |h: &str| {
            let x = s.multi.get(h);
            let g = |k: &str| x.and_then(|x| x.get(k)).copied().unwrap_or(1.0);
            ZawMulti {
                base: g("Base"),
                leap: g("Leap"),
                slide: g("Slide"),
                wall: g("Wall"),
            }
        };
        t.strikes.push(ZawStrike {
            key: StableKey(0),
            image: textures.get(&un).cloned(),
            name: NameKey::new(un.as_str()),
            unique_name: un,
            damage: damage(&s.damage),
            class: [
                class(s.kind.get("OneHanded")),
                class(s.kind.get("TwoHanded")),
            ],
            multi: [multi("OneHanded"), multi("TwoHanded")],
            cc: s.crit_chance.unwrap_or(0.0),
            cd: s.crit_multiplier.unwrap_or(0.0),
            sc: s.status_chance.unwrap_or(0.0),
            speed: s.speed.unwrap_or(0.0),
            plague_split: name.starts_with("Plague "),
        });
    }
    for (key, g) in &m.zaw.grip {
        let name = g.name.as_deref().unwrap_or(key);
        let un = namer.name("zaw/grip", name, "Handle", report);
        t.grips.push(ModularPart {
            key: StableKey(0),
            image: textures.get(&un).cloned(),
            name: NameKey::new(un.as_str()),
            unique_name: un,
            kind: ModularPartKind::ZawGrip,
            slot: Some(WeaponSlot::Melee),
            hand: match g.kind.as_deref() {
                Some("TwoHanded") => Some(ZawHand::TwoHanded),
                Some("OneHanded") => Some(ZawHand::OneHanded),
                _ => None,
            },
            damage: g.damage.unwrap_or(0.0),
            speed: g.speed.unwrap_or(0.0),
            cc: 0.0,
            cd: 0.0,
            sc: 0.0,
            reload: None,
            magazine_tier: None,
        });
    }
    for (key, l) in &m.zaw.link {
        let name = l.name.as_deref().unwrap_or(key);
        let un = namer.name("zaw/link", name, "Balance", report);
        t.links.push(ModularPart {
            key: StableKey(0),
            image: textures.get(&un).cloned(),
            name: NameKey::new(un.as_str()),
            unique_name: un,
            kind: ModularPartKind::ZawLink,
            slot: Some(WeaponSlot::Melee),
            hand: None,
            damage: l.damage.unwrap_or(0.0),
            speed: l.speed.unwrap_or(0.0),
            cc: l.crit_chance.unwrap_or(0.0),
            cd: 0.0,
            sc: l.status_chance.unwrap_or(0.0),
            reload: None,
            magazine_tier: None,
        });
    }
    (t, namer.names)
}
