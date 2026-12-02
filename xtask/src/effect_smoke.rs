//! `cargo xtask effect-smoke [<slug>…]` (testing.md §3; owner T19): the effect smoke test over the generated bundle
//! (`data/generated/`).
//!
//! 1. Every curated item and every tier-1 item in the optimizer pool that is a weapon mod is evaluated on its
//!    reference weapon (`data/fixtures/reference_weapons.toml`, by the item's compatibility class) against the Lancer
//!    (`wfd:enemy/grineer/lancer`, T-02 `all_max`), with and without the item, with every conditional effect of the
//!    item forced on (`CondOverride::Force`), L0-L2 (`Engine::compile_scenario`, `compile_build`) over every attack of
//!    the weapon. Per build attack the smoke compares, slot by slot, the stat vector (`CompiledBuild.sv`) and the
//!    dynamic coefficients (`CompiledBuild.coeffs`, per-instance gates) term by term, keyed by slot and state variables
//!    (T19b, T22-R4: `Per::ComboTierAboveOne` lowers to `coef·M − coef`, whose coefficients sum to 0 on the slot), and
//!    the element and mechanic outcomes. The direction of a dynamic change is read at a probe state (indicators 1,
//!    counts and multipliers 2). A `counter_bonus` is probed on its `params.stat` (under `all_max` a bounded counter
//!    is a constant there, 04 §5.4) or on the mechanics, within its `applies_to`; a `convert_damage` on the mechanics
//!    or the element outcome (a conversion to an element combines, 01 E-1.13). Each
//!    effect's declared scope is read from the data (weapon filter, attack roles and triggers, form, hit kinds, gates,
//!    distance; body-part scopes depend on T-03 and are not judged) on each attack:
//!    - in scope: every declared target changes, in the direction of the effect's value (for summed rows);
//!    - outside the scope: the target does not change (unless another effect of the item covers it there);
//!    - a scope that matches no attack of any reference weapon of the item's slot (or of the weapons it names) is a
//!      problem: the effect would silently do nothing;
//!    - a slot that no effect of the item declares never changes.
//!
//!    When the class weapon has no attack inside (or, for a scoped effect, outside) an effect's scope, the other
//!    reference weapons of the item's slot are tried, and the weapons the scope names. An item whose class has no
//!    reference weapon is a problem. Targets without an observable slot (weapon-panel stats) are counted as not
//!    probed; a value typed by a parameter is probed without a direction.
//!
//!    The records placed from non-catalogue curated files (T18b) are evaluated the same way: a buff is added to the
//!    scenario (its parameters at their defaults, its default caster), a custom stat with its `value` (the parameter's
//!    default when not 0, else 1), both on the weapons their scopes name and then on every reference weapon (the
//!    rifle first); an Incarnon perk of evolutions II-V is picked on the weapons whose Incarnon line holds it (the
//!    Genesis adapter installed in both builds; evolution I has no perk slot and is counted as not probed); a set
//!    bonus is probed with the set's counting members equipped in both builds, comparing the bundle with and without
//!    the bonus, on the reference weapons of its weapon-mod members (every reference weapon for a set of warframe
//!    mods). An exalted-weapon augment (a warframe mod whose effects all name exalted weapons: Chromatic Blade,
//!    Reactive Storm; T19b, T22-R13) sits in the frame's first general slot and is tried on those weapons. Arcanes,
//!    other warframe mods, auras, shards and stances are still counted as not probed.
//! 2. Every mechanic id of the bundle (the fixed list of 08 E-8.17 and the derived `eff/<item>#<effect>`,
//!    `eff/<item>#<effect>/phase`, `xh/<item>/<effect>`, `dup/<item>#<effect>` ids of engine.md §8.2, for items and set
//!    bonuses) hashes to a distinct FNV-1a value (`MechIdTable::insert`).
//! 3. For every weapon, the items legal in some position of its search (a superset: the weapon mods of its slot,
//!    every slot for an exalted weapon, the weapon arcanes, the frame's mods, auras, arcanes and shards, every
//!    Incarnon perk, buff and custom stat) need at most `N_MECH` (16) `mech.<n>` signatures and 8 extra-hit kinds (engine.md §3, ENG-R8,
//!    P3-1).
//! 4. The curated items that need `Cond::Any`, `Cond::Attack` or a `target_vuln` group with a parameter type are
//!    listed: L2 reports them as `UnsupportedMechanic` (T06 request 3, rulings R-T13-6), and an engine follow-up
//!    implements them once this list is not empty.
//!
//! With slugs, only the items whose slug (`slugify(name)`) or uniqueName is listed are evaluated (the curator's run of
//! pipeline.md §6.3 step 4). With `--dir <d>` (repeatable; the batch acceptance of work-breakdown.md T20-T29, T20-R2),
//! the ids of the curated files under `data/curated/<d>/` are added to that list: every item file's `id` (a set
//! file's mod-set path) and every perk `id` of an Incarnon family file; an id the bundle lacks is a problem (the bundle
//! was not regenerated), and a directory without item files (`overrides/…`) evaluates nothing. `--data <dir>` reads
//! the bundle from another generated directory than `data/generated/` (a build of a curated overlay, T18b).

use anyhow::{Context, Result, bail};
use clap::Parser;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use wfd_engine::Engine;
use wfd_engine::compile::CompiledBuild;
use wfd_engine::mc::keys::{FIXED_MECHANIC_IDS, MechIdTable};
use wfd_engine::state::StateVar;
use wfd_engine::stats::Coeff;
use wfd_model::{
    Aggregate, Attack, AttackRoles, BodyPartSel, BuffInstance, Build, Bundle, ComboType, Cond,
    CondOverride, ConditionMode, ConditionPolicy, CritOutcome, EffectDef, EffectKey, EffectTier,
    EnemyInstance, EvalSettings, ExaltedSel, EximusKind, FactionSel, FormSel, FrameLoadout,
    HitKind, Item, ItemId, ItemKind, LayerSet, Mechanic, ModSlotType, Monotone, ParamValue,
    PelletSel, ProcOutcome, Profile, Scenario, Scope, Slot, SquadAuras, StatKey, Target, Toggles,
    TypeSel, UniqueName, ValueExpr, Variant, Weapon, WeaponItem, WeaponSlot, WeaponTraits,
};

#[derive(Parser, Debug)]
struct Args {
    /// Only these items (slug of the English name, or uniqueName).
    items: Vec<String>,
    /// Workspace root (default: this workspace).
    #[arg(long)]
    root: Option<PathBuf>,
    /// Also the items, perks and set bonuses of the curated files under this directory (relative to
    /// `data/curated/`, or a path); repeatable.
    #[arg(long = "dir")]
    dirs: Vec<PathBuf>,
    /// The generated bundle directory (default: `data/generated/` of the root).
    #[arg(long)]
    data: Option<PathBuf>,
    /// Print every evaluated item.
    #[arg(long)]
    verbose: bool,
}

/// What the smoke run found.
#[derive(Debug, Default)]
pub struct Outcome {
    /// Items (and set bonuses) evaluated with and without themselves.
    pub evaluated: usize,
    /// `evaluated` per kind (`weapon_mod`, `buff`, `custom_stat`, `incarnon_perk`, `set`; T18b).
    pub evaluated_by_kind: BTreeMap<String, usize>,
    /// Effects probed in scope (their declared targets changed as declared on at least one attack).
    pub probed: usize,
    /// Effects not probed, by reason.
    pub not_probed: BTreeMap<String, usize>,
    /// Failures (the run fails when this is not empty).
    pub problems: Vec<String>,
    /// Distinct mechanic ids of the bundle.
    pub mech_ids: usize,
    /// The largest `mech.<n>` signature count of a weapon's search pool and that weapon (the first one on a tie).
    pub max_signatures: (usize, String),
    /// Curated items that need `Cond::Any`.
    pub needs_any: Vec<String>,
    /// Curated items that need `Cond::Attack`.
    pub needs_attack: Vec<String>,
    /// Curated items that need a parameter-typed `target_vuln` group.
    pub needs_param_vuln: Vec<String>,
}

pub fn run(args: &[String]) -> Result<()> {
    let args: Args = crate::parse_args("effect-smoke", args);
    let root = args.root.unwrap_or_else(crate::workspace_root);
    let dir = args.data.unwrap_or_else(|| root.join("data/generated"));
    let gd = wfd_data::GameData::from_json_dir(&dir)
        .with_context(|| format!("loading {}", dir.display()))?;
    let refs = reference_weapons(&root)?;
    let mut only = args.items.clone();
    let mut missing: Vec<String> = Vec::new();
    if !args.dirs.is_empty() {
        let curated = root.join("data/curated");
        let mut ids: Vec<String> = Vec::new();
        for d in &args.dirs {
            let d = if !d.is_absolute() && curated.join(d).is_dir() {
                curated.join(d)
            } else {
                d.clone()
            };
            let found = curated_ids(&d)?;
            println!(
                "effect-smoke: {} item, perk or set id(s) under {}",
                found.len(),
                d.display()
            );
            ids.extend(found);
        }
        let b = gd.bundle();
        let known: BTreeSet<&str> = b
            .items
            .iter()
            .map(|i| i.unique_name.as_str())
            .chain(b.sets.iter().map(|s| s.unique_name.as_str()))
            .collect();
        missing = ids
            .iter()
            .filter(|u| !known.contains(u.as_str()))
            .map(|u| {
                format!(
                    "{u}: a curated file's id that is not in the bundle (regenerate data/generated)"
                )
            })
            .collect();
        only.extend(ids);
        if only.is_empty() {
            // No item file under the directories (an `overrides/` batch): nothing to evaluate, but the bundle-wide
            // checks still run. "/" is neither a slug nor a uniqueName, so it selects nothing.
            only.push("/".into());
        }
    }
    let mut o = smoke(gd.bundle(), &refs, &only, args.verbose)?;
    o.problems.extend(missing);
    let not_probed: usize = o.not_probed.values().sum();
    let widest = if o.max_signatures.0 == 0 {
        "no weapon's pool has one".to_owned()
    } else {
        o.max_signatures.1.clone()
    };
    println!(
        "effect-smoke: {} items evaluated, {} effects probed in and out of scope, {} not probed, {} mechanic ids \
         distinct, at most {} mech.<n> signatures ({widest})",
        o.evaluated, o.probed, not_probed, o.mech_ids, o.max_signatures.0
    );
    for (kind, n) in &o.evaluated_by_kind {
        println!("  evaluated: {n} {kind}");
    }
    for (why, n) in &o.not_probed {
        println!("  not probed: {n} ({why})");
    }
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

/// The ids of the curated files under `dir` (recursively, `*.toml`): an item or set file's `id` (a file with `kind`)
/// and the `id` of every `[[perk]]` of an Incarnon family file. Other files (weapon and attack overrides, rule tables,
/// aliases) add nothing.
pub fn curated_ids(dir: &std::path::Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    if !dir.is_dir() {
        bail!("{} is not a directory", dir.display());
    }
    let mut files = Vec::new();
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).with_context(|| d.display().to_string())? {
            let p = e?.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "toml") {
                files.push(p);
            }
        }
    }
    files.sort();
    for p in files {
        let text = std::fs::read_to_string(&p).with_context(|| p.display().to_string())?;
        let v: serde_json::Value =
            wfd_model::curated::parse_toml(&p, &text).map_err(|e| anyhow::anyhow!("{e}"))?;
        // An item or set file has a `kind`; a weapon override's `id` names a weapon, not an item.
        if v.get("kind").is_some()
            && let Some(id) = v.get("id").and_then(|x| x.as_str())
        {
            out.push(id.to_owned());
        }
        for perk in v
            .get("perk")
            .and_then(|x| x.as_array())
            .into_iter()
            .flatten()
        {
            if let Some(id) = perk.get("id").and_then(|x| x.as_str()) {
                out.push(id.to_owned());
            }
        }
    }
    Ok(out)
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

fn build(w: &Weapon) -> Build {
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

/// The mod slot type of a weapon slot (`None` for exalted weapons, which take the mods of their own kind: every slot
/// is a superset of their pool).
fn mod_slot(s: WeaponSlot) -> Option<ModSlotType> {
    match s {
        WeaponSlot::Primary => Some(ModSlotType::Primary),
        WeaponSlot::Secondary => Some(ModSlotType::Secondary),
        WeaponSlot::Melee => Some(ModSlotType::Melee),
        WeaponSlot::ArchGun => Some(ModSlotType::ArchGun),
        WeaponSlot::ArchMelee => Some(ModSlotType::ArchMelee),
        WeaponSlot::Companion => Some(ModSlotType::Companion),
        WeaponSlot::Exalted => None,
    }
}

fn effect_key(owner: &UniqueName, e: &EffectDef) -> String {
    format!("{owner}#{}", e.id)
}

/// The derived mechanic ids of one effect of an item or a set bonus (engine.md §8.2).
fn derived_ids(owner: &UniqueName, e: &EffectDef) -> Vec<String> {
    let k = effect_key(owner, e);
    let mut v = vec![format!("eff/{k}"), format!("eff/{k}/phase")];
    match &e.target {
        Target::Mechanic(Mechanic::ExtraHit(_)) => v.push(format!("xh/{owner}/{}", e.id)),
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

// ---- 1. Evaluation with and without each item ----

/// Where an effect's declared target shows on a build attack.
#[derive(Debug, Clone, PartialEq)]
enum Probe {
    /// These stat slots (any of them for a group target); `sign` is the declared direction of a summed row (+1 or
    /// −1), `None` when the row's aggregate or the value does not fix it.
    Slots { slots: Vec<u16>, sign: Option<f64> },
    /// The element outcome (01 §4.10).
    Elements,
    /// The mechanic set or its `mech.<n>` / extra-hit slots.
    Mechanic,
    /// A `convert_damage`: the mechanic set (and its slots) or the element outcome; a conversion to an element changes
    /// the element outcome (01 E-1.13: Chromatic Blade's element acts as an innate element and combines), one to
    /// `target_weakness` the mechanics (01 E-1.9). T19b.
    Conversion,
    /// A `counter_bonus`: its `params.stat` slot (the counter at its maximum under `all_max` is a constant there; 04
    /// §5.4, domain-model.md §12.2), in the declared direction of a summed row, or the mechanic set and its slots
    /// (T19b, T22-R4).
    Counter { stat: u16, sign: Option<f64> },
}

/// The maximum-rank number of a value, if it has one.
fn value_of(v: &ValueExpr) -> Option<f64> {
    match v {
        ValueExpr::Const(x) => Some(*x),
        ValueExpr::Ranked { max, .. } => Some(*max),
        ValueExpr::Linear { base, .. } => value_of(base),
        _ => None,
    }
}

/// The probe of an effect's target, or why it has none.
fn probe_of(e: &EffectDef) -> Result<Probe, &'static str> {
    let sign = |k: StatKey| {
        matches!(
            k.meta().aggregate,
            Aggregate::Sum | Aggregate::SumClamp | Aggregate::SumFactor | Aggregate::SumProduct
        )
        .then(|| value_of(&e.value))
        .flatten()
        .filter(|v| *v != 0.0)
        .map(f64::signum)
    };
    match &e.target {
        Target::Stat(StatKey::ElemNc(_)) | Target::Element(_) => Ok(Probe::Elements),
        Target::Stat(k) if k.meta().monotone == Monotone::None => {
            Err("weapon-panel stat (no damage slot)")
        }
        Target::Stat(k) => Ok(Probe::Slots {
            slots: vec![k.index() as u16],
            sign: sign(*k),
        }),
        Target::Faction(_) => Ok(Probe::Slots {
            slots: vec![StatKey::Faction.index() as u16],
            sign: sign(StatKey::Faction),
        }),
        Target::Mult(_) => Ok(Probe::Slots {
            slots: slots_named("mult."),
            sign: None,
        }),
        Target::VulnAdd => Ok(Probe::Slots {
            slots: slots_named("vuln_add."),
            sign: value_of(&e.value).filter(|v| *v != 0.0).map(f64::signum),
        }),
        Target::Mechanic(Mechanic::CounterBonus(p)) => Ok(Probe::Counter {
            stat: p.stat.index() as u16,
            sign: sign(p.stat),
        }),
        Target::Mechanic(Mechanic::ConvertDamage(_)) => Ok(Probe::Conversion),
        Target::Mechanic(_) => Ok(Probe::Mechanic),
    }
}

/// Every stat slot whose registry name starts with `prefix`.
fn slots_named(prefix: &str) -> Vec<u16> {
    (0..wfd_model::N_STATS)
        .filter_map(|i| {
            StatKey::from_index(i)
                .filter(|k| k.name().starts_with(prefix))
                .map(|_| i as u16)
        })
        .collect()
}

/// The mechanic slots (`mech.<n>`, extra-hit rows) a mechanic target may also move.
fn mechanic_slots() -> Vec<u16> {
    let mut v = slots_named("mech.");
    v.extend(slots_named("xh."));
    v
}

/// The declared scope of an effect on one attack of one weapon, read from the data (domain-model.md §11.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InScope {
    /// Every instance of the attack.
    Yes,
    /// Some instances (a per-instance gate: hit outcome, instance flag, extra pellets, DoT ticks or extra hits only,
    /// layers): the target changes through a gated coefficient or a static term.
    Gated,
    /// None of the attack.
    No,
    /// Not decidable from the data alone (a body-part scope: T-03 and the enemy's parts).
    Unknown,
}

fn weapon_in(b: &Bundle, w: &Weapon, s: &Scope) -> bool {
    let f = &s.weapon;
    let named = |names: &[Box<str>], table: &dyn Fn(&str) -> bool| {
        names.is_empty() || names.iter().any(|n| table(n))
    };
    (f.slots.is_empty() || f.slots.contains(&w.slot))
        && (f.classes.is_empty() || f.classes.contains(&w.class))
        && (f.melee_classes.is_empty()
            || w.melee
                .as_ref()
                .is_some_and(|m| f.melee_classes.contains(&m.class)))
        && named(&f.categories, &|n| {
            b.rules
                .categories
                .iter()
                .find(|c| &*c.name == n)
                .is_some_and(|c| w.categories.contains(wfd_model::CategorySet::bit(c.bit)))
        })
        && named(&f.tags, &|n| {
            b.rules
                .tags
                .iter()
                .find(|t| &*t.name == n)
                .is_some_and(|t| w.compat_tags.contains(&t.id))
        })
        && w.traits.contains(f.traits)
        && !w.traits.intersects(f.none_traits)
        && match f.exalted {
            ExaltedSel::Any => true,
            ExaltedSel::Never => !w.traits.contains(WeaponTraits::EXALTED),
            ExaltedSel::Only => w.traits.contains(WeaponTraits::EXALTED),
        }
        && (f.weapons.is_empty() || f.weapons.contains(&w.unique_name))
}

fn in_scope(b: &Bundle, toggles: &Toggles, w: &Weapon, a: &Attack, s: &Scope) -> InScope {
    if !weapon_in(b, w, s) {
        return InScope::No;
    }
    let r = &s.attacks;
    if (!r.any_of.is_empty() && !a.roles.intersects(r.any_of))
        || a.roles.intersects(r.none_of)
        || (!r.triggers.is_empty() && !r.triggers.contains(&a.fire.trigger))
    {
        return InScope::No;
    }
    let incarnon = a.roles.contains(AttackRoles::INCARNON_FORM);
    if (s.form == FormSel::Normal && incarnon) || (s.form == FormSel::Incarnon && !incarnon) {
        return InScope::No;
    }
    let h = &s.hit;
    if let Some(d) = h.min_distance
        && toggles.distance_m <= d
    {
        return InScope::No;
    }
    let mut gated = false;
    if !h.kinds.is_empty() {
        let own = if a.roles.contains(AttackRoles::RADIAL) {
            HitKind::Radial
        } else {
            HitKind::Direct
        };
        if !h.kinds.contains(&own) {
            if !h
                .kinds
                .iter()
                .any(|k| matches!(k, HitKind::DotTick | HitKind::ExtraHit))
            {
                return InScope::No;
            }
            gated = true;
        }
    }
    if s.layers.is_empty() {
        return InScope::No;
    }
    gated |= h
        .outcome
        .as_ref()
        .is_some_and(|o| o.crit != CritOutcome::Any || o.status != ProcOutcome::Any)
        || !h.flags.is_empty()
        || h.pellet == PelletSel::ExtraOnly
        || s.layers != LayerSet::all();
    if !h.body_part.is_empty()
        && !(h.body_part.contains(&BodyPartSel::Body)
            && h.body_part.contains(&BodyPartSel::Head)
            && h.body_part.contains(&BodyPartSel::WeakPoint))
    {
        return InScope::Unknown;
    }
    if gated { InScope::Gated } else { InScope::Yes }
}

/// The scope of an effect on an attack under two scopes at once (the effect's and a `counter_bonus.applies_to`).
fn both(x: InScope, y: InScope) -> InScope {
    use InScope::*;
    match (x, y) {
        (No, _) | (_, No) => No,
        (Unknown, _) | (_, Unknown) => Unknown,
        (Gated, _) | (_, Gated) => Gated,
        (Yes, Yes) => Yes,
    }
}

/// The item's observable change on one build attack: per slot, the static change (`sv`) and the change of the dynamic
/// coefficients compared term by term (slot and state variables; T19b, T22-R4); whether the element outcome and the
/// mechanic set changed.
#[derive(Debug, Default)]
struct Delta {
    /// Per slot, the change of the slot's value at the probe state ([`probe_state_value`]): the static change plus
    /// every changed dynamic term evaluated there. It may be 0 for a slot in `moved` (terms that cancel there).
    slots: BTreeMap<u16, f64>,
    /// The slots with a changed static value or a changed dynamic term.
    moved: BTreeSet<u16>,
    elements: bool,
    mechanics: bool,
}

/// The distinct-status count n of the probe state.
const PROBE_DISTINCT: u8 = 2;

/// The value of a state variable at the smoke's probe state, where the direction of a dynamic change is read: every
/// indicator (gates, predicates, flags, the reloaded fraction) at 1 and every count or multiplier at 2 (the combo
/// tier M(c̄) ≥ 1, 07 §6, so `Per::ComboTierAboveOne`'s M − 1 is positive there; the distinct-status count, stacks of
/// a status or a conditional effect, a `counter_bonus` counter, the sniper combo). The distinct-status predicates are
/// read at that same count: 1{n ≥ k} and 1{n < k} with n = [`PROBE_DISTINCT`].
fn probe_state_value(v: &StateVar) -> f64 {
    match v {
        // The distinct-status predicates read the same n = PROBE_DISTINCT as `Distinct` (08 E-8.9 step 4a).
        StateVar::DistinctAtLeast(k) => f64::from(u8::from(PROBE_DISTINCT >= *k)),
        StateVar::DistinctBelow(k) => f64::from(u8::from(PROBE_DISTINCT < *k)),
        StateVar::Distinct => f64::from(PROBE_DISTINCT),
        StateVar::Stacks(_)
        | StateVar::ComboTier
        | StateVar::SniperCombo
        | StateVar::CondStacks(_)
        | StateVar::Counter(_) => 2.0,
        _ => 1.0,
    }
}

/// The key of a dynamic term: its slot and its state variables (order-free).
fn term_key(c: &Coeff) -> (u16, String) {
    let mut vars: Vec<String> = c.vars.iter().map(|v| format!("{v:?}")).collect();
    vars.sort();
    (c.slot, vars.join("*"))
}

fn delta(base: &CompiledBuild, with: &CompiledBuild, k: usize) -> Delta {
    let mut d = Delta::default();
    let scale = wfd_engine::stats::FIXED_SCALE as f64;
    for (i, (x, y)) in base.sv[k].0.iter().zip(with.sv[k].0.iter()).enumerate() {
        if x != y {
            *d.slots.entry(i as u16).or_default() += (y - x) as f64 / scale;
            d.moved.insert(i as u16);
        }
    }
    // Dynamic terms by (slot, variables): `coef·M − coef` (`Per::ComboTierAboveOne`) is a change even though its
    // coefficients sum to 0 on the slot (T22-R4).
    let mut terms: BTreeMap<(u16, String), (f64, f64)> = BTreeMap::new();
    for (sign, cs) in [(1.0, &with.coeffs[k]), (-1.0, &base.coeffs[k])] {
        for c in cs.iter() {
            let at: f64 = c.vars.iter().map(probe_state_value).product();
            let t = terms.entry(term_key(c)).or_default();
            t.0 += sign * c.coef;
            t.1 += sign * c.coef * at;
        }
    }
    for ((slot, _), (coef, at)) in terms {
        if coef.abs() > 1e-12 {
            *d.slots.entry(slot).or_default() += at;
            d.moved.insert(slot);
        }
    }
    d.slots
        .retain(|s, v| v.abs() > 1e-12 || d.moved.contains(s));
    d.elements = format!("{:?}", base.elements[k]) != format!("{:?}", with.elements[k]);
    d.mechanics = format!("{:?}", base.mechanics[k]) != format!("{:?}", with.mechanics[k]);
    d
}

/// Whether the probe's target moved on this attack, and in the declared direction (`None` = moved, direction not
/// checked or not moved).
fn moved(p: &Probe, d: &Delta) -> (bool, bool) {
    let slots_moved = |slots: &[u16], sign: Option<f64>| {
        let vals: Vec<f64> = slots
            .iter()
            .filter(|s| d.moved.contains(s))
            .map(|s| d.slots.get(s).copied().unwrap_or(0.0))
            .collect();
        let any = !vals.is_empty();
        let dir = match sign {
            Some(sg) => vals.iter().all(|v| v * sg > 0.0),
            None => true,
        };
        (any, any && dir)
    };
    match p {
        Probe::Slots { slots, sign } => slots_moved(slots, *sign),
        Probe::Elements => (d.elements, d.elements),
        Probe::Mechanic => {
            let m = d.mechanics || mechanic_slots().iter().any(|s| d.moved.contains(s));
            (m, m)
        }
        Probe::Conversion => {
            let m =
                d.mechanics || d.elements || mechanic_slots().iter().any(|s| d.moved.contains(s));
            (m, m)
        }
        Probe::Counter { stat, sign } => {
            // Under `all_max` a bounded counter is a constant on its stat (no mechanic instance); otherwise a
            // coefficient on the counter variable and the mechanic (04 §5.4, domain-model.md §12.2).
            let (any, dir) = slots_moved(&[*stat], *sign);
            if any {
                return (any, dir);
            }
            let m = d.mechanics || mechanic_slots().iter().any(|s| d.moved.contains(s));
            (m, m)
        }
    }
}

/// The slots a probe may move (for the "nothing outside the declared targets" check).
fn declared_slots(p: &Probe) -> Vec<u16> {
    match p {
        Probe::Slots { slots, .. } => slots.clone(),
        Probe::Elements => Vec::new(),
        Probe::Mechanic | Probe::Conversion => mechanic_slots(),
        Probe::Counter { stat, .. } => {
            let mut v = mechanic_slots();
            v.push(*stat);
            v
        }
    }
}

/// The weapons an item is tried on: its class weapon first, then the reference weapons of its slot, then the weapons
/// its effects' scopes name. A subject without a slot and class (a buff, a custom stat, a set of warframe mods) is
/// tried on the weapons its scopes name, then on every reference weapon (the rifle first).
fn candidate_weapons<'b>(
    b: &'b Bundle,
    refs: &BTreeMap<String, String>,
    slot: Option<ModSlotType>,
    class: Option<&str>,
    effects: &[EffectDef],
) -> Vec<&'b Weapon> {
    let by_name = |u: &str| b.weapons.iter().find(|w| w.unique_name.as_str() == u);
    let mut out: Vec<&Weapon> = Vec::new();
    let push = |w: &'b Weapon, out: &mut Vec<&'b Weapon>| {
        if !out.iter().any(|x| x.id == w.id) {
            out.push(w);
        }
    };
    if let Some(w) = class.and_then(|c| refs.get(c)).and_then(|u| by_name(u)) {
        push(w, &mut out);
    }
    for u in refs.values() {
        if let Some(w) = by_name(u)
            && w.modular.is_none()
            && slot.is_some()
            && mod_slot(w.slot) == slot
        {
            push(w, &mut out);
        }
    }
    for e in effects {
        for u in &e.scope.weapon.weapons {
            if let Some(w) = by_name(u.as_str()) {
                push(w, &mut out);
            }
        }
    }
    if slot.is_none() && class.is_none() {
        let rifle = refs.get("rifle").map(String::as_str);
        let mut all: Vec<&str> = rifle.into_iter().collect();
        all.extend(
            refs.values()
                .map(String::as_str)
                .filter(|u| Some(*u) != rifle),
        );
        for u in all {
            if let Some(w) = by_name(u)
                && w.modular.is_none()
            {
                push(w, &mut out);
            }
        }
    }
    out
}

/// What the smoke equips to evaluate a subject "with" it; "without" is the same build and scenario without it (for a
/// set bonus, the same build on a bundle without that bonus). T18b added every kind but `Gen`.
#[derive(Debug, Clone)]
enum Equip {
    /// A weapon mod in `gen0` at its maximum rank.
    Gen { item: ItemId, rank: u8 },
    /// A buff in the scenario, its parameters at their defaults, cast by its default caster (04 E-4.10).
    Buff(BuffInstance),
    /// A custom stat with a value (T-26; its effects read the parameter `value`).
    Custom { item: ItemId, value: f64 },
    /// An Incarnon evolution perk of evolutions II-V (`Build.incarnon`), the Genesis adapter installed in both builds.
    Perk { tier: u8, index: u8 },
    /// The counting members of a set, equipped in both builds (09 E-9.40).
    Set { members: Vec<ItemId> },
    /// A warframe mod in the frame's first general slot at its maximum rank (an exalted-weapon augment, T22-R13).
    Frame { item: ItemId, rank: u8 },
}

/// The frame that casts an exalted weapon: the base frame (no `variant_of`) whose Public Export uniqueName shares the
/// weapon's directory (`/Lotus/Powersuits/Excalibur/DoomSword` → `/Lotus/Powersuits/Excalibur/Excalibur`), else any
/// frame there; `None` when no frame shares it.
fn own_frame(b: &Bundle, w: &Weapon) -> Option<wfd_model::FrameId> {
    let dir = |u: &str| u.rsplit_once('/').map(|(d, _)| d.to_owned());
    let wd = dir(w.unique_name.as_str())?;
    let mut there: Vec<&wfd_model::Frame> = b
        .frames
        .iter()
        .filter(|f| dir(f.unique_name.as_str()).as_deref() == Some(wd.as_str()))
        .collect();
    there.sort_by_key(|f| (f.variant_of.is_some(), f.id));
    there.first().map(|f| f.id)
}

/// The exalted weapons an item's effects name, when every effect names only exalted weapons (a frame-slot augment
/// of an exalted weapon: Chromatic Blade on Exalted Blade, Reactive Storm on Desert Wind; T22-R13); else empty.
fn exalted_targets<'b>(b: &'b Bundle, effects: &[EffectDef]) -> Vec<&'b Weapon> {
    let mut out: Vec<&Weapon> = Vec::new();
    for e in effects {
        if e.scope.weapon.weapons.is_empty() {
            return Vec::new();
        }
        for u in &e.scope.weapon.weapons {
            let Some(w) = b.weapons.iter().find(|w| &w.unique_name == u) else {
                return Vec::new();
            };
            if !(w.slot == WeaponSlot::Exalted || w.traits.contains(WeaponTraits::EXALTED)) {
                return Vec::new();
            }
            if !out.iter().any(|x| x.id == w.id) {
                out.push(w);
            }
        }
    }
    out
}

/// An item or a set bonus under test.
struct Subject<'a> {
    name: String,
    unique_name: &'a UniqueName,
    effects: &'a [EffectDef],
    equip: Equip,
}

/// The value a custom stat is evaluated with: its `value` parameter's default when not 0, else 1.
fn custom_value(it: &Item) -> f64 {
    it.params
        .iter()
        .find(|p| p.key.as_str() == "value")
        .and_then(|p| match p.default {
            ParamValue::Num(x) if x != 0.0 => Some(x),
            _ => None,
        })
        .unwrap_or(1.0)
}

/// Puts the members of a set in the slots that count (09 E-9.40 `slots(S-count)`): warframe mods in `fgen`, auras in
/// `aura`, companion mods as declared companion pieces, every other member in the weapon's `gen` slots.
fn equip_members(b: &Bundle, bd: &mut Build, members: &[ItemId]) {
    let (mut g, mut fg, mut au) = (0usize, 0usize, 0usize);
    for id in members {
        let Some(it) = b.items.get(id.idx()) else {
            continue;
        };
        let slot = Slot::Mod {
            item: *id,
            rank: it.max_rank,
            params: Default::default(),
        };
        match it.kind {
            ItemKind::FrameMod { .. } if fg < 8 => {
                bd.frame.r#gen[fg] = slot;
                fg += 1;
            }
            ItemKind::Aura if au < 2 => {
                bd.frame.auras[au] = slot;
                au += 1;
            }
            _ if it.compat.slot_type == Some(ModSlotType::Companion) => {
                bd.companion_set_mods.push(*id);
            }
            _ if g < 8 => {
                bd.r#gen[g] = slot;
                g += 1;
            }
            _ => {}
        }
    }
}

/// The per-effect findings of one item over the weapons tried.
#[derive(Debug, Default, Clone)]
struct EffectProbe {
    in_seen: bool,
    out_seen: bool,
    ok_in: bool,
}

/// Whether a faction bonus applies to the scenario's target (01 §4.15, D-008: the target's faction takes the bonuses
/// of the factions in its `bane_of`).
fn faction_applies(b: &Bundle, sc: &Scenario, sel: &FactionSel) -> bool {
    let FactionSel::Of(slugs) = sel else {
        return true;
    };
    let Some(target) = b
        .enemies
        .get(sc.enemy.enemy.idx())
        .and_then(|e| b.rules.factions.get(e.faction.idx()))
    else {
        return false;
    };
    slugs.iter().any(|s| {
        b.rules
            .factions
            .iter()
            .find(|f| &f.slug == s)
            .is_some_and(|f| target.bane_of.contains(&f.id))
    })
}

/// The scenario against the first enemy of the bundle that takes a faction bonus of `sel` (the in-scope probe of a
/// bane for another faction than the Lancer's).
fn faction_scenario(b: &Bundle, base: &Scenario, sel: &FactionSel) -> Option<Scenario> {
    b.enemies.iter().find_map(|e| {
        let mut sc = base.clone();
        sc.enemy.enemy = e.id;
        sc.enemy.level = e.base_level;
        faction_applies(b, &sc, sel).then_some(sc)
    })
}

/// Probes one subject (an item or a set bonus). `engines` are the engines of the builds without and with it (one
/// bundle, except for a set bonus). Returns the problems found.
#[allow(clippy::too_many_arguments)]
fn probe_item(
    b: &Bundle,
    engines: (&Engine<'_>, &Engine<'_>),
    lancer: &Scenario,
    subject: &Subject<'_>,
    weapons: &[&Weapon],
    probes: &[Option<Probe>],
    o: &mut Outcome,
    verbose: bool,
) -> Vec<String> {
    let en = |k: &wfd_model::NameKey| b.names.get("en", k).unwrap_or_default().to_owned();
    let name = subject.name.as_str();
    let effects = subject.effects;
    let mut problems = Vec::new();
    let mut seen: Vec<EffectProbe> = vec![EffectProbe::default(); effects.len()];
    // Every conditional effect forced on (testing.md §3).
    let mut sc = lancer.clone();
    for e in effects {
        if !e.when.is_always() {
            sc.conditions.overrides.insert(
                EffectKey::of(subject.unique_name, &e.id),
                CondOverride::Force(true),
            );
        }
    }
    // The Lancer on every weapon; a bane of another faction also against an enemy of that faction, on the class
    // weapon.
    let mut runs: Vec<(Scenario, &Weapon)> = weapons.iter().map(|w| (sc.clone(), *w)).collect();
    for e in effects {
        if let Target::Faction(sel) = &e.target
            && !faction_applies(b, &sc, sel)
            && let Some(f) = faction_scenario(b, &sc, sel)
        {
            runs.insert(1.min(runs.len()), (f, weapons[0]));
        }
    }
    for (wi, (sc, w)) in runs.iter().enumerate() {
        // After the first run, another is only needed while an effect lacks an in-scope probe (or, with a
        // non-default scope or a faction target, an out-of-scope one).
        if wi > 0
            && !effects.iter().zip(&seen).zip(probes).any(|((e, s), p)| {
                p.is_some()
                    && (!s.in_seen
                        || ((!e.scope.is_any() || matches!(e.target, Target::Faction(_)))
                            && !s.out_seen))
            })
        {
            break;
        }
        let mut base = build(w);
        let mut sc_with = sc.clone();
        match &subject.equip {
            Equip::Perk { .. } => base.genesis_installed = true,
            Equip::Set { members } => equip_members(b, &mut base, members),
            // The augment's exalted weapon is cast by its own frame (T22-R13): that frame is equipped in both builds.
            Equip::Frame { .. } => base.frame.frame = own_frame(b, w),
            _ => {}
        }
        let mut with = base.clone();
        match &subject.equip {
            Equip::Gen { item, rank } => {
                with.r#gen[0] = Slot::Mod {
                    item: *item,
                    rank: *rank,
                    params: Default::default(),
                };
            }
            Equip::Buff(bi) => sc_with.buffs.push(bi.clone()),
            Equip::Custom { item, value } => sc_with.custom.push((*item, *value)),
            Equip::Perk { tier, index } => {
                // Evolutions II-V have a slot; the caller only probes tiers 2..=T(W).
                if let Some(slot) = with.incarnon.get_mut(usize::from(*tier).wrapping_sub(2)) {
                    *slot = Some(*index);
                }
            }
            Equip::Set { .. } => {}
            Equip::Frame { item, rank } => {
                with.frame.r#gen[0] = Slot::Mod {
                    item: *item,
                    rank: *rank,
                    params: Default::default(),
                };
            }
        }
        let compile =
            |engine: &Engine<'_>, bd: &Build, sc: &Scenario| -> Result<CompiledBuild, String> {
                let cs = engine
                    .compile_scenario(bd, sc, None)
                    .map_err(|e| format!("L0: {e}"))?;
                engine
                    .compile_build(&cs, bd)
                    .map_err(|e| format!("L2: {e}"))
            };
        let (cb0, cb1) = match (
            compile(engines.0, &base, sc),
            compile(engines.1, &with, &sc_with),
        ) {
            (Ok(x), Ok(y)) => (x, y),
            (Err(e), _) | (_, Err(e)) => {
                problems.push(format!("{name} on {}: {e}", en(&w.name)));
                continue;
            }
        };
        let toggles = &sc.toggles;
        for (k, a_idx) in cb1.attacks.iter().enumerate() {
            let Some(a) = w.attacks.get(a_idx.idx()) else {
                continue;
            };
            let d = delta(&cb0, &cb1, k);
            let at = format!("{} / {}", en(&w.name), a.key.slug);
            let mut covered: BTreeSet<u16> = BTreeSet::new();
            let mut elements_ok = false;
            let mut mech_ok = false;
            let scopes: Vec<InScope> = effects
                .iter()
                .map(|e| match &e.target {
                    // A bane is in scope against a target of its faction only (01 §4.15).
                    Target::Faction(sel) if !faction_applies(b, sc, sel) => InScope::No,
                    // A counter's `applies_to` narrows the instances that read it (Melee Animosity: heavies only).
                    Target::Mechanic(Mechanic::CounterBonus(p)) => match &p.applies_to {
                        Some(at) => both(
                            in_scope(b, toggles, w, a, &e.scope),
                            in_scope(b, toggles, w, a, at),
                        ),
                        None => in_scope(b, toggles, w, a, &e.scope),
                    },
                    _ => in_scope(b, toggles, w, a, &e.scope),
                })
                .collect();
            for (i, (e, p)) in effects.iter().zip(probes).enumerate() {
                let Some(p) = p else { continue };
                if scopes[i] != InScope::No {
                    covered.extend(declared_slots(p));
                    elements_ok |= matches!(p, Probe::Elements | Probe::Conversion);
                    mech_ok |= matches!(
                        p,
                        Probe::Mechanic | Probe::Counter { .. } | Probe::Conversion
                    );
                }
                let (any, dir) = moved(p, &d);
                match scopes[i] {
                    InScope::Yes | InScope::Gated => {
                        seen[i].in_seen = true;
                        if dir {
                            seen[i].ok_in = true;
                        } else if !any {
                            problems.push(format!(
                                "{name}#{}: no change of its target on {at} (in scope)",
                                e.id
                            ));
                        } else {
                            problems.push(format!(
                                "{name}#{}: its target moves against the declared direction on {at}",
                                e.id
                            ));
                        }
                    }
                    InScope::No => {
                        seen[i].out_seen = true;
                        // Another effect of the item in scope here may move the same target.
                        let shared = effects.iter().zip(probes).enumerate().any(|(j, (_, q))| {
                            j != i
                                && scopes[j] != InScope::No
                                && q.as_ref().is_some_and(|q| {
                                    *q == *p
                                        || declared_slots(q)
                                            .iter()
                                            .any(|s| declared_slots(p).contains(s))
                                })
                        });
                        if any && !shared {
                            problems.push(format!(
                                "{name}#{}: changes its target on {at}, outside its scope",
                                e.id
                            ));
                        }
                    }
                    InScope::Unknown => {}
                }
            }
            let unknown = scopes.contains(&InScope::Unknown) || probes.iter().any(Option::is_none);
            if !unknown {
                for slot in &d.moved {
                    let v = d.slots.get(slot).copied().unwrap_or(0.0);
                    if !covered.contains(slot) {
                        let key = StatKey::from_index(usize::from(*slot))
                            .map(|k| k.name())
                            .unwrap_or_default();
                        problems.push(format!(
                            "{name}: changes {key} (by {v} at the probe state) on {at}, which no effect in scope \
                             declares"
                        ));
                    }
                }
                if d.elements && !elements_ok {
                    problems.push(format!(
                        "{name}: changes the element outcome on {at}, which no effect in scope declares"
                    ));
                }
                if d.mechanics && !mech_ok {
                    problems.push(format!(
                        "{name}: changes the mechanics on {at}, which no effect in scope declares"
                    ));
                }
            }
        }
    }
    for (i, (e, p)) in effects.iter().zip(probes).enumerate() {
        if p.is_none() {
            continue;
        }
        if !seen[i].in_seen {
            if scope_undecidable(&e.scope) {
                *o.not_probed
                    .entry("scope decided by T-03 (body part)".into())
                    .or_default() += 1;
            } else {
                problems.push(format!(
                    "{name}#{}: its scope matches no attack of the reference weapons of its slot ({}): the effect \
                     would do nothing",
                    e.id,
                    weapons
                        .iter()
                        .map(|w| en(&w.name))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        } else if seen[i].ok_in {
            o.probed += 1;
        }
    }
    if verbose && problems.is_empty() {
        println!("ok {name}");
    }
    problems
}

fn scope_undecidable(s: &Scope) -> bool {
    !s.hit.body_part.is_empty()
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
    let owners = b
        .items
        .iter()
        .map(|it| (&it.unique_name, &it.effects))
        .chain(b.sets.iter().map(|s| (&s.unique_name, &s.bonus)));
    for (owner, effects) in owners {
        for e in effects {
            for id in derived_ids(owner, e) {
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
    let sig_of = |effects: &[EffectDef]| -> (BTreeSet<String>, BTreeSet<String>) {
        let mut m = BTreeSet::new();
        let mut x = BTreeSet::new();
        for e in effects {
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
    // A weapon mod whose compat names weapons and no category node (an augment) attaches only to those weapons
    // (09 E-9.4; `wfd-data` legality `node_ok`), so it joins their pools, not its slot's.
    let mut by_weapon: BTreeMap<wfd_model::WeaponId, (BTreeSet<String>, BTreeSet<String>)> =
        BTreeMap::new();
    for it in &b.items {
        let (m, x) = sig_of(&it.effects);
        if m.is_empty() && x.is_empty() {
            continue;
        }
        if matches!(it.kind, ItemKind::WeaponMod { .. })
            && it.compat.categories.is_empty()
            && !it.compat.weapons.is_empty()
        {
            for w in &it.compat.weapons {
                let e = by_weapon.entry(*w).or_default();
                e.0.extend(m.iter().cloned());
                e.1.extend(x.iter().cloned());
            }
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
    // Set bonuses (T18b) join the pool of every weapon: their members may sit on the weapon or the frame.
    for s in &b.sets {
        let (m, x) = sig_of(&s.bonus);
        let e = by_slot.entry("any".to_owned()).or_default();
        e.0.extend(m);
        e.1.extend(x);
    }
    for w in &b.weapons {
        // An exalted weapon takes the mods of its kind (Artemis Bow primary, Regulators secondary, Exalted Blade
        // melee): the union of every slot is a superset of its pool.
        let slots: Vec<String> = match mod_slot(w.slot) {
            Some(s) => vec![format!("{s:?}")],
            None => [
                ModSlotType::Primary,
                ModSlotType::Secondary,
                ModSlotType::Melee,
            ]
            .iter()
            .map(|s| format!("{s:?}"))
            .collect(),
        };
        let mut m = frame_side.0.clone();
        let mut x = frame_side.1.clone();
        for key in slots.iter().map(String::as_str).chain(["any"]) {
            if let Some((a, c)) = by_slot.get(key) {
                m.extend(a.iter().cloned());
                x.extend(c.iter().cloned());
            }
        }
        if let Some((a, c)) = by_weapon.get(&w.id) {
            m.extend(a.iter().cloned());
            x.extend(c.iter().cloned());
        }
        if m.len() > o.max_signatures.0 {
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
    let wanted = |name: &str, u: &UniqueName| {
        only.is_empty()
            || only
                .iter()
                .any(|s| *s == slug(name) || s.as_str() == u.as_str())
    };
    let probes_of = |effects: &[EffectDef], o: &mut Outcome| -> Vec<Option<Probe>> {
        effects
            .iter()
            .map(|e| match probe_of(e) {
                Ok(p) => Some(p),
                Err(why) => {
                    *o.not_probed.entry(why.into()).or_default() += 1;
                    None
                }
            })
            .collect()
    };
    for it in &b.items {
        let tier = it.effect_tier;
        if !matches!(tier, Some(EffectTier::Curated | EffectTier::StatLine))
            || !it.status.in_optimizer_pool()
        {
            continue;
        }
        let name = en(&it.name);
        if !wanted(&name, &it.unique_name) {
            continue;
        }
        let not_probed = |why: &str, n: usize, o: &mut Outcome| {
            if n > 0 {
                *o.not_probed.entry(why.into()).or_default() += n;
            }
        };
        // The subject's equipment and the weapons it is tried on (T18b: buffs, custom stats and Incarnon perks).
        let (equip, weapons) = match &it.kind {
            ItemKind::WeaponMod { .. } => {
                let probes = probes_of(&it.effects, &mut o);
                if probes.iter().all(Option::is_none) {
                    continue;
                }
                let Some(class) = class_of(b, it) else {
                    // Archmelee damage is out of scope (00 §1.3).
                    not_probed(
                        "archmelee or unslotted mod (00 §1.3)",
                        probes.iter().filter(|p| p.is_some()).count(),
                        &mut o,
                    );
                    continue;
                };
                if !refs.contains_key(class) {
                    o.problems.push(format!(
                        "{name}: class {class} has no reference weapon in data/fixtures/reference_weapons.toml"
                    ));
                    continue;
                }
                let weapons =
                    candidate_weapons(b, refs, it.compat.slot_type, Some(class), &it.effects);
                if weapons.is_empty() {
                    o.problems.push(format!(
                        "{name}: reference weapon {} ({class}) is not in the bundle",
                        refs[class]
                    ));
                    continue;
                }
                let subject = Subject {
                    name: name.clone(),
                    unique_name: &it.unique_name,
                    effects: &it.effects,
                    equip: Equip::Gen {
                        item: it.id,
                        rank: it.max_rank,
                    },
                };
                o.evaluated += 1;
                *o.evaluated_by_kind.entry("weapon_mod".into()).or_default() += 1;
                let p = probe_item(
                    b,
                    (&engine, &engine),
                    &sc,
                    &subject,
                    &weapons,
                    &probes,
                    &mut o,
                    verbose,
                );
                o.problems.extend(p);
                continue;
            }
            ItemKind::Buff { default_caster, .. } => (
                Equip::Buff(BuffInstance {
                    item: it.id,
                    params: it
                        .params
                        .iter()
                        .map(|p| (p.key.clone(), p.default.clone()))
                        .collect(),
                    caster: default_caster.caster(),
                }),
                candidate_weapons(b, refs, None, None, &it.effects),
            ),
            ItemKind::CustomStat { .. } => (
                Equip::Custom {
                    item: it.id,
                    value: custom_value(it),
                },
                candidate_weapons(b, refs, None, None, &it.effects),
            ),
            ItemKind::IncarnonPerk { tier, index, .. } => {
                if *tier < 2 {
                    // Evolution I is the form itself: no `Build.incarnon` slot picks it (09 §13).
                    not_probed(
                        "Incarnon evolution I (no perk slot)",
                        it.effects.len(),
                        &mut o,
                    );
                    continue;
                }
                let carriers: Vec<&Weapon> = b
                    .weapons
                    .iter()
                    .filter(|w| {
                        // An evolution above T(W) (5 native, 4 Genesis; 09 E-9.60) has no choice.
                        w.incarnon.as_ref().is_some_and(|inc| {
                            *tier <= if inc.native { 5 } else { 4 }
                                && inc
                                    .tiers
                                    .get(usize::from(*tier) - 1)
                                    .is_some_and(|t| t.get(usize::from(*index)) == Some(&it.id))
                        })
                    })
                    .collect();
                if carriers.is_empty() {
                    o.problems.push(format!(
                        "{name}: no weapon's Incarnon line holds the perk at evolution {tier}, index {index}"
                    ));
                    continue;
                }
                (
                    Equip::Perk {
                        tier: *tier,
                        index: *index,
                    },
                    carriers,
                )
            }
            // An exalted-weapon augment (Chromatic Blade, Reactive Storm; T22-R13): a warframe mod whose effects all
            // name exalted weapons sits in the frame's general slots and is tried on those weapons.
            ItemKind::FrameMod { .. } if !exalted_targets(b, &it.effects).is_empty() => (
                Equip::Frame {
                    item: it.id,
                    rank: it.max_rank,
                },
                exalted_targets(b, &it.effects),
            ),
            _ => {
                not_probed(
                    "item kind the smoke cannot equip yet",
                    it.effects.len(),
                    &mut o,
                );
                continue;
            }
        };
        let probes = probes_of(&it.effects, &mut o);
        if probes.iter().all(Option::is_none) {
            continue;
        }
        let subject = Subject {
            name: name.clone(),
            unique_name: &it.unique_name,
            effects: &it.effects,
            equip,
        };
        o.evaluated += 1;
        *o.evaluated_by_kind
            .entry(it.kind.slug().into())
            .or_default() += 1;
        let p = probe_item(
            b,
            (&engine, &engine),
            &sc,
            &subject,
            &weapons,
            &probes,
            &mut o,
            verbose,
        );
        o.problems.extend(p);
    }
    // Set bonuses (T18b): the counting members equipped in both builds; "without" is the bundle without this bonus.
    for s in b.sets.iter().filter(|s| !s.bonus.is_empty()) {
        let name = en(&s.name);
        if !wanted(&name, &s.unique_name) {
            continue;
        }
        let probes = probes_of(&s.bonus, &mut o);
        if probes.iter().all(Option::is_none) {
            continue;
        }
        let members: Vec<ItemId> = s
            .members
            .iter()
            .copied()
            .filter(|m| !s.noncounting.contains(m))
            .collect();
        let weapon_member = members
            .iter()
            .filter_map(|m| b.items.get(m.idx()))
            .find(|it| matches!(it.kind, ItemKind::WeaponMod { .. }));
        let weapons = match weapon_member {
            Some(m) => match class_of(b, m) {
                Some(class) => {
                    candidate_weapons(b, refs, m.compat.slot_type, Some(class), &s.bonus)
                }
                None => {
                    *o.not_probed
                        .entry("archmelee or unslotted mod (00 §1.3)".into())
                        .or_default() += probes.iter().filter(|p| p.is_some()).count();
                    continue;
                }
            },
            None => candidate_weapons(b, refs, None, None, &s.bonus),
        };
        if weapons.is_empty() {
            o.problems
                .push(format!("set {name}: no reference weapon to equip it on"));
            continue;
        }
        let mut without = b.clone();
        without.sets[s.id.idx()].bonus.clear();
        let engine_without = Engine::new(&without);
        let subject = Subject {
            name: format!("set {name}"),
            unique_name: &s.unique_name,
            effects: &s.bonus,
            equip: Equip::Set { members },
        };
        o.evaluated += 1;
        *o.evaluated_by_kind.entry("set".into()).or_default() += 1;
        let p = probe_item(
            b,
            (&engine_without, &engine),
            &sc,
            &subject,
            &weapons,
            &probes,
            &mut o,
            verbose,
        );
        o.problems.extend(p);
    }
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle() -> (Bundle, BTreeMap<String, String>) {
        let root = crate::workspace_root();
        let gd = wfd_data::GameData::from_json_dir(&root.join("data/generated")).expect("bundle");
        (
            gd.bundle().clone(),
            reference_weapons(&root).expect("references"),
        )
    }

    fn serration(b: &mut Bundle) -> &mut Item {
        b.items
            .iter_mut()
            .find(|i| i.unique_name.as_str() == "/Lotus/Upgrades/Mods/Rifle/WeaponDamageAmountMod")
            .expect("Serration")
    }

    /// testing.md §3 on the committed data: Serration's `base_dmg` changes on every attack of the Braton Prime, in
    /// the declared direction; a conditional copy is forced on.
    #[test]
    fn smoke_serration_passes_and_conditions_are_forced() {
        let (mut b, refs) = bundle();
        let o = smoke(&b, &refs, &["serration".into()], false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!((o.evaluated, o.probed), (1, 1));
        serration(&mut b).effects[0].when = Cond::Trigger {
            trigger: wfd_model::TriggerId::OnKill,
            chance: 1.0,
            chance_rank: None,
            bind_chance: None,
            hit_unit: Default::default(),
        };
        let o = smoke(&b, &refs, &["serration".into()], false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!(o.probed, 1);
    }

    /// A mis-scoped effect that would silently do nothing (a rifle mod scoped to heavy attacks) is a problem.
    #[test]
    fn smoke_reports_a_scope_that_matches_nothing() {
        let (mut b, refs) = bundle();
        serration(&mut b).effects[0].scope.attacks.any_of = AttackRoles::HEAVY;
        let o = smoke(&b, &refs, &["serration".into()], false).unwrap();
        assert!(
            o.problems.iter().any(|p| p.contains("matches no attack")),
            "{:?}",
            o.problems
        );
    }

    fn item_mut<'b>(b: &'b mut Bundle, u: &str) -> &'b mut Item {
        b.items
            .iter_mut()
            .find(|i| i.unique_name.as_str() == u)
            .unwrap_or_else(|| panic!("{u}"))
    }

    /// T22-R4 on the committed data: Blood Rush and Weeping Wounds (`Per::ComboTierAboveOne`, lowered to
    /// `coef·M − coef`, whose coefficients sum to 0 on the slot) and Power Throw and its Flawed form (`counter_bonus`
    /// under `all_max`, a constant on `params.stat`) change their targets in scope, in the declared direction.
    #[test]
    fn smoke_dynamic_terms_and_counters_pass() {
        let (b, refs) = bundle();
        let only: Vec<String> = [
            "blood_rush",
            "weeping_wounds",
            "power_throw",
            "flawed_power_throw",
        ]
        .map(String::from)
        .to_vec();
        let o = smoke(&b, &refs, &only, false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!(o.evaluated, 4);
        assert!(o.probed >= 4, "{}", o.probed);
    }

    /// A mis-scoped counter still fails (T19b keeps what the smoke checks): Power Throw's counter scoped to primary
    /// weapons matches no attack of the melee reference weapons, so it would silently do nothing.
    #[test]
    fn smoke_reports_a_misscoped_counter() {
        let (mut b, refs) = bundle();
        let pt = item_mut(
            &mut b,
            "/Lotus/Upgrades/Mods/Melee/WeaponGlaivePowerthrowMod",
        );
        let e = pt
            .effects
            .iter_mut()
            .find(|e| &*e.id == "throw")
            .expect("throw");
        e.scope.weapon.slots = vec![WeaponSlot::Primary].into();
        let o = smoke(&b, &refs, &["power_throw".into()], false).unwrap();
        assert!(
            o.problems
                .iter()
                .any(|p| p.contains("Power Throw#throw") && p.contains("matches no attack")),
            "{:?}",
            o.problems
        );
    }

    /// The direction of a dynamic change is read at the probe state (indicators 1, counts and multipliers 2): the
    /// terms `0.4·M − 0.4` of `Per::ComboTierAboveOne` move a summed row up, `−0.4·M + 0.4` against a positive value;
    /// terms on one slot with other variables are kept apart (they do not cancel).
    #[test]
    fn smoke_direction_reads_dynamic_terms_at_the_probe_state() {
        let c = |coef: f64, vars: &[StateVar]| Coeff {
            slot: 23,
            coef,
            vars: vars.iter().copied().collect(),
        };
        let up = [c(0.4, &[StateVar::ComboTier]), c(-0.4, &[])];
        assert_ne!(term_key(&up[0]), term_key(&up[1]));
        let at = |cs: &[Coeff]| -> f64 {
            cs.iter()
                .map(|c| c.coef * c.vars.iter().map(probe_state_value).product::<f64>())
                .sum()
        };
        let p = Probe::Slots {
            slots: vec![23],
            sign: Some(1.0),
        };
        for (cs, dir) in [
            (up.to_vec(), true),
            (vec![c(-0.4, &[StateVar::ComboTier]), c(0.4, &[])], false),
        ] {
            let d = Delta {
                slots: [(23u16, at(&cs))].into(),
                moved: [23u16].into(),
                ..Default::default()
            };
            assert_eq!(moved(&p, &d), (true, dir));
        }
        // A counter moves its stat (constant under `all_max`) or, unbounded, its mechanic slots.
        let k = Probe::Counter {
            stat: 23,
            sign: Some(1.0),
        };
        let d = Delta {
            slots: [(23u16, 3.0)].into(),
            moved: [23u16].into(),
            ..Default::default()
        };
        assert_eq!(moved(&k, &d), (true, true));
        assert_eq!(moved(&k, &Delta::default()), (false, false));
        // The distinct-status predicates read the probe's own count n = 2.
        assert_eq!(probe_state_value(&StateVar::Distinct), 2.0);
        assert_eq!(probe_state_value(&StateVar::DistinctAtLeast(2)), 1.0);
        assert_eq!(probe_state_value(&StateVar::DistinctAtLeast(3)), 0.0);
        assert_eq!(probe_state_value(&StateVar::DistinctBelow(3)), 1.0);
        assert_eq!(probe_state_value(&StateVar::DistinctBelow(2)), 0.0);
    }

    /// T22-R13: the exalted-weapon augments (warframe mods in the bundle) are equipped in the frame's general slots
    /// and evaluated on the exalted weapons their effects name, the weapon's own frame equipped: Reactive Storm on
    /// Desert Wind (Baruuk), Chromatic Blade (its conversion parameter now in the bundle, T22-R3) on the three Exalted
    /// Blades (Excalibur). A mis-scoped copy still fails.
    #[test]
    fn smoke_equips_an_exalted_augment() {
        let (mut b, refs) = bundle();
        let only: Vec<String> = ["reactive_storm", "chromatic_blade"]
            .map(String::from)
            .to_vec();
        let o = smoke(&b, &refs, &only, false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!(o.evaluated_by_kind.get("frame_mod"), Some(&2));
        assert!(o.probed >= 4, "{}", o.probed);
        // Each exalted weapon is probed with its own frame equipped (the base frame of its directory).
        let frame_of = |weapon: &str| {
            let w = b
                .weapons
                .iter()
                .find(|w| w.unique_name.as_str() == weapon)
                .unwrap_or_else(|| panic!("{weapon}"));
            own_frame(&b, w).map(|f| b.frames[f.idx()].unique_name.as_str().to_owned())
        };
        for (weapon, frame) in [
            (
                "/Lotus/Powersuits/Excalibur/DoomSword",
                "/Lotus/Powersuits/Excalibur/Excalibur",
            ),
            (
                "/Lotus/Powersuits/Excalibur/DoomSwordPrime",
                "/Lotus/Powersuits/Excalibur/Excalibur",
            ),
            (
                "/Lotus/Powersuits/Pacifist/PacifistFist",
                "/Lotus/Powersuits/Pacifist/Pacifist",
            ),
        ] {
            assert_eq!(frame_of(weapon).as_deref(), Some(frame), "{weapon}");
        }
        let rs = item_mut(&mut b, "/Lotus/Powersuits/Pacifist/PacifistFistAugmentCard");
        let e = rs
            .effects
            .iter_mut()
            .find(|e| &*e.id == "status")
            .expect("status");
        e.scope.attacks.any_of = AttackRoles::THROWN;
        let o = smoke(&b, &refs, &["reactive_storm".into()], false).unwrap();
        assert!(
            o.problems
                .iter()
                .any(|p| p.contains("Reactive Storm#status") && p.contains("matches no attack")),
            "{:?}",
            o.problems
        );
    }

    fn effect(v: serde_json::Value) -> EffectDef {
        serde_json::from_value(v).expect("effect")
    }

    /// Adds a curated item of `kind` with `effects` to the bundle (a placed record of T18b: no compatibility, no set)
    /// and its English name; returns its id.
    fn add_item(
        b: &mut Bundle,
        u: &str,
        name: &str,
        kind: ItemKind,
        effects: Vec<EffectDef>,
        params: Vec<wfd_model::ParamSpec>,
    ) -> ItemId {
        let mut it = serration(b).clone();
        let id = ItemId(b.items.len() as u32);
        it.id = id;
        it.unique_name = UniqueName::from(u);
        it.name = wfd_model::NameKey::new(u);
        it.kind = kind;
        it.compat = Default::default();
        it.incompat = Default::default();
        it.set = None;
        it.effects = effects;
        it.params = params;
        it.status = wfd_model::EffectStatus::Draft;
        it.effect_tier = Some(EffectTier::Curated);
        b.names
            .0
            .get_mut("en")
            .unwrap()
            .insert(it.name.clone(), name.into());
        b.items.push(it);
        id
    }

    /// T18b: a placed test item of each kind (a buff, a custom stat, an Incarnon perk on the Braton Prime, a set
    /// bonus) is evaluated with and without itself and reaches its declared stat in scope; an Incarnon form perk
    /// (evolution I) has no slot and is counted as not probed.
    #[test]
    fn smoke_evaluates_a_placed_item_of_each_kind() {
        let (mut b, refs) = bundle();
        add_item(
            &mut b,
            "wfd:buff/smoke_test",
            "Smoke Test Buff",
            ItemKind::Buff {
                group: wfd_model::BuffGroup::Ability,
                toggle: None,
                strength_scaled: true,
                duration_scaled: false,
                default_caster: Default::default(),
                subsumable: false,
                inspiration_key: None,
                ability_source: true,
            },
            vec![effect(
                serde_json::json!({ "id": "e0", "stat": "base_dmg", "value": 0.5 }),
            )],
            Vec::new(),
        );
        let param: wfd_model::ParamSpec = serde_json::from_value(serde_json::json!({
            "key": "value", "kind": "number", "min": -100.0, "max": 1000.0, "step": 0.0, "default": 0.0
        }))
        .unwrap();
        add_item(
            &mut b,
            "wfd:custom/smoke_test",
            "Smoke Test Custom",
            ItemKind::CustomStat {
                inspiration_key: "p.smoke".into(),
            },
            vec![effect(
                serde_json::json!({ "id": "e0", "stat": "sc_abs", "value": { "param": "value" } }),
            )],
            vec![param],
        );
        let family = wfd_model::FamilyId(0);
        let perk = |tier: u8| ItemKind::IncarnonPerk {
            family,
            tier,
            index: 0,
        };
        let form = add_item(
            &mut b,
            "wfd:perk/smoke_test/form",
            "Smoke Test Form",
            perk(1),
            vec![effect(
                serde_json::json!({ "id": "e0", "stat": "base_dmg", "value": 0.1 }),
            )],
            Vec::new(),
        );
        let second = add_item(
            &mut b,
            "wfd:perk/smoke_test/second",
            "Smoke Test Second",
            perk(2),
            vec![effect(
                serde_json::json!({ "id": "e0", "stat": "cd_base_add", "value": 0.2 }),
            )],
            Vec::new(),
        );
        let w = b
            .weapons
            .iter_mut()
            .find(|w| w.unique_name.as_str() == "/Lotus/Weapons/Tenno/Rifle/BratonPrime")
            .unwrap();
        let mut tiers: [_; 5] = Default::default();
        tiers[0] = std::iter::once(form).collect();
        tiers[1] = std::iter::once(second).collect();
        w.family = Some(family);
        w.incarnon = Some(wfd_model::IncarnonDef {
            family,
            variant: "braton_prime".into(),
            native: false,
            tiers,
        });
        // A set of primary weapon mods and a warframe mod (Aero: Hawk set).
        let set = b
            .sets
            .iter_mut()
            .find(|s| s.unique_name.as_str() == "/Lotus/Upgrades/Mods/Sets/Hawk/HawkSetMod")
            .expect("Aero Set");
        set.bonus = vec![effect(
            serde_json::json!({ "id": "bonus", "stat": "cc_rel", "value": 0.1, "per": ["set_piece"] }),
        )];
        let only: Vec<String> = [
            "smoke_test_buff",
            "smoke_test_custom",
            "smoke_test_form",
            "smoke_test_second",
            "aero_set",
        ]
        .map(String::from)
        .to_vec();
        let o = smoke(&b, &refs, &only, false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        for kind in ["buff", "custom_stat", "incarnon_perk", "set"] {
            assert_eq!(
                o.evaluated_by_kind.get(kind),
                Some(&1),
                "{kind}: {:?}",
                o.evaluated_by_kind
            );
        }
        assert_eq!((o.evaluated, o.probed), (4, 4));
        assert_eq!(
            o.not_probed.get("Incarnon evolution I (no perk slot)"),
            Some(&1)
        );
    }

    /// A placed buff whose scope matches no attack of any reference weapon is a problem, as for a weapon mod.
    #[test]
    fn smoke_reports_a_placed_buff_that_does_nothing() {
        let (mut b, refs) = bundle();
        let mut e = effect(serde_json::json!({ "id": "e0", "stat": "base_dmg", "value": 0.5 }));
        e.scope.weapon.weapons =
            std::iter::once(UniqueName::from("/Lotus/Weapons/Tenno/Rifle/BratonPrime")).collect();
        e.scope.attacks.any_of = AttackRoles::HEAVY;
        add_item(
            &mut b,
            "wfd:buff/smoke_nothing",
            "Smoke Nothing",
            ItemKind::Buff {
                group: wfd_model::BuffGroup::Squad,
                toggle: None,
                strength_scaled: false,
                duration_scaled: false,
                default_caster: Default::default(),
                subsumable: false,
                inspiration_key: None,
                ability_source: false,
            },
            vec![e],
            Vec::new(),
        );
        let o = smoke(&b, &refs, &["smoke_nothing".into()], false).unwrap();
        assert!(
            o.problems.iter().any(|p| p.contains("matches no attack")),
            "{:?}",
            o.problems
        );
    }

    /// `--dir`: the ids of a curated directory are its item files' and set files' `id`s and its perks' `id`s (the T18b
    /// placement fixture tree: a buff, a custom stat, a set file, an Incarnon family).
    #[test]
    fn curated_ids_of_a_directory() {
        let dir = crate::workspace_root().join("crates/wfd-datagen/tests/fixtures/placed/curated");
        let ids = curated_ids(&dir).unwrap();
        for id in [
            "wfd:buff/placement_test",
            "wfd:custom/placement_test",
            "/Lotus/Upgrades/Mods/Sets/Test/PlacementSetMod",
            "wfd:perk/placement_test/form",
            "wfd:perk/placement_test/fifth",
        ] {
            assert!(ids.iter().any(|i| i == id), "{id}: {ids:?}");
        }
        assert_eq!(ids.len(), 3 + 6);
        assert!(curated_ids(&dir.join("missing")).is_err());
    }

    /// The curated overlay of [`smoke_evaluates_placed_files_of_a_datagen_build`]: one file of each placed kind on
    /// real records (the Braton Prime's Genesis line, the Aero Set). Test data, not game data.
    const CHAIN_FILES: [(&str, &str); 4] = [
        (
            "buff/ability/smoke_chain_buff.toml",
            "schema = 1\nid = \"wfd:buff/smoke_chain\"\nname = \"Smoke Chain Buff\"\nkind = \"buff\"\n\
             status = \"draft\"\nsources = [\"T18b smoke chain test\"]\n\
             [[effect]]\nstat = \"base_dmg\"\nvalue = 0.5\n",
        ),
        (
            "custom/smoke_chain_custom.toml",
            "schema = 1\nid = \"wfd:custom/smoke_chain\"\nname = \"Smoke Chain Custom Stat\"\n\
             kind = \"custom_stat\"\nstatus = \"draft\"\ninspiration_key = \"p.smoke_chain\"\n\
             sources = [\"T18b smoke chain test\"]\n\
             [[param]]\nkey = \"value\"\nkind = \"number\"\nmin = -100.0\nmax = 1000.0\nstep = 0.0\ndefault = 0.0\n\
             [[effect]]\nstat = \"sc_abs\"\nvalue = { param = \"value\" }\n",
        ),
        (
            "set/smoke_chain_set.toml",
            "schema = 1\nid = \"/Lotus/Upgrades/Mods/Sets/Hawk/HawkSetMod\"\nname = \"Aero Set\"\nkind = \"set\"\n\
             status = \"draft\"\nsources = [\"T18b smoke chain test\"]\n\
             [[effect]]\nid = \"bonus\"\nstat = \"cc_rel\"\nvalue = 0.1\nper = [\"set_piece\"]\n",
        ),
        (
            "incarnon/primary/smoke_chain.toml",
            "schema = 1\nfamily = \"smoke_chain\"\n\
             variants = { braton_prime = \"/Lotus/Weapons/Tenno/Rifle/BratonPrime\" }\n\
             sources = [\"T18b smoke chain test\"]\n\
             [[perk]]\nid = \"wfd:perk/smoke_chain/form\"\nname = \"Smoke Chain Form\"\ntier = 1\nindex = 0\n\
             status = \"draft\"\n  [[perk.effect]]\n  stat = \"base_dmg\"\n  value = 0.1\n\
             [[perk]]\nid = \"wfd:perk/smoke_chain/two\"\nname = \"Smoke Chain Two\"\ntier = 2\nindex = 0\n\
             status = \"draft\"\n  [[perk.effect]]\n  stat = \"cd_base_add\"\n  value = 0.2\n\
             [[perk]]\nid = \"wfd:perk/smoke_chain/three\"\nname = \"Smoke Chain Three\"\ntier = 3\nindex = 0\n\
             status = \"draft\"\n  [[perk.effect]]\n  stat = \"base_dmg\"\n  value = 0.2\n\
             [[perk]]\nid = \"wfd:perk/smoke_chain/four\"\nname = \"Smoke Chain Four\"\ntier = 4\nindex = 0\n\
             status = \"draft\"\n  [[perk.effect]]\n  stat = \"cc_base_add\"\n  value = 0.1\n",
        ),
    ];

    fn copy_tree(from: &std::path::Path, to: &std::path::Path, skip: &dyn Fn(&str) -> bool) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let p = e.unwrap().path();
            let t = to.join(p.file_name().unwrap());
            if p.is_dir() {
                copy_tree(&p, &t, skip);
            } else {
                let text = std::fs::read(&p).unwrap();
                if !skip(&String::from_utf8_lossy(&text)) {
                    std::fs::write(&t, text).unwrap();
                }
            }
        }
    }

    /// T18b, the whole chain: curated files of each placed kind (a buff, a custom stat, a set bonus, a Genesis
    /// Incarnon family; [`CHAIN_FILES`]) added to `data/curated/` go through the datagen build (join, placement, merge,
    /// validation, derive, emit) from the source cache, are written as a `data/generated/` directory, loaded by
    /// `wfd-data` and evaluated by the smoke, selected by `--dir` ids. Every kind is evaluated and reaches its stat.
    #[test]
    #[ignore = "full_cache: needs `wfd-datagen fetch --from-lock` (a datagen build from the source cache)"]
    fn smoke_evaluates_placed_files_of_a_datagen_build() {
        let root = crate::workspace_root();
        let tmp = std::env::temp_dir().join(format!("xtask-smoke-chain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let (overlay, curated, generated) = (
            tmp.join("overlay"),
            tmp.join("curated"),
            tmp.join("generated"),
        );
        for (rel, text) in CHAIN_FILES {
            let p = overlay.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        // The committed curated tree without a file that names the overlay's set or weapon line (a later batch may
        // author them), then the overlay.
        copy_tree(&root.join("data/curated"), &curated, &|text| {
            text.contains("/Lotus/Upgrades/Mods/Sets/Hawk/HawkSetMod")
                || (text.contains("[[perk]]")
                    && text.contains("\"/Lotus/Weapons/Tenno/Rifle/BratonPrime\""))
        });
        copy_tree(&overlay, &curated, &|_| false);
        let mut cfg = wfd_datagen::PipelineConfig::developer(&root);
        cfg.curated = wfd_datagen::InputTree::Dir(curated);
        cfg.offline = true;
        // The batches' coverage minimums count `data/curated/`, not this overlay.
        cfg.validation = None;
        let out = wfd_datagen::build(
            &cfg,
            &wfd_datagen::NoProgress,
            &std::sync::atomic::AtomicBool::new(false),
        )
        .expect("the datagen build of the overlay");
        assert!(out.report.errors.is_empty(), "{:?}", out.report.errors);
        assert_eq!(
            out.report.set_bonuses.get(&UniqueName::from(
                "/Lotus/Upgrades/Mods/Sets/Hawk/HawkSetMod"
            )),
            Some(&wfd_model::EffectStatus::Draft)
        );
        out.json
            .write(&generated)
            .expect("write the generated files");
        let gd = wfd_data::GameData::from_json_dir(&generated).expect("the generated files load");
        let refs = reference_weapons(&root).unwrap();
        let only = curated_ids(&overlay).unwrap();
        assert_eq!(only.len(), 3 + 4);
        let o = smoke(gd.bundle(), &refs, &only, false).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        for (kind, n) in [
            ("buff", 1),
            ("custom_stat", 1),
            ("incarnon_perk", 3),
            ("set", 1),
        ] {
            assert_eq!(
                o.evaluated_by_kind.get(kind),
                Some(&n),
                "{kind}: {:?}",
                o.evaluated_by_kind
            );
        }
        assert_eq!(o.evaluated, 6);
        assert_eq!(o.probed, 6);
        assert_eq!(
            o.not_probed.get("Incarnon evolution I (no perk slot)"),
            Some(&1)
        );
    }

    /// A bane of another faction is probed against an enemy of that faction (in scope) and the Lancer (out of
    /// scope).
    #[test]
    fn smoke_probes_banes_on_their_faction() {
        let (b, refs) = bundle();
        let o = smoke(&b, &refs, &["bane_of_corpus".into()], false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!(o.probed, 1);
    }
}
