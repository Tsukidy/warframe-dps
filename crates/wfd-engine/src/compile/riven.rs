//! Riven traits to contributions (04 §8, 09 §12; the f32 values of 04 E-4.18 come from the model). Owner: T06.
//!
//! Each trait of a riven is one source: the trait's effect template of `Rules.riven_traits` (04 §8.1) with the
//! parameter `value` set to the trait's value in model units (04 §8.2 conversion done by the document layer; a
//! faction multiplier ×1.45 arrives as 0.45). Element templates default to the riven order (`ElemOrder::Riven`), and
//! the trait's display index is its element `line`, which L2 turns into the bottom-up sub-index of E-1.8. A trait
//! without a template (zoom, recoil) or unknown to the rules contributes nothing (legality reports unknown traits,
//! 09 §12).

use wfd_model::{Bundle, ItemId, ParamKey, ParamValue, Riven, UniqueName};

use crate::compile::lower::{SRC_RIVEN, Source, SrcKind};

/// The sources of a riven's traits, in display order.
pub fn riven_sources<'b>(b: &'b Bundle, r: &Riven) -> Vec<Source<'b>> {
    let mut out = Vec::new();
    for (i, t) in r.traits.iter().enumerate() {
        let Some(def) = b.rules.riven_traits.iter().find(|d| d.id == t.trait_id) else {
            continue;
        };
        let Some(template) = def.template.as_ref() else {
            continue;
        };
        let mut s = Source::new(
            SrcKind::Riven,
            ItemId(SRC_RIVEN),
            UniqueName::new(format!("wfd:riven/{}", def.id)),
            std::slice::from_ref(template),
        );
        s.params
            .push((ParamKey::new("value"), ParamValue::Num(t.value)));
        s.offset = u16::try_from(i).unwrap_or(u16::MAX);
        out.push(s);
    }
    out
}
