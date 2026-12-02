//! `Steady` fidelity benchmark (engine.md §13: ≤ 1 µs per build, CI within 2×): 08 E-8.13/E-8.14 on the spec 00 §3.8
//! scenario (Braton Prime vs level-100 Steel Path Lancer, armor view): the steady fixed point, `dps_burst` and
//! `dps_sustained` of `ev::steady::steady_ranged`, and one proc event of the kernel (`ev::kernel::event`). Created by
//! T15a for its acceptance line (`cargo bench -p wfd-engine --bench steady -- --quick`); the file is T15c's to extend
//! (work-breakdown.md T15c Owns; CONTRACTS.md "T15a").

use std::path::Path;

use criterion::{Criterion, criterion_group, criterion_main};
use wfd_engine::ev::kernel::{EvState, event};
use wfd_engine::ev::opt_kernel::Workspace;
use wfd_engine::ev::steady::steady_ranged;
use wfd_engine::{Engine, EvalCtx, StageCtx};
use wfd_model::View;

fn bench_steady(c: &mut Criterion) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let gd =
        wfd_data::GameData::from_json_dir(&root.join("data/fixtures/mini")).expect("mini fixture");
    let text = std::fs::read_to_string(
        root.join("data/fixtures/scenarios/braton_prime_lancer_l100_sp.json"),
    )
    .expect("scenario");
    let inp: wfd_model::CalcInput = serde_json::from_str(&text).expect("CalcInput");
    let (r, _) = gd.resolve(&inp).expect("resolves");
    let e = Engine::new(gd.bundle());
    let cs = e.compile_scenario(&r.build, &r.scenario, None).expect("L0");
    let cb = e.compile_build(&cs, &r.build).expect("L2");
    let ra = e.resolve(&cs, &cb, cb.attacks[0]);
    let mechs = wfd_engine::mechanics::instances(gd.bundle(), &cs, &cb.mechanics[0], &ra);
    let cx = EvalCtx {
        stage: StageCtx::new(&gd.bundle().rules, cs.profile),
        cs: &cs,
        coeffs: &cb.coeffs[0],
        conditions: &cb.conditions,
    };
    let mut ws = Workspace::new();
    c.bench_function("steady_ranged (burst + sustained, armor view)", |b| {
        b.iter(|| steady_ranged(&cx, &ra, &mechs, View::Armor, &mut ws))
    });
    let shot = e.schedule(&cs, &ra, 1.0).shots[0];
    let st = EvState::fresh(&ra, View::Armor);
    c.bench_function("kernel event (one shot, fresh state, armor view)", |b| {
        b.iter(|| event(&cx, &mechs, &ra, &shot, &st, View::Armor))
    });
}

criterion_group!(benches, bench_steady);
criterion_main!(benches);
