//! The weapon side of spec 09 that several rules read: the equipment class and slot layout (E-9.1, E-9.2, §2.2), the
//! weapon's tags with the derived ones (E-9.5, E-9.6), the mod slot types (E-9.4) and the mod compatibility predicate
//! (E-9.4-E-9.8, X-EXALT).

use crate::GameData;
use smallvec::{SmallVec, smallvec};
use std::borrow::Cow;
use wfd_model::{
    ArcaneClass, ArcaneFamily, AttackRoles, Build, CategorySet, EquipmentClass, ExaltedLift, Item,
    ItemKind, MeleeClass, ModSlotType, ModularKind, SlotDef, SlotId, SlotKind, TagId, Trigger,
    Weapon, WeaponClass, WeaponSlot, WeaponTraits, ZawHand,
};

/// 09 E-9.1 `exalted(W)`: an exalted weapon by tag, trait, slot or `Class` (the Necramech exalted weapons Arquebex
/// and Ironbride have `Class = 'Exalted Weapon'` and no tag, EC-09-80).
pub(crate) fn is_exalted(w: &Weapon) -> bool {
    w.traits
        .intersects(WeaponTraits::EXALTED | WeaponTraits::PSEUDO_EXALTED | WeaponTraits::NECRAMECH)
        || w.slot == WeaponSlot::Exalted
        || matches!(
            w.class,
            WeaponClass::ExaltedRanged | WeaponClass::ExaltedMelee
        )
}

/// 09 E-9.1 `kitgun(W)`.
pub(crate) fn is_kitgun(w: &Weapon) -> bool {
    w.traits.contains(WeaponTraits::KITGUN)
        || w.modular
            .as_ref()
            .is_some_and(|m| m.kind == ModularKind::Kitgun)
}

/// 09 E-9.1 `zaw(W)`.
pub(crate) fn is_zaw(w: &Weapon) -> bool {
    w.traits.contains(WeaponTraits::ZAW)
        || w.modular
            .as_ref()
            .is_some_and(|m| m.kind == ModularKind::Zaw)
}

/// A melee weapon (09 E-9.1 `cls(W) = melee`; exalted melee included).
pub(crate) fn is_melee(w: &Weapon) -> bool {
    w.slot == WeaponSlot::Melee
        || w.class == WeaponClass::ExaltedMelee
        || (w.slot == WeaponSlot::Exalted && w.melee.is_some())
}

/// The equipment class of 09 E-9.1 and the table of 09 §2.2 (the slot layout the weapon uses).
pub(crate) fn equipment_class(w: &Weapon) -> EquipmentClass {
    if w.traits.contains(WeaponTraits::NECRAMECH) {
        return EquipmentClass::Necramech;
    }
    let pseudo = w.traits.contains(WeaponTraits::PSEUDO_EXALTED);
    match w.slot {
        WeaponSlot::ArchGun => EquipmentClass::Archgun,
        WeaponSlot::ArchMelee => EquipmentClass::Archmelee,
        WeaponSlot::Companion => EquipmentClass::Robotic,
        _ if pseudo => EquipmentClass::PseudoExaltedMelee,
        _ if is_exalted(w) => {
            if is_melee(w) {
                EquipmentClass::ExaltedMelee
            } else {
                EquipmentClass::ExaltedRanged
            }
        }
        WeaponSlot::Melee if is_zaw(w) => EquipmentClass::Zaw,
        WeaponSlot::Melee | WeaponSlot::Exalted => EquipmentClass::Melee,
        WeaponSlot::Primary if is_kitgun(w) => EquipmentClass::KitgunPrimary,
        WeaponSlot::Secondary if is_kitgun(w) => EquipmentClass::KitgunSecondary,
        WeaponSlot::Primary => EquipmentClass::Primary,
        WeaponSlot::Secondary => EquipmentClass::Secondary,
    }
}

fn slot(id: SlotId, accepts: &[SlotKind], family: Option<ArcaneFamily>, eo: Option<u8>) -> SlotDef {
    SlotDef {
        id,
        accepts: accepts.iter().copied().collect(),
        arcane_family: family,
        element_order: eo,
        fixed: false,
    }
}

/// The slot layout of 09 §2.2 for a class whose row `Rules.slot_layouts` lacks (the mini fixture has four rows): the
/// rows of `data/curated/rules/slot_layout.toml` (T03b), which encode the same table.
pub(crate) fn default_layout(class: EquipmentClass) -> Vec<SlotDef> {
    use ArcaneFamily as F;
    use EquipmentClass as C;
    let mut v = Vec::new();
    if class == C::Warframe {
        v.extend((0..8).map(|i| slot(SlotId::FGen(i), &[SlotKind::General], None, None)));
        v.push(slot(SlotId::FExilus, &[SlotKind::Exilus], None, None));
        v.extend((0..2).map(|i| slot(SlotId::Aura(i), &[SlotKind::Aura], None, None)));
        v.extend((0..2).map(|i| {
            slot(
                SlotId::FArcane(i),
                &[SlotKind::Arcane],
                Some(F::Warframe),
                None,
            )
        }));
        v.extend((0..5).map(|i| slot(SlotId::Shard(i), &[SlotKind::Shard], None, None)));
        v.push(slot(SlotId::Subsumed, &[SlotKind::Subsumed], None, None));
        return v;
    }
    let riven = !matches!(
        class,
        C::ExaltedRanged | C::ExaltedMelee | C::PseudoExaltedMelee | C::Necramech | C::Archmelee
    );
    let general: &[SlotKind] = if riven {
        &[SlotKind::General, SlotKind::Riven]
    } else {
        &[SlotKind::General]
    };
    v.extend((0..8).map(|i| slot(SlotId::Gen(i), general, None, Some(i))));
    let exilus = matches!(
        class,
        C::Primary
            | C::Secondary
            | C::Melee
            | C::KitgunPrimary
            | C::KitgunSecondary
            | C::Zaw
            | C::ExaltedRanged
            | C::ExaltedMelee
    );
    if exilus {
        v.push(slot(SlotId::Exilus, &[SlotKind::Exilus], None, Some(8)));
    }
    if matches!(
        class,
        C::Melee | C::Zaw | C::ExaltedMelee | C::PseudoExaltedMelee
    ) {
        let mut s = slot(SlotId::Stance, &[SlotKind::Stance], None, None);
        s.fixed = matches!(class, C::ExaltedMelee | C::PseudoExaltedMelee);
        v.push(s);
    }
    let arcanes: &[Option<F>] = match class {
        C::Primary => &[Some(F::Primary)],
        C::Secondary => &[Some(F::Secondary)],
        C::Melee | C::ExaltedMelee | C::PseudoExaltedMelee => &[Some(F::Melee)],
        C::KitgunPrimary => &[Some(F::Primary), Some(F::Kitgun)],
        C::KitgunSecondary => &[Some(F::Secondary), Some(F::Kitgun)],
        C::Zaw => &[Some(F::Melee), Some(F::Zaw)],
        C::ExaltedRanged => &[None],
        C::Archgun => &[Some(F::Primary), Some(F::Secondary)],
        _ => &[],
    };
    for (i, f) in arcanes.iter().enumerate() {
        v.push(slot(
            SlotId::Arcane(i as u8),
            &[SlotKind::Arcane],
            *f,
            Some(9),
        ));
    }
    if matches!(class, C::Primary | C::Secondary | C::Melee) {
        v.extend((2..6).map(|t| slot(SlotId::Inc(t), &[SlotKind::IncarnonPerk], None, Some(9))));
    }
    v
}

/// The layout of an equipment class: `Rules.slot_layouts`, else [`default_layout`].
pub(crate) fn layout(gd: &GameData, class: EquipmentClass) -> Cow<'_, [SlotDef]> {
    match gd
        .bundle()
        .rules
        .slot_layouts
        .iter()
        .find(|l| l.class == class)
    {
        Some(l) => Cow::Borrowed(&l.slots),
        None => Cow::Owned(default_layout(class)),
    }
}

/// A tag by name (`Rules.tags`).
pub(crate) fn tag(gd: &GameData, name: &str) -> Option<TagId> {
    gd.bundle()
        .rules
        .tags
        .iter()
        .find(|t| &*t.name == name)
        .map(|t| t.id)
}

/// The name of a tag (its id when the table lacks it).
pub(crate) fn tag_name(gd: &GameData, t: TagId) -> Box<str> {
    gd.bundle()
        .rules
        .tags
        .iter()
        .find(|d| d.id == t)
        .map(|d| d.name.clone())
        .unwrap_or_else(|| t.0.to_string().into())
}

/// The names of the categories of a set (`Rules.categories`).
pub(crate) fn category_names(gd: &GameData, c: CategorySet) -> Vec<&str> {
    gd.bundle()
        .rules
        .categories
        .iter()
        .filter(|d| c.contains(CategorySet::bit(d.bit)))
        .map(|d| &*d.name)
        .collect()
}

/// `stance_tag(c)` of 09 §3.2 for the classes a zaw can have (07 E-7.42).
fn stance_tag(c: MeleeClass) -> Option<&'static str> {
    Some(match c {
        MeleeClass::Dagger => "DAGGERS_STANCE",
        MeleeClass::Machete => "MACHETES_STANCE",
        MeleeClass::Nikana => "NIKANAS_STANCE",
        MeleeClass::Polearm => "POLEARMS_STANCE",
        MeleeClass::Rapier => "RAPIER_STANCE",
        MeleeClass::Scythe => "SCYTHES_STANCE",
        MeleeClass::Staff => "STAVES_STANCE",
        MeleeClass::Sword => "SWORDS_STANCE",
        MeleeClass::HeavyBlade => "HEAVY_BLADE_STANCE",
        MeleeClass::Hammer => "HAMMERS_STANCE",
        _ => return None,
    })
}

/// The weapon of a build with the facts of 09 §2-§3 its rules read.
pub(crate) struct WeaponCtx<'a> {
    pub gd: &'a GameData,
    pub w: &'a Weapon,
    pub layout: Cow<'a, [SlotDef]>,
    pub exalted: bool,
    pub stance_fixed: bool,
    /// tags(W) = W.CompatibilityTags ∪ derived(W) (E-9.5).
    pub tags: SmallVec<[TagId; 8]>,
    /// The Incarnon form is available (E-9.60: line ∧ (native ∨ genesis_installed)).
    pub form_available: bool,
}

impl<'a> WeaponCtx<'a> {
    pub fn new(gd: &'a GameData, b: &Build) -> Option<WeaponCtx<'a>> {
        let w = gd.bundle().weapons.get(b.weapon.idx())?;
        let class = equipment_class(w);
        let layout = layout(gd, class);
        let form_available = w
            .incarnon
            .as_ref()
            .is_some_and(|inc| inc.native || b.genesis_installed);
        let mut tags: SmallVec<[TagId; 8]> = w.compat_tags.iter().copied().collect();
        let mut add = |name: &str| {
            if let Some(t) = tag(gd, name)
                && !tags.contains(&t)
            {
                tags.push(t);
            }
        };
        if semi_only(w, form_available) {
            add("SEMI_AUTO");
        }
        if is_kitgun(w) {
            add("MODULAR_GUN");
        }
        if is_zaw(w)
            && let Some(c) = zaw_class(gd, w, b)
            && let Some(t) = stance_tag(c)
        {
            add(t);
        }
        let stance_fixed = layout.iter().any(|s| s.id == SlotId::Stance && s.fixed)
            || (is_exalted(w) && is_melee(w));
        Some(WeaponCtx {
            gd,
            w,
            layout,
            exalted: is_exalted(w),
            stance_fixed,
            tags,
            form_available,
        })
    }

    /// The layout's definition of a slot.
    pub fn slot_def(&self, id: SlotId) -> Option<&SlotDef> {
        self.layout.iter().find(|s| s.id == id)
    }

    pub fn has_tag(&self, t: TagId) -> bool {
        self.tags.contains(&t)
    }

    /// The mod slot types (PE `type`) a mod in a general or exilus slot of the weapon may have (E-9.4 `pe_type_ok`).
    pub fn mod_slot_types(&self) -> SmallVec<[ModSlotType; 3]> {
        match self.w.slot {
            WeaponSlot::Primary => smallvec![ModSlotType::Primary],
            WeaponSlot::Secondary => smallvec![ModSlotType::Secondary],
            WeaponSlot::Melee => smallvec![ModSlotType::Melee],
            WeaponSlot::ArchGun => smallvec![ModSlotType::ArchGun],
            WeaponSlot::ArchMelee => smallvec![ModSlotType::ArchMelee],
            WeaponSlot::Exalted | WeaponSlot::Companion => {
                if is_melee(self.w) || self.w.melee.is_some() {
                    smallvec![ModSlotType::Melee]
                } else {
                    match ranged_side(self.gd, self.w) {
                        Some(t) => smallvec![t],
                        None => smallvec![ModSlotType::Primary, ModSlotType::Secondary],
                    }
                }
            }
        }
    }

    /// The arcane family of an arcane slot (E-9.30); a slot without one (exalted ranged weapons: "as their slot
    /// class") takes the weapon's side, or either side when the data does not tell.
    pub fn arcane_families(&self, id: SlotId) -> SmallVec<[ArcaneFamily; 2]> {
        match self.slot_def(id).and_then(|s| s.arcane_family) {
            Some(f) => smallvec![f],
            None => match ranged_side(self.gd, self.w) {
                Some(ModSlotType::Secondary) => smallvec![ArcaneFamily::Secondary],
                Some(ModSlotType::Primary) => smallvec![ArcaneFamily::Primary],
                _ if is_melee(self.w) => smallvec![ArcaneFamily::Melee],
                _ => smallvec![ArcaneFamily::Primary, ArcaneFamily::Secondary],
            },
        }
    }

    /// Umbra Forma is allowed on the item (09 §6.1: warframes and melee weapons, Deconstructor).
    pub fn umbra_item(&self) -> bool {
        is_melee(self.w) || (self.w.slot == WeaponSlot::Companion && self.w.melee.is_some())
    }
}

/// Primary or secondary side of a ranged weapon whose slot does not say (exalted and robotic weapons): its class, else
/// its category names.
pub(crate) fn ranged_side(gd: &GameData, w: &Weapon) -> Option<ModSlotType> {
    match w.slot {
        WeaponSlot::Primary => return Some(ModSlotType::Primary),
        WeaponSlot::Secondary => return Some(ModSlotType::Secondary),
        _ => {}
    }
    match w.class {
        WeaponClass::Rifle
        | WeaponClass::Shotgun
        | WeaponClass::Sniper
        | WeaponClass::Bow
        | WeaponClass::Launcher
        | WeaponClass::Speargun => return Some(ModSlotType::Primary),
        WeaponClass::Pistol
        | WeaponClass::DualPistols
        | WeaponClass::Thrown
        | WeaponClass::ShotgunSidearm
        | WeaponClass::DualShotguns
        | WeaponClass::Tome => return Some(ModSlotType::Secondary),
        _ => {}
    }
    let names = category_names(gd, w.categories);
    let has = |list: &[&str]| names.iter().any(|n| list.contains(n));
    if has(&["Pistol", "Secondary", "Tome", "Thrown"]) {
        Some(ModSlotType::Secondary)
    } else if has(&[
        "Primary",
        "Rifle",
        "Shotgun",
        "Sniper",
        "Bow",
        "Assault Rifle",
    ]) {
        Some(ModSlotType::Primary)
    } else {
        None
    }
}

/// 09 E-9.6 `semi_only(W)`: every trigger of every attack the build can use is Semi-Auto (the Incarnon-form attacks
/// only while evolution I is available; Duplex and Active are not Semi-Auto, OQ-907).
pub(crate) fn semi_only(w: &Weapon, form_available: bool) -> bool {
    let mut any = false;
    for a in &w.attacks {
        if a.roles.contains(AttackRoles::INCARNON_FORM) && !form_available {
            continue;
        }
        if a.synthesized.is_some() {
            continue;
        }
        any = true;
        if a.fire.trigger != Trigger::Semi {
            return false;
        }
    }
    any
}

/// The melee class of an assembled zaw (07 E-7.42: the strike's class for the grip's hand type).
fn zaw_class(gd: &GameData, w: &Weapon, b: &Build) -> Option<MeleeClass> {
    let m = &gd.bundle().modular;
    let strike = m.strikes.get(w.modular.as_ref()?.base as usize)?;
    let (grip, _) = b.variant.zaw?;
    let hand = m.grips.get(grip as usize)?.hand?;
    Some(strike.class[usize::from(hand == ZawHand::TwoHanded)])
}

/// The family of an arcane (09 E-9.30 `fam(a)`); `None` for arcanes no slot of this tool takes.
pub(crate) fn arcane_family(it: &Item) -> Option<ArcaneFamily> {
    match it.kind {
        ItemKind::FrameArcane => Some(ArcaneFamily::Warframe),
        ItemKind::WeaponArcane { class } => match class {
            ArcaneClass::Primary
            | ArcaneClass::Bow
            | ArcaneClass::Shotgun
            | ArcaneClass::Sniper => Some(ArcaneFamily::Primary),
            ArcaneClass::Secondary | ArcaneClass::Pistol | ArcaneClass::Akimbo => {
                Some(ArcaneFamily::Secondary)
            }
            ArcaneClass::Melee => Some(ArcaneFamily::Melee),
            ArcaneClass::Kitgun => Some(ArcaneFamily::Kitgun),
            ArcaneClass::Zaw => Some(ArcaneFamily::Zaw),
            ArcaneClass::Frame => Some(ArcaneFamily::Warframe),
            ArcaneClass::ArchGun => None,
        },
        _ => None,
    }
}

/// Why a mod does not fit a weapon (E-9.8), in the order the predicates are tested.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CompatFail {
    /// E-9.4.
    Type,
    /// E-9.5 (the tag named).
    Tags(Option<TagId>),
    /// E-9.6.
    Semi,
    /// E-9.7.
    Magazine,
}

/// 09 E-9.8 `compatible(m, W)` for a general or exilus weapon mod.
pub(crate) fn mod_compat(cx: &WeaponCtx<'_>, b: &Build, it: &Item) -> Result<(), CompatFail> {
    let c = &it.compat;
    let w = cx.w;
    // E-9.4: pe_type_ok ∧ norm_type(Type) ∈ nodes(W).
    let pe_ok = c
        .slot_type
        .is_some_and(|t| cx.mod_slot_types().contains(&t));
    let node_ok = c.categories.intersects(w.categories) || c.weapons.contains(&w.id);
    if !pe_ok || !node_ok {
        return Err(CompatFail::Type);
    }
    // E-9.5 with X-EXALT; the Cannonade rule acts through the derived SEMI_AUTO tag (E-9.6).
    let semi = tag(cx.gd, "SEMI_AUTO");
    if !c.tags.is_empty() && !c.tags.iter().any(|t| cx.has_tag(*t)) {
        return Err(if semi.is_some_and(|s| c.tags.contains(&s)) {
            CompatFail::Semi
        } else {
            CompatFail::Tags(c.tags.first().copied())
        });
    }
    if c.trigger == Some(Trigger::Semi) && !semi_only(w, cx.form_available) {
        return Err(CompatFail::Semi);
    }
    let power = tag(cx.gd, "POWER_WEAPON");
    let lifted = cx.exalted
        && match &c.exalted_lift {
            ExaltedLift::None => false,
            ExaltedLift::AllExalted => true,
            ExaltedLift::Only(list) => list.contains(&w.id),
        };
    if let Some(t) = c
        .forbid_tags
        .iter()
        .find(|t| cx.has_tag(**t) && !(lifted && Some(**t) == power))
    {
        return Err(CompatFail::Tags(Some(*t)));
    }
    if cx.exalted
        && let Some(t) = c.exalt_req.iter().find(|t| cx.has_tag(**t))
    {
        return Err(CompatFail::Tags(Some(*t)));
    }
    // E-9.7 (Synth Charge): the base magazine, for a kitgun the assembled Mag0 of 06 E-6.30.
    if let Some(min) = c.min_base_magazine
        && !c.magazine_exempt.contains(&w.id)
        && base_magazine(cx.gd, w, b) < min
    {
        return Err(CompatFail::Magazine);
    }
    Ok(())
}

/// `Mag0(W)` of 09 E-9.7: the weapon record's magazine; for a kitgun the chamber's `Magazine[loader tier]` (06 E-6.30;
/// 0 without a loader, the chamber record's placeholder).
pub(crate) fn base_magazine(gd: &GameData, w: &Weapon, b: &Build) -> f64 {
    if is_kitgun(w)
        && let Some(m) = &w.modular
    {
        let t = &gd.bundle().modular;
        let tier = b
            .variant
            .kitgun
            .and_then(|(_, loader)| t.loaders.get(loader as usize))
            .and_then(|l| l.magazine_tier.as_ref());
        return t
            .chambers
            .get(m.base as usize)
            .zip(tier)
            .and_then(|(c, tier)| c.magazine_by_tier.get(tier).copied())
            .unwrap_or(0.0);
    }
    w.magazine.as_ref().map_or(0.0, |m| m.size)
}

/// 09 E-9.8 for a stance mod: a melee weapon whose tags meet the stance's `CompatibilityTags` (Garuda Talons: any
/// claw stance). A stance without tags is matched by its compatibility categories (the mini fixture's Blind Justice
/// carries the `Nikanas` category and no tag); a stance with neither, such as a beast posture, never fits.
pub(crate) fn stance_compat(cx: &WeaponCtx<'_>, it: &Item) -> Result<(), CompatFail> {
    if !is_melee(cx.w) {
        return Err(CompatFail::Type);
    }
    let c = &it.compat;
    if !c.tags.is_empty() {
        if c.tags.iter().any(|t| cx.has_tag(*t)) {
            return Ok(());
        }
        return Err(CompatFail::Tags(c.tags.first().copied()));
    }
    if c.categories.intersects(cx.w.categories) || c.weapons.contains(&cx.w.id) {
        Ok(())
    } else {
        Err(CompatFail::Tags(None))
    }
}
