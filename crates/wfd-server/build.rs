//! Build script of `wfd-server` (server-api.md §10; overview.md AD-13). Owner: T11.
//!
//! 1. The frontend: copies `frontend/dist/` into `$OUT_DIR/web/` when `frontend/dist/index.html` exists, and otherwise
//!    writes a one-page placeholder `index.html` there that says how to build the frontend. `src/web.rs` embeds the
//!    directory with `include_dir!("$OUT_DIR/web")`, so `cargo build` and `cargo test` never need Node and never write
//!    into the source tree.
//! 2. With feature `refresh`: the in-app pipeline's inputs (pipeline.md §9.2) into `$OUT_DIR/refresh/`: `curated/`
//!    (a copy of `data/curated/`), `spec/` (a copy of `data/generated/spec/`, an empty directory while it is missing)
//!    and `spec_tables.toml` (a copy of `data/spec_tables.toml`, or a placeholder list without tables while it is
//!    missing, so a refresh then fails with `DatagenError::Config` naming it; rulings T02c-R6 and NEW-CR-1). The build
//!    never fails for their absence.
//!
//! Change detection: each input is watched with `cargo:rerun-if-changed`. Cargo reruns a build script on every build
//! while a watched path does not exist (and the crate is then recompiled every time), so a missing input is watched
//! through its nearest existing ancestor directory instead: creating it changes that directory and reruns the script.
//! Cargo scans a watched directory recursively, and no narrower path sees the input appear, so while an input is
//! missing (CONTRACTS.md, T11 "Embedding"):
//! - `frontend/dist` missing: `frontend/` is watched, `node_modules/` included (stat'ed on every build), and any write
//!   under it (`npm ci`, Vite's dependency cache, Playwright's `test-results/`) reruns this script and recompiles
//!   `wfd-server` once on the next build;
//! - `data/generated/spec` or `data/spec_tables.toml` missing (feature `refresh`): `data/` is watched, so an edit
//!   anywhere under `data/` (fixtures, curated data, validation files) recompiles `wfd-server` once (once T04's
//!   `wfd-data/build.rs` embeds the fixture bundle while `data/generated/` is missing, a fixture edit recompiles this
//!   crate through `wfd-data` anyway).
//!
//! Each consequence ends when its input exists (T12/T39 build `frontend/dist`; T18 writes the spec inputs).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The placeholder page of a binary built without `frontend/dist` (server-api.md §10). `cargo xtask dist-smoke` (T39)
/// recognises it by the marker comment.
const PLACEHOLDER: &str = r#"<!doctype html>
<!-- warframe-dps:placeholder -->
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>warframe-dps</title>
<style>
  :root { color-scheme: light dark; }
  body { font: 16px/1.5 system-ui, sans-serif; max-width: 40rem; margin: 3rem auto; padding: 0 1rem; }
  code, pre { font-family: ui-monospace, monospace; }
  pre { padding: 0.75rem; border-radius: 0.375rem; background: rgba(127, 127, 127, 0.15); overflow-x: auto; }
</style>
</head>
<body>
<h1>warframe-dps</h1>
<p>This binary was built without the frontend: <code>frontend/dist</code> did not exist when it was compiled.
The JSON API under <code>/api/</code> works; the user interface needs a frontend build.</p>
<p>Build the frontend, then rebuild the server:</p>
<pre>npm --prefix frontend ci
npm --prefix frontend run build
cargo build --release -p wfd-server</pre>
</body>
</html>
"#;

/// The placeholder of `data/spec_tables.toml`: a list without tables (`SpecTablesConfig` parses it), which makes
/// `ingest_spec_tables` fail with `DatagenError::Config` naming `data/spec_tables.toml` (NEW-CR-1).
const SPEC_TABLES_PLACEHOLDER: &str = "# Placeholder written by wfd-server/build.rs: data/spec_tables.toml did not exist when this binary was built\n\
# (T18 writes it). A refresh with this list fails with DatagenError::Config naming data/spec_tables.toml.\n\
table = []\n";

fn main() -> io::Result<()> {
    let manifest =
        PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../..");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    println!("cargo:rerun-if-changed=build.rs");

    // 1. Frontend.
    let dist = root.join("frontend/dist");
    let web = out.join("web");
    reset_dir(&web)?;
    watch(&dist);
    if dist.join("index.html").is_file() {
        copy_tree(&dist, &web)?;
    } else {
        fs::write(web.join("index.html"), PLACEHOLDER)?;
    }

    // 2. Refresh inputs (feature `refresh`).
    if std::env::var_os("CARGO_FEATURE_REFRESH").is_some() {
        let refresh = out.join("refresh");
        reset_dir(&refresh)?;
        let curated = root.join("data/curated");
        let spec = root.join("data/generated/spec");
        let spec_tables = root.join("data/spec_tables.toml");
        for input in [&curated, &spec, &spec_tables] {
            watch(input);
        }
        fs::create_dir_all(refresh.join("curated"))?;
        if curated.is_dir() {
            copy_tree(&curated, &refresh.join("curated"))?;
        } else {
            println!(
                "cargo:warning=data/curated/ is missing: the embedded refresh inputs have no curated data"
            );
        }
        fs::create_dir_all(refresh.join("spec"))?;
        if spec.is_dir() {
            copy_tree(&spec, &refresh.join("spec"))?;
        }
        if spec_tables.is_file() {
            fs::copy(&spec_tables, refresh.join("spec_tables.toml"))?;
        } else {
            fs::write(refresh.join("spec_tables.toml"), SPEC_TABLES_PLACEHOLDER)?;
        }
    }
    Ok(())
}

/// Emits `cargo:rerun-if-changed` for `path`, or for its nearest existing ancestor while it does not exist (module
/// doc).
fn watch(path: &Path) {
    let mut p = path;
    while !p.exists() {
        match p.parent() {
            Some(parent) => p = parent,
            None => return,
        }
    }
    println!("cargo:rerun-if-changed={}", p.display());
}

/// Removes and recreates a directory, so files of an earlier build do not survive.
fn reset_dir(dir: &Path) -> io::Result<()> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir_all(dir)
}

/// Copies a directory tree (files and sub-directories; symbolic links are followed).
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let mut entries: Vec<_> = fs::read_dir(from)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let src = entry.path();
        let dst = to.join(entry.file_name());
        if src.is_dir() {
            copy_tree(&src, &dst)?;
        } else {
            fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}
