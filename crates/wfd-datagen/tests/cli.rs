//! The `wfd-datagen` binary (work-breakdown.md T02c acceptance: `cargo run -p wfd-datagen -- --help`): help lists every
//! subcommand of pipeline.md §2 the way `cargo xtask ci` detects them, and usage errors exit with status 2.

use std::process::{Command, Output};

fn datagen(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wfd-datagen"))
        .args(args)
        .output()
        .expect("run wfd-datagen")
}

/// The detection rule of `xtask/src/ci.rs` (`lists_subcommand`): a line of the `Commands:` section whose first word is
/// the subcommand.
fn listed(help: &str) -> Vec<String> {
    let mut in_commands = false;
    let mut out = Vec::new();
    for line in help.lines() {
        if !line.starts_with(' ') {
            in_commands = line.trim_end().eq_ignore_ascii_case("commands:");
            continue;
        }
        if in_commands && let Some(w) = line.split_whitespace().next() {
            out.push(w.to_owned());
        }
    }
    out
}

#[test]
fn help_lists_every_subcommand() {
    let out = datagen(&["--help"]);
    assert!(out.status.success(), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        listed(&help),
        [
            "fetch",
            "build",
            "check",
            "diff",
            "report",
            "spec-tables",
            "curate",
            "help"
        ],
        "{help}"
    );
    for opt in ["--root", "--cache-dir", "--curated", "--version"] {
        assert!(help.contains(opt), "{opt} missing from:\n{help}");
    }
}

#[test]
fn curate_help_lists_the_curator_tools() {
    let out = datagen(&["curate", "--help"]);
    assert!(out.status.success(), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        listed(&help),
        ["todo", "scaffold", "rebind", "render", "help"],
        "{help}"
    );
}

#[test]
fn every_subcommand_has_help() {
    for sub in [
        &["fetch"][..],
        &["build"],
        &["check"],
        &["diff"],
        &["report"],
        &["spec-tables"],
        &["curate", "todo"],
        &["curate", "scaffold"],
        &["curate", "rebind"],
        &["curate", "render"],
    ] {
        let mut args = sub.to_vec();
        args.push("--help");
        let out = datagen(&args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("Usage: wfd-datagen"),
            "{args:?}"
        );
    }
}

#[test]
fn usage_errors_exit_with_status_2() {
    for args in [
        &[][..],
        &["fetch", "--from-lock", "--update-lock"],
        &["fetch", "--offline", "--update-lock"],
        &["fetch", "--only", "github"],
        &["curate", "rebind"],
        &["frobnicate"],
    ] {
        let out = datagen(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
    }
}

/// `report --coverage <file>` is offered (work-breakdown.md T20-T29 acceptance; T20-R3, T22-R5).
#[test]
fn report_takes_a_coverage_file() {
    let out = datagen(&["report", "--help"]);
    assert!(out.status.success(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("--coverage <FILE>"),
        "{out:?}"
    );
}

/// `report --coverage <file>` on the committed data: T20's minimums hold (exit 0); a candidate file that raises
/// T20's minimum above the batch's count fails with `data.check.coverage` (exit 1). Neither run writes into
/// `data/generated/` (every file keeps its length and modification time).
#[test]
#[ignore = "full_cache: needs `wfd-datagen fetch --from-lock` (the pipeline runs on the source cache)"]
fn report_coverage_full_cache() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root_s = root.to_str().unwrap();
    let generated = root.join("data/generated");
    let before = snapshot(&generated);
    assert!(!before.is_empty(), "{}", generated.display());
    let out = datagen(&[
        "--root",
        root_s,
        "report",
        "--coverage",
        "data/validation/coverage/T20.toml",
    ]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        snapshot(&generated),
        before,
        "report --coverage wrote into data/generated"
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("minimums of T20 hold"));
    let dir = std::env::temp_dir().join(format!("wfd-coverage-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let raised = dir.join("T20.toml");
    let text = std::fs::read_to_string(root.join("data/validation/coverage/T20.toml")).unwrap();
    let text = regex_replace_minimum(&text);
    std::fs::write(&raised, text).unwrap();
    let out = datagen(&[
        "--root",
        root_s,
        "report",
        "--coverage",
        raised.to_str().unwrap(),
    ]);
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("data.check.coverage"));
    assert_eq!(
        snapshot(&generated),
        before,
        "a failing report --coverage wrote into data/generated"
    );
}

/// Every file under `dir` with its length and modification time (a rewrite, even with the same bytes, changes it).
fn snapshot(
    dir: &std::path::Path,
) -> std::collections::BTreeMap<std::path::PathBuf, (u64, std::time::SystemTime)> {
    let mut out = std::collections::BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap_or_else(|e| panic!("{}: {e}", d.display())) {
            let e = e.unwrap();
            let m = e.metadata().unwrap();
            if m.is_dir() {
                stack.push(e.path());
            } else {
                out.insert(e.path(), (m.len(), m.modified().unwrap()));
            }
        }
    }
    out
}

/// The coverage file with every `<kind> = <n>` minimum raised to 100000.
fn regex_replace_minimum(text: &str) -> String {
    let mut in_min = false;
    text.lines()
        .map(|l| {
            if l.trim_start().starts_with('[') {
                in_min = l.trim() == "[min_modelled]";
                return l.to_owned();
            }
            match l.split_once('=') {
                Some((k, _)) if in_min && !k.trim().is_empty() => format!("{} = 100000", k.trim()),
                _ => l.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
