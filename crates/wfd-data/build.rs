//! Embeds the game data (pipeline.md §8.2; overview.md AD-11; ruling T02c-R5 of the contract review): reads the JSON
//! directory `WFD_DATA_DIR` (a relative path is taken from the workspace root, else from this crate), else
//! `data/generated/` when it exists, else `data/fixtures/mini/` with a `cargo:warning`; deserializes it into the
//! `wfd-model` types (the schema check), runs the reference validator and writes `OUT_DIR/bundle.bin` (zstd level 19),
//! which `GameData::embedded` includes. A broken data file fails the build, not the user. The loader, the validator and
//! the framing are the library's own modules, included here with `#[path]`.

#![allow(dead_code)]

#[path = "src/error.rs"]
mod error;
#[path = "src/framing.rs"]
mod framing;
#[path = "src/json_dir.rs"]
mod json_dir;
#[path = "src/validate.rs"]
mod validate;

use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/error.rs");
    println!("cargo:rerun-if-changed=src/framing.rs");
    println!("cargo:rerun-if-changed=src/json_dir.rs");
    println!("cargo:rerun-if-changed=src/validate.rs");
    println!("cargo:rerun-if-env-changed=WFD_DATA_DIR");

    let crate_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let root = crate_dir.join("../..");
    let dir = match std::env::var_os("WFD_DATA_DIR").filter(|d| !d.is_empty()) {
        Some(d) => {
            let p = PathBuf::from(d);
            if p.is_absolute() || !root.join(&p).is_dir() {
                p
            } else {
                root.join(p)
            }
        }
        None => {
            let generated = root.join("data/generated");
            if generated.is_dir() {
                generated
            } else {
                println!(
                    "cargo:warning=wfd-data: data/generated/ does not exist; embedding the mini fixture \
                     data/fixtures/mini/ (set WFD_DATA_DIR or run `wfd-datagen fetch --from-lock && wfd-datagen \
                     build --offline`; xtask dist refuses a fixture bundle)"
                );
                // Watch `data/` so that creating `data/generated/` rebuilds the embedded bundle.
                println!("cargo:rerun-if-changed={}", root.join("data").display());
                root.join("data/fixtures/mini")
            }
        }
    };
    println!("cargo:rerun-if-changed={}", dir.display());

    let bundle = load(&dir).unwrap_or_else(|e| panic!("wfd-data: {}: {e}", dir.display()));
    let bytes = framing::write_file(&bundle, |raw| {
        zstd::bulk::compress(raw, 19).expect("zstd compression of the embedded bundle")
    });
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("set by cargo")).join("bundle.bin");
    std::fs::write(&out, bytes).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    println!(
        "cargo:rustc-env=WFD_EMBEDDED_DATA_VERSION={}",
        bundle.manifest.data_version
    );
}

fn load(dir: &Path) -> Result<wfd_model::Bundle, error::DataError> {
    let bundle = json_dir::load_json_dir(dir)?;
    validate::validate(&bundle)?;
    Ok(bundle)
}
