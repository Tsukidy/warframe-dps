//! `WindowExact` benchmark (engine.md §13: ≤ 0.2 µs per event, informational since ruling 1 on T15a and T16; T15b
//! records the baseline): the window walk of 08 E-8.12 on the spec 00 §3.8 scenario (Braton Prime vs level-100 Steel
//! Path Lancer, t_win 20: 225 shots and their Slash ticks), armor view, through `ev::window_exact::window_exact` on a
//! prepared unit, and `Engine::ev` with the armor and health views (the walks, the steady metrics, the hit metrics).
//! Created by T15b for its acceptance line (`cargo bench -p wfd-engine --bench window -- --quick`); the file is T15c's
//! to extend (work-breakdown.md T15c Owns; CONTRACTS.md "T15b"). T15c adds `WindowFast` (`ev::window_fast`) on the same
//! unit, with its relative error against `WindowExact`.

use std::path::Path;

use criterion::{Criterion, criterion_group, criterion_main};
use wfd_engine::Engine;
use wfd_engine::ev::EvRequest;
use wfd_engine::ev::group::UnitPrep;
use wfd_engine::ev::opt_kernel::{Fidelity, Workspace};
use wfd_engine::ev::window_exact::{WindowReq, window_exact};
use wfd_model::View;

fn bench_window(c: &mut Criterion) {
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
    let unit = UnitPrep::new(e, &cs, &cb, &[cb.attacks[0]]).expect("unit");
    let n_events = unit.events(wfd_engine::schedule::grid(cs.window)).len();
    let mut ws = Workspace::new();
    let req = WindowReq {
        view: View::Armor,
        t_win: cs.window,
        bin_s: 1.0,
        keep: false,
    };
    c.bench_function(
        &format!("window_exact (armor view, {n_events} events and their ticks)"),
        |b| b.iter(|| window_exact(&unit, &req, &mut ws)),
    );
    // T15c: `WindowFast` (engine.md §7.2, §13: ≤ 10 µs), the node plan of `ev::window_fast` on the same unit.
    let fast = wfd_engine::ev::window_fast::window_fast(&unit, &req, &mut ws);
    let exact = window_exact(&unit, &req, &mut ws);
    eprintln!(
        "WindowFast: dps_window {} vs WindowExact {} (relative error {:.2e})",
        fast.dps_window,
        exact.dps_window,
        (fast.dps_window - exact.dps_window).abs() / exact.dps_window
    );
    c.bench_function(
        &format!("window_fast (armor view, {n_events} events, node plan)"),
        |b| b.iter(|| wfd_engine::ev::window_fast::window_fast(&unit, &req, &mut ws)),
    );
    let views = [View::Armor, View::Health];
    let ev_req = EvRequest {
        build: &cb,
        fidelity: Fidelity::WindowExact,
        views: &views,
        series_bin_s: 1.0,
        breakdown: true,
    };
    let eu = wfd_engine::EvalUnit {
        attacks: smallvec::smallvec![cb.attacks[0]],
        combined: false,
    };
    c.bench_function("Engine::ev (armor and health views)", |b| {
        b.iter(|| e.ev(&cs, &eu, &ev_req, &mut ws))
    });
}

criterion_group!(benches, bench_window);
criterion_main!(benches);
