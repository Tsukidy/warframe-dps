//! `wfd-datagen`: the CLI of the data pipeline (pipeline.md §2). Owner: T18 (work-breakdown.md §8); T02c registered
//! every subcommand of pipeline.md §2.
//!
//! The global options are [`CommonArgs`]; `fetch` is handled by `wfd_datagen::fetch::cli` (T05) and `curate` by
//! `wfd_datagen::curated::cli` (T19), so those tasks never edit this file. Exit status: 0 on success, 1 when a command
//! fails (the error and its causes on stderr), 2 on a usage error (clap).

use clap::{Args, Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use wfd_datagen::DatagenError;
use wfd_datagen::cli::CommonArgs;
use wfd_datagen::curated::cli::CurateCommand;
use wfd_datagen::fetch::cli::FetchArgs;

/// The data pipeline of warframe-dps: fetch upstream sources, build data/generated/ and the bundle, check, diff,
/// report, ingest spec tables, curate (docs/data/pipeline.md).
#[derive(Parser, Debug)]
#[command(name = "wfd-datagen", version)]
struct Cli {
    #[command(flatten)]
    common: CommonArgs,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Refresh the source cache (the only stage that uses the network); --from-lock restores the locked inputs
    Fetch(FetchArgs),
    /// Build data/generated/ (and optionally a bundle) from the locked inputs
    Build(BuildArgs),
    /// Parse, join, attach effects and validate without writing anything (CI gate)
    Check,
    /// Field-level difference of two generated directories or bundles
    Diff(DiffArgs),
    /// Write the coverage, conflict and stale-entry report (REPORT.md, report.json); with --coverage, check one batch's
    /// coverage minimums instead
    Report(ReportArgs),
    /// (Re)ingest the spec tables of docs/mechanics/ into data/generated/spec/
    SpecTables(SpecTablesArgs),
    /// Curator tools: todo, scaffold, rebind, render
    #[command(subcommand)]
    Curate(CurateCommand),
}

/// `wfd-datagen build [--offline] [--out data/generated] [--bundle out.bin]`.
#[derive(Args, Debug, Clone, PartialEq, Eq)]
struct BuildArgs {
    /// Use the cache only: do not fetch the locked inputs first
    #[arg(long)]
    offline: bool,
    /// Output directory of the canonical JSON [default: ROOT/data/generated]
    #[arg(long, value_name = "DIR")]
    out: Option<PathBuf>,
    /// Also write the binary bundle to this file
    #[arg(long, value_name = "FILE")]
    bundle: Option<PathBuf>,
}

/// `wfd-datagen diff <old dir|bundle> <new dir|bundle>`.
#[derive(Args, Debug, Clone, PartialEq, Eq)]
struct DiffArgs {
    /// The old data: a generated directory or a bundle file
    #[arg(value_name = "OLD")]
    old: PathBuf,
    /// The new data: a generated directory or a bundle file
    #[arg(value_name = "NEW")]
    new: PathBuf,
}

/// `wfd-datagen report [--coverage <file>]`.
#[derive(Args, Debug, Clone, PartialEq, Eq)]
struct ReportArgs {
    /// A coverage file (`data/validation/coverage/<task>.toml`, or a candidate elsewhere): print the batch's modelled
    /// count per kind against its minimums and exit non-zero when one fails; nothing is written (T20-R3, T22-R5)
    #[arg(long, value_name = "FILE")]
    coverage: Option<PathBuf>,
}

/// `wfd-datagen spec-tables [--check]`.
#[derive(Args, Debug, Clone, PartialEq, Eq)]
struct SpecTablesArgs {
    /// Fail when data/generated/spec/ is stale against the Markdown instead of rewriting it
    #[arg(long)]
    check: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("wfd-datagen: error: {e}");
            let mut cause = std::error::Error::source(&e);
            while let Some(c) = cause {
                eprintln!("  caused by: {c}");
                cause = c.source();
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli) -> Result<(), DatagenError> {
    let common = &cli.common;
    match &cli.command {
        Command::Fetch(args) => wfd_datagen::fetch::cli::run(common, args),
        Command::Build(args) => build(common, args),
        Command::Check => check(common),
        Command::Diff(args) => diff(common, args),
        Command::Report(args) => report(common, args),
        Command::SpecTables(args) => spec_tables(common, args),
        Command::Curate(cmd) => wfd_datagen::curated::cli::run(common, cmd),
    }
}

/// Prints pipeline steps to stderr.
struct CliProgress;

impl wfd_datagen::Progress for CliProgress {
    fn step(&self, step: wfd_datagen::PipelineStep, done: u32, total: u32) {
        if done == 0 {
            eprintln!(
                "wfd-datagen: {step:?}{}",
                if total > 1 {
                    format!(" ({total})")
                } else {
                    String::new()
                }
            );
        }
    }
    fn message(&self, m: wfd_model::message::Message) {
        eprintln!("{} {:?}", m.key.as_str(), m.args);
    }
}

/// Runs [`wfd_datagen::build()`] and prints the validation errors of a failed run.
fn run_pipeline(
    cfg: &wfd_datagen::PipelineConfig,
) -> Result<wfd_datagen::BuildOutput, DatagenError> {
    let cancel = AtomicBool::new(false);
    match wfd_datagen::build(cfg, &CliProgress, &cancel) {
        Err(DatagenError::Validation { report }) => {
            for e in report.errors.iter().take(200) {
                eprintln!("error: {} {:?}", e.key.as_str(), e.args);
            }
            Err(DatagenError::Validation { report })
        }
        other => other,
    }
}

/// `wfd-datagen build`: unless `--offline`, [`wfd_datagen::fetch()`] of the locked inputs first (same configuration,
/// [`wfd_datagen::LockMode::Pinned`]); then [`wfd_datagen::build()`], which reads the cache only; then write the
/// canonical JSON (and the bundle). The stable keys are read from `ROOT/data/generated/` whatever `--out` says, so a
/// build into another directory reproduces the committed keys; `data/NOTICE.md` is rewritten only by a build into the
/// default directory.
fn build(common: &CommonArgs, args: &BuildArgs) -> Result<(), DatagenError> {
    let cfg = common.config();
    if !args.offline {
        let cancel = AtomicBool::new(false);
        wfd_datagen::fetch(&cfg, &CliProgress, &cancel)?;
    }
    let out = run_pipeline(&cfg)?;
    let dir = args
        .out
        .clone()
        .unwrap_or_else(|| common.root.join(wfd_datagen::GENERATED_DIR));
    out.json.write(&dir)?;
    if args.out.is_none() {
        let notice = common.root.join("data/NOTICE.md");
        std::fs::write(&notice, wfd_datagen::emit::notice_md(&out.bundle.manifest)).map_err(
            |source| DatagenError::Io {
                path: notice.clone(),
                source,
            },
        )?;
    }
    if let Some(b) = &args.bundle {
        std::fs::write(b, wfd_data::encode_bundle(&out.bundle)).map_err(|source| {
            DatagenError::Io {
                path: b.clone(),
                source,
            }
        })?;
    }
    let r = &out.report;
    println!(
        "{}: {} weapons, {} items, {} enemies, {} frames; {} warnings, {} corrections, {} unmatched; written to {}",
        out.bundle.manifest.data_version,
        out.bundle.weapons.len(),
        out.bundle.items.len(),
        out.bundle.enemies.len(),
        out.bundle.frames.len(),
        r.warnings.len(),
        r.corrections.len(),
        r.unmatched.len(),
        dir.display()
    );
    Ok(())
}

/// `wfd-datagen check`: parse + join + effects + validate, no emit; exit 1 on a validation error.
fn check(common: &CommonArgs) -> Result<(), DatagenError> {
    let out = run_pipeline(&common.config())?;
    println!(
        "check passed: {} warnings, {} conflicts, {} unmatched records",
        out.report.warnings.len(),
        out.report.conflicts.len(),
        out.report.unmatched.len()
    );
    Ok(())
}

/// A bundle from a generated directory or a bundle file.
fn load_bundle(path: &Path) -> Result<wfd_model::Bundle, DatagenError> {
    let bad = |e: wfd_data::DataError| DatagenError::Bundle {
        detail: format!("{}: {e}", path.display()),
    };
    if path.is_dir() {
        Ok(wfd_data::GameData::from_json_dir(path)
            .map_err(bad)?
            .bundle()
            .clone())
    } else {
        let bytes = std::fs::read(path).map_err(|source| DatagenError::Io {
            path: path.to_owned(),
            source,
        })?;
        wfd_data::decode_bundle(&bytes).map_err(bad)
    }
}

/// `wfd-datagen diff`: [`wfd_datagen::diff()`] of two directories or bundles, one line per change.
fn diff(common: &CommonArgs, args: &DiffArgs) -> Result<(), DatagenError> {
    let rel = |p: &PathBuf| {
        if p.is_absolute() {
            p.clone()
        } else {
            common.root.join(p)
        }
    };
    let d = wfd_datagen::diff(
        &load_bundle(&rel(&args.old))?,
        &load_bundle(&rel(&args.new))?,
    );
    print!("{}", render_diff(&d));
    Ok(())
}

/// The text of `wfd-datagen diff`: `+`/`-` lines for added and removed records, one line per changed field.
fn render_diff(d: &wfd_datagen::DataDiff) -> String {
    let mut s = String::new();
    for r in &d.added {
        s.push_str(&format!("+ {:?} {}\n", r.section, r.id));
    }
    for r in &d.removed {
        s.push_str(&format!("- {:?} {}\n", r.section, r.id));
    }
    for c in &d.changed {
        s.push_str(&format!("{c}\n"));
    }
    if d.is_empty() {
        s.push_str("no differences\n");
    }
    s
}

/// `wfd-datagen report`: REPORT.md and report.json; with `--coverage <file>`, the coverage check of one batch.
fn report(common: &CommonArgs, args: &ReportArgs) -> Result<(), DatagenError> {
    if let Some(file) = &args.coverage {
        return report_coverage(common, file);
    }
    let out = run_pipeline(&common.config())?;
    let dir = common.root.join(wfd_datagen::GENERATED_DIR);
    for f in ["REPORT.md", "report.json"] {
        let text = &out.json.files[Path::new(f)];
        let path = dir.join(f);
        std::fs::create_dir_all(&dir).map_err(|source| DatagenError::Io {
            path: dir.clone(),
            source,
        })?;
        std::fs::write(&path, text).map_err(|source| DatagenError::Io { path, source })?;
    }
    println!("{}", dir.join("REPORT.md").display());
    Ok(())
}

/// `wfd-datagen report --coverage <file>` (work-breakdown.md T20-T29 acceptance; T20-R3, T22-R5): the pipeline runs as
/// for `check` (a validation error fails it, the minimums of every committed coverage file included), then each key of
/// the given file is printed with the batch's modelled count and its minimum (`validate::coverage_rows`); a count
/// below its minimum is a `data.check.coverage` error and a non-zero exit. Writes nothing.
fn report_coverage(common: &CommonArgs, file: &Path) -> Result<(), DatagenError> {
    let path = if file.is_absolute() {
        file.to_owned()
    } else {
        common.root.join(file)
    };
    let text = std::fs::read_to_string(&path).map_err(|source| DatagenError::Io {
        path: path.clone(),
        source,
    })?;
    let f: wfd_datagen::validate::CoverageFile = wfd_model::curated::parse_toml(&path, &text)
        .map_err(|e| DatagenError::Config {
            detail: e.to_string(),
        })?;
    let cfg = common.config();
    let out = run_pipeline(&cfg)?;
    let tree = cfg.curated.load_curated()?;
    let exalted = wfd_datagen::validate::exalted_counts(&out.bundle).0;
    let rows = wfd_datagen::validate::coverage_rows(&f, &tree, exalted);
    let mut r = wfd_datagen::Report::default();
    println!("coverage of {} ({}):", f.task, path.display());
    for row in &rows {
        println!(
            "  {:<14} {:>5} modelled, minimum {:>5}  {}",
            row.kind,
            row.count,
            row.minimum,
            if row.holds() { "ok" } else { "FAILS" }
        );
        if !row.holds() {
            r.error(
                wfd_model::message::DataKey::CheckCoverage
                    .message()
                    .arg("kind", format!("{} ({})", row.kind, path.display()))
                    .arg("count", row.count)
                    .arg("minimum", row.minimum),
            );
        }
    }
    if r.errors.is_empty() {
        println!("coverage minimums of {} hold", f.task);
        Ok(())
    } else {
        for e in &r.errors {
            eprintln!("error: {} {:?}", e.key.as_str(), e.args);
        }
        Err(DatagenError::Validation {
            report: Box::new(r),
        })
    }
}

/// `wfd-datagen spec-tables [--check]` (pipeline.md §5.2).
fn spec_tables(common: &CommonArgs, args: &SpecTablesArgs) -> Result<(), DatagenError> {
    let cfg = common.config();
    let list = wfd_datagen::SpecTablesConfig::read(&cfg.spec_tables)?;
    let tables = wfd_datagen::ingest_spec_tables(
        &wfd_datagen::SpecSource::Docs(common.root.clone()),
        &list,
    )?;
    let dir = common.root.join(wfd_datagen::GENERATED_DIR);
    if args.check {
        wfd_datagen::spec_tables::check_generated(&tables, &dir)?;
        println!("spec tables current: {}", tables.ids.join(", "));
        return Ok(());
    }
    for (rel, text) in tables.json_files() {
        let path = dir.join(rel);
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|source| DatagenError::Io {
                path: p.to_owned(),
                source,
            })?;
        }
        std::fs::write(&path, text).map_err(|source| DatagenError::Io { path, source })?;
    }
    println!("spec tables written: {}", tables.ids.join(", "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use std::collections::BTreeSet;

    /// The CLI synopsis block of pipeline.md §2: every line that starts with `wfd-datagen`.
    fn synopsis() -> Vec<String> {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/data/pipeline.md");
        let md = std::fs::read_to_string(path).unwrap();
        let (_, after) = md
            .split_once("CLI (`crates/wfd-datagen/src/main.rs`, clap):")
            .expect("the §2 CLI block");
        let block = after
            .split("```")
            .nth(1)
            .expect("a code block after the CLI heading");
        block
            .lines()
            .map(str::trim)
            .filter(|l| l.starts_with("wfd-datagen "))
            .map(str::to_owned)
            .collect()
    }

    /// One concrete invocation of a synopsis line: every optional flag given, `<…>` placeholders filled, the first
    /// alternative of `a|b|c`, comments dropped.
    fn invocation(line: &str) -> Vec<String> {
        let line = line.split('#').next().unwrap();
        let mut s = String::new();
        let mut placeholder = false;
        for ch in line.chars() {
            match ch {
                '<' => {
                    placeholder = true;
                    s.push('x');
                }
                '>' => placeholder = false,
                _ if placeholder => {}
                '[' | ']' => s.push(' '),
                _ => s.push(ch),
            }
        }
        s.split_whitespace()
            .map(|t| {
                t.trim_end_matches("...")
                    .split('|')
                    .next()
                    .unwrap()
                    .to_owned()
            })
            .collect()
    }

    /// Options a synopsis line shows side by side that the CLI rejects together (`fetch --offline --update-lock`:
    /// updating the lock needs the network).
    const EXCLUSIVE: [(&str, &str); 1] = [("--offline", "--update-lock")];

    /// The invocations of a synopsis line: [`invocation`], split in two (one option of the pair each) when it holds both
    /// options of an [`EXCLUSIVE`] pair.
    fn invocations(line: &str) -> Vec<Vec<String>> {
        let args = invocation(line);
        for (a, b) in EXCLUSIVE {
            if args.iter().any(|x| x == a) && args.iter().any(|x| x == b) {
                let without = |drop: &str| args.iter().filter(|x| *x != drop).cloned().collect();
                return vec![without(b), without(a)];
            }
        }
        vec![args]
    }

    #[test]
    fn invocation_of_a_synopsis_line() {
        assert_eq!(
            invocation("wfd-datagen fetch   [--offline] [--only wiki|pe|wfcd]   # refresh; --x"),
            ["wfd-datagen", "fetch", "--offline", "--only", "wiki"]
        );
        assert_eq!(
            invocation("wfd-datagen diff <old dir|bundle> <new>"),
            ["wfd-datagen", "diff", "x", "x"]
        );
        assert_eq!(
            invocation("wfd-datagen curate rebind <file>..."),
            ["wfd-datagen", "curate", "rebind", "x"]
        );
        assert_eq!(
            invocations("wfd-datagen fetch [--offline] [--update-lock] [--only wiki|pe]"),
            [
                ["wfd-datagen", "fetch", "--offline", "--only", "wiki"],
                ["wfd-datagen", "fetch", "--update-lock", "--only", "wiki"]
            ]
        );
    }

    /// Every synopsis line of pipeline.md §2 parses, with every option it shows, into the subcommand it names; and the
    /// CLI has no subcommand the document does not list.
    #[test]
    fn every_documented_invocation_parses() {
        let lines = synopsis();
        assert!(lines.len() >= 11, "{lines:?}");
        let mut documented = BTreeSet::new();
        for line in &lines {
            for args in invocations(line) {
                let cli = Cli::try_parse_from(&args)
                    .unwrap_or_else(|e| panic!("`{line}` → {args:?}:\n{e}"));
                let name = match &cli.command {
                    Command::Fetch(a) => {
                        assert_eq!(a.from_lock, line.contains("--from-lock"));
                        "fetch"
                    }
                    Command::Build(a) => {
                        assert!(a.offline && a.out.is_some() && a.bundle.is_some(), "{a:?}");
                        "build"
                    }
                    Command::Check => "check",
                    Command::Diff(_) => "diff",
                    Command::Report(_) => "report",
                    Command::SpecTables(a) => {
                        assert!(a.check);
                        "spec-tables"
                    }
                    Command::Curate(c) => match c {
                        CurateCommand::Todo { kind, limit } => {
                            assert_eq!((kind.is_some(), *limit), (true, 50));
                            "curate todo"
                        }
                        CurateCommand::Scaffold { .. } => "curate scaffold",
                        CurateCommand::Rebind { files } => {
                            assert_eq!(files.len(), 1);
                            "curate rebind"
                        }
                        CurateCommand::Render { .. } => "curate render",
                    },
                };
                assert!(
                    args[1..].join(" ").starts_with(name),
                    "{line} parsed as {name}"
                );
                documented.insert(name.split(' ').next().unwrap().to_owned());
            }
        }
        let cmd = Cli::command();
        let registered: BTreeSet<String> = cmd
            .get_subcommands()
            .map(|c| c.get_name().to_owned())
            .collect();
        assert_eq!(registered, documented);
        let curate = cmd.find_subcommand("curate").unwrap();
        let tools: BTreeSet<&str> = curate.get_subcommands().map(|c| c.get_name()).collect();
        assert_eq!(
            tools,
            BTreeSet::from(["todo", "scaffold", "rebind", "render"])
        );
    }

    #[test]
    fn defaults_and_global_options() {
        let cli = Cli::try_parse_from(["wfd-datagen", "curate", "todo"]).unwrap();
        assert_eq!(
            cli.command_debug(),
            "Curate(Todo { kind: None, limit: 50 })"
        );
        for (kind, debug) in [
            ("set", "Set"),
            ("incarnon", "Incarnon"),
            ("custom_stat", "Custom"),
        ] {
            let cli =
                Cli::try_parse_from(["wfd-datagen", "curate", "todo", "--kind", kind]).unwrap();
            assert_eq!(
                cli.command_debug(),
                format!("Curate(Todo {{ kind: Some({debug}), limit: 50 }})")
            );
        }
        let cli = Cli::try_parse_from([
            "wfd-datagen",
            "build",
            "--root",
            "/repo",
            "--cache-dir",
            "/c",
        ])
        .unwrap();
        assert_eq!(cli.common.root, PathBuf::from("/repo"));
        assert_eq!(cli.common.config().cache_dir, PathBuf::from("/c"));
        let Command::Build(b) = &cli.command else {
            panic!()
        };
        assert!(!b.offline && b.out.is_none() && b.bundle.is_none());
    }

    #[test]
    fn usage_errors() {
        for bad in [
            &["wfd-datagen"][..],
            &["wfd-datagen", "fetch", "--from-lock", "--update-lock"],
            &["wfd-datagen", "fetch", "--offline", "--update-lock"],
            &["wfd-datagen", "fetch", "--only", "github"],
            &["wfd-datagen", "diff", "a"],
            &["wfd-datagen", "curate", "rebind"],
            &["wfd-datagen", "curate", "todo", "--kind", "rifle"],
            &["wfd-datagen", "frobnicate"],
        ] {
            assert!(Cli::try_parse_from(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn clap_definition_is_consistent() {
        Cli::command().debug_assert();
    }

    impl Cli {
        fn command_debug(&self) -> String {
            format!("{:?}", self.command)
        }
    }
}
