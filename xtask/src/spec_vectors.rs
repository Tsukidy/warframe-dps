//! `cargo xtask spec-vectors [--check]` (work-breakdown.md T09; engine.md §14 step 1).
//!
//! Topic documents may embed a vector's machine form as a fenced ```` ```testvector ```` block (TOML in the twin
//! format of `crates/wfd-engine/tests/spec_vectors/twin.rs`). This command copies the blocks of
//! `docs/mechanics/nn-*.md`, in document order, into the generated region at the end of the twin file
//! `crates/wfd-engine/tests/spec_vectors/nn.toml`, between the markers [`BEGIN`] and [`END`]; a document without blocks
//! has no region. Hand-transcribed twins live outside the region (above it, or below its [`END`] marker) and are never
//! touched; a twin with only one of the two markers is reported, not rewritten.
//!
//! It also checks what can be checked without parsing TOML: every `TV-nn-mm` the document defines (a bold heading
//! `**TV-nn-mm …` or a table row `| TV-nn-mm |` in its "Test vectors" section; `TV-00-01` for the 00 §3.8 worked
//! example) has exactly one `[vector."TV-nn-mm"]` table in the twin and the twin names no other, and it prints the
//! pending cases per task (`pending = "Txx"` lines). The transcription check proper (expected numbers against the
//! Markdown) is `cargo test -p wfd-engine --test spec_conformance`.
//!
//! Without `--check` the twin files are rewritten where their region differs (trailing blank lines do not count);
//! with `--check` nothing is written and a stale region or an id mismatch is an error.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use regex::Regex;

/// The twin directory, relative to the workspace root.
pub const TWIN_DIR: &str = "crates/wfd-engine/tests/spec_vectors";
/// First line of the generated region.
pub const BEGIN: &str =
    "# ---- BEGIN testvector blocks of the document (cargo xtask spec-vectors; do not edit) ----";
/// Last line of the generated region.
pub const END: &str = "# ---- END testvector blocks ----";
/// Documents with a twin file.
pub const DOCS: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

#[derive(clap::Parser, Debug)]
#[command(
    name = "cargo xtask spec-vectors",
    about = "Extract the spec's testvector blocks into the twin files and check the twin ids (T09)"
)]
struct Args {
    /// Do not write; fail when a twin's generated region is stale or its ids differ from the document's.
    #[arg(long)]
    check: bool,
    /// Workspace root to read (default: this workspace). Tests use a copy.
    #[arg(long)]
    root: Option<PathBuf>,
}

/// Entry point (`cargo xtask spec-vectors`).
pub fn run(args: &[String]) -> Result<()> {
    let args: Args = crate::parse_args("spec-vectors", args);
    let root = args.root.unwrap_or_else(crate::workspace_root);
    let outcome = sync(&root, args.check)?;
    println!("{}", outcome.summary);
    if outcome.problems.is_empty() {
        return Ok(());
    }
    for p in &outcome.problems {
        eprintln!("{p}");
    }
    bail!(
        "{} problem(s) in the spec-vector twins",
        outcome.problems.len()
    )
}

/// What a run found.
#[derive(Debug, Default)]
pub struct Outcome {
    /// One-paragraph report (ids per document, pending per task, files written).
    pub summary: String,
    /// Id mismatches and stale regions.
    pub problems: Vec<String>,
}

/// The document `docs/mechanics/nn-*.md`.
pub fn doc_path(root: &Path, nn: u8) -> Result<PathBuf> {
    let dir = root.join(crate::spec_sync::MECHANICS_DIR);
    let prefix = format!("{nn:02}-");
    let mut hits: Vec<PathBuf> = std::fs::read_dir(&dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".md"))
        })
        .collect();
    if hits.len() != 1 {
        bail!(
            "expected one {}/{prefix}*.md, found {hits:?}",
            dir.display()
        );
    }
    Ok(hits.pop().unwrap())
}

/// The ids document `nn` defines (in order): bold headings and table rows of its "Test vectors" section.
pub fn doc_ids(nn: u8, text: &str) -> Vec<String> {
    if nn == 0 {
        return if text.lines().any(|l| l.starts_with("### 3.8 ")) {
            vec!["TV-00-01".to_owned()]
        } else {
            Vec::new()
        };
    }
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines
        .iter()
        .position(|l| l.starts_with("## ") && l.to_lowercase().contains("test vectors"))
    else {
        return Vec::new();
    };
    let end = (start + 1..lines.len())
        .find(|&i| lines[i].starts_with("## "))
        .unwrap_or(lines.len());
    let re = Regex::new(&format!(r"^(?:\*\*|\| )(TV-{nn:02}-\d\d)(?:\D|$)")).unwrap();
    let row = Regex::new(&format!(r"^\| TV-{nn:02}-\d\d \|")).unwrap();
    lines[start..end]
        .iter()
        .filter(|l| l.starts_with("**") || row.is_match(l))
        .filter_map(|l| re.captures(l).map(|c| c[1].to_owned()))
        .collect()
}

/// The fenced ```` ```testvector ```` blocks of a document, in order (their bodies).
pub fn testvector_blocks(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur: Option<Vec<&str>> = None;
    for l in text.lines() {
        match &mut cur {
            None if l.trim_start().starts_with("```testvector") => cur = Some(Vec::new()),
            None => {}
            Some(body) if l.trim_start().starts_with("```") => {
                out.push(body.join("\n"));
                cur = None;
            }
            Some(body) => body.push(l),
        }
    }
    out
}

/// The twin text with its generated region replaced by `blocks` (none: the region is removed). Text after the region
/// ([`END`]) is hand-written and kept after it; a [`BEGIN`] without a following [`END`], or an [`END`] without a
/// [`BEGIN`], is an error, because the extent of the generated text is then unknown.
pub fn with_region(twin: &str, blocks: &[String]) -> Result<String> {
    let (head, tail) = match twin.find(BEGIN) {
        Some(i) => {
            let after = &twin[i + BEGIN.len()..];
            let Some(j) = after.find(END) else {
                bail!("the twin has the BEGIN marker of the generated region but no END marker");
            };
            (twin[..i].trim_end(), after[j + END.len()..].trim())
        }
        None if twin.contains(END) => {
            bail!("the twin has the END marker of the generated region but no BEGIN marker")
        }
        None => (twin.trim_end(), ""),
    };
    let mut out = head.to_owned();
    out.push('\n');
    if !blocks.is_empty() {
        out.push('\n');
        out.push_str(BEGIN);
        out.push('\n');
        for b in blocks {
            out.push_str(b.trim_end());
            out.push_str("\n\n");
        }
        out.push_str(END);
        out.push('\n');
    }
    if !tail.is_empty() {
        out.push('\n');
        out.push_str(tail);
        out.push('\n');
    }
    Ok(out)
}

/// The twin needs no rewrite: equal up to trailing whitespace (a twin that ends in blank lines is not stale).
pub fn is_current(twin: &str, want: &str) -> bool {
    twin.trim_end() == want.trim_end()
}

/// The `[vector."…"]` ids of a twin text and the `pending = "…"` values.
pub fn twin_ids(text: &str) -> (Vec<String>, Vec<String>) {
    let id = Regex::new(r#"(?m)^\[vector\."(TV-\d\d-\d\d)"\]\s*$"#).unwrap();
    let pending = Regex::new(r#"(?m)^pending = "([^"]+)"\s*$"#).unwrap();
    (
        id.captures_iter(text).map(|c| c[1].to_owned()).collect(),
        pending
            .captures_iter(text)
            .map(|c| c[1].to_owned())
            .collect(),
    )
}

/// Extracts the blocks into the twins (unless `check`) and checks the ids.
pub fn sync(root: &Path, check: bool) -> Result<Outcome> {
    let mut problems = Vec::new();
    let mut written = Vec::new();
    let mut counts = Vec::new();
    let mut pending: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for nn in DOCS {
        let dp = doc_path(root, nn)?;
        let doc = std::fs::read_to_string(&dp).with_context(|| dp.display().to_string())?;
        let tp = root.join(TWIN_DIR).join(format!("{nn:02}.toml"));
        let Ok(twin) = std::fs::read_to_string(&tp) else {
            problems.push(format!("{}: missing twin file", tp.display()));
            continue;
        };
        let blocks = testvector_blocks(&doc);
        let want = match with_region(&twin, &blocks) {
            Ok(w) => w,
            Err(e) => {
                problems.push(format!("{}: {e}", tp.display()));
                continue;
            }
        };
        if !is_current(&twin, &want) {
            if check {
                problems.push(format!(
                    "{}: the generated region differs from the testvector blocks of {} (run `cargo xtask spec-vectors`)",
                    tp.display(),
                    dp.display()
                ));
            } else {
                std::fs::write(&tp, &want).with_context(|| tp.display().to_string())?;
                written.push(format!("{nn:02}.toml"));
            }
        }
        let text = if check { twin } else { want };
        let ids = doc_ids(nn, &doc);
        let (tids, pend) = twin_ids(&text);
        let mut seen = BTreeSet::new();
        for t in &tids {
            if !seen.insert(t.clone()) {
                problems.push(format!("{}: {t} has two vector tables", tp.display()));
            }
        }
        let doc_set: BTreeSet<_> = ids.iter().cloned().collect();
        for id in doc_set.difference(&seen) {
            problems.push(format!(
                "{id}: defined in {}, no twin in {}",
                dp.display(),
                tp.display()
            ));
        }
        for id in seen.difference(&doc_set) {
            problems.push(format!(
                "{id}: in {}, not a vector of {}",
                tp.display(),
                dp.display()
            ));
        }
        for p in pend {
            *pending.entry(p).or_default() += 1;
        }
        if nn > 0 {
            total += ids.len();
        }
        counts.push(format!("{nn:02}: {}", ids.len()));
    }
    let mut summary = format!(
        "spec-vectors: {total} TV ids in 01-09 plus TV-00-01 ({}); pending lines per task: {}",
        counts.join(", "),
        pending
            .iter()
            .map(|(t, n)| format!("{t} {n}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    if !written.is_empty() {
        summary.push_str(&format!("; wrote {}", written.join(", ")));
    }
    Ok(Outcome { summary, problems })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_come_from_headings_and_rows_of_the_vector_section() {
        let doc = "# 02\n\nTV-02-99 is named here but not defined.\n\n## 9. Test vectors\n\n\
                   **TV-02-01 Crit (E-2.5)**\n\n| a | b |\n|---|---|\n| TV-02-07 is a cell | x |\n\n\
                   **TV-02-02: tiers.** text TV-02-03\n\n## 10. Review notes\n\n**TV-02-04 later**\n";
        assert_eq!(doc_ids(2, doc), vec!["TV-02-01", "TV-02-02"]);
        let doc1 =
            "## 8. Test vectors\n\n| ID | In |\n|---|---|\n| TV-01-01 | x |\n| TV-01-02 | y |\n";
        assert_eq!(doc_ids(1, doc1), vec!["TV-01-01", "TV-01-02"]);
        assert_eq!(doc_ids(0, "### 3.8 Worked example\n"), vec!["TV-00-01"]);
    }

    #[test]
    fn blocks_are_copied_into_one_region_and_removed_when_gone() {
        let doc = "text\n```testvector\n[vector.\"TV-05-99\"]\nsource = \"05 §24\"\n```\nmore\n```toml\nx = 1\n```\n";
        let blocks = testvector_blocks(doc);
        assert_eq!(
            blocks,
            vec!["[vector.\"TV-05-99\"]\nsource = \"05 §24\"".to_owned()]
        );
        let twin = "# header\n\n[vector.\"TV-05-01\"]\nsource = \"05 §24\"\n";
        let once = with_region(twin, &blocks).unwrap();
        assert!(once.contains(BEGIN) && once.contains(END) && once.contains("TV-05-99"));
        assert_eq!(with_region(&once, &blocks).unwrap(), once, "idempotent");
        assert_eq!(
            with_region(&once, &[]).unwrap(),
            twin,
            "no blocks, no region"
        );
        let (ids, _) = twin_ids(&once);
        assert_eq!(ids, vec!["TV-05-01", "TV-05-99"]);
    }

    #[test]
    fn hand_written_text_after_the_region_is_kept() {
        let blocks = vec!["[vector.\"TV-05-99\"]\nsource = \"05 §24\"".to_owned()];
        let twin = format!(
            "[vector.\"TV-05-01\"]\n\n{BEGIN}\n[vector.\"TV-05-98\"]\n\n{END}\n\n[vector.\"TV-05-02\"]\nsource = \"05 §24\"\n"
        );
        let out = with_region(&twin, &blocks).unwrap();
        assert!(out.contains("TV-05-99") && !out.contains("TV-05-98"));
        assert!(
            out.ends_with("[vector.\"TV-05-02\"]\nsource = \"05 §24\"\n"),
            "{out}"
        );
        assert_eq!(
            with_region(&out, &blocks).unwrap(),
            out,
            "idempotent with a tail"
        );
        let removed = with_region(&out, &[]).unwrap();
        assert!(
            removed.contains("TV-05-01")
                && removed.contains("TV-05-02")
                && !removed.contains(BEGIN)
        );
        assert!(
            with_region(&format!("x\n{BEGIN}\ny\n"), &blocks).is_err(),
            "BEGIN without END"
        );
        assert!(
            with_region(&format!("x\n{END}\n"), &blocks).is_err(),
            "END without BEGIN"
        );
    }

    #[test]
    fn trailing_blank_lines_are_not_a_stale_region() {
        let twin = "[vector.\"TV-05-01\"]\nsource = \"05 §24\"\n\n\n";
        let want = with_region(twin, &[]).unwrap();
        assert!(is_current(twin, &want));
        assert!(!is_current("[vector.\"TV-05-02\"]\n", &want));
    }

    #[test]
    fn the_workspace_twins_are_in_sync() {
        let o = sync(&crate::workspace_root(), true).unwrap();
        assert!(o.problems.is_empty(), "{:#?}", o.problems);
        assert!(o.summary.contains("plus TV-00-01"));
    }
}
