//! Custom stats (00 §6.3, 04 §10; T-26) into `CompiledScenario.fixed`. Owner: T06.

use wfd_model::{Bundle, ItemKind, ParamKey, ParamValue, Scenario};

use crate::compile::lower::{Source, SrcKind};

/// The scenario's custom stats as sources (class (u), 00 §6.3, 04 §10): each item's effects with the parameter
/// `value` set to the user's number (the effects read `{ param = "value" }`). Items that are not custom stats are
/// skipped.
pub fn custom_sources<'b>(b: &'b Bundle, scenario: &Scenario) -> Vec<Source<'b>> {
    let mut out = Vec::new();
    for &(id, v) in &scenario.custom {
        let Some(item) = b.items.get(id.idx()) else {
            continue;
        };
        if !matches!(item.kind, ItemKind::CustomStat { .. }) {
            continue;
        }
        let mut s = Source::new(
            SrcKind::Custom,
            item.id,
            item.unique_name.clone(),
            &item.effects,
        );
        s.record = Some(item);
        s.params.push((ParamKey::new("value"), ParamValue::Num(v)));
        s.strength = crate::compile::scenario::self_strength(&scenario.toggles);
        s.duration = scenario.toggles.ability_duration;
        out.push(s);
    }
    out
}
