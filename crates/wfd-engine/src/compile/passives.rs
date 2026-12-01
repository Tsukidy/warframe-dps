//! Weapon and attack passives, zoom (T-38) and toggles that are stats into `CompiledScenario.fixed`. Owner: T06.

use wfd_model::{
    AttackIdx, Build, Bundle, Caster, ConditionMode, Frame, ItemId, ItemKind, Scenario, UniqueName,
    Weapon,
};

use crate::compile::lower::{
    SRC_ATTACK_PASSIVE, SRC_FRAME_PASSIVE, SRC_WEAPON_PASSIVE, SRC_ZOOM, Source, SrcKind,
};

/// The weapon's passives (every attack in scope), each attack's own passives (that attack only), the active zoom
/// level's effects (T-38: the selected level, else the highest under `all_max` and `simulated` and none under `none`,
/// 04 D-406; no zoom while not aiming) and the build frame's passives (04 §5.11), as sources.
pub fn passive_sources<'b>(
    b: &'b Bundle,
    build: &Build,
    w: &'b Weapon,
    scenario: &Scenario,
) -> Vec<Source<'b>> {
    let t = &scenario.toggles;
    let strength = crate::compile::scenario::self_strength(t);
    let mk = |kind, item: u32, unique: UniqueName, effects| {
        let mut s = Source::new(kind, ItemId(item), unique, effects);
        s.strength = strength;
        s.duration = t.ability_duration;
        s
    };
    let mut out = Vec::new();
    if !w.passives.is_empty() {
        out.push(mk(
            SrcKind::Passive,
            SRC_WEAPON_PASSIVE,
            w.unique_name.clone(),
            &w.passives[..],
        ));
    }
    for (i, a) in w.attacks.iter().enumerate() {
        if a.passives.is_empty() {
            continue;
        }
        let Ok(idx) = u8::try_from(i) else { continue };
        let mut s = mk(
            SrcKind::Passive,
            SRC_ATTACK_PASSIVE + u32::from(idx),
            UniqueName::new(format!("{}/{}", w.unique_name.as_str(), a.key.slug)),
            &a.passives[..],
        );
        s.attack_only = Some(AttackIdx(idx));
        out.push(s);
    }
    let zoom = match t.zoom_level {
        _ if !t.aiming => None,
        Some(i) => Some(usize::from(i)),
        None if scenario.conditions.mode == ConditionMode::None => None,
        None => w.zoom.len().checked_sub(1),
    };
    if let Some(z) = zoom.and_then(|i| w.zoom.get(i).map(|l| (i, l))) {
        out.push(mk(
            SrcKind::Passive,
            SRC_ZOOM + u32::try_from(z.0).unwrap_or(0),
            UniqueName::new(format!("{}/zoom{}", w.unique_name.as_str(), z.0)),
            &z.1.effects[..],
        ));
    }
    if let Some(f) = build_frame(b, build, scenario)
        && !f.passives.is_empty()
    {
        out.push(mk(
            SrcKind::Passive,
            SRC_FRAME_PASSIVE + u32::from(f.id.0),
            f.unique_name.clone(),
            &f.passives[..],
        ));
    }
    out
}

/// The build's frame: `FrameLoadout.frame`, else the frame a scenario buff implies. A self-cast ability buff that
/// cannot be subsumed (`subsumable = false`) can only be cast by its own frame, so the frame whose ability carries it
/// as `self_buff` is the build's frame (spec 00 T-16: Toxic Lash implies Saryn, D-037; found from the data, never by
/// name, I-2). The first such frame in bundle order wins.
pub fn build_frame<'b>(b: &'b Bundle, build: &Build, scenario: &Scenario) -> Option<&'b Frame> {
    if let Some(f) = build.frame.frame {
        return b.frames.get(f.idx());
    }
    for bi in &scenario.buffs {
        if bi.caster != Caster::SelfCast {
            continue;
        }
        let Some(item) = b.items.get(bi.item.idx()) else {
            continue;
        };
        if !matches!(
            item.kind,
            ItemKind::Buff {
                subsumable: false,
                ..
            }
        ) {
            continue;
        }
        if let Some(f) = b
            .frames
            .iter()
            .find(|f| f.abilities.iter().any(|a| a.self_buff == Some(item.id)))
        {
            return Some(f);
        }
    }
    None
}
