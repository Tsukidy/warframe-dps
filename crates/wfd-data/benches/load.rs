//! `bench_load` (pipeline.md §8.2; testing.md §4 "Bundle"): decoding the embedded bundle and building its indexes,
//! target < 100 ms on one core. The bundle size is printed so a run states what it measured (the mini fixture until
//! `data/generated/` exists).

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use wfd_data::{GameData, encode_bundle};

fn bench_load(c: &mut Criterion) {
    let gd = GameData::embedded().expect("the embedded bundle loads");
    let bytes = encode_bundle(gd.bundle());
    eprintln!(
        "bench_load: bundle {} ({} bytes encoded; {} weapons, {} items, {} enemies, {} frames)",
        gd.bundle().manifest.data_version,
        bytes.len(),
        gd.bundle().weapons.len(),
        gd.bundle().items.len(),
        gd.bundle().enemies.len(),
        gd.bundle().frames.len(),
    );
    c.bench_function("bench_load", |b| {
        b.iter(|| GameData::from_bytes(black_box(&bytes)).expect("decodes"))
    });
}

criterion_group!(benches, bench_load);
criterion_main!(benches);
