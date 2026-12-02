//! `cargo xtask effect-smoke [<slug>…]` (testing.md §3; owner T19): the effect smoke test over the generated bundle
//! (`data/generated/`).
//!
//! 1. Every curated item and every tier-1 item with a damage effect is evaluated on its reference weapon
//!    (`data/fixtures/reference_weapons.toml`, by the item's compatibility class) against the Lancer
//!    (`wfd:enemy/grineer/lancer`, T-02 `all_max`), with and without the item (L0-L3: `Engine::compile_scenario`,
//!    `compile_build`, `resolve`). An effect whose target the reference attack reads must change the resolved attack;
//!    a faction bonus for another faction, an effect scoped to other attacks or hits must not (its scope). Targets the
//!    reference attack cannot show (radius and projectile speed on a hitscan weapon, locks, weapon-panel stats) are
//!    not probed.
//! 2. Every mechanic id of the bundle (the fixed list of 08 E-8.17 and the derived `eff/<item>#<effect>`,
//!    `eff/<item>#<effect>/phase`, `xh/<item>/<effect>`, `dup/<item>#<effect>` ids of engine.md §8.2) hashes to a
//!    distinct FNV-1a value (`MechIdTable::insert`).
//! 3. For every weapon, the items legal in some position of its search (a superset: the weapon mods of its slot,
//!    the weapon arcanes, the frame's mods, auras, arcanes and shards, and every Incarnon perk) need at most `N_MECH`
//!    (16) `mech.<n>` signatures and 8 extra-hit kinds (engine.md §3, ENG-R8, P3-1).
//! 4. The curated items that need `Cond::Any`, `Cond::Attack` or a `target_vuln` group with a parameter type are
//!    listed: L2 reports them as `UnsupportedMechanic` (T06 request 3, rulings R-T13-6), and an engine follow-up
//!    implements them once this list is not empty.
//!
//! With slugs, only the items whose slug (`slugify(name)`) or uniqueName is listed are evaluated (the curator's run of
//! pipeline.md §6.3 step 4).

use anyhow::{Context, Result, bail};
use clap::Parser;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use wfd_engine::Engine;
use wfd_engine::mc::keys::{FIXED_MECHANIC_IDS, MechIdTable};
use wfd_model::{
    AttackIdx, Build, Bundle, ComboType, Cond, ConditionMode, ConditionPolicy, EffectDef,
    EffectTier, EnemyInstance, EvalSettings, EximusKind, FactionSel, FrameLoadout, Item, ItemKind,
    Mechanic, ModSlotType, Profile, Scenario, Slot, SquadAuras, StatKey, Target, Toggles, TypeSel,
    Variant, WeaponItem,
};

#[derive(Parser, Debug)]
struct Args {
    /// Only these items (slug of the English name, or uniqueName).
    items: Vec<String>,
    /// Workspace root (default: this workspace).
    #[arg(long)]
    root: Option<PathBuf>,
    /// Print every evaluated item.
    #[arg(long)]
    verbose: bool,
}

/// What the smoke run found.
#[derive(Debug, Default)]
pub struct Outcome {
    pub evaluated: usize,
    pub not_probed: usize,
    pub problems: Vec<String>,
    pub mech_ids: usize,
    pub max_signatures: (usize, String),
    pub needs_any: Vec<String>,
    pub needs_attack: Vec<String>,
    pub needs_param_vuln: Vec<String>,
}

pub fn run(args: &[String]) -> Result<()> {
    let args: Args = crate::parse_args("effect-smoke", args);
    let root = args.root.unwrap_or_else(crate::workspace_root);
    let dir = root.join("data/generated");
    let gd = wfd_data::GameData::from_json_dir(&dir)
        .with_context(|| format!("loading {}", dir.display()))?;
    let refs = reference_weapons(&root)?;
    let o = smoke(gd.bundle(), &refs, &args.items, args.verbose)?;
    println!(
        "effect-smoke: {} items evaluated ({} effects not probed), {} mechanic ids distinct, at most {} mech.<n> \
         signatures ({})",
        o.evaluated, o.not_probed, o.mech_ids, o.max_signatures.0, o.max_signatures.1
    );
    for (what, list) in [
        ("Cond::Any (T06 request 3)", &o.needs_any),
        ("Cond::Attack (T06 request 3)", &o.needs_attack),
        (
            "target_vuln group with a parameter type (R-T13-6)",
            &o.needs_param_vuln,
        ),
    ] {
        println!(
            "curated items that need {what}: {}",
            if list.is_empty() {
                "none".to_owned()
            } else {
                list.join(", ")
            }
        );
    }
    if o.problems.is_empty() {
        return Ok(());
    }
    for p in &o.problems {
        eprintln!("{p}");
    }
    bail!("effect-smoke: {} problem(s)", o.problems.len())
}

/// `data/fixtures/reference_weapons.toml`: class key → weapon uniqueName.
pub fn reference_weapons(root: &std::path::Path) -> Result<BTreeMap<String, String>> {
    let p = root.join("data/fixtures/reference_weapons.toml");
    let text = std::fs::read_to_string(&p).with_context(|| p.display().to_string())?;
    let v: serde_json::Value =
        wfd_model::curated::parse_toml(&p, &text).map_err(|e| anyhow::anyhow!("{e}"))?;
    let mut out = BTreeMap::new();
    if let Some(m) = v.get("weapons").and_then(|w| w.as_object()) {
        for (k, u) in m {
            if let Some(u) = u.as_str() {
                out.insert(k.clone(), u.to_owned());
            }
        }
    }
    Ok(out)
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_owned()
}

/// The reference class of a weapon mod: a category name of its compatibility (Shotgun, Sniper, Bow, Pistol …),
/// else its slot.
fn class_of(b: &Bundle, it: &Item) -> Option<&'static str> {
    let names: Vec<String> = it
        .compat
        .categories
        .indices()
        .iter()
        .filter_map(|i| {
            b.rules
                .categories
                .iter()
                .find(|c| c.bit == *i)
                .map(|c| c.name.to_lowercase())
        })
        .collect();
    for (cat, class) in [
        ("shotgun", "shotgun"),
        ("sniper", "sniper"),
        ("bow", "bow"),
        ("glaive", "glaive"),
        ("pistol", "pistol"),
        ("rifle", "rifle"),
    ] {
        if names.iter().any(|n| n == cat) {
            return Some(class);
        }
    }
    Some(match it.compat.slot_type? {
        ModSlotType::Primary => "rifle",
        ModSlotType::Secondary => "pistol",
        ModSlotType::Melee => "melee",
        ModSlotType::ArchGun => "arch_gun",
        // Archmelee damage is out of scope (00 §1.3): the Veritux has no melee model to show attack speed on.
        ModSlotType::ArchMelee => return None,
        ModSlotType::Companion => "companion_weapon",
        _ => return None,
    })
}

fn scenario(b: &Bundle) -> Option<Scenario> {
    let e = b
        .enemies
        .iter()
        .find(|e| e.unique_name.as_str() == "wfd:enemy/grineer/lancer")?;
    Some(Scenario {
        enemy: EnemyInstance {
            enemy: e.id,
            level: e.base_level,
            steel_path: false,
            eximus: false,
            party: 1,
            mission: None,
            context_overguard: false,
            eximus_kind: EximusKind::default(),
            armor_hydroid: false,
            squad_cp: SquadAuras::default(),
            squad_shield_disruption: SquadAuras::default(),
            shield_strips: Vec::new(),
            flat_strip_rate: 0.0,
            aura_guardian: false,
            aura_prosecutor: Vec::new(),
            shield_removed_externally: false,
            pt_shield_type: None,
        },
        toggles: Toggles::default(),
        buffs: Default::default(),
        custom: Default::default(),
        conditions: ConditionPolicy {
            mode: ConditionMode::AllMax,
            overrides: Default::default(),
        },
        eval: EvalSettings::default(),
        profile: Profile::Game,
    })
}

fn build(w: &wfd_model::Weapon) -> Build {
    Build {
        weapon: w.id,
        item: WeaponItem {
            rank: 30,
            catalyst: true,
            capacity_override: None,
            polarities: Default::default(),
        },
        variant: Variant::default(),
        r#gen: Default::default(),
        exilus: Slot::Empty,
        stance: None,
        stance_rank: None,
        combo: ComboType::Neutral,
        arcanes: [None, None],
        genesis_installed: false,
        incarnon: [None; 4],
        frame: FrameLoadout::default(),
        companion_set_mods: Default::default(),
        companion_kind: Default::default(),
    }
}

/// Whether the reference attack must show the effect (`Some(true)`), must not (`Some(false)`: another faction, a
/// scope the attack is outside of), or cannot show it (`None`).
fn expectation(e: &EffectDef) -> Option<bool> {
    if !e.scope.is_any() || !e.when.is_always() || !e.per.is_empty() {
        return None;
    }
    match &e.target {
        Target::Faction(FactionSel::Of(v)) => {
            Some(v.iter().any(|f| matches!(&**f, "grineer" | "kuva_grineer")))
        }
        Target::Faction(FactionSel::Any) => Some(true),
        Target::Element(_) => Some(true),
        Target::Stat(
            StatKey::BaseDmg
            | StatKey::Phys(_)
            | StatKey::ElemNc(_)
            | StatKey::CcRel
            | StatKey::CdRel
            | StatKey::ScRel
            | StatKey::Multishot
            | StatKey::StatusDur
            | StatKey::StatusDmg
            | StatKey::FireRate
            | StatKey::ReloadSpeed
            | StatKey::Magazine
            | StatKey::MagazineFlat
            | StatKey::AttackSpeed
            | StatKey::InitialCombo
            | StatKey::ComboDur
            | StatKey::ComboDurFlat
            | StatKey::HeavyEff
            | StatKey::WindUp,
        ) => Some(true),
        _ => None,
    }
}

fn effect_key(it: &Item, e: &EffectDef) -> String {
    format!("{}#{}", it.unique_name, e.id)
}

/// The derived mechanic ids of one effect (engine.md §8.2).
fn derived_ids(it: &Item, e: &EffectDef) -> Vec<String> {
    let k = effect_key(it, e);
    let mut v = vec![format!("eff/{k}"), format!("eff/{k}/phase")];
    match &e.target {
        Target::Mechanic(Mechanic::ExtraHit(_)) => {
            v.push(format!("xh/{}/{}", it.unique_name, e.id))
        }
        Target::Mechanic(Mechanic::RepeatHit(_)) => v.push(format!("dup/{k}")),
        _ => {}
    }
    v
}

fn conds(c: &Cond, out: &mut Vec<Cond>) {
    out.push(c.clone());
    if let Cond::All(v) | Cond::Any(v) = c {
        for x in v {
            conds(x, out);
        }
    }
}

/// The smoke run on a bundle.
pub fn smoke(
    b: &Bundle,
    refs: &BTreeMap<String, String>,
    only: &[String],
    verbose: bool,
) -> Result<Outcome> {
    let mut o = Outcome::default();
    let en = |k: &wfd_model::NameKey| b.names.get("en", k).unwrap_or_default().to_owned();
    // 2. Mechanic ids.
    let mut ids = MechIdTable::new();
    for id in FIXED_MECHANIC_IDS {
        if let Err(e) = ids.insert(id) {
            o.problems.push(format!("mechanic id collision: {e}"));
        }
    }
    for it in &b.items {
        for e in &it.effects {
            for id in derived_ids(it, e) {
                if let Err(err) = ids.insert(&id) {
                    o.problems.push(format!("mechanic id collision: {err}"));
                }
            }
        }
    }
    o.mech_ids = ids.len();
    // 4. Constructs L2 does not lower yet.
    let groups: BTreeMap<&str, &wfd_model::MultGroupDef> =
        b.rules.mult_groups.iter().map(|g| (&*g.id, g)).collect();
    for it in b
        .items
        .iter()
        .filter(|i| i.effect_tier == Some(EffectTier::Curated))
    {
        let name = format!("{} ({})", en(&it.name), it.unique_name);
        for e in &it.effects {
            let mut cs = Vec::new();
            conds(&e.when, &mut cs);
            if let Some(g) = e.stacks.as_ref().and_then(|s| s.gain_on.as_ref()) {
                conds(g, &mut cs);
            }
            if cs.iter().any(|c| matches!(c, Cond::Any(_))) && !o.needs_any.contains(&name) {
                o.needs_any.push(name.clone());
            }
            if cs.iter().any(|c| matches!(c, Cond::Attack(_))) && !o.needs_attack.contains(&name) {
                o.needs_attack.push(name.clone());
            }
            if let Target::Mult(g) = &e.target {
                let param = e
                    .vuln
                    .as_ref()
                    .is_some_and(|m| matches!(m.types, TypeSel::Param(_)))
                    || groups
                        .get(&**g)
                        .and_then(|d| d.vuln.as_ref())
                        .is_some_and(|m| matches!(m.types, TypeSel::Param(_)));
                if param && !o.needs_param_vuln.contains(&name) {
                    o.needs_param_vuln.push(name.clone());
                }
            }
        }
    }
    // 3. N_MECH per weapon over a superset of its search pool.
    let sig_of = |it: &Item| -> (BTreeSet<String>, BTreeSet<String>) {
        let mut m = BTreeSet::new();
        let mut x = BTreeSet::new();
        for e in &it.effects {
            if let Target::Mechanic(mech) = &e.target {
                let s = serde_json::to_string(mech).unwrap_or_default();
                if matches!(mech, Mechanic::ExtraHit(_)) {
                    x.insert(s);
                } else {
                    m.insert(s);
                }
            }
        }
        (m, x)
    };
    let mut frame_side = (BTreeSet::new(), BTreeSet::new());
    let mut by_slot: BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)> = BTreeMap::new();
    for it in &b.items {
        let (m, x) = sig_of(it);
        if m.is_empty() && x.is_empty() {
            continue;
        }
        let key = match (&it.kind, it.compat.slot_type) {
            (ItemKind::WeaponMod { .. }, Some(s)) => format!("{s:?}"),
            (
                ItemKind::FrameMod { .. }
                | ItemKind::Aura
                | ItemKind::FrameArcane
                | ItemKind::Shard { .. },
                _,
            ) => {
                frame_side.0.extend(m);
                frame_side.1.extend(x);
                continue;
            }
            _ => "any".to_owned(),
        };
        let e = by_slot.entry(key).or_default();
        e.0.extend(m);
        e.1.extend(x);
    }
    for w in &b.weapons {
        let slot = format!(
            "{:?}",
            match w.slot {
                wfd_model::WeaponSlot::Primary => ModSlotType::Primary,
                wfd_model::WeaponSlot::Secondary => ModSlotType::Secondary,
                wfd_model::WeaponSlot::Melee | wfd_model::WeaponSlot::Exalted => ModSlotType::Melee,
                wfd_model::WeaponSlot::ArchGun => ModSlotType::ArchGun,
                wfd_model::WeaponSlot::ArchMelee => ModSlotType::ArchMelee,
                wfd_model::WeaponSlot::Companion => ModSlotType::Companion,
            }
        );
        let mut m = frame_side.0.clone();
        let mut x = frame_side.1.clone();
        for key in [slot.as_str(), "any"] {
            if let Some((a, c)) = by_slot.get(key) {
                m.extend(a.iter().cloned());
                x.extend(c.iter().cloned());
            }
        }
        if m.len() > o.max_signatures.0 || o.max_signatures.1.is_empty() {
            o.max_signatures = (m.len(), en(&w.name));
        }
        if m.len() > wfd_engine::resolve::N_MECH || x.len() > wfd_engine::resolve::N_XH {
            o.problems.push(format!(
                "{}: {} mechanic signatures (N_MECH {}), {} extra-hit kinds (8) in its search pool",
                en(&w.name),
                m.len(),
                wfd_engine::resolve::N_MECH,
                x.len()
            ));
        }
    }
    // 1. Evaluation with and without each item.
    let Some(sc) = scenario(b) else {
        bail!("the Lancer (wfd:enemy/grineer/lancer) is not in the bundle");
    };
    let engine = Engine::new(b);
    for it in &b.items {
        let tier = it.effect_tier;
        if !matches!(tier, Some(EffectTier::Curated | EffectTier::StatLine))
            || !it.status.in_optimizer_pool()
        {
            continue;
        }
        let name = en(&it.name);
        if !only.is_empty()
            && !only
                .iter()
                .any(|s| *s == slug(&name) || s.as_str() == it.unique_name.as_str())
        {
            continue;
        }
        let ItemKind::WeaponMod { .. } = it.kind else {
            o.not_probed += it.effects.len();
            continue;
        };
        let expect: Vec<Option<bool>> = it.effects.iter().map(expectation).collect();
        o.not_probed += expect.iter().filter(|e| e.is_none()).count();
        let must_change = expect.contains(&Some(true));
        let must_not = !must_change && expect.contains(&Some(false));
        if !must_change && !must_not {
            continue;
        }
        let Some(class) = class_of(b, it) else {
            o.not_probed += it.effects.len();
            continue;
        };
        let Some(wu) = refs.get(class) else { continue };
        let Some(w) = b.weapons.iter().find(|w| w.unique_name.as_str() == wu) else {
            o.problems.push(format!(
                "{name}: reference weapon {wu} ({class}) is not in the bundle"
            ));
            continue;
        };
        let base = build(w);
        let mut with = base.clone();
        with.r#gen[0] = Slot::Mod {
            item: it.id,
            rank: it.max_rank,
            params: Default::default(),
        };
        let resolve_build = |bd: &Build| -> Result<String, String> {
            let cs = engine
                .compile_scenario(bd, &sc, None)
                .map_err(|e| format!("L0: {e}"))?;
            let cb = engine
                .compile_build(&cs, bd)
                .map_err(|e| format!("L2: {e}"))?;
            let a = cb.attacks.first().copied().unwrap_or(AttackIdx(0));
            Ok(format!("{:?}", engine.resolve(&cs, &cb, a)))
        };
        o.evaluated += 1;
        match (resolve_build(&base), resolve_build(&with)) {
            (Ok(a), Ok(z)) => {
                let changed = a != z;
                if must_change && !changed {
                    o.problems
                        .push(format!("{name}: no effect on {} ({class})", en(&w.name)));
                } else if must_not && changed {
                    o.problems.push(format!(
                        "{name}: changes {} ({class}) outside its scope",
                        en(&w.name)
                    ));
                } else if verbose {
                    println!("ok {name} on {}", en(&w.name));
                }
            }
            (Err(e), _) | (_, Err(e)) => o.problems.push(format!("{name} on {}: {e}", en(&w.name))),
        }
    }
    Ok(o)
}
