//! Stable keys (pipeline.md §5.3 "Stable keys"; domain-model.md §2, AD-18, API-5): append-only and global. A
//! uniqueName keeps its key forever; new uniqueNames get the next integer (in uniqueName order, so a build is
//! reproducible); removed ones keep their key in the retired list; a key is never reused. A uniqueName that comes back
//! takes its retired key again. The in-app refresh (`StableKeySource::Embedded`) never assigns global keys: new
//! uniqueNames get session-local keys ≥ `LOCAL_KEY_BASE`.

use std::collections::{BTreeMap, BTreeSet};
use wfd_model::{LOCAL_KEY_BASE, StableKey, UniqueName};

/// The key tables of one build.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyTables {
    /// Live keys, sorted by key.
    pub live: Vec<(StableKey, UniqueName)>,
    /// Retired keys, sorted by key; disjoint from `live`.
    pub retired: Vec<(StableKey, UniqueName)>,
    /// uniqueNames that had no key before this build (`Report.new_items`).
    pub new: Vec<UniqueName>,
}

impl KeyTables {
    /// The key of a uniqueName (live).
    pub fn map(&self) -> BTreeMap<UniqueName, StableKey> {
        self.live.iter().map(|(k, u)| (u.clone(), *k)).collect()
    }
}

/// Assigns keys to `names` (the uniqueNames of every record of the build) from the previous tables `prev_live` and
/// `prev_retired`. `global`: the developer build (next free global key); otherwise session-local keys.
pub fn assign_keys(
    names: &BTreeSet<UniqueName>,
    prev_live: &[(StableKey, UniqueName)],
    prev_retired: &[(StableKey, UniqueName)],
    global: bool,
) -> KeyTables {
    let mut known: BTreeMap<&UniqueName, StableKey> = BTreeMap::new();
    let mut max_global = 0u32;
    let mut max_local = LOCAL_KEY_BASE - 1;
    for (k, u) in prev_live.iter().chain(prev_retired) {
        known.entry(u).or_insert(*k);
        if k.0 < LOCAL_KEY_BASE {
            max_global = max_global.max(k.0);
        } else {
            max_local = max_local.max(k.0);
        }
    }
    let mut out = KeyTables::default();
    for u in names {
        let k = match known.get(u) {
            Some(k) => *k,
            None => {
                out.new.push(u.clone());
                if global {
                    max_global += 1;
                    StableKey(max_global)
                } else {
                    max_local += 1;
                    StableKey(max_local)
                }
            }
        };
        out.live.push((k, u.clone()));
    }
    let live: BTreeSet<&UniqueName> = names.iter().collect();
    let mut retired_seen = BTreeSet::new();
    for (k, u) in prev_live.iter().chain(prev_retired) {
        if !live.contains(u) && retired_seen.insert(*k) {
            out.retired.push((*k, u.clone()));
        }
    }
    out.live.sort_by_key(|(k, _)| *k);
    out.retired.sort_by_key(|(k, _)| *k);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn set(v: &[&str]) -> BTreeSet<UniqueName> {
        v.iter().map(|s| UniqueName::from(*s)).collect()
    }

    #[test]
    fn removed_items_retire_and_return() {
        let a = assign_keys(&set(&["/a", "/b", "/c"]), &[], &[], true);
        assert_eq!(
            a.live.iter().map(|(k, _)| k.0).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        let b = assign_keys(&set(&["/a", "/c", "/d"]), &a.live, &a.retired, true);
        assert_eq!(b.retired, [(StableKey(2), UniqueName::from("/b"))]);
        assert_eq!(b.map()[&UniqueName::from("/d")], StableKey(4));
        let c = assign_keys(&set(&["/a", "/b", "/c", "/d"]), &b.live, &b.retired, true);
        assert_eq!(c.map()[&UniqueName::from("/b")], StableKey(2));
        assert!(c.retired.is_empty());
        // Session-local keys for an in-app refresh.
        let d = assign_keys(&set(&["/a", "/e"]), &c.live, &c.retired, false);
        assert!(d.map()[&UniqueName::from("/e")].0 >= LOCAL_KEY_BASE);
        assert_eq!(d.map()[&UniqueName::from("/a")], StableKey(1));
    }

    proptest! {
        /// Over simulated updates (each a random subset of a fixed universe), a uniqueName keeps one key forever and
        /// no key ever names two uniqueNames; the live and retired lists stay disjoint (testing.md §4).
        #[test]
        fn keys_are_never_reused(updates in proptest::collection::vec(proptest::collection::btree_set(0u8..24, 0..24), 1..12)) {
            let mut live: Vec<(StableKey, UniqueName)> = Vec::new();
            let mut retired: Vec<(StableKey, UniqueName)> = Vec::new();
            let mut seen: BTreeMap<UniqueName, StableKey> = BTreeMap::new();
            let mut owner: BTreeMap<StableKey, UniqueName> = BTreeMap::new();
            for u in updates {
                let names: BTreeSet<UniqueName> = u.iter().map(|i| UniqueName::from(format!("/x/{i}").as_str())).collect();
                let t = assign_keys(&names, &live, &retired, true);
                for (k, n) in t.live.iter().chain(&t.retired) {
                    if let Some(old) = seen.get(n) { prop_assert_eq!(old, k); }
                    if let Some(o) = owner.get(k) { prop_assert_eq!(o, n); }
                    seen.insert(n.clone(), *k);
                    owner.insert(*k, n.clone());
                }
                let lk: BTreeSet<StableKey> = t.live.iter().map(|(k, _)| *k).collect();
                prop_assert!(t.retired.iter().all(|(k, _)| !lk.contains(k)));
                prop_assert_eq!(t.live.len(), names.len());
                live = t.live;
                retired = t.retired;
            }
        }
    }
}
