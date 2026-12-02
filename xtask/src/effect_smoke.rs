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
//!    distance; body-part scopes depend on T-03 and are not judged), intersected with the attack-role filters of its
//!    `when` (`Cond::Attack(Roles)`, a static gate per attack that L0 applies also under `Force`; T29-R13), on each
//!    attack:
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
//!    Reactive Storm; T19b, T22-R13) sits in the frame's first general slot and is tried on those weapons. Every other
//!    item kind has its equip path (T19c, T24-R13): a warframe mod in the frame's first general slot, an aura in the
//!    first aura slot, an Archon shard in the first socket (evaluated normal and Tauforged; the Tauforged change of a
//!    slot is checked against the normal one × its factor, 09 §9), a warframe arcane in the frame's first arcane slot
//!    (all four tried like a buff, an exalted weapon with its own frame equipped); a weapon arcane in the slot of its
//!    family (09 E-9.30: `arcane1` for Kitgun and Zaw arcanes, else `arcane0`) on the reference weapons of its arcane
//!    class (a kitgun or zaw assembled from its first parts); a stance with effects equipped in both builds on the melee weapons of its class, "without" being the
//!    bundle without its effects. An effect gated on an Eximus target (`target = eximus`, a gate that
//!    `CondOverride::Force` does not lift) is also run against the Eximus Lancer and is in scope there only
//!    (T21-R10a); a bane, against an enemy of its faction; an effect gated on the T-27 distance (`scope.hit.
//!    min_distance`) also with the target 1 m beyond its farthest gate (T29-R13; the default distance 0 m is inside
//!    every gate's range, where the effect must not move). A weapon mod that names its weapons and no category node
//!    (an augment) is also tried on those weapons (09 E-9.4; T29-R13). A member of a set with a bonus is probed with
//!    that bonus held fixed (T23-R15).
//! 2. Every mechanic id of the bundle (the fixed list of 08 E-8.17 and the derived `eff/<item>#<effect>`,
//!    `eff/<item>#<effect>/phase`, `xh/<item>/<effect>`, `dup/<item>#<effect>` ids of engine.md §8.2, for items and set
//!    bonuses) hashes to a distinct FNV-1a value (`MechIdTable::insert`).
//! 3. For every weapon, the items legal in some position of its search (a superset: the engine's allocation pool,
//!    `compile::sources::allocation_pool` with 09 legality per item, plus every evolution of the weapon's own Incarnon
//!    family, every buff, custom stat and set bonus) need at most `N_MECH` (16) `mech.<n>` signatures and 8 extra-hit
//!    kinds (engine.md §3, ENG-R8, P3-1).
//! 4. The curated items that need `Cond::Any`, `Cond::Attack` on a resolved stat (a role filter is lowered) or a
//!    `target_vuln` group with a parameter type are listed: L2 reports them as `UnsupportedMechanic` (T06 request 3,
//!    rulings R-T13-6), and an engine follow-up implements them once this list is not empty.
//!
//! With slugs, only the items whose slug (`slugify(name)`) or uniqueName is listed are evaluated (the curator's run of
//! pipeline.md §6.3 step 4). With `--dir <d>` (repeatable; the batch acceptance of work-breakdown.md T20-T29, T20-R2),
//! the ids of the curated files under `data/curated/<d>/` are added to that list: every item file's `id` (a set
//! file's mod-set path) and every perk `id` of an Incarnon family file; an id the bundle lacks is a problem (the bundle
//! was not regenerated), a batch directory of [`BATCH_DIRS`] that does not exist yet evaluates nothing (T21-R10c),
//! and any other missing directory is an error (a typo). The override files of one weapon under the directories (`overrides/weapons/<slot>/`,
//! `overrides/attacks/`) are checked field by field ([`check_overrides`], T19c, T21-R10b): each named attack exists,
//! each named field holds its value in the bundle, and a field the schedule reads reaches it (the weapon's schedules
//! change when the field is set to its neutral value). `--data <dir>` reads the bundle from another generated
//! directory than `data/generated/` (a build of a curated overlay, T18b).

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
    Aggregate, ArcaneClass, Attack, AttackIdx, AttackPred, AttackRoles, BodyPartSel, BuffInstance,
    Build, Bundle, ComboType, Cond, CondOverride, ConditionMode, ConditionPolicy, CritOutcome,
    EffectDef, EffectKey, EffectTier, EnemyInstance, EvalSettings, ExaltedSel, EximusKind,
    FactionSel, FormSel, FrameLoadout, HeadshotRule, HitKind, Item, ItemId, ItemKind, LayerSet,
    Mechanic, MeleeClass, ModSlotType, ModularKind, ModularPartKind, Monotone, ParamValue,
    PelletSel, Pick, ProcOutcome, Profile, ReloadSpec, RoleFilter, Scenario, Scope, ShardPick,
    Slot, SquadAuras, StatKey, Target, TargetPred, Toggles, Trigger, TypeSel, UniqueName,
    ValueExpr, Variant, Weapon, WeaponItem, WeaponSlot, WeaponTraits,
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
    /// `evaluated` per kind (the `ItemKind` slug, `set`, and `shard (tauforged)` for the Tauforged run of a shard).
    pub evaluated_by_kind: BTreeMap<String, usize>,
    /// Items (and set bonuses) of the optimizer pool that carry effects, per kind (the denominator of
    /// `evaluated_by_kind` on a full run; T19c).
    pub with_effects_by_kind: BTreeMap<String, usize>,
    /// Effects probed in scope (their declared targets changed as declared on at least one attack).
    pub probed: usize,
    /// Shards whose Tauforged change was compared with their normal change (09 §9; T19c).
    pub tauforged_compared: usize,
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
    /// Curated items that need `Cond::Attack` on a resolved stat (`AttackPred::StatBelow`, `StatAtLeast`; a role
    /// filter is lowered as a gate per attack).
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
    let mut override_files: Vec<PathBuf> = Vec::new();
    if !args.dirs.is_empty() {
        let curated = root.join("data/curated");
        let mut ids: Vec<String> = Vec::new();
        for arg in &args.dirs {
            let Some(d) = resolve_dir(&curated, arg) else {
                println!(
                    "effect-smoke: {} does not exist (a batch directory without a curated file yet): nothing to \
                     evaluate there",
                    curated.join(arg).display()
                );
                continue;
            };
            let found = curated_ids(&d)?;
            override_files.extend(toml_files(&d)?);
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
    if !override_files.is_empty() {
        let ov = check_overrides(gd.bundle(), &override_files)?;
        println!(
            "effect-smoke: {} override file(s) of one weapon checked ({} name no field), {} named field(s) in the \
             bundle, {} of them reach the schedule; {} other file(s) under the directories",
            ov.files, ov.empty, ov.fields, ov.schedule, ov.other
        );
        for n in &ov.notes {
            println!("  note: {n}");
        }
        o.problems.extend(ov.problems);
    }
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
    // Every kind, also those without items yet (T19c: every item kind has an equip path).
    let mut kinds: Vec<String> = [
        "weapon_mod",
        "stance",
        "weapon_arcane",
        "frame_mod",
        "aura",
        "frame_arcane",
        "shard",
        "shard (tauforged)",
        "incarnon_perk",
        "buff",
        "custom_stat",
        "set",
    ]
    .map(String::from)
    .to_vec();
    kinds.extend(
        o.evaluated_by_kind
            .keys()
            .filter(|k| !kinds.contains(k))
            .cloned()
            .collect::<Vec<_>>(),
    );
    for kind in &kinds {
        let n = o.evaluated_by_kind.get(kind).copied().unwrap_or(0);
        let total = o
            .with_effects_by_kind
            .get(kind.trim_end_matches(" (tauforged)"))
            .copied()
            .unwrap_or(0);
        let note = match (kind.as_str(), total) {
            // A kind without effect-bearing items yet: its equip path is covered by the unit tests only (T19c); the
            // batch that authors its items shows a non-zero count in its acceptance.
            (_, 0) => "; none yet: equip path covered by the unit tests".to_owned(),
            ("shard (tauforged)", _) => format!(
                "; {} compared with the normal run (09 §9)",
                o.tauforged_compared
            ),
            _ => String::new(),
        };
        println!("  evaluated: {n} {kind} ({total} in the pool carry effects{note})");
    }
    for (why, n) in &o.not_probed {
        println!("  not probed: {n} ({why})");
    }
    for (what, list) in [
        ("Cond::Any (T06 request 3)", &o.needs_any),
        (
            "Cond::Attack on a resolved stat (T06 request 3)",
            &o.needs_attack,
        ),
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

/// The directories the curation batches own (work-breakdown.md T20-T29, relative to `data/curated/`; the `<slot>`s of
/// `overrides/weapons/` are the bundle weapon files of pipeline.md §8.1). A batch runs `effect-smoke --dir` on each of
/// them as its acceptance, also before its first file exists (T21-R10c).
pub const BATCH_DIRS: &[&str] = &[
    "weapon_mod/rifle",
    "weapon_mod/shotgun",
    "weapon_mod/sniper",
    "weapon_mod/bow",
    "weapon_mod/primary",
    "weapon_mod/launcher",
    "weapon_mod/pistol",
    "weapon_mod/secondary",
    "weapon_mod/melee",
    "weapon_mod/exalted",
    "weapon_mod/archgun",
    "weapon_mod/companion",
    "weapon_mod/augment",
    "stance",
    "weapon_arcane",
    "frame_arcane",
    "set",
    "shard",
    "aura",
    "frame_mod",
    "buff",
    "custom",
    "incarnon/primary",
    "incarnon/secondary",
    "incarnon/melee",
    "overrides/enemies",
    "overrides/weapons/primary",
    "overrides/weapons/secondary",
    "overrides/weapons/melee",
    "overrides/weapons/archgun",
    "overrides/weapons/archmelee",
    "overrides/weapons/companion",
    "overrides/weapons/exalted",
    "overrides/weapons/modular",
];

/// A `--dir` argument: relative to `data/curated/` (a path as given when it exists and `data/curated/<d>` does not).
/// `None` for a batch directory of [`BATCH_DIRS`] that holds no file yet (T21-R10c: `overrides/weapons/modular`);
/// any other missing path (a typo: `shrad`, `overrides/weapons/secondray`) is returned and fails in [`curated_ids`].
pub fn resolve_dir(curated: &std::path::Path, d: &std::path::Path) -> Option<PathBuf> {
    let p = if d.is_absolute() || (d.exists() && !curated.join(d).exists()) {
        d.to_path_buf()
    } else {
        curated.join(d)
    };
    if p.exists() {
        return Some(p);
    }
    // The path below `data/curated/`, without `.` parts and trailing separators; a missing path elsewhere is kept.
    let Ok(rel) = p.strip_prefix(curated) else {
        return Some(p);
    };
    let rel: PathBuf = rel
        .components()
        .filter(|c| !matches!(c, std::path::Component::CurDir))
        .collect();
    let batch = BATCH_DIRS
        .iter()
        .any(|b| std::path::Path::new(b) == rel.as_path());
    (!batch).then_some(p)
}

/// The ids of the curated files under `dir` (recursively, `*.toml`): an item or set file's `id` (a file with `kind`)
/// and the `id` of every `[[perk]]` of an Incarnon family file. Other files (weapon and attack overrides, rule tables,
/// aliases) add nothing.
pub fn curated_ids(dir: &std::path::Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        bail!("{} is not a directory", dir.display());
    }
    for p in toml_files(dir)? {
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

/// The neutral build of a weapon: no mods, rank 30 with a catalyst; a kitgun or zaw takes its first grip and first
/// loader or link (06 E-6.30, 07 E-7.42), so arcanes and mods of assembled weapons can be tried (T19c).
fn build(b: &Bundle, w: &Weapon) -> Build {
    let mut variant = Variant::default();
    if let Some(m) = &w.modular {
        match m.kind {
            ModularKind::Kitgun => {
                variant.kitgun = b
                    .modular
                    .chambers
                    .get(usize::from(m.base))
                    .and_then(|c| c.by_grip.first())
                    .map(|g| (g.grip, 0));
            }
            ModularKind::Zaw => {
                variant.zaw = b
                    .modular
                    .grips
                    .iter()
                    .position(|g| g.kind == ModularPartKind::ZawGrip)
                    .map(|g| (g as u16, 0));
            }
        }
    }
    Build {
        weapon: w.id,
        item: WeaponItem {
            rank: 30,
            catalyst: true,
            capacity_override: None,
            polarities: Default::default(),
        },
        variant,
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

/// The weapons a weapon arcane is tried on (T19c): the reference weapon of its arcane class (09 E-9.30; a kitgun or
/// zaw assembled from its first parts), the other reference weapons of that slot, and the weapons its scopes name; a
/// warframe-class arcane as a buff.
fn arcane_weapons<'b>(
    b: &'b Bundle,
    refs: &BTreeMap<String, String>,
    class: ArcaneClass,
    effects: &[EffectDef],
) -> Vec<&'b Weapon> {
    let (key, slot) = match class {
        ArcaneClass::Primary => ("rifle", Some(ModSlotType::Primary)),
        ArcaneClass::Secondary | ArcaneClass::Pistol => ("pistol", Some(ModSlotType::Secondary)),
        ArcaneClass::Akimbo => ("dual_pistols", Some(ModSlotType::Secondary)),
        ArcaneClass::Melee => ("melee", Some(ModSlotType::Melee)),
        ArcaneClass::Kitgun => ("kitgun", None),
        ArcaneClass::Zaw => ("zaw", None),
        ArcaneClass::Bow => ("bow", Some(ModSlotType::Primary)),
        ArcaneClass::Shotgun => ("shotgun", Some(ModSlotType::Primary)),
        ArcaneClass::Sniper => ("sniper", Some(ModSlotType::Primary)),
        ArcaneClass::ArchGun => ("arch_gun", Some(ModSlotType::ArchGun)),
        ArcaneClass::Frame => return candidate_weapons(b, refs, None, None, effects),
    };
    candidate_weapons(b, refs, slot, Some(key), effects)
}

/// The arcane slot of a weapon arcane's family (09 E-9.30 `slots(W)`): `kitgun(W) → arcane1 ∈ kitgun; zaw(W) → arcane1
/// ∈ zaw`; every other family sits in `arcane0` (the archgun's second slot, `arcane1 ∈ secondary`, is not probed: a
/// secondary arcane is tried on the secondary reference weapons).
fn weapon_arcane_slot(class: ArcaneClass) -> usize {
    match class {
        ArcaneClass::Kitgun | ArcaneClass::Zaw => 1,
        _ => 0,
    }
}

/// The weapons a stance is tried on (T19c): the melee reference weapon when its class is the stance's, then the first
/// non-modular weapons of that melee class in the bundle (two at most).
fn stance_weapons<'b>(
    b: &'b Bundle,
    refs: &BTreeMap<String, String>,
    class: MeleeClass,
) -> Vec<&'b Weapon> {
    let fits = |w: &Weapon| w.melee.as_ref().is_some_and(|m| m.class == class);
    let mut out: Vec<&Weapon> = refs
        .get("melee")
        .and_then(|u| b.weapons.iter().find(|w| w.unique_name.as_str() == u))
        .filter(|w| fits(w))
        .into_iter()
        .collect();
    for w in b.weapons.iter().filter(|w| w.modular.is_none() && fits(w)) {
        if out.len() >= 2 {
            break;
        }
        if !out.iter().any(|x| x.id == w.id) {
            out.push(w);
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
    /// A warframe mod in the frame's first general slot at its maximum rank (an exalted-weapon augment, T22-R13; every
    /// other warframe mod, T19c).
    Frame { item: ItemId, rank: u8 },
    /// An aura in the frame's first aura slot at its maximum rank (T19c, T24-R13).
    Aura { item: ItemId, rank: u8 },
    /// An Archon shard in the frame's first shard socket, normal or Tauforged (09 §9; T19c, T24-R13).
    Shard { item: ItemId, tauforged: bool },
    /// A weapon arcane at its maximum rank in the arcane slot of its family ([`weapon_arcane_slot`], 09 E-9.30; T19c).
    WeaponArcane { item: ItemId, rank: u8, slot: usize },
    /// A warframe arcane in the frame's first arcane slot at its maximum rank (T19c).
    FrameArcane { item: ItemId, rank: u8 },
    /// A stance with effects, equipped in both builds; "without" is the bundle without the stance item's effects (the
    /// stance's combo table stays: it is the weapon's attacks, not an effect; T19c).
    Stance(wfd_model::StanceId),
}

impl Equip {
    /// The equipment sits on the warframe: an exalted weapon is then probed with its own frame equipped in both builds
    /// (it casts the weapon, T22-R13).
    fn frame_side(&self) -> bool {
        matches!(
            self,
            Equip::Frame { .. }
                | Equip::Aura { .. }
                | Equip::Shard { .. }
                | Equip::FrameArcane { .. }
        )
    }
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
            if !is_exalted(w) {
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

/// Whether an effect is gated on an Eximus target (`target = eximus`, 04 §4.3, 05 §7): a gate is static per scenario,
/// never assumed under `all_max` and not lifted by `CondOverride::Force` (L0 drops the effect against another target,
/// `compile/conditions.rs`), so the effect is in scope against an Eximus target only. Read in `when` and
/// `stacks.gain_on`, at the top level or inside an `all` (an `any` is not lowered yet: the list of step 4).
fn needs_eximus(e: &EffectDef) -> bool {
    let mut cs = Vec::new();
    conds(&e.when, &mut cs);
    if let Some(g) = e.stacks.as_ref().and_then(|s| s.gain_on.as_ref()) {
        conds(g, &mut cs);
    }
    cs.iter()
        .any(|c| matches!(c, Cond::Target(TargetPred::Eximus)))
}

/// The attack-role filters of an effect's `when` and `stacks.gain_on` (`Cond::Attack(Roles)`, at the top level or
/// inside an `all`; an `any` is not lowered yet, the list of step 4). L0 reads such a filter as a static gate per
/// attack that `CondOverride::Force` does not lift (`compile/conditions.rs`, `roles_match`; 04 §4.3: attack roles are
/// gates), in the gain event's conjuncts as in the activity condition's, so the effect's scope is the intersection of
/// its `scope` and these filters (T29-R13: Pain Points gains on the primary fire only, Precision Strike on the
/// non-radial grenade hit).
fn when_role_filters(e: &EffectDef) -> Vec<&RoleFilter> {
    fn walk<'c>(c: &'c Cond, out: &mut Vec<&'c RoleFilter>) {
        match c {
            Cond::Attack(AttackPred::Roles(f)) => out.push(f),
            Cond::All(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&e.when, &mut out);
    if let Some(g) = e.stacks.as_ref().and_then(|s| s.gain_on.as_ref()) {
        walk(g, &mut out);
    }
    out
}

/// Whether an attack passes an attack-role filter: the engine's `roles_match` (any of `any_of`, empty = any; none of
/// `none_of`; trigger class in `triggers`, empty = any).
fn roles_match(a: &Attack, f: &RoleFilter) -> bool {
    (f.any_of.is_empty() || a.roles.intersects(f.any_of))
        && !a.roles.intersects(f.none_of)
        && (f.triggers.is_empty() || f.triggers.contains(&a.fire.trigger))
}

/// The T-27 distance gates of an effect (`scope.hit.min_distance`, also on a `counter_bonus.applies_to` and on the
/// sub-scope `when` of a `scope_factor`, which L0 tests through the same scope function): the effect, or its factor,
/// applies only when the target is farther (04 §3.2, §5.3; Range Advantage 10 m, Spring-Loaded Broadhead 15 m).
fn distance_gates(e: &EffectDef) -> Vec<f64> {
    let mut v: Vec<f64> = e.scope.hit.min_distance.into_iter().collect();
    if let Target::Mechanic(Mechanic::CounterBonus(p)) = &e.target
        && let Some(at) = &p.applies_to
    {
        v.extend(at.hit.min_distance);
    }
    v.extend(
        e.scope_factor
            .iter()
            .filter_map(|f| f.when.hit.min_distance),
    );
    v
}

/// The T-27 distance (m) of the scenario that opens every distance gate of the subject (T29-R13): 1 m beyond the
/// farthest gate (a gate holds for a distance strictly greater, `HitScope.min_distance`); `None` without a gate.
fn gate_distance(effects: &[EffectDef]) -> Option<f64> {
    effects
        .iter()
        .flat_map(distance_gates)
        .reduce(f64::max)
        .map(|d| d + 1.0)
}

/// The declared scope of one effect of a subject on one attack of a weapon in scenario `sc`: the effect's `scope`
/// (and a `counter_bonus.applies_to`), intersected with the attack-role filters of its `when` (T29-R13), a bane's
/// faction (01 §4.15) and an Eximus gate (04 §4.3).
fn effect_scope(b: &Bundle, sc: &Scenario, w: &Weapon, a: &Attack, e: &EffectDef) -> InScope {
    let toggles = &sc.toggles;
    if when_role_filters(e).iter().any(|f| !roles_match(a, f)) {
        return InScope::No;
    }
    match &e.target {
        // A bane is in scope against a target of its faction only (01 §4.15).
        Target::Faction(sel) if !faction_applies(b, sc, sel) => InScope::No,
        // An Eximus gate holds against an Eximus target only (04 §4.3: a gate is never assumed or forced).
        _ if needs_eximus(e) && !sc.enemy.eximus => InScope::No,
        // A counter's `applies_to` narrows the instances that read it (Melee Animosity: heavies only).
        Target::Mechanic(Mechanic::CounterBonus(p)) => match &p.applies_to {
            Some(at) => both(
                in_scope(b, toggles, w, a, &e.scope),
                in_scope(b, toggles, w, a, at),
            ),
            None => in_scope(b, toggles, w, a, &e.scope),
        },
        _ => in_scope(b, toggles, w, a, &e.scope),
    }
}

/// The scenario against an Eximus target (T21-R10a): the Lancer as an Eximus when its record allows one (05 §7.3,
/// `EximusData.off`, `kinds`), else the first enemy of the bundle that allows one, with the first kind it lists.
fn eximus_scenario(b: &Bundle, base: &Scenario) -> Option<Scenario> {
    let lancer = b.enemies.get(base.enemy.enemy.idx());
    lancer
        .into_iter()
        .chain(b.enemies.iter())
        .find(|e| !e.eximus.off)
        .map(|e| {
            let mut sc = base.clone();
            sc.enemy.enemy = e.id;
            sc.enemy.level = e.base_level;
            sc.enemy.eximus = true;
            if !e.eximus.kinds.is_empty() && !e.eximus.kinds.contains(&sc.enemy.eximus_kind) {
                sc.enemy.eximus_kind = e.eximus.kinds[0];
            }
            sc
        })
}

/// An exalted weapon (bundle file `exalted`, or the trait).
fn is_exalted(w: &Weapon) -> bool {
    w.slot == WeaponSlot::Exalted || w.traits.contains(WeaponTraits::EXALTED)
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
    // The Lancer on every weapon; an effect gated on an Eximus target (T21-R10a) also against the Eximus Lancer on
    // each weapon, right after the plain run; a bane of another faction also against an enemy of that faction, on
    // the class weapon.
    let eximus = effects
        .iter()
        .any(needs_eximus)
        .then(|| eximus_scenario(b, &sc))
        .flatten();
    // An effect gated on the T-27 distance (`scope.hit.min_distance`) is also run with the target beyond its gate
    // (T29-R13), right after each run at the default distance (0 m, inside every gate's range), on each weapon.
    let far = |x: &Scenario| {
        gate_distance(effects).map(|d| {
            let mut x = x.clone();
            x.toggles.distance_m = d;
            x
        })
    };
    let mut runs: Vec<(Scenario, &Weapon)> = Vec::new();
    for w in weapons {
        for x in std::iter::once(sc.clone()).chain(eximus.clone()) {
            let distant = far(&x);
            runs.push((x, *w));
            if let Some(d) = distant {
                runs.push((d, *w));
            }
        }
    }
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
                        || ((!e.scope.is_any()
                            || matches!(e.target, Target::Faction(_))
                            || needs_eximus(e)
                            || !when_role_filters(e).is_empty())
                            && !s.out_seen))
            })
        {
            break;
        }
        let mut base = build(b, w);
        let mut sc_with = sc.clone();
        match &subject.equip {
            Equip::Perk { .. } => base.genesis_installed = true,
            Equip::Set { members } => equip_members(b, &mut base, members),
            Equip::Stance(st) => base.stance = Some(*st),
            // An exalted weapon is cast by its own frame (T22-R13): that frame is equipped in both builds.
            e if e.frame_side() && is_exalted(w) => base.frame.frame = own_frame(b, w),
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
            Equip::Set { .. } | Equip::Stance(_) => {}
            Equip::Frame { item, rank } => {
                with.frame.r#gen[0] = Slot::Mod {
                    item: *item,
                    rank: *rank,
                    params: Default::default(),
                };
            }
            Equip::Aura { item, rank } => {
                with.frame.auras[0] = Slot::Mod {
                    item: *item,
                    rank: *rank,
                    params: Default::default(),
                };
            }
            Equip::Shard { item, tauforged } => {
                with.frame.shards[0] = Some(ShardPick {
                    item: *item,
                    tauforged: *tauforged,
                });
            }
            Equip::WeaponArcane { item, rank, slot } => with.arcanes[*slot] = Some((*item, *rank)),
            Equip::FrameArcane { item, rank } => with.frame.arcanes[0] = Some((*item, *rank)),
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
                .map(|e| effect_scope(b, sc, w, a, e))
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

/// The Tauforged run of a shard against its normal run (09 §9; T19c): on the first weapon where an effect's declared
/// slot moves, the Tauforged change of every such slot is the normal change × the shard's `tauforged_factor`, or, for
/// an effect with `tauforged_values` and a constant or ranked value, × `tauforged_values[0] / value` (a slot shared by
/// effects with different factors, an effect whose ratio is not a constant, and an element or mechanic target, whose
/// change is not a slot value, are skipped). The slot change is linear in the
/// effect's value (`delta` sums its coefficients), so the ratio holds to the fixed-point step. Counts the compared
/// shards in `o.tauforged_compared`; a shard with no comparable slot is counted as not probed.
fn tauforged_problems(
    b: &Bundle,
    engine: &Engine<'_>,
    lancer: &Scenario,
    it: &Item,
    weapons: &[&Weapon],
    probes: &[Option<Probe>],
    o: &mut Outcome,
) -> Vec<String> {
    let ItemKind::Shard {
        tauforged_factor, ..
    } = it.kind
    else {
        return Vec::new();
    };
    let en = |k: &wfd_model::NameKey| b.names.get("en", k).unwrap_or_default().to_owned();
    let name = en(&it.name);
    // The expected ratio per declared slot (`None`: not comparable).
    let mut ratio: BTreeMap<u16, Option<f64>> = BTreeMap::new();
    for (e, p) in it.effects.iter().zip(probes) {
        let Some(Probe::Slots { slots, .. }) = p else {
            continue;
        };
        // A shard has no rank: a ranked value is its `max` (09 E-9.13 at r = R).
        let r = match (e.tauforged_values.first(), &e.value) {
            (None, _) => Some(tauforged_factor),
            (Some(t), ValueExpr::Const(v) | ValueExpr::Ranked { max: v, .. }) if *v != 0.0 => {
                Some(t / v)
            }
            _ => None,
        };
        for s in slots {
            let x = ratio.entry(*s).or_insert(r);
            if *x != r {
                *x = None;
            }
        }
    }
    let mut sc = lancer.clone();
    for e in &it.effects {
        if !e.when.is_always() {
            sc.conditions.overrides.insert(
                EffectKey::of(&it.unique_name, &e.id),
                CondOverride::Force(true),
            );
        }
    }
    let compile = |bd: &Build| -> Result<CompiledBuild, String> {
        let cs = engine
            .compile_scenario(bd, &sc, None)
            .map_err(|e| format!("L0: {e}"))?;
        engine
            .compile_build(&cs, bd)
            .map_err(|e| format!("L2: {e}"))
    };
    let mut problems = Vec::new();
    for w in weapons {
        let mut base = build(b, w);
        if is_exalted(w) {
            base.frame.frame = own_frame(b, w);
        }
        let with = |tauforged: bool| {
            let mut bd = base.clone();
            bd.frame.shards[0] = Some(ShardPick {
                item: it.id,
                tauforged,
            });
            bd
        };
        let (Ok(cb0), Ok(cbn), Ok(cbt)) =
            (compile(&base), compile(&with(false)), compile(&with(true)))
        else {
            // A compile error is reported by the probes.
            continue;
        };
        let mut compared = false;
        for k in 0..cbn.attacks.len() {
            let (dn, dt) = (delta(&cb0, &cbn, k), delta(&cb0, &cbt, k));
            let (any, bad) = tauforged_mismatches(&ratio, &dn, &dt);
            compared |= any;
            for (s, t, r, n) in bad {
                let key = StatKey::from_index(usize::from(s))
                    .map(|k| k.name())
                    .unwrap_or_default();
                problems.push(format!(
                    "{name} (Tauforged): {key} changes by {t} on {} / {}, not {r} × the normal {n}",
                    en(&w.name),
                    w.attacks
                        .get(cbn.attacks[k].idx())
                        .map(|a| a.key.slug.to_string())
                        .unwrap_or_default()
                ));
            }
        }
        if compared {
            o.tauforged_compared += 1;
            return problems;
        }
    }
    *o.not_probed
        .entry("Tauforged ratio not comparable (no constant ratio on a moved slot)".into())
        .or_default() += 1;
    problems
}

/// The slots of `ratio` that moved in the normal run `dn` and whether the Tauforged run `dt` moved each by the
/// expected ratio (to the fixed-point step): whether any slot was compared, and the mismatches as (slot, Tauforged
/// change, ratio, normal change).
fn tauforged_mismatches(
    ratio: &BTreeMap<u16, Option<f64>>,
    dn: &Delta,
    dt: &Delta,
) -> (bool, Vec<(u16, f64, f64, f64)>) {
    let step = 4.0 / wfd_engine::stats::FIXED_SCALE as f64;
    let mut compared = false;
    let mut bad = Vec::new();
    for (s, r) in ratio {
        let Some(r) = *r else { continue };
        let n = dn.slots.get(s).copied().unwrap_or(0.0);
        if n == 0.0 {
            continue;
        }
        compared = true;
        let t = dt.slots.get(s).copied().unwrap_or(0.0);
        if (t - r * n).abs() > step * r.abs().max(1.0) + 1e-9 * (r * n).abs() {
            bad.push((*s, t, r, n));
        }
    }
    (compared, bad)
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
            // A role filter is lowered (a static gate per attack, `compile/conditions.rs`); a predicate on a resolved
            // stat is not (T29-R13 correction of the triage).
            if cs
                .iter()
                .any(|c| matches!(c, Cond::Attack(p) if !matches!(p, AttackPred::Roles(_))))
                && !o.needs_attack.contains(&name)
            {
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
    // The superset is the engine's own allocation pool (`wfd_engine::compile::sources::allocation_pool`, 09 legality
    // per item: a weapon mod by its slot, compatibility nodes, named weapons and tags (09 E-9.4, E-9.8), a weapon
    // arcane by the arcane slots of the weapon's families (E-9.30), the frame's mods, auras, arcanes and shards), plus
    // every evolution of the weapon's own Incarnon family (E-9.60: evolution I included, which the allocation leaves
    // out) and, in every weapon's pool, the scenario-side items (buffs, custom stats) and the set bonuses
    // (CONTRACTS.md "Rulings on the curation batches T20-T25 and T29" item 3, T23-R2, T26b-R1, T27-R7, T28-R10).
    let item_sigs: Vec<Option<(BTreeSet<String>, BTreeSet<String>)>> = b
        .items
        .iter()
        .map(|it| {
            let (m, x) = sig_of(&it.effects);
            (!m.is_empty() || !x.is_empty()).then_some((m, x))
        })
        .collect();
    let mut any = (BTreeSet::new(), BTreeSet::new());
    for (it, sig) in b.items.iter().zip(&item_sigs) {
        if let (ItemKind::Buff { .. } | ItemKind::CustomStat { .. }, Some((m, x))) = (&it.kind, sig)
        {
            any.0.extend(m.iter().cloned());
            any.1.extend(x.iter().cloned());
        }
    }
    // Set bonuses (T18b) join the pool of every weapon: their members may sit on the weapon or the frame.
    for s in &b.sets {
        let (m, x) = sig_of(&s.bonus);
        any.0.extend(m);
        any.1.extend(x);
    }
    for w in &b.weapons {
        let mut ids: BTreeSet<ItemId> =
            wfd_engine::compile::sources::allocation_pool(b, w, &build(b, w))
                .iter()
                .filter_map(|p| match p {
                    Pick::Mod { item, .. }
                    | Pick::Arcane { item, .. }
                    | Pick::Shard { item, .. }
                    | Pick::Stance { item, .. }
                    | Pick::FrameMod { item, .. }
                    | Pick::Aura { item, .. } => Some(*item),
                    _ => None,
                })
                .collect();
        if let Some(inc) = &w.incarnon {
            ids.extend(inc.tiers.iter().flatten().copied());
        }
        let mut m = any.0.clone();
        let mut x = any.1.clone();
        for id in ids {
            if let Some(Some((a, c))) = item_sigs.get(id.idx()) {
                m.extend(a.iter().cloned());
                x.extend(c.iter().cloned());
            }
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
        if matches!(
            it.effect_tier,
            Some(EffectTier::Curated | EffectTier::StatLine)
        ) && it.status.in_optimizer_pool()
            && !it.effects.is_empty()
        {
            *o.with_effects_by_kind
                .entry(it.kind.slug().into())
                .or_default() += 1;
        }
    }
    // A set bonus of the pool: its status (`SetDef.status`, T19b) in the optimizer pool, as for items.
    let pool_set = |s: &&wfd_model::SetDef| !s.bonus.is_empty() && s.status.in_optimizer_pool();
    *o.with_effects_by_kind.entry("set".into()).or_default() +=
        b.sets.iter().filter(pool_set).count();
    // A member of a set with a bonus is probed with that bonus held fixed: both builds run on the bundle without the
    // bonus, so the change is the member's own (equipping one piece activates the bonus at one piece in the game too,
    // and the bonus is probed by itself in the set run below; T23-R15).
    let set_held_fixed = |it: &Item| -> Option<Bundle> {
        let s = it.set?;
        if b.sets.get(s.idx()).is_none_or(|d| d.bonus.is_empty()) {
            return None;
        }
        let mut x = b.clone();
        x.sets[s.idx()].bonus.clear();
        Some(x)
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
                let mut weapons =
                    candidate_weapons(b, refs, it.compat.slot_type, Some(class), &it.effects);
                // An augment that names its weapons and no category node attaches to those weapons only (09 E-9.4,
                // `wfd-data` legality `node_ok`; T29-R13): they are tried after the reference weapons.
                if it.compat.categories.is_empty() {
                    for w in &it.compat.weapons {
                        if let Some(w) = b.weapons.get(w.idx())
                            && !weapons.iter().any(|x| x.id == w.id)
                        {
                            weapons.push(w);
                        }
                    }
                }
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
                let held = set_held_fixed(it);
                let engine = held.as_ref().map_or(engine, Engine::new);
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
                // A variant whose per-variant value of an effect is 0 gets nothing from that effect by design
                // (`W:Boltor_Incarnon_Genesis` L58-64: Crimson Overture X = 0 on Telos Boltor and Boltor Prime;
                // T26-R1): such a carrier cannot show the effect, so it is tried only when no other carrier is left.
                let zero_on = |w: &Weapon| {
                    w.incarnon.as_ref().is_some_and(|inc| {
                        it.effects.iter().any(|e| match &e.value {
                            ValueExpr::Variants { by } => by.get(&inc.variant) == Some(&0.0),
                            _ => false,
                        })
                    })
                };
                let carriers = if carriers.iter().all(|w| zero_on(w)) {
                    carriers
                } else {
                    carriers.into_iter().filter(|w| !zero_on(w)).collect()
                };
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
            // Every other warframe mod, aura, Archon shard and warframe arcane sits on the frame (T19c, T24-R13) and,
            // like a buff, is tried on the weapons its scopes name, then on every reference weapon (the rifle first).
            ItemKind::FrameMod { .. } => (
                Equip::Frame {
                    item: it.id,
                    rank: it.max_rank,
                },
                candidate_weapons(b, refs, None, None, &it.effects),
            ),
            ItemKind::Aura => (
                Equip::Aura {
                    item: it.id,
                    rank: it.max_rank,
                },
                candidate_weapons(b, refs, None, None, &it.effects),
            ),
            ItemKind::Shard { .. } => (
                Equip::Shard {
                    item: it.id,
                    tauforged: false,
                },
                candidate_weapons(b, refs, None, None, &it.effects),
            ),
            ItemKind::FrameArcane => (
                Equip::FrameArcane {
                    item: it.id,
                    rank: it.max_rank,
                },
                candidate_weapons(b, refs, None, None, &it.effects),
            ),
            // A weapon arcane on the reference weapons of its arcane class (09 E-9.30; T19c).
            ItemKind::WeaponArcane { class } => {
                let weapons = arcane_weapons(b, refs, *class, &it.effects);
                if weapons.is_empty() {
                    o.problems.push(format!(
                        "{name}: arcane class {class:?} has no reference weapon in the bundle"
                    ));
                    continue;
                }
                (
                    Equip::WeaponArcane {
                        item: it.id,
                        rank: it.max_rank,
                        slot: weapon_arcane_slot(*class),
                    },
                    weapons,
                )
            }
            // A stance on the melee weapons of its class (T19c); the stance is equipped in both builds and "without"
            // is the bundle without the stance item's effects.
            ItemKind::Stance { stance } => {
                let Some(class) = b.stances.get(stance.idx()).map(|s| s.class) else {
                    o.problems
                        .push(format!("{name}: its stance record is not in the bundle"));
                    continue;
                };
                let weapons = stance_weapons(b, refs, class);
                if weapons.is_empty() {
                    o.problems.push(format!(
                        "{name}: no melee weapon of its class {class:?} in the bundle"
                    ));
                    continue;
                }
                (Equip::Stance(*stance), weapons)
            }
        };
        let probes = probes_of(&it.effects, &mut o);
        if probes.iter().all(Option::is_none) {
            continue;
        }
        // A shard is also evaluated Tauforged (09 §9: × tauforged_factor, or the effect's `tauforged_values`).
        let mut equips = vec![(equip, it.kind.slug().to_owned(), name.clone())];
        if let Equip::Shard { item, .. } = equips[0].0 {
            equips.push((
                Equip::Shard {
                    item,
                    tauforged: true,
                },
                "shard (tauforged)".to_owned(),
                format!("{name} (Tauforged)"),
            ));
        }
        // A stance's "without" is the bundle without the stance item's effects (its combo table stays).
        let without_bundle = matches!(equips[0].0, Equip::Stance(_)).then(|| {
            let mut x = b.clone();
            x.items[it.id.idx()].effects.clear();
            x
        });
        let held = set_held_fixed(it);
        let engine_with = held.as_ref().map_or(engine, Engine::new);
        let engine_without = without_bundle.as_ref().map_or(engine_with, Engine::new);
        for (equip, kind, label) in equips {
            let subject = Subject {
                name: label,
                unique_name: &it.unique_name,
                effects: &it.effects,
                equip,
            };
            o.evaluated += 1;
            *o.evaluated_by_kind.entry(kind).or_default() += 1;
            let p = probe_item(
                b,
                (&engine_without, &engine_with),
                &sc,
                &subject,
                &weapons,
                &probes,
                &mut o,
                verbose,
            );
            o.problems.extend(p);
        }
        // The Tauforged run applies the Tauforged values (09 §9), not only the normal ones.
        let p = tauforged_problems(b, &engine, &sc, it, &weapons, &probes, &mut o);
        o.problems.extend(p);
    }
    // Set bonuses (T18b): the counting members equipped in both builds; "without" is the bundle without this bonus.
    for s in b.sets.iter().filter(pool_set) {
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

// ---- 5. Override directories (T19c, T21-R10b) ----

/// What the override check found.
#[derive(Debug, Default)]
pub struct OverrideOutcome {
    /// Override files of one weapon checked (`overrides/weapons/<slot>/`, `overrides/attacks/`).
    pub files: usize,
    /// Files that name no field (a documented non-override, e.g. Athodai's T21-R2 note).
    pub empty: usize,
    /// Other files under the directories (rule tables, the Primary Compression rows): not an override of one weapon.
    /// Item, set and Incarnon family files are skipped (the item smoke evaluates them) and not counted.
    pub other: usize,
    /// Named fields whose value is in the bundle.
    pub fields: usize,
    /// Named fields that also reach the schedule (it differs from the schedule with the field at its neutral value).
    pub schedule: usize,
    /// Fields the schedule reads whose absence falls back to an equal value (informational).
    pub notes: Vec<String>,
    /// Failures.
    pub problems: Vec<String>,
}

/// The roles an override adds that the schedule reads (06 §6.4 returning and speargun throws, §6.7 gauge, §9.5
/// reload-triggered and whole-magazine attacks): with these the schedule check applies; other roles act through
/// scopes and are checked in the bundle only.
const SCHEDULE_ROLES: AttackRoles = AttackRoles::RELOAD_TRIGGERED
    .union(AttackRoles::RELOAD_FROM_EMPTY)
    .union(AttackRoles::WHOLE_MAGAZINE)
    .union(AttackRoles::RETURNING)
    .union(AttackRoles::GAUGE_GATED)
    .union(AttackRoles::SPEARGUN_THROW);

/// The horizon of the override schedules (s): long enough for a spool, a Kohm ramp and a reload of every overridden
/// weapon (Catabolyst's reload-triggered impacts, Epitaph's battery).
const SCHEDULE_HORIZON: f64 = 10.0;

/// The schedules of a weapon's attacks (every attack of the build, or those in `only`) on its neutral build against the
/// Lancer (over [`SCHEDULE_HORIZON`]), keyed by attack index: an error is kept as its text, so a field whose removal makes the
/// schedule fail also counts as reaching it.
fn weapon_schedules(
    b: &Bundle,
    sc: &Scenario,
    w: &Weapon,
    only: Option<&BTreeSet<u8>>,
) -> Result<Vec<(u8, String)>, String> {
    let engine = Engine::new(b);
    let mut bd = build(b, w);
    if is_exalted(w) {
        bd.frame.frame = own_frame(b, w);
    }
    let cs = engine
        .compile_scenario(&bd, sc, None)
        .map_err(|e| format!("L0: {e}"))?;
    let cb = engine
        .compile_build(&cs, &bd)
        .map_err(|e| format!("L2: {e}"))?;
    Ok(cb
        .attacks
        .iter()
        .filter(|a| only.is_none_or(|o| o.contains(&a.0)))
        .map(|a| {
            let ra = engine.resolve(&cs, &cb, *a);
            let s = match engine.try_schedule(&cs, &ra, SCHEDULE_HORIZON) {
                Ok(s) => format!("{s:?}"),
                Err(e) => format!("error: {e}"),
            };
            (a.0, s)
        })
        .collect())
}

/// The attacks whose schedules an attack-level field can change: the attack, its parents and every attack below it
/// (children are scheduled with their parent's shots, 06 §9.3).
fn related_attacks(w: &Weapon, i: usize) -> BTreeSet<u8> {
    let above = |mut j: usize| {
        let mut v = vec![j];
        while let Some(p) = w.attacks.get(j).and_then(|a| a.parent) {
            if v.contains(&usize::from(p.0)) {
                break;
            }
            j = usize::from(p.0);
            v.push(j);
        }
        v
    };
    let mut out: BTreeSet<u8> = above(i).into_iter().map(|j| j as u8).collect();
    for j in 0..w.attacks.len() {
        if above(j).contains(&i) {
            out.insert(j as u8);
        }
    }
    out
}

/// Another trigger than `t` (the neutral value of a trigger override: the check is then a sensitivity check).
fn other_trigger(t: Trigger) -> Trigger {
    if t == Trigger::Auto {
        Trigger::Semi
    } else {
        Trigger::Auto
    }
}

/// A change to a copy of a weapon.
type WeaponEdit = Box<dyn Fn(&mut Weapon)>;
/// A change to a copy of an attack.
type AttackEdit = Box<dyn Fn(&mut Attack)>;

/// One named field of an override.
struct FieldCheck {
    label: String,
    /// The bundle holds the override's value.
    in_bundle: bool,
    /// The field's neutral values, tried in order: its absence first, then another value where the absence falls
    /// back to an equal one (Miter's form magazine 20 is also its weapon magazine). Empty: no schedule check (the
    /// field acts through effects, scopes or mods).
    neutral: Vec<WeaponEdit>,
    /// Applied to both copies before the comparison, so the field can act on the neutral build (Komorex's semi-auto
    /// cap binds only above 8 shots/s: the attack's rate is raised to four times the cap).
    stress: Option<WeaponEdit>,
    /// The attack an attack-level field belongs to (its related attacks are compared); `None`: every attack.
    attack: Option<usize>,
}

impl FieldCheck {
    fn bundle_only(label: impl Into<String>, in_bundle: bool) -> Self {
        FieldCheck {
            label: label.into(),
            in_bundle,
            neutral: Vec::new(),
            stress: None,
            attack: None,
        }
    }
    fn weapon(label: impl Into<String>, in_bundle: bool, neutral: Vec<WeaponEdit>) -> Self {
        FieldCheck {
            label: label.into(),
            in_bundle,
            neutral,
            stress: None,
            attack: None,
        }
    }
    /// A check of attack `i`'s field.
    fn attack(
        label: String,
        in_bundle: bool,
        i: usize,
        neutral: Vec<AttackEdit>,
        stress: Option<AttackEdit>,
    ) -> Self {
        let lift = move |f: AttackEdit| -> WeaponEdit {
            Box::new(move |w: &mut Weapon| f(&mut w.attacks[i]))
        };
        FieldCheck {
            label,
            in_bundle,
            neutral: neutral.into_iter().map(lift).collect(),
            stress: stress.map(lift),
            attack: Some(i),
        }
    }
}

/// Whether every authored passive of an override is in the bundle's passives (equal `EffectDef`: the pipeline
/// appends the parsed effects unchanged, T18's `derive::weapons`); other passives of the weapon or attack may be there
/// too.
fn holds_passives(have: &[EffectDef], authored: &[EffectDef]) -> bool {
    authored.iter().all(|p| have.contains(p))
}

fn attack_of(b: &Bundle, w: &Weapon, name: &str) -> Option<usize> {
    w.attacks
        .iter()
        .position(|a| b.names.get("en", &a.name) == Some(name))
}

/// The field checks of a weapon override file (`overrides/weapons/<slot>/`).
fn weapon_override_checks(
    b: &Bundle,
    w: &Weapon,
    f: &wfd_model::curated::WeaponOverrideFile,
    problems: &mut Vec<String>,
) -> Vec<FieldCheck> {
    let mut out: Vec<FieldCheck> = Vec::new();
    if let Some(t) = f.trigger {
        out.push(FieldCheck::weapon(
            "trigger",
            w.trigger == t,
            vec![Box::new(move |w: &mut Weapon| w.trigger = other_trigger(t))],
        ));
    }
    if let Some(m) = &f.magazine {
        let spec = w.magazine.as_ref();
        if let Some(s) = m.size {
            out.push(FieldCheck::weapon(
                "magazine.size",
                spec.is_some_and(|x| x.size == s),
                vec![Box::new(move |w: &mut Weapon| {
                    if let Some(x) = &mut w.magazine {
                        x.size = (s * 2.0).max(1.0);
                    }
                })],
            ));
        }
        if let Some(i) = m.infinite {
            out.push(FieldCheck::weapon(
                "magazine.infinite",
                spec.is_some_and(|x| x.infinite == i),
                vec![Box::new(move |w: &mut Weapon| {
                    if let Some(x) = &mut w.magazine {
                        x.infinite = !i;
                    }
                })],
            ));
        }
        if let Some(bt) = &m.battery {
            out.push(FieldCheck::weapon(
                "magazine.battery",
                spec.is_some_and(|x| x.battery.as_ref() == Some(bt)),
                vec![Box::new(|w: &mut Weapon| {
                    if let Some(x) = &mut w.magazine {
                        x.battery = None;
                    }
                    w.reload = ReloadSpec::Standard { time: 1.0 };
                })],
            ));
        }
    }
    if let Some(r) = &f.reload {
        let neutral = match r {
            ReloadSpec::Standard { time } => ReloadSpec::Standard { time: time * 2.0 },
            _ => ReloadSpec::Standard { time: 1.0 },
        };
        out.push(FieldCheck::weapon(
            "reload",
            w.reload == *r,
            vec![Box::new(move |w: &mut Weapon| w.reload = neutral.clone())],
        ));
    }
    for (label, on, bit) in [
        ("bow", f.bow, WeaponTraits::BOW),
        (
            "cyte_strength",
            f.cyte_strength,
            WeaponTraits::CYTE_STRENGTH,
        ),
    ] {
        if let Some(on) = on {
            out.push(FieldCheck::bundle_only(label, w.traits.contains(bit) == on));
        }
    }
    if let Some(e) = &f.exalted {
        out.push(FieldCheck::bundle_only(
            "exalted",
            w.exalted.as_ref() == Some(e),
        ));
    }
    for g in &f.volley {
        let members: Option<Vec<usize>> = g.iter().map(|n| attack_of(b, w, n)).collect();
        let ok = members.is_some_and(|m| {
            w.groups.iter().any(|x| {
                x.volley
                    && x.members.len() == m.len()
                    && m.iter().all(|i| x.members.contains(&AttackIdx(*i as u8)))
            })
        });
        out.push(FieldCheck::bundle_only(
            format!("volley [{}]", g.join(", ")),
            ok,
        ));
    }
    if !f.passives.is_empty() {
        out.push(FieldCheck::bundle_only(
            "passive",
            holds_passives(&w.passives, &f.passives),
        ));
    }
    for a in &f.attacks {
        let Some(i) = attack_of(b, w, &a.name) else {
            problems.push(format!("the weapon has no attack named \"{}\"", a.name));
            continue;
        };
        let at = &w.attacks[i];
        let mut push =
            |field: &str, ok: bool, neutral: Vec<AttackEdit>, stress: Option<AttackEdit>| {
                out.push(FieldCheck::attack(
                    format!("{}.{field}", a.name),
                    ok,
                    i,
                    neutral,
                    stress,
                ));
            };
        if let Some(t) = a.trigger {
            push(
                "trigger",
                at.fire.trigger == t,
                vec![Box::new(move |x| x.fire.trigger = other_trigger(t))],
                None,
            );
        }
        if let Some(s) = &a.spool {
            push(
                "spool",
                at.fire.spool.as_ref() == Some(s),
                vec![Box::new(|x| x.fire.spool = None)],
                None,
            );
        }
        if let Some(k) = &a.kohm {
            push(
                "kohm",
                at.fire.kohm.as_ref() == Some(k),
                vec![Box::new(|x| x.fire.kohm = None)],
                None,
            );
        }
        if let Some(r) = a.ramp_start {
            // 06 §7.1: s_rmp defaults to 0.2; then half the authored value.
            let set = |v: f64| -> AttackEdit {
                Box::new(move |x: &mut Attack| {
                    if let Some(h) = &mut x.fire.held {
                        h.ramp_start = v;
                    }
                })
            };
            push(
                "ramp_start",
                at.fire.held.as_ref().is_some_and(|h| h.ramp_start == r),
                vec![set(0.2), set(r * 0.5)],
                None,
            );
        }
        if let Some(c) = a.semi_cap {
            // The cap binds above c shots/s only (06 §5.2): both copies fire at 4c.
            push(
                "semi_cap",
                at.fire.semi_cap == Some(c),
                vec![Box::new(|x| x.fire.semi_cap = None)],
                Some(Box::new(move |x| x.fire.rate = x.fire.rate.max(4.0 * c))),
            );
        }
        if let Some(c) = a.charge_time {
            push(
                "charge_time",
                at.fire.charge_time == Some(c),
                vec![
                    Box::new(|x| x.fire.charge_time = None),
                    Box::new(move |x| x.fire.charge_time = Some(2.0 * c)),
                ],
                None,
            );
        }
        if let Some(c) = a.charge_fixed {
            // Charge-rate mods only (06 E-6.4): the neutral build has none.
            out.push(FieldCheck::bundle_only(
                format!("{}.charge_fixed", a.name),
                at.fire.charge_fixed == c,
            ));
        }
        let mut push = |field: &str, ok: bool, neutral: Vec<AttackEdit>| {
            out.push(FieldCheck::attack(
                format!("{}.{field}", a.name),
                ok,
                i,
                neutral,
                None,
            ));
        };
        if let Some(m) = a.magazine_override {
            push(
                "magazine_override",
                at.magazine_override == Some(m),
                vec![
                    Box::new(|x| x.magazine_override = None),
                    Box::new(move |x| x.magazine_override = Some(2.0 * m)),
                ],
            );
        }
        if let Some(g) = &a.gauge {
            push(
                "gauge",
                at.fire.gauge.as_ref() == Some(g) && at.roles.contains(AttackRoles::GAUGE_GATED),
                vec![Box::new(|x| {
                    x.fire.gauge = None;
                    x.roles.remove(AttackRoles::GAUGE_GATED);
                })],
            );
        }
        if let Some(s) = &a.sniper_combo {
            push(
                "sniper_combo",
                at.sniper_combo.as_ref() == Some(s),
                vec![Box::new(|x| x.sniper_combo = None)],
            );
        }
        if let Some(f) = a.no_first_flag {
            push(
                "no_first_flag",
                at.fire.no_first_flag == f,
                vec![Box::new(move |x| x.fire.no_first_flag = !f)],
            );
        }
        if let Some(t) = a.return_time {
            push(
                "return_time",
                at.reload_override == Some(t),
                vec![
                    Box::new(|x| x.reload_override = None),
                    Box::new(move |x| x.reload_override = Some(2.0 * t)),
                ],
            );
        }
        if !a.roles.is_empty() {
            let sched = a.roles & SCHEDULE_ROLES;
            let neutral: Vec<AttackEdit> = if sched.is_empty() {
                Vec::new()
            } else {
                vec![Box::new(move |x| x.roles.remove(sched))]
            };
            push("roles", at.roles.contains(a.roles), neutral);
        }
        if !a.passives.is_empty() {
            push(
                "passive",
                holds_passives(&at.passives, &a.passives),
                Vec::new(),
            );
        }
        if let Some(s) = a.exalted_s {
            push("exalted_s", at.exalted_s == Some(s), Vec::new());
        }
    }
    out
}

/// The field checks of an attack override file (`overrides/attacks/`, 02 §4.10, 06 E-6.23).
fn attack_override_checks(
    b: &Bundle,
    w: &Weapon,
    f: &wfd_model::curated::AttackOverrideFile,
    problems: &mut Vec<String>,
) -> Vec<FieldCheck> {
    let mut out: Vec<FieldCheck> = Vec::new();
    for r in &f.attacks {
        let Some(i) = attack_of(b, w, &r.name) else {
            problems.push(format!("the weapon has no attack named \"{}\"", r.name));
            continue;
        };
        let at = &w.attacks[i];
        let mut push = |field: &str, ok: bool, neutral: Vec<AttackEdit>| {
            out.push(FieldCheck::attack(
                format!("{}.{field}", r.name),
                ok,
                i,
                neutral,
                None,
            ));
        };
        let mut roles = r.roles;
        for (on, bit) in [
            (r.speargun_throw, AttackRoles::SPEARGUN_THROW),
            (r.radial_parent_part, AttackRoles::RADIAL_PARENT_PART),
            (r.torso_only, AttackRoles::TORSO_ONLY),
        ] {
            if on == Some(true) {
                roles |= bit;
            }
        }
        if r.zoom_level.is_some() {
            roles |= AttackRoles::ZOOM_ONLY;
        }
        if !roles.is_empty() {
            let sched = roles & SCHEDULE_ROLES;
            let neutral: Vec<AttackEdit> = if sched.is_empty() {
                Vec::new()
            } else {
                vec![Box::new(move |x| x.roles.remove(sched))]
            };
            push("roles", at.roles.contains(roles), neutral);
        }
        if r.headshot_1x == Some(true) {
            push("headshot_1x", at.headshot == HeadshotRule::OneX, Vec::new());
        }
        if let Some(h) = r.hs_unique {
            push("hs_unique", at.hs_unique == Some(h), Vec::new());
        }
        if !r.forced.is_empty() {
            push(
                "forced",
                r.forced.iter().all(|x| at.forced_cond.contains(x)),
                Vec::new(),
            );
        }
        if let Some(p) = &r.parent {
            let pi = attack_of(b, w, p);
            // A child is scheduled with its parent's shots (06 §9.3): unlinked, it is not.
            push(
                "parent",
                pi.is_some() && at.parent == pi.map(|p| AttackIdx(p as u8)),
                vec![Box::new(|x| x.parent = None)],
            );
        }
        if r.no_parent {
            push("no_parent", at.parent.is_none(), Vec::new());
        }
        if let Some(z) = r.zoom_level {
            push(
                "zoom_level",
                w.zoom
                    .get(usize::from(z))
                    .is_some_and(|l| l.enables.contains(&AttackIdx(i as u8))),
                Vec::new(),
            );
        }
    }
    for g in &f.groups {
        let members: Option<Vec<usize>> = g.members.iter().map(|n| attack_of(b, w, n)).collect();
        let ok = members.is_some_and(|m| {
            w.groups.iter().any(|x| {
                x.combinable == g.combinable
                    && x.summed == g.summed
                    && x.members.len() == m.len()
                    && m.iter().all(|i| x.members.contains(&AttackIdx(*i as u8)))
            })
        });
        out.push(FieldCheck::bundle_only(
            format!("group [{}]", g.members.join(", ")),
            ok,
        ));
    }
    out
}

/// `--dir overrides/…` (T19c, T21-R10b): every override file of one weapon under the directories is checked field by
/// field: the weapon and every named attack exist in the bundle, each named field holds the override's value there,
/// and a field the schedule reads (trigger, magazine, reload, spool, Kohm, ramp, semi cap, charge time, Incarnon
/// magazine, gauge, sniper combo, first-shot flag, return time, the schedule roles, parent links) reaches the schedule:
/// the schedules of the weapon's attacks (neutral build, Lancer, over [`SCHEDULE_HORIZON`]) differ from those of a copy
/// of the weapon with that field at its neutral value (absent; the 06 §7.1 default ramp start 0.2; another trigger,
/// reload or magazine size). Other files (rule tables, the Primary Compression rows, `co_names.toml`) are counted, not
/// checked; item, set and Incarnon family files are skipped.
pub fn check_overrides(b: &Bundle, files: &[PathBuf]) -> Result<OverrideOutcome> {
    use wfd_model::curated::{AttackOverrideFile, WeaponOverrideFile};
    let mut o = OverrideOutcome::default();
    let Some(sc) = scenario(b) else {
        bail!("the Lancer (wfd:enemy/grineer/lancer) is not in the bundle");
    };
    let mut copy = b.clone();
    for p in files {
        let text = std::fs::read_to_string(p).with_context(|| p.display().to_string())?;
        let v: serde_json::Value =
            wfd_model::curated::parse_toml(p, &text).map_err(|e| anyhow::anyhow!("{e}"))?;
        let file = p.display();
        // An item or set file (`kind`) or an Incarnon family file (`[[perk]]`) is the item smoke's: not an override.
        if v.get("kind").is_some() || v.get("perk").is_some() {
            continue;
        }
        let (weapon, parsed): (String, Result<Either, String>) =
            match (v.get("id"), v.get("weapon"), v.get("kind")) {
                (Some(id), _, None) => (
                    id.as_str().unwrap_or_default().to_owned(),
                    wfd_model::curated::parse_toml::<WeaponOverrideFile>(p, &text)
                        .map(Either::Weapon)
                        .map_err(|e| e.to_string()),
                ),
                (None, Some(w), None) => (
                    w.as_str().unwrap_or_default().to_owned(),
                    wfd_model::curated::parse_toml::<AttackOverrideFile>(p, &text)
                        .map(Either::Attacks)
                        .map_err(|e| e.to_string()),
                ),
                _ => {
                    o.other += 1;
                    continue;
                }
            };
        let parsed = match parsed {
            Ok(x) => x,
            Err(e) => {
                o.problems.push(format!("{file}: {e}"));
                continue;
            }
        };
        let Some(w) = b.weapons.iter().find(|w| w.unique_name.as_str() == weapon) else {
            o.problems.push(format!(
                "{file}: weapon {weapon} is not in the bundle (regenerate data/generated)"
            ));
            continue;
        };
        o.files += 1;
        let mut problems = Vec::new();
        let checks = match &parsed {
            Either::Weapon(f) => weapon_override_checks(b, w, f, &mut problems),
            Either::Attacks(f) => attack_override_checks(b, w, f, &mut problems),
        };
        if checks.is_empty() && problems.is_empty() {
            o.empty += 1;
        }
        let wi = w.id.idx();
        for c in &checks {
            if !c.in_bundle {
                problems.push(format!(
                    "{}: the bundle does not hold the override's value",
                    c.label
                ));
                continue;
            }
            o.fields += 1;
            if c.neutral.is_empty() {
                continue;
            }
            // The schedules with the field (after the stress edit, if any) and with each neutral value in turn.
            let related = c.attack.map(|i| related_attacks(w, i));
            let schedules = |edits: &[&WeaponEdit], copy: &mut Bundle| {
                for e in edits {
                    e(&mut copy.weapons[wi]);
                }
                let s = weapon_schedules(copy, &sc, &copy.weapons[wi], related.as_ref());
                copy.weapons[wi] = w.clone();
                s
            };
            let stress: Vec<&WeaponEdit> = c.stress.iter().collect();
            let with = match schedules(&stress, &mut copy) {
                Ok(x) => x,
                Err(e) => {
                    problems.push(format!("{}: the weapon does not compile: {e}", c.label));
                    continue;
                }
            };
            let reached = c.neutral.iter().position(|n| {
                let mut edits = stress.clone();
                edits.push(n);
                schedules(&edits, &mut copy).as_ref() != Ok(&with)
            });
            match reached {
                Some(0) => o.schedule += 1,
                Some(_) => {
                    o.schedule += 1;
                    o.notes.push(format!(
                        "{file}: {}: the schedule reads the field, but without it falls back to an equal value",
                        c.label
                    ));
                }
                None => problems.push(format!(
                    "{}: the override does not reach the schedule (the schedules equal those with the field at its \
                     neutral values)",
                    c.label
                )),
            }
        }
        o.problems
            .extend(problems.into_iter().map(|x| format!("{file}: {x}")));
    }
    Ok(o)
}

/// A parsed override file.
enum Either {
    Weapon(wfd_model::curated::WeaponOverrideFile),
    Attacks(wfd_model::curated::AttackOverrideFile),
}

/// The `*.toml` files under `dir`, recursively, sorted.
fn toml_files(dir: &std::path::Path) -> Result<Vec<PathBuf>> {
    let mut stack = vec![dir.to_path_buf()];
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
    Ok(files)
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
        // A set without a curated file is `unmodelled` (T19b): the bonus enters the pool with its file's status.
        set.status = wfd_model::EffectStatus::Draft;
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

    // ---- T19c: every item kind, target gates, override directories ----

    /// A scope that matches no attack of any reference weapon (primary weapons have no heavy attack): the effect would
    /// silently do nothing.
    fn nowhere(e: &mut EffectDef) {
        e.scope.weapon.slots = vec![WeaponSlot::Primary].into();
        e.scope.attacks.any_of = AttackRoles::HEAVY;
    }

    fn has_nothing_problem(o: &Outcome, who: &str) -> bool {
        o.problems
            .iter()
            .any(|p| p.contains(who) && p.contains("matches no attack"))
    }

    /// T19c, T24-R13 on the committed data: a warframe mod (Intensify, Tek Collateral), an aura (Rifle Amp,
    /// Corrosive Projection) and an Archon shard (normal and Tauforged) sit on the frame and reach their declared stats
    /// in scope, in the declared direction, and nothing else.
    #[test]
    fn smoke_equips_frame_mods_auras_and_shards() {
        let (b, refs) = bundle();
        let only: Vec<String> = [
            "intensify",
            "tek_collateral",
            "rifle_amp",
            "corrosive_projection",
            "crimson_archon_shard_primary_status_chance",
        ]
        .map(String::from)
        .to_vec();
        let o = smoke(&b, &refs, &only, false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        for (kind, n) in [
            ("frame_mod", 2),
            ("aura", 2),
            ("shard", 1),
            ("shard (tauforged)", 1),
        ] {
            assert_eq!(
                o.evaluated_by_kind.get(kind),
                Some(&n),
                "{kind}: {:?}",
                o.evaluated_by_kind
            );
        }
        assert_eq!(o.probed, 6, "{:?}", o.not_probed);
        assert!(o.not_probed.is_empty(), "{:?}", o.not_probed);
        // The Tauforged run moved the shard's slot by tauforged_factor × the normal change (09 §9).
        assert_eq!(o.tauforged_compared, 1);
    }

    /// 09 §9: the Tauforged comparison fails when the Tauforged run moves a slot by the normal change (the Tauforged
    /// values ignored) and passes at × factor; an explicit Tauforged value sets the ratio; an incomparable slot and an
    /// unmoved one are skipped.
    #[test]
    fn tauforged_comparison_needs_the_tauforged_ratio() {
        let d = |pairs: &[(u16, f64)]| Delta {
            slots: pairs.iter().copied().collect(),
            moved: pairs.iter().map(|p| p.0).collect(),
            ..Default::default()
        };
        let ratio: BTreeMap<u16, Option<f64>> =
            [(10, Some(1.5)), (11, None), (12, Some(1.5))].into();
        let normal = d(&[(10, 0.3), (11, 2.0)]);
        let (any, bad) = tauforged_mismatches(&ratio, &normal, &d(&[(10, 0.45), (11, 3.0)]));
        assert!(any);
        assert!(bad.is_empty(), "{bad:?}");
        let (any, bad) = tauforged_mismatches(&ratio, &normal, &normal);
        assert!(any);
        assert_eq!(bad, vec![(10, 0.3, 1.5, 0.3)]);
        // An integer stat with an explicit Tauforged value (Emerald: stack cap 2 → 3).
        let ratio: BTreeMap<u16, Option<f64>> = [(10, Some(3.0 / 2.0))].into();
        let (_, bad) = tauforged_mismatches(&ratio, &d(&[(10, 2.0)]), &d(&[(10, 3.0)]));
        assert!(bad.is_empty(), "{bad:?}");
        let (any, _) = tauforged_mismatches(&ratio, &d(&[(11, 2.0)]), &d(&[(11, 3.0)]));
        assert!(!any);
    }

    /// A mis-scoped warframe mod, aura and shard (normal and Tauforged) still fail: their scopes match no attack.
    #[test]
    fn smoke_reports_misscoped_frame_side_items() {
        let (mut b, refs) = bundle();
        for u in [
            "/Lotus/Upgrades/Mods/Sets/Tek/WarframeTekCollateralMod",
            "/Lotus/Upgrades/Mods/Aura/PlayerRifleDamageAuraMod",
            "wfd:shard/crimson/primary_status_chance",
        ] {
            nowhere(&mut item_mut(&mut b, u).effects[0]);
        }
        let only: Vec<String> = [
            "tek_collateral",
            "rifle_amp",
            "crimson_archon_shard_primary_status_chance",
        ]
        .map(String::from)
        .to_vec();
        let o = smoke(&b, &refs, &only, false).unwrap();
        for who in [
            "Tek Collateral#e0",
            "Rifle Amp#e0",
            "Crimson Archon Shard: Primary Status Chance#e0",
            "Crimson Archon Shard: Primary Status Chance (Tauforged)#e0",
        ] {
            assert!(has_nothing_problem(&o, who), "{who}: {:?}", o.problems);
        }
    }

    /// T19c: a mis-scoped custom stat (T-26) and a mis-scoped set bonus (the Aero Set, its members equipped in both
    /// builds) fail like a weapon mod: their scopes match no attack.
    #[test]
    fn smoke_reports_misscoped_custom_stats_and_set_bonuses() {
        let (mut b, refs) = bundle();
        let param: wfd_model::ParamSpec = serde_json::from_value(serde_json::json!({
            "key": "value", "kind": "number", "min": -100.0, "max": 1000.0, "step": 0.0, "default": 0.0
        }))
        .unwrap();
        let mut e = effect(
            serde_json::json!({ "id": "e0", "stat": "sc_abs", "value": { "param": "value" } }),
        );
        nowhere(&mut e);
        add_item(
            &mut b,
            "wfd:custom/smoke_misscoped",
            "Smoke Misscoped Custom",
            ItemKind::CustomStat {
                inspiration_key: "p.smoke_misscoped".into(),
            },
            vec![e],
            vec![param],
        );
        let set = b
            .sets
            .iter_mut()
            .find(|s| s.unique_name.as_str() == "/Lotus/Upgrades/Mods/Sets/Hawk/HawkSetMod")
            .expect("Aero Set");
        let mut bonus = effect(
            serde_json::json!({ "id": "bonus", "stat": "cc_rel", "value": 0.1, "per": ["set_piece"] }),
        );
        nowhere(&mut bonus);
        set.bonus = vec![bonus];
        set.status = wfd_model::EffectStatus::Draft;
        let only: Vec<String> = ["smoke_misscoped_custom", "aero_set"]
            .map(String::from)
            .to_vec();
        let o = smoke(&b, &refs, &only, false).unwrap();
        assert_eq!(o.evaluated_by_kind.get("custom_stat"), Some(&1));
        assert_eq!(o.evaluated_by_kind.get("set"), Some(&1));
        for who in ["Smoke Misscoped Custom#e0", "set Aero Set#bonus"] {
            assert!(has_nothing_problem(&o, who), "{who}: {:?}", o.problems);
        }
    }

    /// T19c: a weapon arcane (on the reference weapons of its class), a warframe arcane (on the frame) and a stance
    /// with effects (equipped in both builds, the bundle without its effects as "without") are evaluated and reach
    /// their stats; mis-scoped copies fail.
    #[test]
    fn smoke_equips_arcanes_and_stances() {
        let (b0, refs) = bundle();
        let make = |misscope: bool| {
            let mut b = b0.clone();
            let mut e = effect(serde_json::json!({ "id": "e0", "stat": "cc_rel", "value": 0.5 }));
            if misscope {
                nowhere(&mut e);
            }
            add_item(
                &mut b,
                "wfd:test/smoke_weapon_arcane",
                "Smoke Weapon Arcane",
                ItemKind::WeaponArcane {
                    class: ArcaneClass::Primary,
                },
                vec![e.clone()],
                Vec::new(),
            );
            add_item(
                &mut b,
                "wfd:test/smoke_frame_arcane",
                "Smoke Frame Arcane",
                ItemKind::FrameArcane,
                vec![e.clone()],
                Vec::new(),
            );
            // Tranquil Cleave, a Nikana stance (the melee reference weapon is the Nikana Prime).
            let st = item_mut(
                &mut b,
                "/Lotus/Weapons/Tenno/Melee/MeleeTrees/KatanaCmbOneMeleeTree",
            );
            if misscope {
                e.scope.weapon.slots = vec![WeaponSlot::Primary].into();
            } else {
                e.scope.weapon.slots = vec![WeaponSlot::Melee].into();
            }
            st.effects = vec![e];
            st.effect_tier = Some(EffectTier::Curated);
            st.status = wfd_model::EffectStatus::Draft;
            b
        };
        let only: Vec<String> = [
            "smoke_weapon_arcane",
            "smoke_frame_arcane",
            "tranquil_cleave",
        ]
        .map(String::from)
        .to_vec();
        let o = smoke(&make(false), &refs, &only, false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        for kind in ["weapon_arcane", "frame_arcane", "stance"] {
            assert_eq!(
                o.evaluated_by_kind.get(kind),
                Some(&1),
                "{kind}: {:?}",
                o.evaluated_by_kind
            );
        }
        assert_eq!(o.probed, 3);
        let o = smoke(&make(true), &refs, &only, false).unwrap();
        for who in [
            "Smoke Weapon Arcane#e0",
            "Smoke Frame Arcane#e0",
            "Tranquil Cleave#e0",
        ] {
            assert!(has_nothing_problem(&o, who), "{who}: {:?}", o.problems);
        }
    }

    /// 09 E-9.30: a Kitgun or Zaw arcane sits in `arcane1` of the assembled kitgun or zaw reference (`kitgun(W) →
    /// arcane1 ∈ kitgun; zaw(W) → arcane1 ∈ zaw`), every other weapon arcane in `arcane0`; both reach their stat, and
    /// mis-scoped copies fail.
    #[test]
    fn smoke_equips_kitgun_and_zaw_arcanes_in_arcane1() {
        assert_eq!(weapon_arcane_slot(ArcaneClass::Kitgun), 1);
        assert_eq!(weapon_arcane_slot(ArcaneClass::Zaw), 1);
        for c in [
            ArcaneClass::Primary,
            ArcaneClass::Secondary,
            ArcaneClass::Melee,
            ArcaneClass::Akimbo,
        ] {
            assert_eq!(weapon_arcane_slot(c), 0, "{c:?}");
        }
        let (b0, refs) = bundle();
        let make = |misscope: bool| {
            let mut b = b0.clone();
            let mut e = effect(serde_json::json!({ "id": "e0", "stat": "cc_rel", "value": 0.5 }));
            if misscope {
                nowhere(&mut e);
            }
            for (u, name, class) in [
                (
                    "wfd:test/smoke_kitgun_arcane",
                    "Smoke Kitgun Arcane",
                    ArcaneClass::Kitgun,
                ),
                (
                    "wfd:test/smoke_zaw_arcane",
                    "Smoke Zaw Arcane",
                    ArcaneClass::Zaw,
                ),
            ] {
                add_item(
                    &mut b,
                    u,
                    name,
                    ItemKind::WeaponArcane { class },
                    vec![e.clone()],
                    Vec::new(),
                );
            }
            b
        };
        let only: Vec<String> = ["smoke_kitgun_arcane", "smoke_zaw_arcane"]
            .map(String::from)
            .to_vec();
        let o = smoke(&make(false), &refs, &only, false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!(o.evaluated_by_kind.get("weapon_arcane"), Some(&2));
        assert_eq!(o.probed, 2);
        let o = smoke(&make(true), &refs, &only, false).unwrap();
        for who in ["Smoke Kitgun Arcane#e0", "Smoke Zaw Arcane#e0"] {
            assert!(has_nothing_problem(&o, who), "{who}: {:?}", o.problems);
        }
    }

    /// A kitgun or a zaw reference weapon assembles from its first parts (so their arcanes can be tried).
    #[test]
    fn smoke_builds_assembled_reference_weapons() {
        let (b, refs) = bundle();
        let sc = scenario(&b).unwrap();
        let engine = Engine::new(&b);
        for class in ["kitgun", "zaw"] {
            let w = b
                .weapons
                .iter()
                .find(|w| w.unique_name.as_str() == refs[class])
                .unwrap_or_else(|| panic!("{class}"));
            let bd = build(&b, w);
            let cs = engine.compile_scenario(&bd, &sc, None).expect(class);
            engine.compile_build(&cs, &bd).expect(class);
        }
    }

    /// T21-R10a: Eximus Advantage (`target = eximus`, a gate never forced) reaches its stat against the Eximus Lancer
    /// and stays out of scope against the plain one; without any Eximus-capable enemy it would do nothing, and a
    /// mis-scoped copy fails.
    #[test]
    fn smoke_runs_eximus_gated_items_against_an_eximus() {
        let (b, refs) = bundle();
        let o = smoke(&b, &refs, &["eximus_advantage".into()], false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!((o.evaluated, o.probed), (1, 1));
        let x = eximus_scenario(&b, &scenario(&b).unwrap()).expect("an Eximus scenario");
        assert!(x.enemy.eximus);
        assert_eq!(
            b.enemies[x.enemy.enemy.idx()].unique_name.as_str(),
            "wfd:enemy/grineer/lancer"
        );
        let mut no_eximus = b.clone();
        for e in &mut no_eximus.enemies {
            e.eximus.off = true;
        }
        let o = smoke(&no_eximus, &refs, &["eximus_advantage".into()], false).unwrap();
        assert!(
            has_nothing_problem(&o, "Eximus Advantage#e0"),
            "{:?}",
            o.problems
        );
        let mut mis = b.clone();
        let ea = item_mut(
            &mut mis,
            "/Lotus/Upgrades/Mods/Rifle/Event/Nightwave/NightwaveZylokAugmentMod",
        );
        assert!(needs_eximus(&ea.effects[0]));
        ea.effects[0].scope.weapon.slots = vec![WeaponSlot::Melee].into();
        let o = smoke(&mis, &refs, &["eximus_advantage".into()], false).unwrap();
        assert!(
            has_nothing_problem(&o, "Eximus Advantage#e0"),
            "{:?}",
            o.problems
        );
    }

    const PAIN_POINTS: &str =
        "/Lotus/Upgrades/Mods/Nightwave/NightwaveTnJetTurbinePistolAugmentMod";
    const PRECISION_STRIKE: &str =
        "/Lotus/Upgrades/Mods/Rifle/Event/Arbitration/GrnGrenadeLauncherArbitrationMod";
    const RANGE_ADVANTAGE: &str =
        "/Lotus/Upgrades/Mods/Rifle/Event/Nightwave/NightwaveAkjagaraAugmentMod";
    const SPRING_LOADED: &str =
        "/Lotus/Upgrades/Mods/PvPMods/Rifle/DaikyuMoreDamageOverDistanceMod";
    const HIGASA_SERRATION: &str =
        "/Lotus/Weapons/Tenno/LongGuns/Gunbrella/ShrineMaidenGunbrellaAugment";

    /// T29-R13 on the committed data: an effect's scope is intersected with the attack-role filter of its `when`
    /// (`Cond::Attack(Roles)`, a static gate per attack that `Force` does not lift). Pain Points (primary fire only) and
    /// Precision Strike (non-radial hits only) pass; without the intersection the smoke counted the Furis's Incarnon
    /// form and the Braton Prime's radial Incarnon child as in scope. A filter no attack of the tried weapons passes
    /// is still a problem.
    #[test]
    fn smoke_intersects_scopes_with_when_role_filters() {
        let (b, refs) = bundle();
        let only = vec!["pain_points".to_owned(), "precision_strike".to_owned()];
        let o = smoke(&b, &refs, &only, false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!((o.evaluated, o.probed), (2, 2), "{o:?}");
        // A role filter is lowered: neither item is listed as needing an unsupported `Cond::Attack`.
        assert!(o.needs_attack.is_empty(), "{:?}", o.needs_attack);
        let sc = scenario(&b).unwrap();
        let pp = b
            .items
            .iter()
            .find(|i| i.unique_name.as_str() == PAIN_POINTS)
            .unwrap();
        let e = &pp.effects[0];
        assert_eq!(when_role_filters(e).len(), 1);
        let furis = b
            .weapons
            .iter()
            .find(|w| {
                refs.get("pistol")
                    .is_some_and(|u| w.unique_name.as_str() == u)
            })
            .expect("pistol reference");
        let (mut normal, mut other) = (0, 0);
        for a in furis.attacks.iter() {
            let scoped = effect_scope(&b, &sc, furis, a, e);
            if a.roles.contains(AttackRoles::NORMAL) {
                assert_ne!(scoped, InScope::No, "{}", a.key.slug);
                normal += 1;
            } else {
                // The plain scope alone would hold here: the `when` filter is what excludes the attack.
                assert_ne!(in_scope(&b, &sc.toggles, furis, a, &e.scope), InScope::No);
                assert_eq!(scoped, InScope::No, "{}", a.key.slug);
                other += 1;
            }
        }
        assert!(normal > 0 && other > 0, "{normal} {other}");
        // Precision Strike on the rifle reference: out of scope exactly on the radial attacks.
        let ps = b
            .items
            .iter()
            .find(|i| i.unique_name.as_str() == PRECISION_STRIKE)
            .unwrap();
        let rifle = b
            .weapons
            .iter()
            .find(|w| {
                refs.get("rifle")
                    .is_some_and(|u| w.unique_name.as_str() == u)
            })
            .expect("rifle reference");
        assert!(
            rifle
                .attacks
                .iter()
                .any(|a| a.roles.contains(AttackRoles::RADIAL))
        );
        for a in rifle.attacks.iter() {
            let out = effect_scope(&b, &sc, rifle, a, &ps.effects[0]) == InScope::No;
            assert_eq!(out, a.roles.contains(AttackRoles::RADIAL), "{}", a.key.slug);
        }
        // Failing fixture: a filter on a role no tried (secondary) weapon has: a melee heavy slam.
        let mut mis = b.clone();
        let pp = item_mut(&mut mis, PAIN_POINTS);
        let Cond::All(cs) = &mut pp.effects[0].when else {
            panic!("Pain Points: an `all` condition");
        };
        for c in cs.iter_mut() {
            if let Cond::Attack(AttackPred::Roles(f)) = c {
                f.any_of = AttackRoles::HEAVY_SLAM;
            }
        }
        let o = smoke(&mis, &refs, &["pain_points".into()], false).unwrap();
        assert!(
            has_nothing_problem(&o, "Pain Points#e0"),
            "{:?}",
            o.problems
        );
        // A role filter in `stacks.gain_on` is a gate per attack as well (L0 lowers the gain event's conjuncts with the
        // same `roles_match`): moved there, Pain Points' filter still narrows its scope.
        let mut gain = e.clone();
        let filter = when_role_filters(e)[0].clone();
        gain.when = Cond::Always;
        let mut sm = gain.stacks.clone().unwrap_or_else(|| {
            serde_json::from_value(serde_json::json!({ "max": 1 })).expect("a stack model")
        });
        sm.gain_on = Some(Cond::Attack(AttackPred::Roles(filter)));
        gain.stacks = Some(sm);
        assert_eq!(when_role_filters(&gain).len(), 1);
        for a in furis.attacks.iter() {
            assert_eq!(
                effect_scope(&b, &sc, furis, a, &gain) == InScope::No,
                !a.roles.contains(AttackRoles::NORMAL),
                "{}",
                a.key.slug
            );
        }
    }

    /// T29-R13 on the committed data: an effect gated on the T-27 distance (`scope.hit.min_distance`) is also run with
    /// the target 1 m beyond its gate, where it is in scope; at the default distance (0 m) it must not move. Range
    /// Advantage (10 m) and Spring-Loaded Broadhead (15 m) pass; a mis-scoped copy matches no attack.
    #[test]
    fn smoke_runs_distance_gated_items_beyond_the_gate() {
        let (b, refs) = bundle();
        let only = vec![
            "range_advantage".to_owned(),
            "spring_loaded_broadhead".to_owned(),
        ];
        let o = smoke(&b, &refs, &only, false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!((o.evaluated, o.probed), (2, 2), "{o:?}");
        let ra = b
            .items
            .iter()
            .find(|i| i.unique_name.as_str() == RANGE_ADVANTAGE)
            .unwrap();
        let sl = b
            .items
            .iter()
            .find(|i| i.unique_name.as_str() == SPRING_LOADED)
            .unwrap();
        assert_eq!(gate_distance(&ra.effects), Some(11.0));
        assert_eq!(gate_distance(&sl.effects), Some(16.0));
        // A gate on a `scope_factor` sub-scope also gets the run beyond it.
        let mut sf = ra.effects[0].clone();
        let mut when = sf.scope.clone();
        sf.scope.hit.min_distance = None;
        when.hit.min_distance = Some(20.0);
        sf.scope_factor
            .push(wfd_model::ScopeFactor { when, factor: 2.0 });
        assert_eq!(gate_distance(std::slice::from_ref(&sf)), Some(21.0));
        assert_eq!(scenario(&b).unwrap().toggles.distance_m, 0.0);
        // Failing fixture: the gate on a weapon slot no tried weapon has.
        let mut mis = b.clone();
        item_mut(&mut mis, RANGE_ADVANTAGE).effects[0]
            .scope
            .weapon
            .slots = vec![WeaponSlot::Melee].into();
        let o = smoke(&mis, &refs, &["range_advantage".into()], false).unwrap();
        assert!(
            has_nothing_problem(&o, "Range Advantage#e0"),
            "{:?}",
            o.problems
        );
        // Failing fixture: the bundle the engine reads lost the gate (the bonus applies at every distance) while the
        // declared scope still says "beyond 10 m": the change at 0 m is outside the declared scope.
        let mut engine_side = b.clone();
        item_mut(&mut engine_side, RANGE_ADVANTAGE).effects[0]
            .scope
            .hit
            .min_distance = None;
        let declared = ra.effects.clone();
        let w = b
            .weapons
            .iter()
            .find(|w| {
                refs.get("pistol")
                    .is_some_and(|u| w.unique_name.as_str() == u)
            })
            .unwrap();
        let engine = Engine::new(&engine_side);
        let subject = Subject {
            name: "Range Advantage".into(),
            unique_name: &ra.unique_name,
            effects: &declared,
            equip: Equip::Gen {
                item: ra.id,
                rank: ra.max_rank,
            },
        };
        let mut o = Outcome::default();
        let probes: Vec<Option<Probe>> = declared.iter().map(|e| probe_of(e).ok()).collect();
        let p = probe_item(
            &engine_side,
            (&engine, &engine),
            &scenario(&b).unwrap(),
            &subject,
            &[w],
            &probes,
            &mut o,
            false,
        );
        assert!(
            p.iter()
                .any(|x| x.contains("Range Advantage#e0") && x.contains("outside its scope")),
            "{p:?}"
        );
    }

    /// T29-R13: an augment's effects are probed on its own weapon's attacks (the Higasa for Higasa Serration). Scoped to
    /// the Higasa's alternate fire as the bundle encodes that attack ("Charged Shot", roles `charged` and
    /// `gauge_gated`; W:Higasa L7, L11), the forced proc passes; scoped to `alt`, a role no Higasa attack carries, it
    /// is reported as doing nothing. The committed file (T29's) keeps `alt` and so fails the full run: a data finding
    /// for T29b (T19d-R1: the Charged Shot gets the `alt` role, or the file's scope changes), not changed here.
    #[test]
    fn smoke_probes_higasa_serration_on_the_higasa_attacks() {
        let (b, refs) = bundle();
        let mut charged = b.clone();
        item_mut(&mut charged, HIGASA_SERRATION).effects[1]
            .scope
            .attacks
            .any_of = AttackRoles::CHARGED;
        let o = smoke(&charged, &refs, &["higasa_serration".into()], false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!((o.evaluated, o.probed), (1, 2), "{o:?}");
        let mut alt = b.clone();
        item_mut(&mut alt, HIGASA_SERRATION).effects[1]
            .scope
            .attacks
            .any_of = AttackRoles::ALT;
        let o = smoke(&alt, &refs, &["higasa_serration".into()], false).unwrap();
        assert!(
            has_nothing_problem(&o, "Higasa Serration#e1"),
            "{:?}",
            o.problems
        );
    }

    /// T23-R15 on the committed data: a member of a set with a bonus is probed with that bonus held fixed (both builds
    /// on the bundle without it). Every weapon-mod member of the Gladiator set passes so; probed on the full bundle,
    /// the member's one piece would also switch on the bonus's `cc_rel`, which no effect of the member declares.
    #[test]
    fn smoke_probes_set_members_with_the_bonus_held_fixed() {
        let (b, refs) = bundle();
        let set = b
            .sets
            .iter()
            .find(|s| {
                s.unique_name.as_str() == "/Lotus/Upgrades/Mods/Sets/Gladiator/GladiatorSetMod"
            })
            .expect("Gladiator set");
        assert!(!set.bonus.is_empty());
        let members: Vec<&Item> = set
            .members
            .iter()
            .filter_map(|m| b.items.get(m.idx()))
            .filter(|it| {
                matches!(it.kind, ItemKind::WeaponMod { .. })
                    && it.status.in_optimizer_pool()
                    && !it.effects.is_empty()
            })
            .collect();
        assert!(!members.is_empty());
        let only: Vec<String> = members
            .iter()
            .map(|it| it.unique_name.to_string())
            .collect();
        let o = smoke(&b, &refs, &only, false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!(o.evaluated, members.len());
        // Failing fixture: the same member probed on the bundle that still holds the bonus.
        let it = members[0];
        let en = |k: &wfd_model::NameKey| b.names.get("en", k).unwrap_or_default().to_owned();
        let probes: Vec<Option<Probe>> = it.effects.iter().map(|e| probe_of(e).ok()).collect();
        let weapons = candidate_weapons(
            &b,
            &refs,
            it.compat.slot_type,
            class_of(&b, it),
            &it.effects,
        );
        let engine = Engine::new(&b);
        let subject = Subject {
            name: en(&it.name),
            unique_name: &it.unique_name,
            effects: &it.effects,
            equip: Equip::Gen {
                item: it.id,
                rank: it.max_rank,
            },
        };
        let mut o = Outcome::default();
        let p = probe_item(
            &b,
            (&engine, &engine),
            &scenario(&b).unwrap(),
            &subject,
            &weapons,
            &probes,
            &mut o,
            false,
        );
        assert!(
            p.iter()
                .any(|x| x.contains("cc_rel") && x.contains("which no effect in scope declares")),
            "{p:?}"
        );
    }

    /// T29-R13 on the committed data: a weapon mod that names its weapons and no category node (an augment) is also
    /// tried on those weapons (09 E-9.4): Critical Precision (burst fire only) has no burst attack on the rifle
    /// references and passes on the Tiberon. Without its named weapons its scope matches no attack.
    #[test]
    fn smoke_tries_augments_on_their_own_weapons() {
        const CRITICAL_PRECISION: &str =
            "/Lotus/Upgrades/Mods/Rifle/Event/Nightwave/NightwaveTiberonAugmentMod";
        let (b, refs) = bundle();
        let o = smoke(&b, &refs, &["critical_precision".into()], false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!((o.evaluated, o.probed), (1, 1), "{o:?}");
        let mut mis = b.clone();
        item_mut(&mut mis, CRITICAL_PRECISION)
            .compat
            .weapons
            .clear();
        let o = smoke(&mis, &refs, &["critical_precision".into()], false).unwrap();
        assert!(
            has_nothing_problem(&o, "Critical Precision#e0"),
            "{:?}",
            o.problems
        );
    }

    /// T23-R2, T27-R7, T28-R10: the `N_MECH` superset of a weapon is its own allocation pool (09 legality), not every
    /// item: 17 distinct mechanic signatures on a melee weapon arcane exceed `N_MECH` on the melee weapons only, never
    /// on the Braton Prime, whose arcane slot takes primary arcanes (09 E-9.30).
    #[test]
    fn n_mech_superset_follows_the_allocation_pool() {
        let (b, refs) = bundle();
        let o = smoke(&b, &refs, &["/".into()], false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert!(
            o.max_signatures.0 <= wfd_engine::resolve::N_MECH,
            "{:?}",
            o.max_signatures
        );
        let mut wide = b.clone();
        let arcane = wide
            .items
            .iter_mut()
            .find(|i| {
                matches!(
                    i.kind,
                    ItemKind::WeaponArcane {
                        class: ArcaneClass::Melee
                    }
                ) && i.status.in_optimizer_pool()
            })
            .expect("a melee arcane in the pool");
        for n in 0..=wfd_engine::resolve::N_MECH {
            arcane.effects.push(EffectDef::new(
                Target::Mechanic(Mechanic::RandomMultiplier(
                    wfd_model::RandomMultiplierParams {
                        factor: 2.0 + n as f64,
                        on: wfd_model::TierCond::CritTierAtLeast(1),
                    },
                )),
                ValueExpr::Const(0.1),
            ));
        }
        let o = smoke(&wide, &refs, &["/".into()], false).unwrap();
        let rifle = refs["rifle"].as_str();
        let braton = b
            .weapons
            .iter()
            .find(|w| w.unique_name.as_str() == rifle)
            .unwrap();
        let braton = b
            .names
            .get("en", &braton.name)
            .unwrap_or_default()
            .to_owned();
        assert!(
            o.problems
                .iter()
                .any(|p| p.contains("mechanic signatures (N_MECH")),
            "{:?}",
            o.problems
        );
        assert!(
            !o.problems
                .iter()
                .any(|p| p.starts_with(&format!("{braton}:"))),
            "{:?}",
            o.problems
        );
    }

    /// On the committed data every effect-bearing pool item is evaluated, kind by kind, except those the smoke
    /// excludes by rule: an item none of whose effects has a probe, an archmelee or unslotted weapon mod (00 §1.3)
    /// and Incarnon evolution I. A kind whose equip path were missing would fall short here, and every kind with
    /// effect-bearing pool items shows a non-zero evaluated count (T19c-R1). The kinds without such items yet
    /// (stances) are covered by the placed-item tests above.
    ///
    /// The zero-problem assertion of the full run is [`smoke_full_run_has_no_problems`] (ignored until T29b).
    #[test]
    fn smoke_full_run_evaluates_every_kind() {
        let (b, refs) = bundle();
        let o = smoke(&b, &refs, &[], false).unwrap();
        let mut expected: BTreeMap<String, usize> = BTreeMap::new();
        for it in b.items.iter().filter(|it| {
            matches!(
                it.effect_tier,
                Some(EffectTier::Curated | EffectTier::StatLine)
            ) && it.status.in_optimizer_pool()
                && it.effects.iter().any(|e| probe_of(e).is_ok())
        }) {
            let excluded = match &it.kind {
                ItemKind::WeaponMod { .. } => class_of(&b, it).is_none(),
                ItemKind::IncarnonPerk { tier, .. } => *tier < 2,
                _ => false,
            };
            if !excluded {
                *expected.entry(it.kind.slug().into()).or_default() += 1;
                if matches!(it.kind, ItemKind::Shard { .. }) {
                    *expected.entry("shard (tauforged)".into()).or_default() += 1;
                }
            }
        }
        // Set bonuses of the pool with a probe, except a set whose weapon-mod member is archmelee or unslotted.
        for set in b
            .sets
            .iter()
            .filter(|s| s.status.in_optimizer_pool() && s.bonus.iter().any(|e| probe_of(e).is_ok()))
        {
            let weapon_member = set
                .members
                .iter()
                .filter(|m| !set.noncounting.contains(m))
                .filter_map(|m| b.items.get(m.idx()))
                .find(|it| matches!(it.kind, ItemKind::WeaponMod { .. }));
            if weapon_member.is_none_or(|m| class_of(&b, m).is_some()) {
                *expected.entry("set".into()).or_default() += 1;
            }
        }
        assert_eq!(o.evaluated_by_kind, expected);
        // T19c-R1: every kind with effect-bearing pool items is evaluated (a non-zero count).
        for (kind, n) in &o.with_effects_by_kind {
            if *n > 0 {
                assert!(
                    o.evaluated_by_kind.get(kind).is_some_and(|e| *e > 0),
                    "{kind}: {n} in the pool carry effects, none evaluated"
                );
            }
        }
        // Every Tauforged run is compared with its normal run, except a shard whose effects move no slot by a constant
        // ratio (Violet's Primary Electricity: an element).
        let incomparable = o
            .not_probed
            .get("Tauforged ratio not comparable (no constant ratio on a moved slot)")
            .copied()
            .unwrap_or(0);
        assert_eq!(o.tauforged_compared + incomparable, expected["shard"]);
        assert!(o.tauforged_compared >= expected["shard"] - 1, "{o:?}");
        for kind in ["weapon_mod", "frame_mod", "aura", "shard"] {
            assert!(expected.get(kind).is_some_and(|n| *n > 0), "{kind}");
        }
    }

    /// testing.md §3 on the committed data: the full run reports no problem. Ignored, not weakened (T19d-R1): two
    /// T29 files fail it, and their fixes are T29b's data work (CONTRACTS.md "Rulings on the curation batches
    /// T20-T25 and T29", ruling 6): Higasa Serration's forced proc is scoped to `alt`, which no Higasa attack carries
    /// (its alternate fire is the `charged` "Charged Shot"), and Wild Frenzy's `fire_rate` is gated on an `alt` attack
    /// the Grakata record lacks (the mod grants the alt-fire; no construct adds a mod-granted attack). Run it with
    /// `cargo test -p xtask -- --ignored smoke_full_run_has_no_problems`.
    #[test]
    #[ignore = "T19d-R1: Higasa Serration and Wild Frenzy (T29 files) fail the full smoke run; their data fixes are T29b's (ruling 6)"]
    fn smoke_full_run_has_no_problems() {
        let (b, refs) = bundle();
        let o = smoke(&b, &refs, &[], false).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
    }

    fn overrides_dir(rel: &str) -> std::path::PathBuf {
        crate::workspace_root().join("data/curated").join(rel)
    }

    /// T21-R10b on the committed data: overrides of `overrides/weapons/secondary/` and `overrides/attacks/` hold their
    /// values in the bundle and the fields the schedule reads reach it: spool and Kohm (Kohmak), trigger and spool
    /// (Cestra), ramp start (Embolist), the roles of the Catabolyst reload attacks, the no-reload model (Epitaph), the
    /// Cedo glaive's role and return time. (The steady cycle of some attacks takes seconds in a debug build; the CLI
    /// acceptance `--dir overrides/weapons/secondary` covers the whole directory.)
    #[test]
    fn overrides_reach_the_bundle_and_the_schedule() {
        let (b, _) = bundle();
        let files: Vec<_> = [
            "overrides/weapons/secondary/kohmak.toml",
            "overrides/weapons/secondary/cestra.toml",
            "overrides/weapons/secondary/embolist.toml",
            "overrides/weapons/secondary/catabolyst.toml",
            "overrides/weapons/secondary/epitaph.toml",
            "overrides/weapons/secondary/athodai.toml",
            "overrides/weapons/primary/cedo.toml",
            "overrides/attacks/cedo.toml",
            "overrides/attacks/compression/primary_compression.toml",
        ]
        .map(overrides_dir)
        .to_vec();
        let o = check_overrides(&b, &files).unwrap();
        assert!(o.problems.is_empty(), "{:?}", o.problems);
        assert_eq!((o.files, o.empty, o.other), (8, 1, 1), "{o:?}");
        // Kohmak 2, Cestra 2, Embolist 1, Catabolyst 2 (the roles of the reload attacks; "normal" acts through
        // scopes), Epitaph 1, Cedo 2.
        assert_eq!(o.schedule, 10, "{o:?}");
        assert_eq!(o.fields, 11, "{o:?}");
    }

    /// An override that names a missing attack, one whose value the bundle does not hold, and one the schedule does
    /// not read (Komorex's semi-auto cap on an attack made automatic) are problems.
    #[test]
    fn overrides_report_missing_wrong_and_inert_fields() {
        let (mut b, _) = bundle();
        let tmp = std::env::temp_dir().join(format!("xtask-smoke-ov-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let kohmak = tmp.join("kohmak.toml");
        std::fs::write(
            &kohmak,
            "schema = 1\nid = \"/Lotus/Weapons/Grineer/Pistols/GrnKohmPistol/GrnKohmPistol\"\n\
             [[attack]]\nname = \"Fully Spooled\"\nspool = { shots = 4, start_frac = 0.20, step = 0.5 }\n\
             [[attack]]\nname = \"No Such Attack\"\nspool = { shots = 4, start_frac = 0.20, step = 0.32 }\n",
        )
        .unwrap();
        let komorex = overrides_dir("overrides/weapons/primary/komorex.toml");
        let o = check_overrides(&b, &[kohmak.clone(), komorex.clone()]).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
        assert_eq!(o.problems.len(), 2, "{:?}", o.problems);
        assert!(
            o.problems
                .iter()
                .any(|p| p.contains("Fully Spooled.spool: the bundle does not hold")),
            "{:?}",
            o.problems
        );
        assert!(
            o.problems
                .iter()
                .any(|p| p.contains("no attack named \"No Such Attack\"")),
            "{:?}",
            o.problems
        );
        // The committed Komorex cap reaches the schedule (above 8 shots/s) ...
        assert_eq!(o.schedule, 1);
        // ... but not on an automatic attack (06 §5.2: the cap is a semi-auto rule).
        let w = b
            .weapons
            .iter_mut()
            .find(|w| w.unique_name.as_str().ends_with("CrpSentAmlgSniper"))
            .unwrap();
        for a in &mut w.attacks {
            a.fire.trigger = Trigger::Auto;
        }
        let o = check_overrides(&b, &[komorex]).unwrap();
        assert!(
            o.problems
                .iter()
                .any(|p| p.contains("semi_cap: the override does not reach the schedule")),
            "{:?}",
            o.problems
        );
    }

    /// `[[passive]]` overrides (weapon and attack level) are checked by value: the bundle must hold each authored
    /// effect, not merely as many passives (another passive of the weapon does not stand in for a dropped one).
    #[test]
    fn overrides_check_passives_by_value() {
        let (mut b, _) = bundle();
        let tmp = std::env::temp_dir().join(format!("xtask-smoke-passive-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let file = tmp.join("kohmak.toml");
        std::fs::write(
            &file,
            "schema = 1\nid = \"/Lotus/Weapons/Grineer/Pistols/GrnKohmPistol/GrnKohmPistol\"\n\
             [[passive]]\nid = \"smoke\"\nstat = \"cc_rel\"\nvalue = 0.25\n\
             [[attack]]\nname = \"Fully Spooled\"\n  [[attack.passive]]\n  id = \"smoke_attack\"\n\
               stat = \"sc_rel\"\n  value = 0.5\n",
        )
        .unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        let f: wfd_model::curated::WeaponOverrideFile =
            wfd_model::curated::parse_toml(&file, &text).unwrap();
        let wi = b
            .weapons
            .iter()
            .position(|w| w.unique_name.as_str().ends_with("GrnKohmPistol"))
            .unwrap();
        let ai = attack_of(&b, &b.weapons[wi], "Fully Spooled").unwrap();
        // Other passives, as many as authored: still missing.
        let other = effect(serde_json::json!({ "id": "other", "stat": "base_dmg", "value": 0.1 }));
        b.weapons[wi].passives.push(other.clone());
        b.weapons[wi].attacks[ai].passives.push(other);
        let o = check_overrides(&b, std::slice::from_ref(&file)).unwrap();
        for field in [": passive: the bundle", "Fully Spooled.passive: the bundle"] {
            assert!(
                o.problems.iter().any(|p| p.contains(field)),
                "{field}: {:?}",
                o.problems
            );
        }
        // The authored effects in the bundle: held.
        b.weapons[wi].passives.extend(f.passives.iter().cloned());
        b.weapons[wi].attacks[ai]
            .passives
            .extend(f.attacks[0].passives.iter().cloned());
        let o = check_overrides(&b, std::slice::from_ref(&file)).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(
            o.problems.iter().all(|p| !p.contains("passive")),
            "{:?}",
            o.problems
        );
    }

    /// Item files under a `--dir` are the item smoke's: the override check skips them and does not count them.
    #[test]
    fn override_check_skips_item_files() {
        let (b, _) = bundle();
        let files = toml_files(&overrides_dir("aura")).unwrap();
        assert!(!files.is_empty());
        let o = check_overrides(&b, &files).unwrap();
        assert_eq!((o.files, o.other, o.fields), (0, 0, 0), "{o:?}");
        assert!(o.problems.is_empty(), "{:?}", o.problems);
    }

    /// T21-R10c: a batch directory of T20-T29 without files yet evaluates nothing; any other missing path is a typo,
    /// kept and failing, whether its parent exists (`shrad`, `overrides/weapons/secondray`) or not.
    #[test]
    fn missing_batch_directory_is_empty_not_an_error() {
        let curated = crate::workspace_root().join("data/curated");
        let p = std::path::Path::new;
        for d in ["overrides/weapons/modular", "./overrides/weapons/modular/"] {
            if !curated.join("overrides/weapons/modular").exists() {
                assert_eq!(resolve_dir(&curated, p(d)), None, "{d}");
            }
        }
        let abs = curated.join("overrides/weapons/modular");
        if !abs.exists() {
            assert_eq!(resolve_dir(&curated, &abs), None);
        }
        // Every batch directory is either present or accepted as empty.
        for d in BATCH_DIRS {
            let r = resolve_dir(&curated, p(d));
            assert!(r.as_ref().is_none_or(|x| x.is_dir()), "{d}: {r:?}");
        }
        assert_eq!(
            resolve_dir(&curated, p("overrides/weapons/secondary")),
            Some(curated.join("overrides/weapons/secondary"))
        );
        for typo in [
            "shrad",
            "weapon_mod/pistl",
            "overrides/weapons/secondray",
            "overides/weapons/modular",
        ] {
            let kept = resolve_dir(&curated, p(typo)).unwrap_or_else(|| panic!("{typo} kept"));
            assert!(curated_ids(&kept).is_err(), "{typo}");
        }
    }
}
