//! `wfd-datagen curate …` (pipeline.md §2, §6.3). Owner: T19.

use crate::DatagenError;
use crate::cli::CommonArgs;
use crate::effects::stat_lines::{LineMap, StatLines};
use crate::join::{JoinedItem, JoinedItemSource};
use crate::render::render_effect;
use crate::validate::PriorityFile;
use std::path::{Path, PathBuf};
use wfd_model::api::ItemKindName;
use wfd_model::curated::{CuratedItemFile, CuratedKind, StatLineUnit};
use wfd_model::{Binding, EffectDef, EffectStatus, RankCurve, ValueExpr};

/// The curator tools.
#[derive(clap::Subcommand, Debug, Clone, PartialEq)]
pub enum CurateCommand {
    /// List items whose status is unmodelled or draft, by the priority of data/curated/priority.toml, with their
    /// upstream text.
    Todo {
        /// Only this kind: a directory of data/curated/ (pipeline.md §6.1).
        #[arg(long, value_enum, value_name = "KIND")]
        kind: Option<TodoKind>,
        /// At most this many items.
        #[arg(long, value_name = "N", default_value_t = 50)]
        limit: u32,
    },
    /// Write a draft TOML for an item, prefilled from upstream text (every rank as comments, tier-1 lines as draft
    /// effects, other lines as `# TODO` naming the DSL construct).
    Scaffold {
        /// The item's English name or uniqueName.
        #[arg(value_name = "NAME|UNIQUENAME")]
        item: String,
    },
    /// Recompute the upstream text, its SHA-256 and the binding check of curated files.
    Rebind {
        /// Curated TOML files.
        #[arg(value_name = "FILE", required = true)]
        files: Vec<PathBuf>,
    },
    /// Print the canonical English rendering of a curated file next to its upstream text.
    Render {
        /// A curated TOML file.
        #[arg(value_name = "FILE")]
        file: PathBuf,
    },
}

/// What `curate todo --kind` selects: one curated directory of pipeline.md §6.1 (the kind directories of
/// [`CuratedKind::dir`] and `incarnon/`). The CLI value is the directory name; the item-kind names of the API
/// ([`ItemKindName`]: `incarnon_perk`, `custom_stat`) are accepted as aliases.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[value(rename_all = "snake_case")]
pub enum TodoKind {
    /// `weapon_mod/`.
    WeaponMod,
    /// `weapon_arcane/`.
    WeaponArcane,
    /// `frame_mod/`.
    FrameMod,
    /// `aura/`.
    Aura,
    /// `frame_arcane/`.
    FrameArcane,
    /// `shard/`.
    Shard,
    /// `stance/`.
    Stance,
    /// `set/`: set bonus effects.
    Set,
    /// `incarnon/`: Incarnon family files (perks).
    #[value(alias = "incarnon_perk")]
    Incarnon,
    /// `buff/`.
    Buff,
    /// `custom/`: the custom stats of spec 00 §6.3.
    #[value(name = "custom", alias = "custom_stat")]
    Custom,
}

impl TodoKind {
    /// Every kind, in the order of pipeline.md §6.1.
    pub const ALL: [TodoKind; 11] = [
        TodoKind::WeaponMod,
        TodoKind::WeaponArcane,
        TodoKind::FrameMod,
        TodoKind::Aura,
        TodoKind::FrameArcane,
        TodoKind::Shard,
        TodoKind::Stance,
        TodoKind::Set,
        TodoKind::Incarnon,
        TodoKind::Buff,
        TodoKind::Custom,
    ];

    /// The item-file kind of the directory; `None` for `incarnon/` (family files, not item files).
    pub fn curated_kind(self) -> Option<CuratedKind> {
        Some(match self {
            TodoKind::WeaponMod => CuratedKind::WeaponMod,
            TodoKind::WeaponArcane => CuratedKind::WeaponArcane,
            TodoKind::FrameMod => CuratedKind::FrameMod,
            TodoKind::Aura => CuratedKind::Aura,
            TodoKind::FrameArcane => CuratedKind::FrameArcane,
            TodoKind::Shard => CuratedKind::Shard,
            TodoKind::Stance => CuratedKind::Stance,
            TodoKind::Set => CuratedKind::Set,
            TodoKind::Incarnon => return None,
            TodoKind::Buff => CuratedKind::Buff,
            TodoKind::Custom => CuratedKind::CustomStat,
        })
    }

    /// The directory of `data/curated/` (`"weapon_mod"`, `"incarnon"`, `"custom"`).
    pub fn dir(self) -> &'static str {
        self.curated_kind().map_or("incarnon", CuratedKind::dir)
    }

    /// The kind whose directory holds the curated file of a bundle item of this kind.
    pub fn of_item_kind(k: ItemKindName) -> TodoKind {
        match k {
            ItemKindName::WeaponMod => TodoKind::WeaponMod,
            ItemKindName::Stance => TodoKind::Stance,
            ItemKindName::WeaponArcane => TodoKind::WeaponArcane,
            ItemKindName::FrameMod => TodoKind::FrameMod,
            ItemKindName::Aura => TodoKind::Aura,
            ItemKindName::FrameArcane => TodoKind::FrameArcane,
            ItemKindName::Shard => TodoKind::Shard,
            ItemKindName::IncarnonPerk => TodoKind::Incarnon,
            ItemKindName::Buff => TodoKind::Buff,
            ItemKindName::CustomStat => TodoKind::Custom,
        }
    }
}

/// Runs `wfd-datagen curate <command>`.
pub fn run(common: &CommonArgs, cmd: &CurateCommand) -> Result<(), DatagenError> {
    let cfg = common.config();
    match cmd {
        CurateCommand::Todo { kind, limit } => {
            let (j, _) = catalogue(&cfg)?;
            let priority = load_priority(&cfg)?;
            print!(
                "{}",
                todo_list(
                    &j,
                    priority.as_ref(),
                    *kind,
                    *limit as usize,
                    &stat_lines(&cfg)?
                )
            );
            Ok(())
        }
        CurateCommand::Scaffold { item } => {
            let (j, _) = catalogue(&cfg)?;
            let it = j
                .items
                .iter()
                .find(|i| i.unique_name.as_str() == item || i.name.eq_ignore_ascii_case(item))
                .ok_or_else(|| config_error(format!("no catalogue item `{item}`")))?;
            let rel = scaffold_path(it);
            let root = match &cfg.curated {
                crate::InputTree::Dir(d) => d.clone(),
                crate::InputTree::Embedded(_) => {
                    return Err(config_error("scaffold needs a curated directory"));
                }
            };
            let path = root.join(&rel);
            if path.exists() {
                return Err(config_error(format!(
                    "{} exists; edit it or run `curate rebind`",
                    path.display()
                )));
            }
            let text = scaffold(it, &stat_lines(&cfg)?);
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|source| DatagenError::Io {
                    path: dir.to_owned(),
                    source,
                })?;
            }
            std::fs::write(&path, text).map_err(|source| DatagenError::Io {
                path: path.clone(),
                source,
            })?;
            println!("wrote {}", path.display());
            Ok(())
        }
        CurateCommand::Rebind { files } => {
            let (j, curated) = catalogue(&cfg)?;
            let mut failed = false;
            for f in files {
                let path = if f.is_absolute() {
                    f.clone()
                } else {
                    common.root.join(f)
                };
                failed |= rebind_file(&path, &j, &curated)?;
            }
            if failed {
                return Err(config_error("binding errors (listed above)"));
            }
            Ok(())
        }
        CurateCommand::Render { file } => {
            let (j, _) = catalogue(&cfg)?;
            let path = if file.is_absolute() {
                file.clone()
            } else {
                common.root.join(file)
            };
            let (_, f) = read_item_file(&path)?;
            let it = j.items.iter().find(|i| i.unique_name == f.id);
            print!("{}", render_file(&f, it));
            Ok(())
        }
    }
}

fn config_error(detail: impl Into<String>) -> DatagenError {
    DatagenError::Config {
        detail: detail.into(),
    }
}

/// The joined catalogue with every effect tier attached (parse, join, effects; no derive, no emit), and the curated
/// tree it was built with.
pub fn catalogue(
    cfg: &crate::PipelineConfig,
) -> Result<(crate::Joined, wfd_model::curated::CuratedTree), DatagenError> {
    let mut report = crate::Report::default();
    let inputs = crate::fetch::read_inputs(cfg)?;
    let wiki = crate::WikiRecords::parse(&inputs.wiki, &crate::LuaLimits::default(), &mut report)?;
    let pe = crate::PeRecords::parse(&inputs.pe, &mut report)?;
    let wfcd = crate::WfcdRecords::parse(
        inputs.lock.wfcd.as_ref().map(|w| w.tag.as_str()),
        &inputs.wfcd,
        &mut report,
    )?;
    let mut j = crate::join(&wiki, &pe, &wfcd)?;
    let curated = cfg.curated.load_curated()?;
    crate::attach_effects(
        &mut j,
        &crate::EffectInputs::from_curated(&curated),
        &mut report,
    )?;
    Ok((j, curated))
}

fn stat_lines(cfg: &crate::PipelineConfig) -> Result<StatLines, DatagenError> {
    let t = cfg.curated.load_curated()?;
    match &t.rules.stat_lines {
        Some(f) => StatLines::compile(f),
        None => Ok(StatLines::default()),
    }
}

fn load_priority(cfg: &crate::PipelineConfig) -> Result<Option<PriorityFile>, DatagenError> {
    match cfg.curated.read(Path::new("priority.toml"))? {
        Some(text) => wfd_model::curated::parse_toml(Path::new("priority.toml"), &text)
            .map(Some)
            .map_err(|e| config_error(e.message)),
        None => Ok(None),
    }
}

fn read_item_file(path: &Path) -> Result<(String, CuratedItemFile), DatagenError> {
    let text = std::fs::read_to_string(path).map_err(|source| DatagenError::Io {
        path: path.to_owned(),
        source,
    })?;
    let f =
        wfd_model::curated::parse_curated(path, &text).map_err(|e| config_error(e.to_string()))?;
    Ok((text, f))
}

/// The curated directory of a catalogue item (pipeline.md §6.1).
pub fn todo_kind(it: &JoinedItem) -> TodoKind {
    match it.source {
        JoinedItemSource::Shard => TodoKind::Shard,
        JoinedItemSource::Buff => TodoKind::Buff,
        JoinedItemSource::CustomStat => TodoKind::Custom,
        JoinedItemSource::IncarnonPerk => TodoKind::Incarnon,
        JoinedItemSource::Arcane => {
            if it.wiki_arcane.as_ref().and_then(|a| a.kind.as_deref()) == Some("Warframe") {
                TodoKind::FrameArcane
            } else {
                TodoKind::WeaponArcane
            }
        }
        JoinedItemSource::Mod => {
            let u = it.unique_name.as_str();
            if u.ends_with("MeleeTree") || u.contains("/MeleeTrees/") {
                return TodoKind::Stance;
            }
            match it.wiki_mod.as_ref().and_then(|m| m.kind.as_deref()) {
                Some("Warframe") => TodoKind::FrameMod,
                Some("Aura") => TodoKind::Aura,
                Some("Stance") => TodoKind::Stance,
                Some(_) => TodoKind::WeaponMod,
                // No wiki `Type` (a `/Lotus/Powersuits/` augment without a wiki mod record; T24-R14): the Public Export
                // `type` decides, as for tier 1 (`effects::tier1_eligible`).
                None => match it.pe_upgrade.as_ref().and_then(|p| p.kind.as_deref()) {
                    Some("WARFRAME") => TodoKind::FrameMod,
                    Some("AURA") => TodoKind::Aura,
                    Some("STANCE") => TodoKind::Stance,
                    _ => TodoKind::WeaponMod,
                },
            }
        }
    }
}

/// `curate todo`: items whose status is `unmodelled` or `draft`, parity set first, then meta items, then by name, each
/// with its upstream text and, for weapon mods, the lines tier 1 does not map.
pub fn todo_list(
    j: &crate::Joined,
    priority: Option<&PriorityFile>,
    kind: Option<TodoKind>,
    limit: usize,
    sl: &StatLines,
) -> String {
    let mut v: Vec<&JoinedItem> = j
        .items
        .iter()
        .filter(|i| matches!(i.status, EffectStatus::Unmodelled | EffectStatus::Draft))
        .filter(|i| kind.is_none_or(|k| todo_kind(i) == k))
        .collect();
    let rank = |i: &JoinedItem| priority.map_or(2, |p| p.rank(&i.name));
    v.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.name.cmp(&b.name)));
    let mut out = String::new();
    for it in v.into_iter().take(limit) {
        out.push_str(&format!(
            "{} {} {:?} {} ({})\n",
            ["parity", "meta", "-"][usize::from(rank(it).min(2))],
            todo_kind(it).dir(),
            it.status,
            it.name,
            it.unique_name
        ));
        if let Some((f, texts)) = crate::effects::best_texts(it) {
            for l in crate::effects::text::normalise_lines(texts.last().map_or("", |t| t.as_str()))
            {
                let mark = match sl.map_line(&l) {
                    LineMap::Unmapped => "  ? ",
                    LineMap::Header => "  : ",
                    _ => "    ",
                };
                out.push_str(&format!("{mark}{l}\n"));
            }
            out.push_str(&format!("    ({f})\n"));
        }
    }
    out
}

/// The path of a new curated file for a catalogue item, relative to `data/curated/` (pipeline.md §6.1).
pub fn scaffold_path(it: &JoinedItem) -> PathBuf {
    let slug = crate::derive::names::slugify(&it.name);
    let k = todo_kind(it);
    let family = match k {
        TodoKind::WeaponMod => {
            let m = it.wiki_mod.as_ref();
            if m.is_some_and(|m| m.is_weapon_augment) {
                "augment".to_owned()
            } else {
                // The wiki `Type`, braces stripped: Flawed Sure Shot has `Type = "{Pistol}"` (a data typo,
                // `Module:Mods/data`; T22-R10), which must not fall to the default branch.
                let kind = m.and_then(|m| m.kind.as_deref()).unwrap_or("");
                match kind.trim_matches(|c: char| c == '{' || c == '}' || c.is_whitespace()) {
                    "Rifle" | "Assault Rifle" => "rifle".to_owned(),
                    "Shotgun" => "shotgun".to_owned(),
                    "Sniper" => "sniper".to_owned(),
                    "Bow" => "bow".to_owned(),
                    "Launcher" => "launcher".to_owned(),
                    "Pistol" => "pistol".to_owned(),
                    "Secondary" => "secondary".to_owned(),
                    "Archgun" => "archgun".to_owned(),
                    "Exalted Weapon" => "exalted".to_owned(),
                    "Companion" | "Sentinel" | "Kubrow" | "Kavat" | "Beast" | "Robotic" => {
                        "companion".to_owned()
                    }
                    _ => match it.pe_upgrade.as_ref().and_then(|p| p.kind.as_deref()) {
                        Some("SECONDARY") => "secondary".to_owned(),
                        Some("MELEE" | "ARCH-MELEE") => "melee".to_owned(),
                        Some("ARCH-GUN") => "archgun".to_owned(),
                        Some("PRIMARY") => "primary".to_owned(),
                        _ => "melee".to_owned(),
                    },
                }
            }
        }
        TodoKind::WeaponArcane => crate::derive::names::slugify(
            it.wiki_arcane
                .as_ref()
                .and_then(|a| a.kind.as_deref())
                .unwrap_or("primary"),
        ),
        TodoKind::Shard => it
            .shard
            .as_ref()
            .map(|(c, _)| c.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    };
    let mut p = PathBuf::from(k.dir());
    if !family.is_empty() {
        p.push(family);
    }
    p.push(format!("{slug}.toml"));
    p
}

/// A TOML basic string on one line (`\n`, `\r`, `\t`, quotes, backslashes and control characters escaped), so an
/// `upstream = { … }` inline table stays one line.
fn toml_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The DSL construct a non-simple line needs (pipeline.md §6.3 step 2: a `# TODO` naming the construct, never a
/// guess at its value).
pub fn construct_hint(line: &str) -> &'static str {
    let l = line.to_lowercase();
    let rules: [(&str, &str); 16] = [
        (
            "tennokai",
            "scope.hit.flags = [\"tennokai\"] plus a `tennokai_window` entry of 2 s (07 E-7.17)",
        ),
        ("fire/charge rate", "one `fire_rate` row only (06 E-6.4)"),
        ("within", "`count_within` (R-2: status draft)"),
        (
            "per status type",
            "`stat = \"co_per_status\"` (CO family, 04 §2)",
        ),
        (
            "combo multiplier",
            "`per = [\"combo_tier_above_one\"]` or `combo(n)` (07)",
        ),
        (
            "stacks up to",
            "`stacks = { max = …, bind_max = … }` (04 §4.2)",
        ),
        ("on kill", "`when = { trigger = \"on_kill\" }`"),
        (
            "headshot",
            "`when = { trigger = \"on_headshot\" }` or `scope.hit.body_part = [\"head\"]`",
        ),
        (
            "weak point",
            "`when = { trigger = \"on_weak_point_hit\" }` or `scope.hit.body_part = [\"weak_point\"]`",
        ),
        ("on reload", "`when = { trigger = \"on_reload\" }`"),
        ("on hit", "`when = { trigger = \"on_hit\" }`"),
        ("ability cast", "`when = { trigger = \"on_ability_cast\" }`"),
        ("aiming", "`when = { trigger = \"while_aiming\" }`"),
        (
            "heavy attack",
            "`scope = { attacks = { any_of = [\"heavy\"] } }`",
        ),
        ("slide", "`scope = { attacks = { any_of = [\"slide\"] } }`"),
        (
            "chance to apply",
            "`mechanic = \"proc_on_event\"` (02 §4.7.3)",
        ),
    ];
    rules.iter().find(|(k, _)| l.contains(k)).map_or(
        "no stat-line rule: curate from the spec catalogue (04 §5) and the cited wiki page",
        |(_, h)| h,
    )
}

/// `curate scaffold`: a draft file with the header, every rank text as a comment, draft effects for the lines tier 1
/// maps (bound to their numbers) and `# TODO` lines naming the construct for the others.
pub fn scaffold(it: &JoinedItem, sl: &StatLines) -> String {
    let (field, texts) = crate::effects::best_texts(it)
        .unwrap_or((crate::effects::field::WIKI_DESCRIPTION, vec![String::new()]));
    let top = texts.last().cloned().unwrap_or_default();
    let mut s = format!(
        "# Scaffolded by `wfd-datagen curate scaffold` from {field} (pipeline.md §6.3). Rank texts:\n"
    );
    for (r, t) in texts.iter().enumerate() {
        s.push_str(&format!(
            "#   rank {r}: {}\n",
            t.replace('\n', " / ").replace('\r', "")
        ));
    }
    let k = todo_kind(it);
    s.push_str(&format!(
        "schema = 1\nid = {}\nname = {}\nkind = \"{}\"\nstatus = \"draft\"\nsources = []\n\
         upstream = {{ field = \"{field}\", text = {}, sha256 = \"{}\" }}\nnotes = \"\"\n",
        toml_str(it.unique_name.as_str()),
        toml_str(&it.name),
        k.curated_kind().map_or("weapon_mod", |c| match c {
            CuratedKind::WeaponMod => "weapon_mod",
            CuratedKind::WeaponArcane => "weapon_arcane",
            CuratedKind::FrameMod => "frame_mod",
            CuratedKind::Aura => "aura",
            CuratedKind::FrameArcane => "frame_arcane",
            CuratedKind::Shard => "shard",
            CuratedKind::Stance => "stance",
            CuratedKind::Set => "set",
            CuratedKind::Buff => "buff",
            CuratedKind::CustomStat => "custom_stat",
        }),
        toml_str(&top),
        crate::effects::text::fingerprint(&top)
    ));
    let mut tokens_before = 0usize;
    let mut n = 0usize;
    for l in crate::effects::text::normalise_lines(&top) {
        let toks = crate::effects::text::number_tokens(&l);
        match sl.map_line(&l) {
            LineMap::Effect {
                rule,
                value,
                written,
                factors,
                ..
            } => {
                if let Some(t) = &sl.rules[rule].template {
                    let mut e = t.clone();
                    e.id = format!("e{n}").into();
                    n += 1;
                    e.scope_factor.extend(factors);
                    e.value = match written {
                        Some((_, off)) => {
                            let k = tokens_before
                                + toks
                                    .iter()
                                    .position(|t| t.span.0 == off)
                                    .map_or(1, |p| p + 1);
                            let conv = match sl.rules[rule].unit {
                                StatLineUnit::Percent => "%",
                                StatLineUnit::Multiplier => "x",
                                StatLineUnit::Absolute => "",
                            };
                            ValueExpr::Ranked {
                                max: value,
                                rank: RankCurve::Linear,
                                bind: Some(Binding(format!("n{k}{conv}").into())),
                            }
                        }
                        None => ValueExpr::Const(value),
                    };
                    #[derive(serde::Serialize)]
                    struct W<'a> {
                        effect: [&'a EffectDef; 1],
                    }
                    s.push_str(&format!("\n# {l}\n"));
                    s.push_str(&toml::to_string(&W { effect: [&e] }).unwrap_or_default());
                }
            }
            LineMap::NoEffect { .. } => s.push_str(&format!(
                "\n# {l}  (no damage effect: list its numbers in ignore_numbers)\n"
            )),
            LineMap::Header => s.push_str(&format!("\n# {l}  (condition header)\n")),
            LineMap::Unmapped => {
                s.push_str(&format!("\n# TODO: \"{l}\" needs {}\n", construct_hint(&l)))
            }
        }
        tokens_before += toks.len();
    }
    s
}

/// `curate rebind` on one file: stores the current upstream text of its field with its SHA-256 (replacing the
/// `upstream = …` line, or adding one after `sources`), then prints the binding, unbound-number and rank checks.
/// Returns `true` when a check reports an error.
pub fn rebind_file(
    path: &Path,
    j: &crate::Joined,
    curated: &wfd_model::curated::CuratedTree,
) -> Result<bool, DatagenError> {
    let (text, f) = read_item_file(path)?;
    let it = j
        .items
        .iter()
        .find(|i| i.unique_name == f.id)
        .ok_or_else(|| config_error(format!("{}: no catalogue item `{}`", path.display(), f.id)))?;
    // The reader placement and the merge use (`effects::placed_current_text`): catalogue fields, and the Public Export
    // ability text of an ability buff (`pe.ability.description`, T18b-R1).
    let abilities = crate::effects::ability_texts(j);
    let field = f
        .upstream
        .as_ref()
        .map(|u| u.field.to_string())
        .or_else(|| crate::effects::best_texts(it).map(|(f, _)| f.to_owned()))
        .or_else(|| {
            (it.source == JoinedItemSource::Buff
                && abilities.get(&*it.name).is_some_and(Option::is_some))
            .then(|| crate::effects::field::PE_ABILITY_DESCRIPTION.to_owned())
        })
        .unwrap_or_else(|| crate::effects::field::WIKI_DESCRIPTION.to_owned());
    // No current text: refuse rather than store "" (whose fingerprint would mark the file stale on the next build).
    let cur = crate::effects::placed_current_text(&abilities, it, &field).ok_or_else(|| {
        config_error(format!(
            "{}: `{}` has no upstream text in field `{field}` (no reader for the field, or the item lacks it); \
             the file is left unchanged",
            path.display(),
            f.id
        ))
    })?;
    let line = format!(
        "upstream = {{ field = {}, text = {}, sha256 = \"{}\" }}",
        toml_str(&field),
        toml_str(&cur),
        crate::effects::text::fingerprint(&cur)
    );
    let new = rewrite_upstream(&text, &line);
    let nf =
        wfd_model::curated::parse_curated(path, &new).map_err(|e| config_error(e.to_string()))?;
    std::fs::write(path, &new).map_err(|source| DatagenError::Io {
        path: path.to_owned(),
        source,
    })?;
    let mut r = crate::Report::default();
    let weapons: std::collections::BTreeMap<&str, &str> = j
        .weapons
        .iter()
        .map(|w| (w.unique_name.as_str(), &*w.name))
        .collect();
    let cx = crate::validate::ItemCtx {
        path,
        file: &nf,
        item: Some(it),
        rules: &curated.rules,
        weapons: &weapons,
        set_exists: false,
    };
    crate::validate::check_item(&cx, &mut r);
    println!(
        "{}: upstream {field} ({} numbers)",
        path.display(),
        crate::effects::text::number_tokens(&cur).len()
    );
    for m in r.errors.iter().chain(&r.warnings) {
        println!("  {} {:?}", m.key.as_str(), m.args);
    }
    Ok(!r.errors.is_empty())
}

/// Replaces the `upstream = …` line of a curated file (or inserts one after `sources = …`, else after `status`).
pub fn rewrite_upstream(text: &str, line: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut done = false;
    for l in text.lines() {
        if !done && l.trim_start().starts_with("upstream") && l.contains('=') {
            out.push(line.to_owned());
            done = true;
        } else {
            out.push(l.to_owned());
        }
    }
    if !done {
        let at = out
            .iter()
            .position(|l| l.trim_start().starts_with("sources"))
            .or_else(|| {
                out.iter()
                    .position(|l| l.trim_start().starts_with("status"))
            })
            .map_or(out.len(), |i| i + 1);
        out.insert(at, line.to_owned());
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

/// `curate render`: the upstream text next to the canonical English rendering of every effect at the maximum rank,
/// and per WFCD rank when the item has rank texts.
pub fn render_file(f: &CuratedItemFile, it: Option<&JoinedItem>) -> String {
    let mut s = String::new();
    if let Some(u) = &f.upstream {
        s.push_str(&format!(
            "upstream ({}):\n  {}\n",
            u.field,
            u.text.replace('\n', "\n  ")
        ));
    }
    let ranks =
        it.and_then(|i| crate::effects::rank_texts(i, crate::effects::field::WFCD_LEVEL_STATS));
    let r_max = ranks.as_ref().map_or(f.max_rank.unwrap_or(0), |v| {
        (v.len().saturating_sub(1)).min(255) as u8
    });
    s.push_str("rendered:\n");
    for (i, e) in f.effects.iter().enumerate() {
        let id = if e.id.is_empty() {
            format!("e{i}")
        } else {
            e.id.to_string()
        };
        s.push_str(&format!(
            "  {id}: {}\n",
            render_effect(e, r_max, r_max).unwrap_or_else(|| "(parameter value)".into())
        ));
        if let Some(ranks) = &ranks {
            for (r, t) in ranks.iter().enumerate() {
                if let Some(x) = render_effect(e, r as u8, r_max) {
                    s.push_str(&format!(
                        "    rank {r}: {x}  |  {}\n",
                        t.replace('\n', " / ")
                    ));
                }
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::ValueEnum;

    fn parse(s: &str) -> Option<TodoKind> {
        TodoKind::from_str(s, false).ok()
    }

    /// The CLI values are exactly the directories of pipeline.md §6.1: every [`CuratedKind`] directory and `incarnon`.
    #[test]
    fn values_are_the_curated_directories() {
        let mut dirs: Vec<&str> = CuratedKind::ALL.iter().map(|k| k.dir()).collect();
        dirs.push("incarnon");
        dirs.sort_unstable();
        let mut values: Vec<String> = TodoKind::value_variants()
            .iter()
            .map(|k| k.to_possible_value().unwrap().get_name().to_owned())
            .collect();
        values.sort_unstable();
        assert_eq!(values, dirs);
        assert_eq!(TodoKind::value_variants(), TodoKind::ALL);
        for k in TodoKind::ALL {
            assert_eq!(parse(k.dir()), Some(k));
        }
        for k in CuratedKind::ALL {
            let t = parse(k.dir()).unwrap();
            assert_eq!(t.curated_kind(), Some(k));
        }
        assert_eq!(parse("set"), Some(TodoKind::Set));
        assert_eq!(TodoKind::Incarnon.curated_kind(), None);
    }

    /// `curate scaffold` on Galvanized Aptitude: the header, the mapped line as a draft effect bound to n1%, `# TODO`
    /// naming the constructs of the conditional lines; the file parses. `rewrite_upstream` replaces or adds the line.
    #[test]
    fn curate_scaffold_and_rebind_text() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/curated/rules/stat_lines.toml");
        let f: wfd_model::curated::StatLinesFile =
            wfd_model::curated::parse_toml(&path, &std::fs::read_to_string(&path).unwrap())
                .unwrap();
        let sl = StatLines::compile(&f).unwrap();
        let it = crate::effects::tests::item(
            "Galvanized Aptitude",
            "+80% Status Chance\r\nOn Kill:\r\n+40% Direct Damage per Status Type affecting the target for 20s. Stacks up to 2x.",
            &[],
        );
        let text = scaffold(&it, &sl);
        assert!(text.contains("status = \"draft\""), "{text}");
        assert!(text.contains("stat = \"sc_rel\""), "{text}");
        assert!(text.contains("bind = \"n1%\""), "{text}");
        assert!(
            text.contains("# TODO") && text.contains("co_per_status"),
            "{text}"
        );
        let parsed: CuratedItemFile =
            wfd_model::curated::parse_curated(Path::new("x.toml"), &text).unwrap();
        assert_eq!(parsed.effects.len(), 1);
        assert_eq!(
            scaffold_path(&it),
            PathBuf::from("weapon_mod/rifle/galvanized_aptitude.toml")
        );
        let a = rewrite_upstream(
            "schema = 1\nsources = []\nstatus = \"draft\"\n",
            "upstream = { field = \"x\", text = \"y\" }",
        );
        assert_eq!(
            a.lines().nth(2),
            Some("upstream = { field = \"x\", text = \"y\" }")
        );
        let b = rewrite_upstream(&a, "upstream = { field = \"x\", text = \"z\" }");
        let q = toml_str("a\"b\\c\nd");
        let v: toml::Value = toml::from_str(&format!("x = {q}")).unwrap();
        assert_eq!(v["x"].as_str(), Some("a\"b\\c\nd"));
        assert!(b.contains("\"z\"") && !b.contains("\"y\""));
        let out = render_file(&parsed, Some(&it));
        assert!(out.contains("+80% Status Chance"), "{out}");
    }

    /// T18b-R1 (T19b review): `curate rebind` on an ability buff stores the Public Export ability text of
    /// `pe.ability.description` (the reader placement uses) with its fingerprint; a field with no upstream text is
    /// refused and the file is left unchanged (it used to be rewritten with `text = ""`).
    #[test]
    fn rebind_reads_the_pe_ability_text_of_a_buff() {
        use crate::effects::field;
        let roar_text = "Grants all nearby Warframes increased damage for a short duration.";
        let ability: crate::pe::PeAbility = serde_json::from_value(serde_json::json!({
            "abilityUniqueName": "/Lotus/A/Roar", "abilityName": "Roar", "description": roar_text
        }))
        .unwrap();
        let mut j = crate::Joined {
            pe_abilities: vec![ability],
            ..Default::default()
        };
        let mut roar = crate::curated::merge::bare_item("Roar");
        roar.unique_name = wfd_model::UniqueName::from("wfd:buff/roar");
        roar.source = JoinedItemSource::Buff;
        j.items.push(roar);
        let mut nameless = crate::curated::merge::bare_item("Nameless");
        nameless.unique_name = wfd_model::UniqueName::from("wfd:buff/nameless");
        nameless.source = JoinedItemSource::Buff;
        j.items.push(nameless);
        let dir = std::env::temp_dir().join(format!("wfd-datagen-rebind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = |id: &str, name: &str, field: &str| {
            format!(
                "schema = 1\nid = \"{id}\"\nname = \"{name}\"\nkind = \"buff\"\nstatus = \"draft\"\n\
                 sources = []\nupstream = {{ field = \"{field}\", text = \"placeholder\" }}\n"
            )
        };
        let curated = wfd_model::curated::CuratedTree::default();

        let path = dir.join("roar.toml");
        std::fs::write(
            &path,
            file("wfd:buff/roar", "Roar", field::PE_ABILITY_DESCRIPTION),
        )
        .unwrap();
        rebind_file(&path, &j, &curated).expect("rebind runs");
        let (_, f) = read_item_file(&path).unwrap();
        let up = f.upstream.expect("upstream");
        assert_eq!(&*up.field, field::PE_ABILITY_DESCRIPTION);
        assert_eq!(&*up.text, roar_text);
        assert_eq!(
            up.sha256.as_deref(),
            Some(crate::effects::text::fingerprint(roar_text).as_str())
        );

        // A buff whose ability text does not exist: refused, the file is unchanged.
        let path = dir.join("nameless.toml");
        let before = file(
            "wfd:buff/nameless",
            "Nameless",
            field::PE_ABILITY_DESCRIPTION,
        );
        std::fs::write(&path, &before).unwrap();
        let e = rebind_file(&path, &j, &curated).expect_err("no upstream text");
        assert!(e.to_string().contains("no upstream text"), "{e}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// T22-R10: a wiki `Type` in braces (Flawed Sure Shot, `Type = "{Pistol}"`) scaffolds into its family's directory,
    /// not into the default `melee/`.
    #[test]
    fn scaffold_path_strips_the_braces_of_a_type() {
        let mut it = crate::curated::merge::bare_item("Flawed Sure Shot");
        for (t, dir) in [
            ("{Pistol}", "pistol"),
            ("Pistol", "pistol"),
            ("{ Shotgun }", "shotgun"),
        ] {
            it.wiki_mod = Some(
                serde_json::from_value(
                    serde_json::json!({ "Name": "Flawed Sure Shot", "Type": t }),
                )
                .unwrap(),
            );
            assert_eq!(
                scaffold_path(&it),
                PathBuf::from(format!("weapon_mod/{dir}/flawed_sure_shot.toml")),
                "{t}"
            );
        }
    }

    /// T24-R14: a mod without a wiki `Type` (a `/Lotus/Powersuits/` augment without a wiki mod record) is classified
    /// by its Public Export `type`: `WARFRAME` is a warframe mod (listed by `curate todo --kind frame_mod`, scaffolded
    /// under `frame_mod/`), `AURA` an aura; another PE type stays a weapon mod. A wiki `Type` still wins.
    #[test]
    fn todo_kind_falls_back_to_the_pe_type() {
        let mut it = crate::curated::merge::bare_item("Rousing Plunder");
        it.unique_name = wfd_model::UniqueName::new("/Lotus/Powersuits/Pirate/LiquifyAugmentCard");
        assert_eq!(it.source, JoinedItemSource::Mod);
        let pe = |t: &str| -> crate::pe::PeUpgrade {
            serde_json::from_value(serde_json::json!({
                "uniqueName": "/Lotus/Powersuits/Pirate/LiquifyAugmentCard",
                "name": "Rousing Plunder",
                "type": t
            }))
            .unwrap()
        };
        for (t, kind, path) in [
            (
                "WARFRAME",
                TodoKind::FrameMod,
                "frame_mod/rousing_plunder.toml",
            ),
            ("AURA", TodoKind::Aura, "aura/rousing_plunder.toml"),
            (
                "PRIMARY",
                TodoKind::WeaponMod,
                "weapon_mod/primary/rousing_plunder.toml",
            ),
        ] {
            it.pe_upgrade = Some(pe(t));
            assert_eq!(todo_kind(&it), kind, "{t}");
            assert_eq!(scaffold_path(&it), PathBuf::from(path), "{t}");
        }
        // Failing case of the old rule: no wiki record and no PE type is a weapon mod (the default directory).
        it.pe_upgrade = None;
        assert_eq!(todo_kind(&it), TodoKind::WeaponMod);
        // A wiki `Type` decides before the PE type.
        it.pe_upgrade = Some(pe("WARFRAME"));
        it.wiki_mod = Some(
            serde_json::from_value(
                serde_json::json!({ "Name": "Rousing Plunder", "Type": "Rifle" }),
            )
            .unwrap(),
        );
        assert_eq!(todo_kind(&it), TodoKind::WeaponMod);
    }

    /// Every item-kind name of the API is accepted too and selects the directory of that kind's files.
    #[test]
    fn item_kind_names_are_aliases() {
        for k in [
            ItemKindName::WeaponMod,
            ItemKindName::Stance,
            ItemKindName::WeaponArcane,
            ItemKindName::FrameMod,
            ItemKindName::Aura,
            ItemKindName::FrameArcane,
            ItemKindName::Shard,
            ItemKindName::IncarnonPerk,
            ItemKindName::Buff,
            ItemKindName::CustomStat,
        ] {
            let slug = serde_json::to_value(k).unwrap();
            let slug = slug.as_str().unwrap();
            assert_eq!(parse(slug), Some(TodoKind::of_item_kind(k)), "{slug}");
        }
        assert_eq!(parse("incarnon_perk"), Some(TodoKind::Incarnon));
        assert_eq!(parse("custom_stat"), Some(TodoKind::Custom));
        assert_eq!(parse("WeaponMod"), None);
        assert_eq!(parse("rifle"), None);
    }
}
