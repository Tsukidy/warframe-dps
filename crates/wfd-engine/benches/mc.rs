//! `bench_mc` (engine.md §13; work-breakdown.md T16 acceptance: ≥ 5 M events/s/core within 2×): the Monte Carlo event
//! loop on the 00 §3.8 Braton Prime scenario of the mini fixture, one thread, throughput in heap events per second.
//! `bench_mc_braton_one_view` is the acceptance configuration of engine.md §13 ("one objective attack, one view":
//! pass V on the health view); `bench_mc_braton_v_and_l` is the interactive one (pass V on the health and armor views
//! and pass L). Each iteration runs 16 runs through `mc::passes::run_one`.

use std::hint::black_box;
use std::path::Path;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use wfd_engine::Engine;
use wfd_engine::mc::passes::{Plan, Scratch, run_one};
use wfd_engine::mc::sim::Prepared;
use wfd_model::{CalcInput, View};

const RUNS: u32 = 16;

/// Heap events of `RUNS` runs of `plan`.
fn events(prep: &Prepared, plan: &Plan, scratch: &mut Scratch) -> u64 {
    (0..RUNS)
        .map(|r| {
            let o = run_one(prep, plan, 0, r, scratch).expect("run");
            [&o.main, &o.og, &o.l, &o.l0]
                .iter()
                .filter_map(|p| p.as_ref().map(|p| p.events))
                .sum::<u64>()
        })
        .sum()
}

fn bench_mc(c: &mut Criterion) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let gd =
        wfd_data::GameData::from_json_dir(&root.join("data/fixtures/mini")).expect("mini fixture");
    let text = std::fs::read_to_string(
        root.join("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json"),
    )
    .expect("scenario file");
    let inp: CalcInput = serde_json::from_str(&text).expect("a CalcInput");
    let (r, _) = gd.resolve(&inp).expect("resolves");
    let e = Engine::new(gd.bundle());
    let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
    let cb = e.compile_build(&cs, &r.build).expect("L2");
    let prep =
        Prepared::new(gd.bundle(), &cs, &cb, &[cb.attacks[0]], 1.0, false).expect("prepared");
    let mut scratch = Scratch::new();
    let mut g = c.benchmark_group("mc");
    for (name, views) in [
        ("bench_mc_braton_one_view", &[View::Health][..]),
        (
            "bench_mc_braton_v_and_l",
            &[View::Health, View::Armor, View::Layered][..],
        ),
    ] {
        let mut plan = Plan::new(&prep, views, false);
        if !views.contains(&View::Layered) {
            // The acceptance configuration of engine.md §13: one view, pass V only (Plan::new adds pass L, which
            // `Engine::mc` always runs).
            plan.layered = false;
            plan.layered_view = false;
        }
        let n = events(&prep, &plan, &mut scratch);
        eprintln!("{name}: {n} events per iteration of {RUNS} runs");
        g.throughput(Throughput::Elements(n));
        g.bench_function(name, |b| {
            b.iter(|| {
                for r in 0..RUNS {
                    black_box(run_one(&prep, &plan, 0, r, &mut scratch).expect("run"));
                }
            })
        });
    }
    g.finish();
}

criterion_group!(benches, bench_mc);
criterion_main!(benches);
