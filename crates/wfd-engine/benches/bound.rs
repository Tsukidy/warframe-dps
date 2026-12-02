//! `Bound` and optimizer-kernel benchmark (engine.md §13: `Bound` ≤ 1.5 µs, `Steady` ≤ 1 µs through `Kernel::score`,
//! `WindowFast` ≤ 10 µs, EV TTK ≤ 2× `WindowExact`; CI within 2×; ruling 1 on T15a and T16): on the spec 00 §3.8
//! scenario (Braton Prime vs level-100 Steel Path Lancer, t_win 20, t_ttk_max 60), armor view, through the optimizer's
//! API: `Kernel::bound` of `dps_window` (the 8-interval envelope of `ev::bound`), `Kernel::score` at `Steady`
//! (`dps_burst`), at `WindowFast` and `WindowExact` (`dps_window`), and EV TTK (`ttk`, layered). Owner: T15c.

use std::path::Path;

use criterion::{Criterion, criterion_group, criterion_main};
use wfd_engine::ev::opt_kernel::{Fidelity, ObjectiveSpec, Workspace};
use wfd_engine::{Engine, EvalUnit, Metric};
use wfd_model::View;

fn bench_bound(c: &mut Criterion) {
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
    let x = cb.point();
    let objective = |metric: Metric, view: View| ObjectiveSpec {
        metric,
        view,
        units: smallvec::smallvec![(
            EvalUnit {
                attacks: smallvec::smallvec![cb.attacks[0]],
                combined: false,
            },
            1.0
        )],
        window: cs.window,
    };
    let mut ws = Workspace::new();
    let window = objective(Metric::DpsWindow, View::Armor);
    let k = e.kernel(&cs, &window);
    c.bench_function(
        "Kernel::bound (dps_window, 8-interval envelope, armor)",
        |b| b.iter(|| k.bound(&x, &mut ws)),
    );
    c.bench_function("Kernel::score WindowFast (dps_window, armor)", |b| {
        b.iter(|| k.score(&x, Fidelity::WindowFast, &mut ws))
    });
    c.bench_function("Kernel::score WindowExact (dps_window, armor)", |b| {
        b.iter(|| k.score(&x, Fidelity::WindowExact, &mut ws))
    });
    let burst = objective(Metric::DpsBurst, View::Armor);
    let kb = e.kernel(&cs, &burst);
    c.bench_function("Kernel::score Steady (dps_burst, armor)", |b| {
        b.iter(|| kb.score(&x, Fidelity::Steady, &mut ws))
    });
    let ttk = objective(Metric::Ttk, View::Layered);
    let kt = e.kernel(&cs, &ttk);
    c.bench_function("Kernel::score EV TTK (ttk, layered, WindowExact)", |b| {
        b.iter(|| kt.score(&x, Fidelity::WindowExact, &mut ws))
    });
}

criterion_group!(benches, bench_bound);
criterion_main!(benches);
