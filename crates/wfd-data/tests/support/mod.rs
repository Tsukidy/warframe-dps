//! Test bundles: the mini fixture plus synthetic records built for one test (a weapon or mod that the fixture lacks,
//! described by the fields spec 09 reads). The extended bundle goes through the real codec and loader
//! (`encode_bundle` → `GameData::from_bytes`), so every record passes the reference validator.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use wfd_data::{GameData, encode_bundle};
use wfd_model::*;

pub fn mini_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/mini")
}

pub fn mini() -> GameData {
    GameData::from_json_dir(&mini_dir()).unwrap_or_else(|e| panic!("{}: {e}", mini_dir().display()))
}

/// A bundle under construction.
pub struct Fx {
    pub b: Bundle,
}

impl Fx {
    pub fn mini() -> Fx {
        Fx {
            b: mini().bundle().clone(),
        }
    }

    pub fn gd(&self) -> GameData {
        GameData::from_bytes(&encode_bundle(&self.b)).expect("the test bundle validates")
    }

    fn next_key(&self) -> StableKey {
        StableKey(
            self.b
                .stable_keys
                .iter()
                .map(|(k, _)| k.0)
                .max()
                .unwrap_or(0)
                + 1,
        )
    }

    fn register(&mut self, un: &UniqueName, name: &str) -> StableKey {
        let k = self.next_key();
        self.b.stable_keys.push((k, un.clone()));
        self.b
            .names
            .0
            .entry("en".into())
            .or_default()
            .insert(NameKey(un.0.clone()), name.into());
        k
    }

    pub fn weapon_id(&self, un_suffix: &str) -> WeaponId {
        self.b
            .weapons
            .iter()
            .find(|w| w.unique_name.as_str().ends_with(un_suffix))
            .unwrap_or_else(|| panic!("no weapon {un_suffix}"))
            .id
    }

    pub fn item_id(&self, un_suffix: &str) -> ItemId {
        self.b
            .items
            .iter()
            .find(|i| i.unique_name.as_str().ends_with(un_suffix))
            .unwrap_or_else(|| panic!("no item {un_suffix}"))
            .id
    }

    pub fn frame_id(&self, un_suffix: &str) -> FrameId {
        self.b
            .frames
            .iter()
            .find(|f| f.unique_name.as_str().ends_with(un_suffix))
            .unwrap_or_else(|| panic!("no frame {un_suffix}"))
            .id
    }

    /// Gives the mini fixture's Blind Justice (`KatanaCmbThreeMeleeTree`) the `NIKANAS_STANCE` tag its real record
    /// carries. The fixture record lacks it (CONTRACTS.md T04-1, request to T03), and 09 E-9.8 matches stances by tag
    /// only, so without it Blind Justice fits no weapon. An extension file cannot add a field to an existing record.
    pub fn tag_blind_justice(&mut self) -> ItemId {
        let tag = self.tag("NIKANAS_STANCE");
        let bj = self.item_id("MeleeTrees/KatanaCmbThreeMeleeTree");
        let tags = &mut self.b.items[bj.idx()].compat.tags;
        if !tags.contains(&tag) {
            tags.push(tag);
        }
        bj
    }

    /// A tag by name, added to `Rules.tags` when missing.
    pub fn tag(&mut self, name: &str) -> TagId {
        if let Some(t) = self.b.rules.tags.iter().find(|t| &*t.name == name) {
            return t.id;
        }
        let id = TagId(self.b.rules.tags.len() as u16);
        self.b.rules.tags.push(TagDef {
            id,
            name: name.into(),
        });
        id
    }

    pub fn tags(&mut self, names: &[&str]) -> Vec<TagId> {
        names.iter().map(|n| self.tag(n)).collect()
    }

    /// A category set by names, adding categories to `Rules.categories` when missing.
    pub fn cats(&mut self, names: &[&str]) -> CategorySet {
        let mut set = CategorySet::empty();
        for n in names {
            let bit = match self.b.rules.categories.iter().find(|c| &*c.name == *n) {
                Some(c) => c.bit,
                None => {
                    let bit = self
                        .b
                        .rules
                        .categories
                        .iter()
                        .map(|c| c.bit + 1)
                        .max()
                        .unwrap_or(0);
                    self.b.rules.categories.push(CategoryDef {
                        bit,
                        name: (*n).into(),
                        label: None,
                    });
                    bit
                }
            };
            set |= CategorySet::bit(bit);
        }
        set
    }

    /// A copy of the weapon `base` (a uniqueName suffix of the mini fixture) named `name`, changed by `f`.
    pub fn weapon(
        &mut self,
        base: &str,
        name: &str,
        f: impl FnOnce(&mut Weapon, &mut Fx),
    ) -> WeaponId {
        let mut w = self.b.weapons[self.weapon_id(base).idx()].clone();
        let un = UniqueName::new(format!("wfd:test/weapon/{name}"));
        w.id = WeaponId(self.b.weapons.len() as u32);
        w.key = self.register(&un, name);
        w.name = NameKey(un.0.clone());
        w.unique_name = un;
        f(&mut w, self);
        let id = w.id;
        self.b.weapons.push(w);
        id
    }

    /// A copy of the item `base` named `name` with no set, exclusions or effects, changed by `f`.
    pub fn item(&mut self, base: &str, name: &str, f: impl FnOnce(&mut Item, &mut Fx)) -> ItemId {
        let mut it = self.b.items[self.item_id(base).idx()].clone();
        let un = UniqueName::new(format!("wfd:test/item/{name}"));
        it.id = ItemId(self.b.items.len() as u32);
        it.key = self.register(&un, name);
        it.name = NameKey(un.0.clone());
        it.unique_name = un;
        it.set = None;
        it.incompat = Default::default();
        it.effects = Vec::new();
        it.params = Vec::new();
        f(&mut it, self);
        let id = it.id;
        self.b.items.push(it);
        id
    }

    /// A general weapon mod (a copy of Serration): PE type, compatibility categories, drain and polarity.
    pub fn wmod(
        &mut self,
        name: &str,
        slot_type: ModSlotType,
        cats: &[&str],
        base_drain: i8,
        max_rank: u8,
        polarity: Option<Polarity>,
    ) -> ItemId {
        let cats = self.cats(cats);
        self.item("Rifle/WeaponDamageAmountMod", name, |it, _| {
            it.compat = CompatRule {
                slot_type: Some(slot_type),
                categories: cats,
                ..CompatRule::default()
            };
            it.base_drain = base_drain;
            it.max_rank = max_rank;
            it.polarity = polarity;
            it.kind = ItemKind::WeaponMod {
                exilus: false,
                augment_of: None,
            };
        })
    }

    /// A rifle mod of drain `base_drain` at maximum rank `max_rank`.
    pub fn rifle_mod(
        &mut self,
        name: &str,
        base_drain: i8,
        max_rank: u8,
        polarity: Polarity,
    ) -> ItemId {
        self.wmod(
            name,
            ModSlotType::Primary,
            &["Rifle"],
            base_drain,
            max_rank,
            Some(polarity),
        )
    }

    /// A warframe mod (a copy of Vigilante Vigor).
    pub fn frame_mod(
        &mut self,
        name: &str,
        base_drain: i8,
        max_rank: u8,
        polarity: Polarity,
    ) -> ItemId {
        let cats = self.cats(&["Warframe"]);
        self.item("Vigilante/WarframeVigilanteVigorMod", name, |it, _| {
            it.compat = CompatRule {
                slot_type: Some(ModSlotType::Warframe),
                categories: cats,
                ..CompatRule::default()
            };
            it.base_drain = base_drain;
            it.max_rank = max_rank;
            it.polarity = Some(polarity);
            it.kind = ItemKind::FrameMod { exilus: false };
        })
    }

    /// An aura mod (a copy of Corrosive Projection).
    pub fn aura(&mut self, name: &str, base_drain: i8, max_rank: u8, polarity: Polarity) -> ItemId {
        self.item("Aura/EnemyArmorReductionAuraMod", name, |it, _| {
            it.base_drain = base_drain;
            it.max_rank = max_rank;
            it.polarity = Some(polarity);
        })
    }

    /// A weapon arcane of `class` (a copy of Primary Merciless).
    pub fn arcane(
        &mut self,
        name: &str,
        class: ArcaneClass,
        max_rank: u8,
        forbid: &[&str],
    ) -> ItemId {
        let forbid = self.tags(forbid);
        self.item("Offensive/PrimaryDamagePerAmmoOnReload", name, |it, _| {
            it.kind = ItemKind::WeaponArcane { class };
            it.max_rank = max_rank;
            it.compat.forbid_tags = forbid.into_iter().collect();
        })
    }
}

/// An empty build of a weapon (every default of 09 §2.1).
pub fn build(gd: &GameData, w: WeaponId) -> Build {
    let wr = &gd.bundle().weapons[w.idx()];
    Build {
        weapon: w,
        item: WeaponItem {
            rank: wr.max_rank,
            catalyst: true,
            capacity_override: None,
            polarities: BTreeMap::new(),
        },
        variant: Variant::default(),
        r#gen: Default::default(),
        exilus: Slot::Empty,
        stance: None,
        stance_rank: None,
        combo: ComboType::Neutral,
        arcanes: [None, None],
        genesis_installed: wr.incarnon.is_some(),
        incarnon: [None; 4],
        frame: FrameLoadout::default(),
        companion_set_mods: Default::default(),
        companion_kind: CompanionKind::None,
    }
}

/// A mod slot at maximum rank.
pub fn at_max(gd: &GameData, item: ItemId) -> Slot {
    Slot::Mod {
        item,
        rank: gd.bundle().items[item.idx()].max_rank,
        params: Default::default(),
    }
}

/// A mod pick at maximum rank.
pub fn pick(gd: &GameData, item: ItemId) -> Pick {
    Pick::Mod {
        item,
        rank: gd.bundle().items[item.idx()].max_rank,
        params: Default::default(),
    }
}

/// A scenario against the mini fixture's first enemy with every default.
pub fn scenario(gd: &GameData) -> Scenario {
    let input: CalcInput = serde_json::from_str(
        &std::fs::read_to_string(mini_dir().join("../scenarios/braton_prime_lancer_l100_sp.json"))
            .unwrap(),
    )
    .unwrap();
    let (r, _) = gd.resolve(&input).unwrap();
    let mut s = r.scenario;
    s.toggles = Toggles::default();
    s.buffs.clear();
    s.custom.clear();
    s
}

/// The rule keys of a violation list.
pub fn keys(vs: &[Violation]) -> Vec<&str> {
    vs.iter().map(|v| v.key.as_str()).collect()
}

/// A riven trait definition of the tests (04 §8.3 coefficients as the TV rows give them).
pub fn trait_def(id: &str, input: RivenUnit, coeff: &[(RivenColumn, f64)]) -> RivenTraitDef {
    RivenTraitDef {
        id: id.into(),
        pe_tag: None,
        input,
        classes: Default::default(),
        template: None,
        label: None,
        coeff: coeff.iter().copied().collect(),
        sign: RivenSign::Any,
        spliced: false,
        recipes: Vec::new(),
        inspiration_key: None,
        vintage_companion: false,
    }
}
