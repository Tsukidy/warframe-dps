//! The public link and code API through `GameData` (work-breakdown.md T10 acceptance), on the mini fixture bundle.
//! The mapping itself is tested in the crate on a bundle loaded by the test loader (`src/inspiration/tests.rs`); these
//! tests run the same checks through `GameData::from_json_dir`, `resolve` and `to_doc`, which T04 implements, and are
//! ignored until then.

use std::path::Path;
use wfd_buildcode::{CodeSource, decode, encode, export_inspiration, import_inspiration};
use wfd_data::GameData;
use wfd_model::CalcInput;

fn mini() -> GameData {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/mini");
    GameData::from_json_dir(&dir).expect("mini fixture bundle")
}

fn furis_url() -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/codes/inspiration/user-example-furis.url");
    std::fs::read_to_string(p).unwrap().trim().to_owned()
}

/// `research/test-cases/user-example-furis.json` imports with zero unmapped entries, resolves, and export → import
/// gives the document back.
#[test]
#[ignore = "T04: GameData::from_json_dir, resolve"]
fn furis_link_imports_resolves_and_exports() {
    let gd = mini();
    let (doc, src, report) = import_inspiration(&furis_url(), &gd).unwrap();
    assert_eq!(src, CodeSource::InspirationLz);
    assert!(report.unmapped.is_empty(), "{:?}", report.unmapped);
    let (resolved, warnings) = gd.resolve(&doc).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(gd.to_doc(&resolved.build, &resolved.scenario), doc);
    let url = export_inspiration(&doc, &gd).unwrap();
    let (again, _, _) = import_inspiration(&url, &gd).unwrap();
    assert_eq!(again, doc);
}

/// The decode route of server-api.md §7: a code whose keys are session-local (another machine's numbering, carried by
/// uniqueName in `x`) decodes, resolves by uniqueName on the mini bundle, and its `to_doc` form encodes to a code that
/// decodes to the same document (AD-18; contract review API-21).
#[test]
#[ignore = "T04: GameData::from_json_dir, resolve, to_doc"]
fn local_key_codes_resolve_on_another_numbering() {
    let gd = mini();
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/fixtures/scenarios/real/braton_prime_lancer_l100_sp.json");
    let input: CalcInput = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    assert!(!input.x.is_empty());
    let (decoded, _) = decode(&encode(&input)).unwrap();
    assert_eq!(decoded, input);
    let (resolved, _) = gd.resolve(&decoded).unwrap_or_else(|e| panic!("{e:?}"));
    let doc = gd.to_doc(&resolved.build, &resolved.scenario);
    assert!(
        doc.x.is_empty(),
        "the mini bundle knows these uniqueNames under global keys"
    );
    let (again, _) = decode(&encode(&doc)).unwrap();
    assert_eq!(again, doc);
}
