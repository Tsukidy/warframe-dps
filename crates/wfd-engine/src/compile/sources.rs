//! The sources of a scenario and a build (engine.md §3): the build's picks by slot, the allocation pool of the L0
//! allocation rule (`compile::conditions` module doc), and the body of L0 (`compile::scenario::compile_with`).
//! Owner: T06.

use smallvec::SmallVec;
use wfd_model::{
    Build, Bundle, ComboKey, ItemKind, ModSlotType, MultGroupId, MultSlot, Pick, Scenario, SetId,
    Slot, SlotId, StatusType, Weapon, WeaponClass, WeaponSlot, XhSlot,
};

use crate::assemble::AssembledWeapon;
use crate::compile::conditions::{CompiledCondition, CondKind};
use crate::compile::lower::{self, Raw, Source};
use crate::compile::monotone::{declared_classes, monotone_classes};
use crate::compile::pick::{CompiledItem, compile_pick, merge, pick_sources};
use crate::compile::scenario::{
    CompiledOverrides, CompiledScenario, MechSignature, MechSlotTable, MultSlotTable, build_attacks,
};
use crate::enemy::ScaledEnemy;
use crate::error::EngineError;
use crate::ev::ObjectiveSpec;
use crate::mc::keys::{FIXED_MECHANIC_IDS, MechIdTable};
use crate::state::StateVarTable;
use crate::stats::SparseContrib;

/// The picks of a build with the slot each sits in, in slot-layout order: the weapon's general slots, exilus,
/// stance, arcanes and Incarnon perks (when the weapon has an Incarnon line and is native or has the Genesis adapter
/// installed), then the frame's general slots, exilus, auras, arcanes and shards. Empty slots are skipped.
pub fn build_picks(b: &Bundle, w: &Weapon, build: &Build) -> Vec<(SlotId, Pick)> {
    let mut out = Vec::new();
    let slot_pick = |s: &Slot| -> Option<Pick> {
        match s {
            Slot::Empty => None,
            Slot::Mod { item, rank, params } => Some(Pick::Mod {
                item: *item,
                rank: *rank,
                params: params.clone(),
            }),
            Slot::Riven(r) => Some(Pick::Riven(r.clone())),
        }
    };
    for (i, s) in build.r#gen.iter().enumerate() {
        if let Some(p) = slot_pick(s) {
            out.push((SlotId::Gen(i as u8), p));
        }
    }
    if let Some(p) = slot_pick(&build.exilus) {
        out.push((SlotId::Exilus, p));
    }
    if let Some(st) = build.stance
        && let Some(item) = b
            .items
            .iter()
            .find(|i| matches!(i.kind, ItemKind::Stance { stance } if stance == st))
    {
        out.push((
            SlotId::Stance,
            Pick::Stance {
                item: item.id,
                combo: ComboKey::new(build.combo.slug()),
            },
        ));
    }
    for (n, a) in build.arcanes.iter().enumerate() {
        if let Some((item, rank)) = a {
            out.push((
                SlotId::Arcane(n as u8),
                Pick::Arcane {
                    item: *item,
                    rank: *rank,
                },
            ));
        }
    }
    if let Some(inc) = &w.incarnon
        && (inc.native || build.genesis_installed)
    {
        for (i, p) in build.incarnon.iter().enumerate() {
            if let Some(index) = p {
                let tier = i as u8 + 2;
                out.push((
                    SlotId::Inc(tier),
                    Pick::Perk {
                        tier,
                        index: *index,
                    },
                ));
            }
        }
    }
    let f = &build.frame;
    for (i, s) in f.r#gen.iter().enumerate() {
        if let Slot::Mod { item, rank, .. } = s {
            out.push((
                SlotId::FGen(i as u8),
                Pick::FrameMod {
                    item: *item,
                    rank: *rank,
                },
            ));
        }
    }
    if let Slot::Mod { item, rank, .. } = &f.exilus {
        out.push((
            SlotId::FExilus,
            Pick::FrameMod {
                item: *item,
                rank: *rank,
            },
        ));
    }
    for (i, s) in f.auras.iter().enumerate() {
        if let Slot::Mod { item, rank, .. } = s {
            out.push((
                SlotId::Aura(i as u8),
                Pick::Aura {
                    item: *item,
                    rank: *rank,
                },
            ));
        }
    }
    for (n, a) in f.arcanes.iter().enumerate() {
        if let Some((item, rank)) = a {
            out.push((
                SlotId::FArcane(n as u8),
                Pick::Arcane {
                    item: *item,
                    rank: *rank,
                },
            ));
        }
    }
    for (i, s) in f.shards.iter().enumerate() {
        if let Some(s) = s {
            out.push((
                SlotId::Shard(i as u8),
                Pick::Shard {
                    item: s.item,
                    tauforged: s.tauforged,
                },
            ));
        }
    }
    out
}

/// Whether a weapon mod can sit on the weapon by its PE slot type (09 E-9.4 `pe_type_ok`, widened: exalted melee
/// takes melee mods, exalted ranged primary and secondary mods). A superset of 09 legality: the allocation needs no
/// more.
fn mod_slot_fits(t: Option<ModSlotType>, w: &Weapon) -> bool {
    let Some(t) = t else { return false };
    match w.slot {
        WeaponSlot::Primary => t == ModSlotType::Primary,
        WeaponSlot::Secondary => t == ModSlotType::Secondary,
        WeaponSlot::Melee => t == ModSlotType::Melee,
        WeaponSlot::ArchGun => t == ModSlotType::ArchGun,
        WeaponSlot::ArchMelee => t == ModSlotType::ArchMelee,
        WeaponSlot::Companion => t == ModSlotType::Companion,
        WeaponSlot::Exalted => match w.class {
            WeaponClass::ExaltedMelee => t == ModSlotType::Melee,
            _ => matches!(t, ModSlotType::Primary | ModSlotType::Secondary),
        },
    }
}

/// The allocation pool with an objective (contract review ENG-R8, P3-1): every bundle item that can sit in some
/// position of the build's search, at every rank 0 ..= R: the weapon's mods (by slot type), stances (melee weapons),
/// weapon arcanes, the weapon's Incarnon perks, and the frame's mods, auras, arcanes and shards (both Tauforged
/// states). A superset of 09 legality and of any pool the optimizer builds after L0, so no candidate needs a new id.
pub fn allocation_pool(b: &Bundle, w: &Weapon, build: &Build) -> Vec<Pick> {
    let mut out = Vec::new();
    for item in &b.items {
        let ranks = 0..=item.max_rank;
        match &item.kind {
            ItemKind::WeaponMod { .. } if mod_slot_fits(item.compat.slot_type, w) => {
                for rank in ranks {
                    out.push(Pick::Mod {
                        item: item.id,
                        rank,
                        params: SmallVec::new(),
                    });
                }
            }
            ItemKind::Stance { .. } if w.melee.is_some() => out.push(Pick::Stance {
                item: item.id,
                combo: ComboKey::new(build.combo.slug()),
            }),
            ItemKind::WeaponArcane { .. } | ItemKind::FrameArcane => {
                for rank in ranks {
                    out.push(Pick::Arcane {
                        item: item.id,
                        rank,
                    });
                }
            }
            ItemKind::FrameMod { .. } => {
                for rank in ranks {
                    out.push(Pick::FrameMod {
                        item: item.id,
                        rank,
                    });
                }
            }
            ItemKind::Aura => {
                for rank in ranks {
                    out.push(Pick::Aura {
                        item: item.id,
                        rank,
                    });
                }
            }
            ItemKind::Shard { .. } => {
                for tauforged in [false, true] {
                    out.push(Pick::Shard {
                        item: item.id,
                        tauforged,
                    });
                }
            }
            _ => {}
        }
    }
    if let Some(inc) = &w.incarnon {
        for (t, perks) in inc.tiers.iter().enumerate().skip(1) {
            for (index, _) in perks.iter().enumerate() {
                out.push(Pick::Perk {
                    tier: t as u8 + 1,
                    index: index as u8,
                });
            }
        }
    }
    out
}

/// The set counts the allocation covers: the build's (calculator), or every count 1 ..= |members| of every set with
/// a member in the pool (objective).
fn allocation_set_counts(
    b: &Bundle,
    build: &Build,
    pool: &[Pick],
    objective: bool,
) -> Vec<(SetId, u8)> {
    if !objective {
        return crate::compile::sets::counts(b, build).into_vec();
    }
    let mut sets: Vec<SetId> = Vec::new();
    for p in pool {
        let id = match p {
            Pick::Mod { item, .. } | Pick::FrameMod { item, .. } | Pick::Aura { item, .. } => *item,
            _ => continue,
        };
        if let Some(s) = b.items.get(id.idx()).and_then(|i| i.set)
            && !sets.contains(&s)
        {
            sets.push(s);
        }
    }
    sets.sort();
    let mut out = Vec::new();
    for s in sets {
        let n = b.sets.get(s.idx()).map(|d| d.members.len()).unwrap_or(0);
        for k in 1..=n {
            out.push((s, u8::try_from(k).unwrap_or(u8::MAX)));
        }
    }
    out
}

fn push_unique<T: PartialEq>(v: &mut Vec<T>, x: T) {
    if !v.contains(&x) {
        v.push(x);
    }
}

/// L0 (see `compile::scenario::compile_with`).
pub(crate) fn compile_scenario(
    b: &Bundle,
    build: &Build,
    scenario: &Scenario,
    objective: Option<&ObjectiveSpec>,
    weapon: AssembledWeapon,
    enemy: ScaledEnemy,
) -> Result<CompiledScenario, EngineError> {
    let toggles = scenario.toggles.clone();
    let w = weapon.weapon.clone();
    let attacks = build_attacks(&w, objective);
    if attacks.iter().any(|a| a.idx() >= w.attacks.len()) {
        return Err(EngineError::MissingData {
            what: "objective attack".into(),
        });
    }
    let n_groups = b.rules.mult_groups.len();
    if n_groups > usize::from(MultSlot::N) {
        return Err(EngineError::MissingData {
            what: "mult.<n> slots".into(),
        });
    }
    let mult_slots = MultSlotTable {
        groups: (0..n_groups).map(|i| MultGroupId(i as u8)).collect(),
    };
    // 08 §7.3, §4.4: t_win, t_ttk_max, horizon.
    let window = scenario.eval.window_s;
    let ttk_max = scenario.eval.ttk_horizon_s;
    // T-41 per attack (06 E-6.24): the entry matching the attack's slug, else its index; 1 without one.
    let hit_fraction = w
        .attacks
        .iter()
        .enumerate()
        .map(|(i, a)| {
            toggles
                .pellet_hit
                .iter()
                .find(|e| e.attack.slug == a.key.slug)
                .or_else(|| {
                    toggles
                        .pellet_hit
                        .iter()
                        .find(|e| usize::from(e.attack.idx) == i)
                })
                .map(|e| e.fraction.clamp(0.0, 1.0))
                .unwrap_or(1.0)
        })
        .collect();
    // T-43 with T-06 folded in (an `external_statuses` entry for VIR wins), 0 on immune types (03 §6.3).
    let mut external = [0u8; wfd_model::N_ST];
    for s in StatusType::ALL {
        if !enemy.immune.has(*s) {
            external[s.index()] = toggles.external_stacks(*s).unwrap_or(0);
        }
    }
    let mut cs = CompiledScenario {
        faction: enemy.faction,
        weapon,
        enemy,
        toggles,
        mode: scenario.conditions.mode,
        overrides: CompiledOverrides {
            entries: scenario
                .conditions
                .overrides
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        },
        melee: None,
        profile: scenario.profile.flags(),
        fixed: SmallVec::new(),
        state_vars: StateVarTable::default(),
        slot_class: declared_classes(),
        readers: SmallVec::new(),
        mech_ids: MechIdTable::new(),
        mech_slots: MechSlotTable::default(),
        mult_slots,
        objective: objective.cloned(),
        window,
        ttk_max,
        horizon: window.max(ttk_max),
        conditions: Vec::new(),
        hit_fraction,
        external,
        eximus: scenario.enemy.eximus,
        fixed_readers: SmallVec::new(),
    };

    let mut fixed_srcs: Vec<Source<'_>> = crate::compile::buffs::buff_sources(b, scenario);
    fixed_srcs.extend(crate::compile::custom::custom_sources(b, scenario));
    fixed_srcs.extend(crate::compile::passives::passive_sources(
        b, build, &w, scenario,
    ));
    let pool: Vec<Pick> = match objective {
        Some(_) => allocation_pool(b, &w, build),
        None => build_picks(b, &w, build)
            .into_iter()
            .map(|(_, p)| p)
            .collect(),
    };
    let set_counts = allocation_set_counts(b, build, &pool, objective.is_some());

    // Allocation (step 3): every condition and signature the allocation sources name.
    let mut conds: Vec<CompiledCondition> = Vec::new();
    let mut mech: Vec<MechSignature> = Vec::new();
    let mut xh: Vec<MechSignature> = Vec::new();
    {
        let env = cs.env(b, &attacks);
        let mut add = |raws: &[Raw]| {
            for raw in raws {
                let (c, m, x) = raw.requests();
                c.into_iter().for_each(|c| push_unique(&mut conds, c));
                m.into_iter().for_each(|m| push_unique(&mut mech, m));
                x.into_iter().for_each(|x| push_unique(&mut xh, x));
            }
        };
        for s in &fixed_srcs {
            add(&lower::lower_source(&env, s, None));
        }
        for p in &pool {
            for s in pick_sources(b, &w, p, &cs.toggles) {
                add(&lower::lower_source(&env, &s, None));
            }
        }
        for (set, n) in &set_counts {
            for s in crate::compile::sets::bonus_sources(b, &[(*set, *n)]) {
                add(&lower::lower_source(&env, &s, None));
            }
        }
    }
    if mech.len() > usize::from(wfd_model::MechSlot::N) {
        return Err(EngineError::MissingData {
            what: "mech.<n> slots".into(),
        });
    }
    if xh.len() > usize::from(XhSlot::N) {
        return Err(EngineError::MissingData {
            what: "xh.<k> slots".into(),
        });
    }
    if conds.len() > usize::from(u16::MAX) {
        return Err(EngineError::MissingData {
            what: "condition ids".into(),
        });
    }
    cs.conditions = conds;
    cs.mech_slots = MechSlotTable {
        signatures: mech.into_iter().collect(),
        xh: xh.into_iter().collect(),
    };

    // Fixed sources (step 4).
    let mut fixed: SmallVec<[SparseContrib; 2]> =
        attacks.iter().map(|_| SparseContrib::default()).collect();
    let mut fixed_readers = SmallVec::new();
    {
        let env = cs.env(b, &attacks);
        for s in &fixed_srcs {
            for (k, raw) in lower::lower_source(&env, s, None).iter().enumerate() {
                for r in &raw.readers {
                    if !fixed_readers.contains(r) {
                        fixed_readers.push(*r);
                    }
                }
                let (c, missing) = lower::finish(raw, cs.tables());
                if let Some((effect, _)) = missing.into_iter().next() {
                    return Err(EngineError::UnsupportedMechanic { effect });
                }
                merge(&mut fixed[k], &c);
            }
        }
    }
    cs.fixed = fixed;
    cs.fixed_readers = fixed_readers;

    // MC mechanic ids (step 6; engine.md §8.2, 08 E-8.16).
    let mut ids = MechIdTable::new();
    for name in FIXED_MECHANIC_IDS {
        ids.insert(name)?;
    }
    for c in &cs.conditions {
        let base = format!("eff/{}", c.key.as_str());
        ids.insert(&base)?;
        if matches!(c.kind, CondKind::Switch { .. }) {
            ids.insert(&format!("{base}/phase"))?;
        }
    }
    cs.mech_ids = ids;

    // Monotone classes and coupled readers (step 7).
    let compiled: Vec<CompiledItem> = pool.iter().map(|p| compile_pick(b, &cs, p)).collect();
    let (classes, readers) = monotone_classes(&cs, &compiled);
    cs.slot_class = classes;
    cs.readers = readers;
    let mut vars = StateVarTable::default();
    for c in cs
        .fixed
        .iter()
        .chain(compiled.iter().flat_map(|i| i.per_attack.iter()))
    {
        for x in &c.coeffs {
            for v in &x.vars {
                if vars.position(*v).is_none() {
                    vars.vars.push(*v);
                }
            }
        }
    }
    cs.state_vars = vars;
    Ok(cs)
}
