//! Weapons (pipeline.md §5.3): slot and class, compatibility categories and tags (09 §3.1-3.2), traits, riven class
//! and family (09 E-9.50, E-9.51), magazine and reload (06 §5.5-5.7), attacks with keys, roles, parents (06 E-6.23),
//! triggers (06 §4.2), firing data (06 §4-§9), the hand tables of `overrides/weapons/` and `overrides/attacks/`
//! (06 §4.3, 02 §4.10), zoom levels and their gates (06 §9.1, N-1), the exalted Strength model (01 E-1.1, N-1).
//! Melee data, heavies and CO are added by the callers ([`super::melee`], [`super::co`]).

use super::names::{self, slugify};
use super::overrides::Overrides;
use crate::{JoinedWeapon, Report};
use std::collections::{BTreeMap, BTreeSet};
use wfd_model::curated::{AttackOverrideFile, AttackRoleRule, CategoriesFile, WeaponOverrideFile};
use wfd_model::message::DataKey;
use wfd_model::{
    Attack, AttackGroup, AttackIdx, AttackKey, AttackRoles, Battery, Burst, CategorySet, CoSpec,
    DamageVec, DisplayValue, Falloff, FireSpec, HeadshotRule, Held, Lingering, MagazineSpec,
    NameKey, Polarity, Provenance, ReloadSpec, RivenClass, ShotType, SniperComboSpec, SourceRef,
    TagId, Trigger, UniqueName, Weapon, WeaponClass, WeaponDisplay, WeaponId, WeaponSlot,
    WeaponTraits, ZoomLevel,
};

/// The bundle weapon file (pipeline.md §8.1) and slot of a wiki weapon; `None` = outside the tool's scope (amps,
/// beast claws, gear, emplacements, vehicles, Railjack: overview §1.3), reported by the caller.
pub fn placement(jw: &JoinedWeapon) -> Option<(WeaponSlot, &'static str)> {
    placement_of(&jw.wiki, &jw.module)
}

/// [`placement`] from the wiki record and its module.
pub fn placement_of(
    wiki: &crate::wiki::WikiWeapon,
    module: &str,
) -> Option<(WeaponSlot, &'static str)> {
    let slot = wiki.slot.as_deref()?;
    let class = wiki.class.as_deref().unwrap_or("");
    let modular = module.ends_with("/modular");
    if class == "Exalted Weapon" {
        return Some((WeaponSlot::Exalted, "exalted"));
    }
    match slot {
        "Primary" if modular => Some((WeaponSlot::Primary, "modular")),
        "Secondary" if modular => Some((WeaponSlot::Secondary, "modular")),
        "Melee" if modular || class.starts_with("Zaw ") => Some((WeaponSlot::Melee, "modular")),
        "Primary" if class == "Unique" => None,
        "Primary" => Some((WeaponSlot::Primary, "primary")),
        "Secondary" => Some((WeaponSlot::Secondary, "secondary")),
        "Melee" => Some((WeaponSlot::Melee, "melee")),
        "Archgun" | "Archgun (Atmosphere)" => Some((WeaponSlot::ArchGun, "archgun")),
        "Archmelee" => Some((WeaponSlot::ArchMelee, "archmelee")),
        "Robotic" | "Hound" => Some((WeaponSlot::Companion, "companion")),
        _ => None,
    }
}

/// The weapon class (09 §3.1, domain-model.md §3).
fn weapon_class(jw: &JoinedWeapon, slot: WeaponSlot) -> WeaponClass {
    let class = jw.wiki.class.as_deref().unwrap_or("");
    let wslot = jw.wiki.slot.as_deref().unwrap_or("");
    if class == "Exalted Weapon" {
        return if matches!(wslot, "Melee" | "Archmelee") {
            WeaponClass::ExaltedMelee
        } else {
            WeaponClass::ExaltedRanged
        };
    }
    match slot {
        WeaponSlot::ArchGun => return WeaponClass::ArchGun,
        WeaponSlot::ArchMelee => return WeaponClass::ArchMelee,
        WeaponSlot::Companion => return WeaponClass::CompanionWeapon,
        WeaponSlot::Melee => return WeaponClass::Melee,
        _ => {}
    }
    match class {
        "Rifle" => WeaponClass::Rifle,
        "Shotgun" => WeaponClass::Shotgun,
        "Sniper Rifle" => WeaponClass::Sniper,
        "Bow" => WeaponClass::Bow,
        "Crossbow" => WeaponClass::Crossbow,
        "Launcher" => WeaponClass::Launcher,
        "Speargun" => WeaponClass::Speargun,
        "Pistol" => WeaponClass::Pistol,
        "Dual Pistols" => WeaponClass::DualPistols,
        "Thrown" => WeaponClass::Thrown,
        "Shotgun Sidearm" => WeaponClass::ShotgunSidearm,
        "Dual Shotguns" => WeaponClass::DualShotguns,
        "Tome" => WeaponClass::Tome,
        _ if slot == WeaponSlot::Secondary => WeaponClass::Pistol,
        _ => WeaponClass::Rifle,
    }
}

/// The shared tables a weapon derivation reads.
pub struct WeaponCtx<'a> {
    pub cats: &'a CategoriesFile,
    /// Category name → bit.
    pub cat_bits: BTreeMap<String, u8>,
    /// Tag name → id (`Rules.tags`).
    pub tags: &'a BTreeMap<String, TagId>,
    /// `rules/attack_roles.toml` with compiled patterns.
    pub role_rules: Vec<(regex::Regex, &'a AttackRoleRule)>,
    pub weapon_ov: BTreeMap<UniqueName, &'a WeaponOverrideFile>,
    pub attack_ov: BTreeMap<UniqueName, &'a AttackOverrideFile>,
}

impl<'a> WeaponCtx<'a> {
    /// Builds the context; a bad attack-role pattern is an error in `report`.
    pub fn new(
        cats: &'a CategoriesFile,
        tags: &'a BTreeMap<String, TagId>,
        roles: &'a [AttackRoleRule],
        ov: &'a Overrides,
        report: &mut Report,
    ) -> WeaponCtx<'a> {
        let cat_bits = cats
            .category
            .iter()
            .map(|c| (c.name.to_string(), c.bit))
            .collect();
        let mut role_rules = Vec::new();
        for r in roles {
            match regex::Regex::new(&r.pattern) {
                Ok(re) => role_rules.push((re, r)),
                Err(e) => report.error(
                    DataKey::CheckSchema
                        .message()
                        .arg("file", "rules/attack_roles.toml")
                        .arg("detail", format!("pattern `{}`: {e}", r.pattern)),
                ),
            }
        }
        WeaponCtx {
            cats,
            cat_bits,
            tags,
            role_rules,
            weapon_ov: ov.weapons.iter().map(|(_, f)| (f.id.clone(), f)).collect(),
            attack_ov: ov
                .attacks
                .iter()
                .map(|(_, f)| (f.weapon.clone(), f))
                .collect(),
        }
    }

    fn bits(&self, names: &[impl AsRef<str>]) -> CategorySet {
        let mut s = CategorySet::empty();
        for n in names {
            if let Some(b) = self.cat_bits.get(n.as_ref()) {
                s |= CategorySet::bit(*b);
            }
        }
        s
    }

    /// chain(W) of 09 §3.1 (`rules/categories.toml` `[[chain]]`): the row naming the weapon, else the row of its slot
    /// and class, else the row of its slot without a class. Kitguns take their chamber class's row; zaws Melee and the
    /// melee types of both hand types of their strike (07 E-7.42).
    pub fn chain(&self, jw: &JoinedWeapon) -> CategorySet {
        let slot = jw.wiki.slot.as_deref().unwrap_or("");
        let class = jw.wiki.class.as_deref().unwrap_or("");
        if let Some(z) = class.strip_prefix("Zaw ") {
            let mut names: Vec<String> = vec!["Melee".into()];
            for c in z.split('/') {
                let c = c.trim();
                names.push(
                    self.cats
                        .type_alias
                        .get(c)
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| c.to_owned()),
                );
            }
            return self.bits(&names);
        }
        let rows = &self.cats.chain;
        let by_weapon = rows.iter().find(|r| r.weapons.contains(&jw.unique_name));
        let by_class = || {
            rows.iter().find(|r| {
                r.weapons.is_empty() && &*r.slot == slot && r.class.as_deref() == Some(class)
            })
        };
        let by_slot = || {
            rows.iter()
                .find(|r| r.weapons.is_empty() && &*r.slot == slot && r.class.is_none())
        };
        match by_weapon.or_else(by_class).or_else(by_slot) {
            Some(r) => self.bits(&r.chain),
            None => CategorySet::empty(),
        }
    }
}

/// The trigger components of attack `a` of `w` (06 §4.1: the attack field first).
fn components(w: &JoinedWeapon, a: &crate::wiki::WikiAttack) -> Vec<String> {
    a.trigger
        .as_deref()
        .or(w.wiki.trigger.as_deref())
        .map(|t| t.split('/').map(|c| c.trim().to_owned()).collect())
        .unwrap_or_default()
}

/// The tag names of a weapon: its `CompatibilityTags` (stance tags renamed, 09 §3.2, EC-09-21) and the derived tags of
/// 09 E-9.5: `SEMI_AUTO` (E-9.6: every trigger component of every attack is Semi-Auto), `MODULAR_GUN` (kitgun), the
/// stance tag of a zaw's class (both hand types).
pub fn weapon_tag_names(jw: &JoinedWeapon, cats: &CategoriesFile) -> Vec<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    for t in &jw.wiki.compatibility_tags {
        let t = t.trim();
        if t.is_empty() {
            continue;
        }
        let t = cats
            .stance_tag_rename
            .get(t)
            .map(|s| s.to_string())
            .unwrap_or_else(|| t.to_owned());
        out.insert(t);
    }
    let melee = jw.wiki.slot.as_deref() == Some("Melee");
    if !melee && !jw.wiki.attacks.is_empty() {
        let semi = jw.wiki.attacks.iter().all(|a| {
            let c = components(jw, a);
            !c.is_empty() && c.iter().all(|x| x == "Semi-Auto" || x == "Semi")
        });
        if semi {
            out.insert("SEMI_AUTO".into());
        }
    }
    let class = jw.wiki.class.as_deref().unwrap_or("");
    if jw.module.ends_with("/modular") && !melee && jw.wiki.slot.as_deref() != Some("Amp") {
        out.insert("MODULAR_GUN".into());
    }
    if let Some(z) = class.strip_prefix("Zaw ") {
        for c in z.split('/') {
            if let Some(t) = cats.stance_tag.get(c.trim()) {
                out.insert(t.to_string());
            }
        }
    }
    out.into_iter().collect()
}

fn traits_of(jw: &JoinedWeapon, tags: &[String], ov: Option<&WeaponOverrideFile>) -> WeaponTraits {
    let mut t = WeaponTraits::empty();
    let has = |x: &str| jw.wiki.traits.iter().any(|y| &**y == x);
    let tag = |x: &str| tags.iter().any(|y| y == x);
    if has("Prime") {
        t |= WeaponTraits::PRIME;
    }
    if has("Kuva Lich") {
        t |= WeaponTraits::KUVA;
    }
    if has("Tenet") {
        t |= WeaponTraits::TENET;
    }
    if has("Technocyte Coda") {
        t |= WeaponTraits::CODA;
    }
    if has("Incarnon")
        || jw.wiki.incarnon_image.is_some()
        || jw
            .wiki
            .attacks
            .iter()
            .any(|a| a.attack_name.starts_with("Incarnon Form") || a.incarnon_charges.is_some())
    {
        t |= WeaponTraits::INCARNON;
    }
    if has("Kitgun") || (jw.module.ends_with("/modular") && tag("MODULAR_GUN")) {
        t |= WeaponTraits::KITGUN;
    }
    if has("Zaw")
        || jw
            .wiki
            .class
            .as_deref()
            .is_some_and(|c| c.starts_with("Zaw "))
    {
        t |= WeaponTraits::ZAW;
    }
    if jw.wiki.class.as_deref() == Some("Exalted Weapon") {
        t |= WeaponTraits::EXALTED | WeaponTraits::STRENGTH_SCALED;
    }
    if tag("POWER_WEAPON_LITE") {
        t |= WeaponTraits::PSEUDO_EXALTED;
    }
    if tag("BATTERY") {
        t |= WeaponTraits::BATTERY;
    }
    if tag("BEAM") {
        t |= WeaponTraits::BEAM;
    }
    if tag("SENTINEL_WEAPON") || jw.wiki.slot.as_deref() == Some("Robotic") {
        t |= WeaponTraits::SENTINEL;
    }
    if jw.wiki.class.as_deref() == Some("Exalted Weapon")
        && matches!(
            jw.wiki.slot.as_deref(),
            Some("Archgun" | "Archgun (Atmosphere)" | "Archmelee")
        )
    {
        t |= WeaponTraits::NECRAMECH;
    }
    if let Some(o) = ov {
        if o.magazine.as_ref().and_then(|m| m.infinite) == Some(true) {
            t |= WeaponTraits::INFINITE_AMMO;
        }
        if o.bow == Some(true) {
            t |= WeaponTraits::BOW;
        }
        // 01 §7 D-104 marker (CONTRACTS.md "T19", R-T13-4).
        if o.cyte_strength == Some(true) {
            t |= WeaponTraits::CYTE_STRENGTH;
        }
    }
    t
}

/// 09 E-9.50.
fn riven_class(jw: &JoinedWeapon, slot: WeaponSlot, traits: WeaponTraits) -> Option<RivenClass> {
    if traits.contains(WeaponTraits::EXALTED)
        || slot == WeaponSlot::ArchMelee
        || jw.wiki.family.as_deref() == Some("Garuda Talons")
    {
        return None;
    }
    if traits.contains(WeaponTraits::KITGUN) {
        return Some(RivenClass::Kitgun);
    }
    if traits.contains(WeaponTraits::ZAW) {
        return Some(RivenClass::Zaw);
    }
    Some(match slot {
        WeaponSlot::ArchGun => RivenClass::Archgun,
        WeaponSlot::Companion => RivenClass::Companion,
        WeaponSlot::Primary if jw.wiki.class.as_deref() == Some("Shotgun") => RivenClass::Shotgun,
        WeaponSlot::Primary => RivenClass::Rifle,
        WeaponSlot::Secondary => RivenClass::Pistol,
        WeaponSlot::Melee => RivenClass::Melee,
        _ => return None,
    })
}

/// 09 E-9.51 (X-FAMILY: the Dark Split-Sword records; kitguns: the chamber name without the slot suffix).
fn riven_family(jw: &JoinedWeapon, traits: WeaponTraits) -> Box<str> {
    let name = &*jw.wiki.name;
    if name.starts_with("Dark Split-Sword") {
        return "Dark Split-Sword".into();
    }
    if traits.contains(WeaponTraits::KITGUN) {
        return name.split(" (").next().unwrap_or(name).into();
    }
    jw.wiki.family.clone().unwrap_or_else(|| name.into())
}

fn polarities(list: &[Box<str>]) -> Vec<Polarity> {
    list.iter().filter_map(|p| names::polarity(p)).collect()
}

/// A weapon with its English names (record name and attack names).
pub struct DerivedWeapon {
    pub file: &'static str,
    pub weapon: Weapon,
    pub names: Vec<(NameKey, Box<str>)>,
    /// The wiki attack names in bundle order (for CO resolution and 9-C rows).
    pub attack_names: Vec<Box<str>>,
}

/// The wiki attack indices of `w` in bundle order: the `_TooltipAttackDisplay` attack first, then wiki order (T04-R1,
/// 09 E-9.57). Position p of the result is the `AttackIdx` p of the bundle weapon.
pub fn bundle_order(w: &crate::wiki::WikiWeapon) -> Vec<usize> {
    let n = w.attacks.len();
    let mut order: Vec<usize> = (0..n).collect();
    if let Some(t) = w.tooltip_attack_display
        && t >= 1
        && (t as usize) <= n
    {
        let d = t as usize - 1;
        order.retain(|i| *i != d);
        order.insert(0, d);
    }
    order
}

/// Builds the weapon record of `jw` (ids and keys are set by the caller; melee data and CO by later passes).
pub fn derive_weapon(
    cx: &WeaponCtx<'_>,
    jw: &JoinedWeapon,
    slot: WeaponSlot,
    file: &'static str,
    revision: &str,
    report: &mut Report,
) -> DerivedWeapon {
    let w = &jw.wiki;
    let un = &jw.unique_name;
    let ov = cx.weapon_ov.get(un).copied();
    let aov = cx.attack_ov.get(un).copied();
    let is_melee_weapon = matches!(w.slot.as_deref(), Some("Melee" | "Archmelee"));
    let tag_names = weapon_tag_names(jw, cx.cats);
    let traits = traits_of(jw, &tag_names, ov);
    let class = weapon_class(jw, slot);
    let mut overridden: Vec<Box<str>> = Vec::new();

    // ---- attacks in data order; parents by 06 E-6.23 ----
    let n = w.attacks.len();
    let index_of: BTreeMap<u32, usize> = w
        .attacks
        .iter()
        .enumerate()
        .map(|(i, a)| (a.attack_index.unwrap_or(i as u32 + 1), i))
        .collect();
    let mut parent: Vec<Option<usize>> = vec![None; n];
    for (i, a) in w.attacks.iter().enumerate() {
        if let Some(p) = a
            .attack_parent_index
            .and_then(|p| index_of.get(&p).copied())
            && p != i
        {
            parent[i] = Some(p);
        } else if !is_melee_weapon
            && matches!(a.shot_type, Some(crate::wiki::ShotType::AoE))
            && a.ammo_cost.is_none()
        {
            // E-6.23 rule 3: the nearest earlier non-AoE attack (flagged in the report).
            if let Some(b) = (0..i)
                .rev()
                .find(|b| !matches!(w.attacks[*b].shot_type, Some(crate::wiki::ShotType::AoE)))
            {
                parent[i] = Some(b);
                report.corrections.push(
                    DataKey::Correction
                        .message()
                        .arg("what", format!("{un} attack {}", a.attack_name))
                        .arg(
                            "detail",
                            format!(
                                "no AttackParentIndex: child of the nearest earlier direct attack {} (06 E-6.23)",
                                w.attacks[b].attack_name
                            ),
                        ),
                );
            }
        }
    }
    // Hand-authored parents (06 E-6.23 rule 1, `overrides/attacks/`).
    if let Some(f) = aov {
        for r in &f.attacks {
            let Some(i) = w.attacks.iter().position(|a| a.attack_name == r.name) else {
                report.error(
                    DataKey::CheckReferences
                        .message()
                        .arg("file", format!("overrides/attacks ({un})"))
                        .arg("id", r.name.to_string()),
                );
                continue;
            };
            if r.no_parent {
                parent[i] = None;
            }
            if let Some(p) = &r.parent {
                match w.attacks.iter().position(|a| a.attack_name == *p) {
                    Some(pi) => parent[i] = Some(pi),
                    None => report.error(
                        DataKey::CheckReferences
                            .message()
                            .arg("file", format!("overrides/attacks ({un})"))
                            .arg("id", p.to_string()),
                    ),
                }
            }
        }
    }

    // ---- bundle order: the `_TooltipAttackDisplay` attack first, then wiki order (T04-R1, 09 E-9.57) ----
    let order = bundle_order(w);
    let pos_of: BTreeMap<usize, usize> = order.iter().enumerate().map(|(p, i)| (*i, p)).collect();

    // ---- triggers (06 §4.2) ----
    let weapon_components: Vec<Trigger> = w
        .trigger
        .as_deref()
        .map(names::trigger_components)
        .unwrap_or_default();
    let weapon_trigger = if is_melee_weapon {
        Trigger::Melee
    } else {
        weapon_components.first().copied().unwrap_or(Trigger::Auto)
    };
    let triggers = resolve_triggers(jw, &parent, &weapon_components, is_melee_weapon, un, report);

    let mut attacks: Vec<Attack> = Vec::with_capacity(n + 1);
    let mut names_out: Vec<(NameKey, Box<str>)> =
        vec![(NameKey::new(un.as_str()), jw.name.clone())];
    let mut slugs: BTreeMap<String, u32> = BTreeMap::new();
    let mut attack_names = Vec::new();
    for (p, &i) in order.iter().enumerate() {
        let a = &w.attacks[i];
        let base_slug = slugify(&a.attack_name);
        let count = slugs.entry(base_slug.clone()).or_insert(0);
        *count += 1;
        let slug = if *count == 1 {
            base_slug
        } else {
            format!("{base_slug}_{count}")
        };
        let name = NameKey::new(format!("{un}#{slug}"));
        names_out.push((name.clone(), a.attack_name.clone()));
        attack_names.push(a.attack_name.clone());
        let trig = triggers[i];
        let held = trig == Trigger::Held;
        let shot = names::shot_type(
            a.shot_type.as_ref(),
            held,
            is_melee_weapon && a.shot_type.is_none(),
        );
        let mut base: DamageVec = [0.0; wfd_model::N_DT];
        for (k, v) in &a.damage {
            match names::damage_type(k) {
                Some(t) => base[t.index()] += *v,
                None => report.warning(DataKey::CheckRuleInvariants.message().arg(
                    "what",
                    format!("{un} {}: unknown damage type `{k}`", a.attack_name),
                )),
            }
        }
        let mut forced = Vec::new();
        for f in &a.forced_procs {
            match names::proc_name(f) {
                Some(names::ProcName::Status(s)) => forced.push(s),
                Some(names::ProcName::Cc(_)) => {}
                None => report.error(DataKey::CheckRuleInvariants.message().arg(
                    "what",
                    format!(
                        "{un} {}: unknown forced proc `{f}` (02 §4.7)",
                        a.attack_name
                    ),
                )),
            }
        }
        let is_child = parent[i].is_some();
        let radial = shot == ShotType::Aoe;
        let mut roles = AttackRoles::empty();
        for (re, r) in &cx.role_rules {
            if !re.is_match(&a.attack_name) {
                continue;
            }
            if r.shot.is_some_and(|s| s != shot) || r.child.is_some_and(|c| c != is_child) {
                continue;
            }
            roles |= r.roles;
        }
        if is_child {
            roles |= AttackRoles::CHILD;
        }
        if radial {
            roles |= AttackRoles::RADIAL;
        }
        if held {
            roles |= AttackRoles::BEAM;
        }
        // 06 §9.4: "Attacks whose ShotType is DoT without EffectDuration … are not scheduled (flagged as unsupported)"
        // (Decision); the named cases (Azima, Quanta, singularities) are rules of `rules/attack_roles.toml` (T21-R7).
        if shot == ShotType::Discharge && a.effect_duration.is_none() {
            roles |= AttackRoles::UNSUPPORTED;
        }
        if is_melee_weapon
            && !is_child
            && matches!(
                shot,
                ShotType::Projectile | ShotType::HitScan | ShotType::Thrown
            )
            && !roles.intersects(AttackRoles::SLAM | AttackRoles::HEAVY_SLAM)
        {
            roles |= AttackRoles::MELEE_PROJECTILE;
        }
        let rate = a
            .fire_rate
            .or_else(|| rest_f64(&w.rest, "FireRate"))
            .unwrap_or(1.0);
        let fire = FireSpec {
            trigger: trig,
            rate,
            charge_time: a.charge_time,
            charge_fixed: false,
            partial_charge: None,
            burst: a.burst_count.filter(|c| *c > 1.0).map(|c| Burst {
                count: c as u16,
                delay: a.burst_delay.unwrap_or(0.0),
            }),
            burst_reload_delay: a.burst_reload_delay,
            spool: None,
            held: held.then_some(Held {
                tick_rate: rate,
                // 06 §4.3 row "beam ramp start" (s_rmp default 0.2, `W:Continuous_Weapon` L123-129; per-weapon values
                // from `overrides/weapons/`), E-6.15 (full ramp in 0.6 s).
                ramp_start: 0.2,
                ramp_time: 0.6,
            }),
            semi_cap: None,
            kohm: None,
            peacemaker: None,
            gauge: None,
            reload_delay_zero: !is_melee_weapon
                && w.reload_delay == Some(0.0)
                && w.reload_style.as_deref() != Some("Regenerate"),
            no_first_flag: false,
        };
        let falloff = a.falloff.as_ref().map(|f| Falloff {
            start: f.start_range,
            end: f.end_range,
            min_factor: 1.0 - f.reduction.unwrap_or(0.0),
        });
        let range_field = a.range.or(w.range);
        let (radius, range) = match shot {
            ShotType::Aoe => (range_field, None),
            ShotType::HitScan | ShotType::Beam => (None, Some(range_field.unwrap_or(300.0))),
            _ => (None, None),
        };
        let headshot = if radial {
            HeadshotRule::NoBodyPart
        } else if a.extra_headshot_dmg == Some(-2.0) {
            HeadshotRule::OneX
        } else {
            HeadshotRule::Normal
        };
        let lingering = a
            .effect_duration
            .filter(|_| is_child || shot == ShotType::Discharge)
            .map(|d| Lingering {
                effect_duration: d,
                tick_rate: rate,
            });
        let battery = match (a.reload_delay, a.reload_rate) {
            (Some(d), Some(r)) if r > 0.0 => Some(Battery {
                delay: d,
                delay_empty: d,
                rate: r,
                rs_scales_delay: true,
            }),
            _ => None,
        };
        let sniper = (!is_child
            && (w.sniper_combo_min.is_some() || w.sniper_combo_reset.is_some()))
        .then(|| SniperComboSpec {
            min: w.sniper_combo_min,
            reset: w.sniper_combo_reset.unwrap_or(0.0),
        });
        attacks.push(Attack {
            key: AttackKey {
                slug: slug.into(),
                idx: p as u8,
            },
            name,
            roles,
            shot,
            parent: parent[i].map(|q| AttackIdx(pos_of[&q] as u8)),
            base,
            cc: a
                .crit_chance
                .or_else(|| rest_f64(&w.rest, "CritChance"))
                .unwrap_or(0.0),
            cd: a
                .crit_multiplier
                .or_else(|| rest_f64(&w.rest, "CritMultiplier"))
                .unwrap_or(1.0),
            sc: a
                .status_chance
                .or_else(|| rest_f64(&w.rest, "StatusChance"))
                .unwrap_or(0.0),
            multishot: a.multishot.unwrap_or(1.0),
            fire,
            ammo_cost: if is_child {
                a.ammo_cost.unwrap_or(0.0)
            } else {
                a.ammo_cost.unwrap_or(1.0)
            },
            magazine_override: a.incarnon_charges,
            reload_override: a.reload,
            battery,
            falloff,
            radius,
            // `math.huge` punch-through (Fluctus …) has no JSON form for a plain f64: the largest finite value stands
            // for "unlimited" (display and multi-target only, 06 §13).
            punch_through: a
                .punch_through
                .map_or(0.0, |p| if p.is_finite() { p } else { f64::MAX }),
            projectile_speed: a.shot_speed,
            range,
            forced: forced.into_iter().collect(),
            forced_cond: Vec::new(),
            headshot,
            hs_unique: None,
            co: CoSpec::default(),
            sniper_combo: sniper,
            is_heavy: None,
            explosion_delay: a.explosion_delay,
            embed_delay: a.embed_delay,
            lingering,
            synthesized: None,
            compression_eff: None, // set by derive::compression (04 §3.1)
            compression_mode: Default::default(),
            exalted_s: None,
            passives: Vec::new(),
        });
    }

    // ---- 02 §4.10 attack records and roles of gated children (`overrides/attacks/`) ----
    let mut zoom_enables: BTreeMap<u8, Vec<AttackIdx>> = BTreeMap::new();
    let mut groups: Vec<AttackGroup> = Vec::new();
    if let Some(f) = aov {
        let by_name = |n: &str| attack_names.iter().position(|x| &**x == n);
        for r in &f.attacks {
            let Some(p) = by_name(&r.name) else { continue };
            let at = &mut attacks[p];
            at.roles |= r.roles;
            if r.headshot_1x == Some(true) {
                at.headshot = HeadshotRule::OneX;
            }
            if let Some(h) = r.hs_unique {
                at.hs_unique = Some(h);
            }
            if r.speargun_throw == Some(true) {
                at.roles |= AttackRoles::SPEARGUN_THROW;
            }
            if r.radial_parent_part == Some(true) {
                at.roles |= AttackRoles::RADIAL_PARENT_PART;
            }
            if r.torso_only == Some(true) {
                at.roles |= AttackRoles::TORSO_ONLY;
            }
            at.forced_cond.extend(r.forced.iter().cloned());
            if let Some(z) = r.zoom_level {
                at.roles |= AttackRoles::ZOOM_ONLY;
                zoom_enables.entry(z).or_default().push(AttackIdx(p as u8));
            }
            overridden.push(format!("attacks.{}", at.key.slug).into());
        }
        for g in &f.groups {
            let members: Vec<AttackIdx> = g
                .members
                .iter()
                .filter_map(|m| by_name(m).map(|p| AttackIdx(p as u8)))
                .collect();
            if members.len() != g.members.len() {
                report.error(
                    DataKey::CheckReferences
                        .message()
                        .arg("file", format!("overrides/attacks ({un}) group"))
                        .arg("id", g.members.join(", ")),
                );
                continue;
            }
            groups.push(AttackGroup {
                members: members.into_iter().collect(),
                combinable: g.combinable,
                summed: g.summed,
                volley: false,
            });
        }
    }
    // T-22 comb groups (pipeline.md §5.3 "Parent links and groups"): a firing attack and every attack below it, unless
    // an `overrides/attacks/` group already holds the firing attack.
    for root in 0..attacks.len() {
        if attacks[root].parent.is_some()
            || groups
                .iter()
                .any(|g| g.members.contains(&AttackIdx(root as u8)))
        {
            continue;
        }
        let mut members = vec![AttackIdx(root as u8)];
        for c in 0..attacks.len() {
            let mut q = attacks[c].parent;
            let mut hops = 0;
            while let Some(x) = q {
                if x.0 as usize == root {
                    members.push(AttackIdx(c as u8));
                    break;
                }
                hops += 1;
                if hops > attacks.len() {
                    break;
                }
                q = attacks[x.0 as usize].parent;
            }
        }
        if members.len() > 1 {
            groups.push(AttackGroup {
                members: members.into_iter().collect(),
                combinable: true,
                summed: true,
                volley: false,
            });
        }
    }
    // Inherited gates (06 E-6.24: the stun gate is inherited by the gated child's own children).
    for p in 0..attacks.len() {
        let mut q = attacks[p].parent;
        let mut gate = AttackRoles::empty();
        while let Some(x) = q {
            gate |= attacks[x.0 as usize].roles & AttackRoles::STUN_GATED;
            q = attacks[x.0 as usize].parent;
        }
        attacks[p].roles |= gate;
    }

    // ---- weapon-level fields ----
    let magazine = if is_melee_weapon {
        None
    } else {
        let battery = (w.reload_style.as_deref() == Some("Regenerate")).then(|| Battery {
            delay: w.reload_delay.unwrap_or(0.0),
            delay_empty: w.reload_delay_empty.unwrap_or(0.0),
            rate: w.reload_rate.unwrap_or(0.0),
            rs_scales_delay: true,
        });
        Some(MagazineSpec {
            size: w.magazine.unwrap_or(0.0),
            ammo_max: w.ammo_max,
            infinite: false,
            battery,
        })
    };
    let reload = if is_melee_weapon {
        ReloadSpec::None
    } else {
        match w.reload_style.as_deref() {
            Some("Regenerate") => ReloadSpec::Regenerate,
            Some("ByRound") => {
                let r = w.reload.unwrap_or(0.0);
                let m = w.magazine.unwrap_or(1.0).max(1.0);
                // 06 E-6.9: t_se 0 and t_sh = R0/Mag0 when the split is unknown (hand table of 06 §4.3).
                ReloadSpec::PerShell {
                    start_end: 0.0,
                    per_shell: r / m,
                }
            }
            _ => ReloadSpec::Standard {
                time: w.reload.unwrap_or(0.0),
            },
        }
    };
    let zoom: Vec<ZoomLevel> = w
        .zoom
        .iter()
        .enumerate()
        .map(|(z, text)| {
            let name = NameKey::new(format!("{un}#zoom{z}"));
            names_out.push((name.clone(), text.clone()));
            ZoomLevel {
                name,
                effects: Vec::new(),
                enables: zoom_enables.remove(&(z as u8)).unwrap_or_default(),
            }
        })
        .collect();
    for z in zoom_enables.keys() {
        report.error(
            DataKey::CheckReferences
                .message()
                .arg("file", format!("overrides/attacks ({un}) zoom_level"))
                .arg("id", z.to_string()),
        );
    }
    let mut display = WeaponDisplay::default();
    for (k, v) in [
        ("disposition", w.disposition),
        ("ammo_max", w.ammo_max.filter(|x| x.is_finite())),
        ("follow_through", w.follow_through),
        ("melee_range", w.melee_range),
        ("block_angle", w.block_angle),
        ("heavy_attack", w.heavy_attack),
    ] {
        if let Some(v) = v {
            display.values.insert(k.into(), DisplayValue::Num(v));
        }
    }
    if let Some(t) = &w.trigger {
        display
            .values
            .insert("trigger".into(), DisplayValue::Text(t.clone()));
    }
    let mut weapon = Weapon {
        id: WeaponId(0),
        key: wfd_model::StableKey(0),
        unique_name: un.clone(),
        name: NameKey::new(un.as_str()),
        slot,
        class,
        categories: cx.chain(jw),
        compat_tags: tag_names
            .iter()
            .filter_map(|t| cx.tags.get(t).copied())
            .collect(),
        traits,
        family: None,
        riven_class: riven_class(jw, slot, traits),
        riven_family: Some(riven_family(jw, traits)),
        trigger: weapon_trigger,
        magazine,
        reload,
        attacks: attacks.into_iter().collect(),
        groups: groups.into_iter().collect(),
        zoom: zoom.into_iter().collect(),
        melee: None,
        incarnon: None,
        modular: None,
        progenitor: None,
        exalted: None,
        passives: Vec::new(),
        polarities: polarities(&w.polarities).into_iter().collect(),
        exilus_polarity: w.exilus_polarity.as_deref().and_then(names::polarity),
        stance_polarity: w.stance_polarity.as_deref().and_then(names::polarity),
        max_rank: w.max_rank.unwrap_or(30) as u8,
        mastery: jw
            .pe
            .as_ref()
            .and_then(|p| p.mastery_req)
            .or(w.mastery)
            .unwrap_or(0) as u8,
        release: w.introduced.clone(),
        image: None,
        display,
        provenance: Provenance {
            sources: vec![SourceRef {
                group: "base".into(),
                source: format!("wiki:{}#{}", jw.module, jw.key).into(),
                revision: revision.into(),
            }],
            overridden: Vec::new(),
        },
    };
    if weapon.riven_class.is_none() {
        weapon.riven_family = None;
    }
    if let Some(o) = ov {
        apply_weapon_override(&mut weapon, &attack_names, o, &mut overridden, report);
    }
    settle_held(&mut weapon.attacks);
    // 06 §4.3, §6.4: a returning projectile that is not a speargun throw (the Cedo glaive, row L400) returns after its
    // T_ret, authored as `AttackFireOverride.return_time` (`overrides/weapons/primary/cedo*.toml`, 5 s; T18-R16) and
    // written into `Attack.reload_override` (CONTRACTS.md "T08a" data conventions); speargun throws keep their data
    // `Reload` (06 §6.4, EC-06-65). The hard-coded fallback `CEDO_GLAIVE_RETURN` is gone (T20-R4, T19b): a returning
    // attack without an authored T_ret is reported instead of given a value silently.
    for a in &weapon.attacks {
        if a.roles.contains(AttackRoles::RETURNING)
            && !a.roles.contains(AttackRoles::SPEARGUN_THROW)
            && a.reload_override.is_none()
        {
            report.warning(DataKey::Correction.message().arg("what", un.as_str()).arg(
                "detail",
                format!(
                    "returning attack {} has no T_ret (06 §6.4): author `return_time` in overrides/weapons/",
                    a.key.slug
                ),
            ));
        }
    }
    weapon.provenance.overridden = overridden;
    DerivedWeapon {
        file,
        weapon,
        names: names_out,
        attack_names,
    }
}

/// 06 §7.1: "Reload-triggered attacks (9.5) are not HELD and get no ramp"; and a hand trigger override (06 §4.3
/// "Precedence") replaces the data class of the attack and of the children that took it (06 §4.2: children take their
/// parent's class). After the overrides, an attack is HELD only when its firing attack's class is HELD and neither the
/// attack nor its firing attack is reload-triggered; every other attack loses what `derive_weapon` gave it for HELD: the
/// role `beam`, the `held` ramp spec, the `Beam` shot type (back to hit-scan, `names::shot_type`) and the class itself
/// (a child takes its firing attack's class; a reload-triggered attack with the data's Held class becomes SEMI, one
/// instance per reload start: a Decision not yet in 06 §9.5, UNVERIFIED, request T18c-R5). Besides the beam ramp and
/// flag, the engine reads the class for the 06 E-6.24 child count: a non-HELD `Projectile` parent gives one child per
/// parent projectile (n_inst = p_i), so the Catabolyst explosion now scales with the impact's multishot (CONTRACTS.md
/// T18c). T21-R5: the Catabolyst grenade then keeps Synth Charge (scope `none_of = ["beam"]`; `W:Synth_Charge` L35,
/// 04 §3.2).
fn settle_held(attacks: &mut [Attack]) {
    let n = attacks.len();
    let root_of = |i: usize| {
        let mut r = i;
        let mut hops = 0;
        while let Some(p) = attacks[r].parent {
            hops += 1;
            if hops > n || p.0 as usize >= n {
                break;
            }
            r = p.0 as usize;
        }
        r
    };
    let plan: Vec<(Trigger, bool)> = (0..n)
        .map(|i| {
            let r = root_of(i);
            let reload =
                (attacks[i].roles | attacks[r].roles).contains(AttackRoles::RELOAD_TRIGGERED);
            (attacks[r].fire.trigger, reload)
        })
        .collect();
    for (a, (root_trigger, reload)) in attacks.iter_mut().zip(plan) {
        if root_trigger == Trigger::Held && !reload {
            continue;
        }
        if a.fire.trigger == Trigger::Held {
            a.fire.trigger = if root_trigger == Trigger::Held {
                Trigger::Semi
            } else {
                root_trigger
            };
        }
        a.fire.held = None;
        a.roles.remove(AttackRoles::BEAM);
        if a.shot == ShotType::Beam {
            a.shot = ShotType::HitScan;
        }
    }
}

fn rest_f64(rest: &crate::wiki::de::Rest, key: &str) -> Option<f64> {
    rest.get(key).and_then(|v| v.as_f64())
}

/// 06 §4.2: the trigger class of every attack (by data index). Children take their parent's class.
fn resolve_triggers(
    jw: &JoinedWeapon,
    parent: &[Option<usize>],
    weapon_components: &[Trigger],
    melee: bool,
    un: &UniqueName,
    report: &mut Report,
) -> Vec<Trigger> {
    let w = &jw.wiki;
    let n = w.attacks.len();
    let mut out: Vec<Option<Trigger>> = vec![None; n];
    if melee {
        return vec![Trigger::Melee; n];
    }
    let firing: Vec<usize> = (0..n).filter(|i| parent[*i].is_none()).collect();
    let compound = weapon_components.len() >= 2;
    let mut claimed: Vec<Trigger> = Vec::new();
    for &i in &firing {
        let a = &w.attacks[i];
        // Rule 2: the attack's own Trigger, a simple weapon string, ChargeTime, burst fields.
        if let Some(t) = a
            .trigger
            .as_deref()
            .and_then(|t| names::trigger_components(t).first().copied())
        {
            out[i] = Some(t);
        } else if !compound {
            out[i] = Some(weapon_components.first().copied().unwrap_or(Trigger::Auto));
        } else if a.charge_time.is_some() && weapon_components.contains(&Trigger::Charge) {
            out[i] = Some(Trigger::Charge);
        } else if a.burst_count.is_some_and(|c| c > 1.0) || a.burst_delay.is_some() {
            out[i] = Some(
                if weapon_components.contains(&Trigger::MagBurst) && a.burst_count.is_none() {
                    Trigger::MagBurst
                } else {
                    Trigger::Burst
                },
            );
        } else {
            // Rule 3: a name keyword whose class is one of the components.
            let name = &*a.attack_name;
            let kw = [
                ("Semi", Trigger::Semi),
                ("Auto", Trigger::Auto),
                ("Burst", Trigger::Burst),
                ("Charge", Trigger::Charge),
                ("Held", Trigger::Held),
            ];
            out[i] = kw
                .iter()
                .find(|(k, t)| name.contains(k) && weapon_components.contains(t))
                .map(|(_, t)| *t);
        }
        if let Some(t) = out[i] {
            claimed.push(t);
        }
    }
    // Rule 4: unclaimed components in string order to the remaining firing attacks in index order.
    let mut free: Vec<Trigger> = weapon_components
        .iter()
        .copied()
        .filter(|c| !claimed.contains(c))
        .collect();
    for &i in &firing {
        if out[i].is_none() {
            let t = if free.is_empty() {
                weapon_components.last().copied().unwrap_or(Trigger::Auto)
            } else {
                free.remove(0)
            };
            out[i] = Some(t);
        }
        if compound {
            report.corrections.push(
                DataKey::Correction
                    .message()
                    .arg("what", format!("{un} attack {}", w.attacks[i].attack_name))
                    .arg(
                        "detail",
                        format!(
                            "trigger {:?} from the compound string `{}` (06 §4.2)",
                            out[i].unwrap_or(Trigger::Auto),
                            w.trigger.as_deref().unwrap_or("")
                        ),
                    ),
            );
        }
    }
    // An Incarnon form that inherits Auto-Spool is AUTO (06 §4.2, OQ-624).
    for &i in &firing {
        let a = &w.attacks[i];
        if a.trigger.is_none()
            && out[i] == Some(Trigger::AutoSpool)
            && (a.attack_name.starts_with("Incarnon Form") || a.incarnon_charges.is_some())
        {
            out[i] = Some(Trigger::Auto);
        }
    }
    // Children: their parent's class (they are never scheduled on their own, 06 §9.1).
    for i in 0..n {
        if out[i].is_none() {
            let mut p = parent[i];
            let mut guard = 0;
            while let Some(q) = p {
                if out[q].is_some() || guard > n {
                    break;
                }
                p = parent[q];
                guard += 1;
            }
            out[i] = p.and_then(|q| out[q]).or(Some(Trigger::Auto));
        }
    }
    out.into_iter()
        .map(|t| t.unwrap_or(Trigger::Auto))
        .collect()
}

/// The hand tables of `overrides/weapons/<slot>/<slug>.toml` (06 §4.3; a hand entry overrides every generic data
/// rule, 06 §4.3 "Precedence").
fn apply_weapon_override(
    w: &mut Weapon,
    attack_names: &[Box<str>],
    o: &WeaponOverrideFile,
    overridden: &mut Vec<Box<str>>,
    report: &mut Report,
) {
    if let Some(t) = o.trigger {
        w.trigger = t;
        overridden.push("trigger".into());
    }
    if let Some(m) = &o.magazine {
        let spec = w.magazine.get_or_insert(MagazineSpec {
            size: 0.0,
            ammo_max: None,
            infinite: false,
            battery: None,
        });
        if let Some(s) = m.size {
            spec.size = s;
        }
        if let Some(i) = m.infinite {
            spec.infinite = i;
        }
        if let Some(b) = &m.battery {
            spec.battery = Some(b.clone());
            w.reload = ReloadSpec::Regenerate;
        }
        overridden.push("magazine".into());
    }
    if let Some(r) = &o.reload {
        w.reload = r.clone();
        overridden.push("reload".into());
    }
    if let Some(e) = &o.exalted {
        w.exalted = Some(e.clone());
        overridden.push("exalted".into());
    }
    w.passives.extend(o.passives.iter().cloned());
    for group in &o.volley {
        let members: Vec<AttackIdx> = group
            .iter()
            .filter_map(|n| {
                attack_names
                    .iter()
                    .position(|x| x == n)
                    .map(|p| AttackIdx(p as u8))
            })
            .collect();
        if members.len() == group.len() {
            w.groups.push(AttackGroup {
                members: members.into_iter().collect(),
                combinable: false,
                summed: false,
                volley: true,
            });
        } else {
            report.error(
                DataKey::CheckReferences
                    .message()
                    .arg("file", format!("overrides/weapons ({})", w.unique_name))
                    .arg("id", group.join(", ")),
            );
        }
    }
    for a in &o.attacks {
        let Some(p) = attack_names.iter().position(|x| *x == a.name) else {
            report.error(
                DataKey::CheckReferences
                    .message()
                    .arg("file", format!("overrides/weapons ({})", w.unique_name))
                    .arg("id", a.name.to_string()),
            );
            continue;
        };
        let at = &mut w.attacks[p];
        if let Some(t) = a.trigger {
            at.fire.trigger = t;
        }
        if let Some(s) = &a.spool {
            at.fire.spool = Some(s.clone());
        }
        if let Some(k) = &a.kohm {
            at.fire.kohm = Some(k.clone());
        }
        if let Some(r) = a.ramp_start
            && let Some(h) = &mut at.fire.held
        {
            h.ramp_start = r;
        }
        if let Some(c) = a.semi_cap {
            at.fire.semi_cap = Some(c);
        }
        if let Some(c) = a.charge_time {
            at.fire.charge_time = Some(c);
        }
        if let Some(c) = a.charge_fixed {
            at.fire.charge_fixed = c;
        }
        if let Some(m) = a.magazine_override {
            at.magazine_override = Some(m);
        }
        if let Some(g) = &a.gauge {
            at.fire.gauge = Some(g.clone());
            at.roles |= AttackRoles::GAUGE_GATED;
        }
        if let Some(s) = &a.sniper_combo {
            at.sniper_combo = Some(s.clone());
        }
        if let Some(f) = a.no_first_flag {
            at.fire.no_first_flag = f;
        }
        // 06 §6.4 T_ret of a returning projectile (`AttackFireOverride.return_time`, CONTRACTS.md "T19", T18-R16): the
        // hand value replaces the data `Reload`.
        if let Some(t) = a.return_time {
            at.reload_override = Some(t);
        }
        // 06 §4.2 (table: Athodai "Alt-Fire" MAG_BURST with BD0 = 1/FR0), E-6.5: the hand burst delay BD0 when the data
        // has no `BurstDelay` (`AttackFireOverride.burst_delay`, T21-R2); the data `BurstCount` keeps its count, else
        // BC = 1 (06 §4.1, `M:Weapons.lua` L476; MAG_BURST takes BC from the magazine, E-6.11). A delay is a time:
        // a value that is not finite or is below 0 is an error and is not copied.
        if let Some(d) = a.burst_delay {
            if d.is_finite() && d >= 0.0 {
                let count = at.fire.burst.as_ref().map_or(1, |b| b.count);
                at.fire.burst = Some(Burst { count, delay: d });
            } else {
                report.error(
                    DataKey::CheckRanges
                        .message()
                        .arg(
                            "effect",
                            format!(
                                "overrides/weapons ({}) {} burst_delay",
                                w.unique_name, a.name
                            ),
                        )
                        .arg("value", d.to_string()),
                );
            }
        }
        at.roles |= a.roles;
        at.passives.extend(a.passives.iter().cloned());
        if let Some(s) = a.exalted_s {
            at.exalted_s = Some(s);
        }
        overridden.push(format!("attacks.{}.fire", at.key.slug).into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first weapon of the mini fixture with `n` copies of its first attack, all firing (no parent).
    fn weapon(n: usize) -> Weapon {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/fixtures/mini/weapons/primary.json");
        let ws: Vec<Weapon> = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        let mut w = ws.into_iter().next().unwrap();
        let a = w.attacks[0].clone();
        w.attacks = (0..n)
            .map(|i| {
                let mut x = a.clone();
                x.key.idx = i as u8;
                x.parent = None;
                x.roles = AttackRoles::empty();
                x.fire.burst = None;
                x
            })
            .collect();
        w
    }

    /// What `derive_weapon` gives an attack of the HELD class (06 §7.1).
    fn make_held(a: &mut Attack) {
        a.fire.trigger = Trigger::Held;
        a.fire.held = Some(Held {
            tick_rate: 12.0,
            ramp_start: 0.2,
            ramp_time: 0.6,
        });
        a.roles |= AttackRoles::BEAM;
        a.shot = ShotType::Beam;
    }

    fn override_file(toml_text: &str) -> WeaponOverrideFile {
        toml::from_str(toml_text).unwrap_or_else(|e| panic!("{e}"))
    }

    /// T21-R5 (06 §7.1, §9.5): the Catabolyst shape. The primary beam stays HELD; the reload-triggered grenade and its
    /// explosion child lose the role `beam`, the ramp and the HELD class, so Synth Charge's `none_of = ["beam"]` scope
    /// admits them (`W:Synth_Charge` L35).
    #[test]
    fn reload_triggered_attacks_are_not_held() {
        let mut w = weapon(3);
        for a in &mut w.attacks {
            make_held(a);
        }
        w.attacks[0].roles |= AttackRoles::NORMAL;
        w.attacks[1].roles |= AttackRoles::RELOAD_TRIGGERED;
        w.attacks[1].shot = ShotType::Projectile;
        // The explosion: a child of the grenade (its name rule gives it reload_triggered too; here only the parent has
        // it, so the chain is what matters).
        w.attacks[2].parent = Some(AttackIdx(1));
        w.attacks[2].roles |= AttackRoles::CHILD | AttackRoles::RADIAL;
        w.attacks[2].shot = ShotType::Aoe;
        settle_held(&mut w.attacks);
        let primary = &w.attacks[0];
        assert_eq!(primary.fire.trigger, Trigger::Held);
        assert!(primary.roles.contains(AttackRoles::BEAM) && primary.fire.held.is_some());
        assert_eq!(primary.shot, ShotType::Beam);
        for a in &w.attacks[1..] {
            assert_eq!(a.fire.trigger, Trigger::Semi, "{}", a.key.slug);
            assert!(!a.roles.contains(AttackRoles::BEAM), "{:?}", a.roles);
            assert!(a.fire.held.is_none());
        }
        assert_eq!(w.attacks[1].shot, ShotType::Projectile);
        assert_eq!(w.attacks[2].shot, ShotType::Aoe);
        // The scope of Synth Charge (`data/curated/weapon_mod/.../synth_charge.toml`) admits the grenade now.
        let none_of = AttackRoles::BEAM | AttackRoles::INCARNON_FORM | AttackRoles::WHOLE_MAGAZINE;
        assert!(!w.attacks[1].roles.intersects(none_of));
    }

    /// T21-R5: a hand trigger that is not HELD (06 §4.3 precedence) clears what HELD gave the attack and its children,
    /// which take the new class; a hit-scan beam becomes hit-scan again.
    #[test]
    fn a_non_held_trigger_override_clears_the_beam() {
        let mut w = weapon(2);
        for a in &mut w.attacks {
            make_held(a);
        }
        w.attacks[1].parent = Some(AttackIdx(0));
        w.attacks[1].roles |= AttackRoles::CHILD;
        let names: Vec<Box<str>> = vec!["Alt-Fire".into(), "Alt-Fire AoE".into()];
        let o = override_file(
            r#"
            id = "/Lotus/Weapons/Test"
            [[attack]]
            name = "Alt-Fire"
            trigger = "auto"
            "#,
        );
        let mut report = Report::default();
        apply_weapon_override(&mut w, &names, &o, &mut Vec::new(), &mut report);
        settle_held(&mut w.attacks);
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        for a in &w.attacks {
            assert_eq!(a.fire.trigger, Trigger::Auto, "{}", a.key.slug);
            assert!(!a.roles.contains(AttackRoles::BEAM) && a.fire.held.is_none());
            assert_eq!(a.shot, ShotType::HitScan);
        }
    }

    /// T21-R2 (06 §4.2 table, E-6.5): `burst_delay` is copied into `FireSpec.burst`; without a data `BurstCount` the
    /// count is 1 (MAG_BURST takes it from the magazine, E-6.11), with one the data count is kept.
    #[test]
    fn burst_delay_reaches_the_fire_spec() {
        let mut w = weapon(2);
        w.attacks[1].fire.burst = Some(Burst {
            count: 3,
            delay: 0.0,
        });
        let names: Vec<Box<str>> = vec!["Alt-Fire".into(), "Burst Shot".into()];
        let o = override_file(
            r#"
            id = "/Lotus/Weapons/Test"
            [[attack]]
            name = "Alt-Fire"
            trigger = "mag_burst"
            burst_delay = 0.08333333333333333
            [[attack]]
            name = "Burst Shot"
            burst_delay = 0.05
            "#,
        );
        let mut report = Report::default();
        apply_weapon_override(&mut w, &names, &o, &mut Vec::new(), &mut report);
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(w.attacks[0].fire.trigger, Trigger::MagBurst);
        assert_eq!(
            w.attacks[0].fire.burst,
            Some(Burst {
                count: 1,
                delay: 1.0 / 12.0
            })
        );
        assert_eq!(
            w.attacks[1].fire.burst,
            Some(Burst {
                count: 3,
                delay: 0.05
            })
        );
    }

    /// A curated `burst_delay` that is negative or not finite is an error and leaves `FireSpec.burst` as derived.
    #[test]
    fn burst_delay_out_of_range_is_an_error() {
        for bad in ["-0.1", "nan", "inf"] {
            let mut w = weapon(2);
            let names: Vec<Box<str>> = vec!["Alt-Fire".into(), "Burst Shot".into()];
            let o = override_file(&format!(
                r#"
                id = "/Lotus/Weapons/Test"
                [[attack]]
                name = "Alt-Fire"
                burst_delay = {bad}
                "#
            ));
            let mut report = Report::default();
            apply_weapon_override(&mut w, &names, &o, &mut Vec::new(), &mut report);
            assert_eq!(report.errors.len(), 1, "{bad}: {:?}", report.errors);
            assert_eq!(w.attacks[0].fire.burst, None, "{bad}");
        }
    }
}
