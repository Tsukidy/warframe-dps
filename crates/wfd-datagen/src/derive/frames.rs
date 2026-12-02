//! Frames (pipeline.md §5.3 "Frames"; 09 §2.2, AD-26): `Warframes/data` joined to `ExportWarframes`: polarities, aura
//! polarity, exilus polarity, aura slot count (`rules/frames.toml`, 2 for Jade), abilities, Prime/Umbra `variant_of`,
//! Helminth host (`rules/helminth.toml`, 09 E-9.32), frame passives (`[[frame.passive]]`, 04 §5.11; DC-14).

use super::names;
use crate::join::JoinedFrame;
use std::collections::BTreeMap;
use wfd_model::curated::FramesFile;
use wfd_model::{
    Frame, FrameAbility, FrameId, HelminthRules, ItemId, NameKey, StableKey, UniqueName,
};

/// The frame records in uniqueName order, with their names (abilities are named `<frame>#ability<n>`).
pub fn derive_frames(
    frames: &[JoinedFrame],
    rules: Option<&FramesFile>,
    helminth: &HelminthRules,
    items: &BTreeMap<UniqueName, ItemId>,
    textures: &BTreeMap<UniqueName, Box<str>>,
    names_out: &mut Vec<(NameKey, Box<str>)>,
    report: &mut crate::Report,
) -> Vec<Frame> {
    // 09 E-9.32 H3: a host whose frame or ability item is not in the bundle gives no `helminth_host`; each is a report
    // line (the host abilities are `wfd:buff/*` items of the buff curation, which may not exist yet).
    for h in &helminth.hosts {
        let frame = frames.iter().any(|f| f.unique_name == h.frame);
        let item = items.contains_key(&h.ability);
        if !(frame && item) {
            report.warning(
                wfd_model::message::DataKey::CheckReferences
                    .message()
                    .arg("file", "rules/helminth.toml")
                    .arg(
                        "id",
                        format!(
                            "host {} → {}: {} not in the bundle, no Frame.helminth_host (09 E-9.32 H3)",
                            h.frame,
                            h.ability,
                            if frame { "ability item" } else { "frame" }
                        ),
                    ),
            );
        }
    }
    let index: BTreeMap<&UniqueName, FrameId> = frames
        .iter()
        .enumerate()
        .map(|(i, f)| (&f.unique_name, FrameId(i as u16)))
        .collect();
    let row = |u: &UniqueName| rules.and_then(|r| r.frame.iter().find(|x| x.id == *u));
    frames
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let w = &f.wiki;
            let r = row(&f.unique_name);
            names_out.push((NameKey::new(f.unique_name.as_str()), f.name.clone()));
            let abilities = w
                .abilities
                .iter()
                .enumerate()
                .map(|(n, a)| {
                    let name = NameKey::new(format!("{}#ability{}", f.unique_name, n + 1));
                    names_out.push((name.clone(), a.clone()));
                    FrameAbility {
                        name,
                        self_buff: None,
                    }
                })
                .collect();
            let host = helminth
                .hosts
                .iter()
                .find(|h| h.frame == f.unique_name)
                .and_then(|h| items.get(&h.ability).copied());
            Frame {
                id: FrameId(i as u16),
                key: StableKey(0),
                unique_name: f.unique_name.clone(),
                name: NameKey::new(f.unique_name.as_str()),
                variant_of: r
                    .and_then(|r| r.variant_of.as_ref())
                    .and_then(|v| index.get(v).copied()),
                polarities: w
                    .polarities
                    .iter()
                    .filter_map(|p| names::polarity(p))
                    .collect(),
                aura_polarities: w
                    .aura_polarity
                    .iter()
                    .filter_map(|p| names::polarity(p))
                    .collect(),
                exilus_polarity: w.exilus_polarity.as_deref().and_then(names::polarity),
                aura_slots: r.and_then(|r| r.aura_slots).unwrap_or(1),
                abilities,
                helminth_host: host,
                image: textures.get(&f.unique_name).cloned(),
                passives: r.map(|r| r.passives.clone()).unwrap_or_default(),
            }
        })
        .collect()
}
