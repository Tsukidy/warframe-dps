//! Name lookup over a bundle for link import and export: the inspiration's names → our records, and back. The order of
//! the lookup is documented in `data/curated/aliases/inspiration.toml` (alias table, then `inspiration_name`, then the
//! English name).

use super::aliases::Aliases;
use std::collections::BTreeMap;
use wfd_model::{
    Bundle, Enemy, Item, ItemKind, ModularPart, ModularPartKind, NameKey, StableKey, Weapon,
};

/// Item kinds a link slot accepts (09 §2.4 slot table; `I:feat` §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotKind {
    /// `m.0` … `m.8`: weapon mods (the riven is handled apart).
    WeaponMod,
    /// `m.9`.
    Stance,
    /// `m.10`, `m.28`, `m.29`.
    WeaponArcane,
    /// `m.11`, `m.12`.
    FrameArcane,
    /// `m.13` … `m.16`.
    FrameMod,
    /// `m.17`.
    Aura,
}

impl SlotKind {
    fn accepts(self, k: &ItemKind) -> bool {
        matches!(
            (self, k),
            (SlotKind::WeaponMod, ItemKind::WeaponMod { .. })
                | (SlotKind::Stance, ItemKind::Stance { .. })
                | (SlotKind::WeaponArcane, ItemKind::WeaponArcane { .. })
                | (SlotKind::FrameArcane, ItemKind::FrameArcane)
                | (SlotKind::FrameMod, ItemKind::FrameMod { .. })
                | (SlotKind::Aura, ItemKind::Aura)
        )
    }
}

/// Normalized form of a name for the case-insensitive step: lower case, inner whitespace runs collapsed, trimmed,
/// typographic apostrophes as `'`.
pub fn norm(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['\u{2019}', '\u{2018}'], "'")
        .to_lowercase()
}

/// Indexes of one bundle.
pub struct Names<'a> {
    pub b: &'a Bundle,
    pub aliases: &'a Aliases,
    en: Option<&'a BTreeMap<NameKey, Box<str>>>,
    weapons_by_un: BTreeMap<&'a str, &'a Weapon>,
    items_by_un: BTreeMap<&'a str, &'a Item>,
    enemies_by_un: BTreeMap<&'a str, &'a Enemy>,
    parts_by_un: BTreeMap<&'a str, (ModularPartKind, u16, &'a ModularPart)>,
    /// StableKey → uniqueName of every live key (for `x` and export).
    key_un: BTreeMap<StableKey, &'a str>,
}

impl<'a> Names<'a> {
    pub fn new(b: &'a Bundle, aliases: &'a Aliases) -> Self {
        let mut parts_by_un = BTreeMap::new();
        for (list, kind) in [
            (&b.modular.grips, None),
            (&b.modular.loaders, Some(ModularPartKind::KitgunLoader)),
            (&b.modular.links, Some(ModularPartKind::ZawLink)),
        ] {
            for (i, p) in list.iter().enumerate() {
                let i = u16::try_from(i).unwrap_or(u16::MAX);
                parts_by_un.insert(p.unique_name.as_str(), (kind.unwrap_or(p.kind), i, p));
            }
        }
        Names {
            b,
            aliases,
            en: b.names.0.get("en"),
            weapons_by_un: b
                .weapons
                .iter()
                .map(|w| (w.unique_name.as_str(), w))
                .collect(),
            items_by_un: b
                .items
                .iter()
                .map(|i| (i.unique_name.as_str(), i))
                .collect(),
            enemies_by_un: b
                .enemies
                .iter()
                .map(|e| (e.unique_name.as_str(), e))
                .collect(),
            parts_by_un,
            key_un: b
                .stable_keys
                .iter()
                .map(|(k, u)| (*k, u.as_str()))
                .collect(),
        }
    }

    /// The English name of a name key.
    pub fn english(&self, k: &NameKey) -> Option<&'a str> {
        self.en.and_then(|m| m.get(k)).map(|s| &**s)
    }

    /// The uniqueName of a live key.
    pub fn unique_name(&self, k: StableKey) -> Option<&'a str> {
        self.key_un.get(&k).copied()
    }

    /// Records whose English name matches `name` exactly, else after [`norm`].
    fn by_english<T>(
        &self,
        name: &str,
        all: impl Iterator<Item = (&'a NameKey, T)> + Clone,
    ) -> Vec<T> {
        let exact: Vec<T> = all
            .clone()
            .filter(|(k, _)| self.english(k) == Some(name))
            .map(|(_, t)| t)
            .collect();
        if !exact.is_empty() {
            return exact;
        }
        let n = norm(name);
        all.filter(|(k, _)| self.english(k).is_some_and(|e| norm(e) == n))
            .map(|(_, t)| t)
            .collect()
    }

    /// `w`: the weapon of an inspiration weapon name.
    pub fn weapon(&self, name: &str) -> Option<&'a Weapon> {
        if let Some(w) = self
            .aliases
            .weapons
            .get(name)
            .and_then(|u| self.weapons_by_un.get(u.as_str()))
        {
            return Some(w);
        }
        let mut found = self.by_english(name, self.b.weapons.iter().map(|w| (&w.name, w)));
        found.sort_by_key(|w| w.key);
        found.into_iter().next()
    }

    /// `e`: the enemy of an inspiration enemy name.
    pub fn enemy(&self, name: &str) -> Option<&'a Enemy> {
        if let Some(e) = self
            .aliases
            .enemies
            .get(name)
            .and_then(|u| self.enemies_by_un.get(u.as_str()))
        {
            return Some(e);
        }
        let mut found = self.by_english(name, self.b.enemies.iter().map(|e| (&e.name, e)));
        found.sort_by_key(|e| e.key);
        found.into_iter().next()
    }

    /// `m.<slot>`: the item of a mod, arcane, stance or aura name for a slot of `kind`.
    pub fn item(&self, name: &str, kind: SlotKind) -> Option<&'a Item> {
        if let Some(i) = self
            .aliases
            .items
            .get(name)
            .and_then(|u| self.items_by_un.get(u.as_str()))
        {
            return Some(i);
        }
        let of_kind = |i: &&Item| kind.accepts(&i.kind);
        let mut by_insp: Vec<&Item> = self
            .b
            .items
            .iter()
            .filter(of_kind)
            .filter(|i| i.inspiration_name.as_deref() == Some(name))
            .collect();
        if by_insp.is_empty() {
            let n = norm(name);
            by_insp = self
                .b
                .items
                .iter()
                .filter(of_kind)
                .filter(|i| i.inspiration_name.as_deref().is_some_and(|x| norm(x) == n))
                .collect();
        }
        if let Some(i) = best_item(by_insp) {
            return Some(i);
        }
        let found = self.by_english(
            name,
            self.b.items.iter().filter(of_kind).map(|i| (&i.name, i)),
        );
        best_item(found)
    }

    /// `m.23` … `m.27`: the shard item and whether the name is the tauforged one.
    pub fn shard(&self, name: &str) -> Option<(&'a Item, bool)> {
        for a in &self.aliases.shard {
            if a.name == name
                && let Some(i) = self.items_by_un.get(a.unique_name.as_str())
            {
                return Some((i, a.tauforged));
            }
        }
        let is_shard = |i: &&Item| matches!(i.kind, ItemKind::Shard { .. });
        let mut found: Vec<&Item> = self
            .b
            .items
            .iter()
            .filter(is_shard)
            .filter(|i| i.inspiration_name.as_deref() == Some(name))
            .collect();
        if found.is_empty() {
            found = self.by_english(
                name,
                self.b.items.iter().filter(is_shard).map(|i| (&i.name, i)),
            );
        }
        best_item(found).map(|i| (i, false))
    }

    /// The shard name the inspiration uses for a shard item (plain or tauforged).
    pub fn shard_name(&self, item: &Item, tauforged: bool) -> Option<String> {
        if let Some(a) = self
            .aliases
            .shard
            .iter()
            .find(|a| a.unique_name == item.unique_name.as_str() && a.tauforged == tauforged)
        {
            return Some(a.name.clone());
        }
        if tauforged {
            return None;
        }
        item.inspiration_name
            .as_deref()
            .or_else(|| self.english(&item.name))
            .map(str::to_owned)
    }

    /// `z.*`, `k.*`: a modular part of a kind by name; the index into its `ModularTables` list.
    pub fn part(&self, name: &str, kind: ModularPartKind) -> Option<(u16, &'a ModularPart)> {
        if let Some((k, i, p)) = self
            .aliases
            .parts
            .get(name)
            .and_then(|u| self.parts_by_un.get(u.as_str()))
            && *k == kind
        {
            return Some((*i, p));
        }
        let list = match kind {
            ModularPartKind::KitgunGrip | ModularPartKind::ZawGrip => &self.b.modular.grips,
            ModularPartKind::KitgunLoader => &self.b.modular.loaders,
            ModularPartKind::ZawLink => &self.b.modular.links,
        };
        let found = self.by_english(
            name,
            list.iter()
                .enumerate()
                .filter(|(_, p)| p.kind == kind)
                .map(|(i, p)| (&p.name, (u16::try_from(i).unwrap_or(u16::MAX), p))),
        );
        found.into_iter().min_by_key(|(_, p)| p.key)
    }

    /// The part with this key.
    pub fn part_by_key(&self, key: StableKey) -> Option<(ModularPartKind, &'a ModularPart)> {
        self.parts_by_un
            .values()
            .find(|(_, _, p)| p.key == key)
            .map(|(k, _, p)| (*k, *p))
    }

    /// The inspiration's name for a record: the reverse entry of an alias table, else `inspiration_name` (items),
    /// else the English name.
    pub fn link_name(
        &self,
        table: &BTreeMap<String, String>,
        unique_name: &str,
        inspiration_name: Option<&str>,
        name: &NameKey,
    ) -> Option<String> {
        table
            .iter()
            .find(|(_, u)| u.as_str() == unique_name)
            .map(|(n, _)| n.clone())
            .or_else(|| inspiration_name.map(str::to_owned))
            .or_else(|| self.english(name).map(str::to_owned))
    }
}

/// The preferred one of several items with the same name: highest max rank, then smallest StableKey.
fn best_item(mut found: Vec<&Item>) -> Option<&Item> {
    found.sort_by(|a, b| b.max_rank.cmp(&a.max_rank).then(a.key.cmp(&b.key)));
    found.into_iter().next()
}
