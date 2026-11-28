//! Set bonuses (09 E-9.40 counting, active weapon rule; `Per::SetPiece` finalizer at L2). The count is
//! `wfd_model::sets::set_counts(bundle, build)`, the one implementation of 09 E-9.40 that `wfd-data`'s
//! `legality::set_counts` also delegates to and that TV-09-09 checks (AD-24; contract review API-6): this module
//! never counts pieces itself. Owner: T06.
//!
//! Set bonuses are lowered at L2 with the build's count N_S known (`Per::SetPiece` = N_S); a set's `member_scale`
//! (Sacrificial: index = pieces − 1) scales the effects of its member mods.

use wfd_model::{Build, Bundle, ItemId, SetId};

use crate::compile::lower::{SRC_SET_BONUS, Source, SrcKind};

/// N_S of every set with a counting piece (09 E-9.40): `wfd_model::sets::set_counts`.
pub fn counts(b: &Bundle, build: &Build) -> smallvec::SmallVec<[(SetId, u8); 4]> {
    wfd_model::sets::set_counts(b, build)
}

/// The bonus sources of the counted sets, each with its count.
pub fn bonus_sources<'b>(b: &'b Bundle, counts: &[(SetId, u8)]) -> Vec<Source<'b>> {
    let mut out = Vec::new();
    for &(id, n) in counts {
        let Some(set) = b.sets.get(id.idx()) else {
            continue;
        };
        if set.bonus.is_empty() || n == 0 {
            continue;
        }
        let mut s = Source::new(
            SrcKind::SetBonus,
            ItemId(SRC_SET_BONUS + u32::from(id.0)),
            set.unique_name.clone(),
            &set.bonus[..],
        );
        s.set_count = Some(n);
        out.push(s);
    }
    out
}

/// The member scale of a set at a count (`SetDef.member_scale[count − 1]`, Sacrificial), 1 without one.
pub fn member_scale(b: &Bundle, set: Option<SetId>, counts: &[(SetId, u8)]) -> f64 {
    let Some(set) = set else { return 1.0 };
    let n = counts
        .iter()
        .find(|(s, _)| *s == set)
        .map(|(_, n)| *n)
        .unwrap_or(0);
    b.sets
        .get(set.idx())
        .and_then(|d| d.member_scale.as_ref())
        .and_then(|v| v.get(usize::from(n).checked_sub(1)?).copied())
        .unwrap_or(1.0)
}
