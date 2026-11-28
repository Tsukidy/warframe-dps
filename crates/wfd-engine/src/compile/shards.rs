//! Archon shards (09 §9; Violet scaling, `Per::ShardCount` finalizer at L2). Owner: T06.
//!
//! The shard counts of a build feed `Per::ShardCount` (Violet scaling: N = Crimson + Azure + Violet shards, the shard
//! itself included, 01 §4.10.2, `F:buffs` §5); normal and Tauforged shards count alike.

use wfd_model::{Build, Bundle, ItemKind};

use crate::compile::lower::shard_index;

/// Equipped shards per colour ([`crate::compile::lower::StaticCtx::shards`] order).
pub fn shard_counts(b: &Bundle, build: &Build) -> [u8; 6] {
    let mut out = [0u8; 6];
    for p in build.frame.shards.iter().flatten() {
        if let Some(ItemKind::Shard { color, .. }) = b.items.get(p.item.idx()).map(|i| &i.kind) {
            let c = &mut out[shard_index(*color)];
            *c = c.saturating_add(1);
        }
    }
    out
}
