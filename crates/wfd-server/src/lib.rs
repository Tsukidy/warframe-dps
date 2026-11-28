//! `wfd-server`: the `warframe-dps` binary's library (docs/architecture/server-api.md). One process serves the JSON
//! API and the built frontend on localhost, runs optimizer and data-refresh jobs, and opens the browser (CLAUDE.md,
//! AD-14).
//!
//! T11 (work-breakdown.md T11): the CLI ([`cli`], server-api.md §1.1), the startup sequence of §1.2 ([`serve`]:
//! [`config`], [`logging`], [`bundles`], [`state`], [`startup`]), [`AppState`] with the pools of AD-15, the job registry
//! ([`jobs`]) and SSE plumbing ([`sse`]), [`cancel::CancelOnDrop`], the embedded frontend ([`web`]), the embedded
//! refresh inputs (`refresh_inputs`, feature `refresh`), the middleware of §12.3 ([`security`]) and the routes backed
//! by `wfd-data` (meta, catalogue, details, schema, candidates, data status, images). The calculation, optimizer,
//! build-code and data-refresh routes answer 501 `api.not_implemented` until T34 wires them ([`routes::ROUTES`]).
//! Ownership (work-breakdown.md §8): T11 owns the crate except the route modules `calc`, `timeline`, `explain`,
//! `build`, `optimize`, `data` and `img`, which T34 owns (T11 wrote the data-status and image handlers; T02d-2).

#![warn(missing_docs)]

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Context;

pub mod bundles;
pub mod cancel;
pub mod cli;
pub mod config;
pub mod error;
pub mod extract;
pub mod jobs;
pub mod logging;
#[cfg(feature = "refresh")]
pub mod refresh_inputs;
pub mod routes;
pub mod security;
pub mod sse;
pub mod startup;
pub mod state;
pub mod time;
pub mod web;

pub use config::Config;
pub use state::AppState;

/// The application router: every route of server-api.md §3 (501 until wired) and the fallbacks (`GET /*` the embedded
/// frontend; unknown `/api` paths and method mismatches 404 `api.not_found`, [`web`]), inside the middleware of
/// [`security`] (trace, panic → 500, Host/Origin, 1 MB body limit). `method_not_allowed_fallback` applies to the
/// routes registered before it, so every route is added in [`routes::api`].
pub fn router(state: Arc<AppState>) -> axum::Router {
    let host = state.host.clone();
    let app = routes::api()
        .fallback(web::fallback)
        .method_not_allowed_fallback(web::method_not_allowed)
        .with_state(state);
    security::secure(app, host)
}

/// Runs the server (server-api.md §1.2): configuration is the caller's ([`cli`]); logging, data loading (newest user
/// bundle, else embedded; `--bundle` forces one), [`AppState`], binding with port fallback and single-instance
/// detection ([`startup::bind`]; another instance → open the browser on it and return), the banner line, the browser,
/// and serving until Ctrl-C (graceful shutdown: running jobs are cancelled, open responses get [`SHUTDOWN_GRACE`] or
/// until a second Ctrl-C, the log file is flushed).
pub async fn serve(cfg: Config) -> anyhow::Result<()> {
    let data_dir = cfg.data_dir();
    let _log = logging::init(&cfg, &data_dir);
    let load_cfg = cfg.clone();
    let (data, bundle) = tokio::task::spawn_blocking(move || bundles::load_startup(&load_cfg))
        .await
        .context("loading data")??;
    tracing::info!(
        bundle = %bundle.id,
        data_version = %data.bundle().manifest.data_version,
        "data loaded"
    );
    let state = Arc::new(AppState::new(cfg.clone(), data, bundle)?);

    let listeners = match startup::bind(cfg.port, cfg.listen)
        .await
        .with_context(|| format!("binding port {}", cfg.port))?
    {
        startup::Bound::OtherInstance(url) => {
            println!("warframe-dps is already running — {url}");
            if cfg.open_browser {
                startup::open_browser(url).await;
            }
            return Ok(());
        }
        startup::Bound::Listening(listeners) => listeners,
    };
    let bound = listeners[0]
        .local_addr()
        .context("reading the bound address")?;
    state.host.set_port(bound.port());
    let addr = startup::browse_addr(bound);
    if let Some(warning) = listen_warning(cfg.listen) {
        eprintln!("{warning}");
    }
    println!(
        "{}",
        banner(addr, Some(&state.snapshot().bundle().manifest.data_version))
    );
    if cfg.open_browser {
        tokio::spawn(startup::open_browser(startup::url(addr)));
    }

    let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);
    let app = router(state.clone());
    let mut servers = tokio::task::JoinSet::new();
    for listener in listeners {
        let mut stop = stop_rx.clone();
        let app = app.clone();
        servers.spawn(async move {
            axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    let _ = stop.wait_for(|s| *s).await;
                })
                .await
        });
    }
    let shutdown_state = state.clone();
    let (forced_tx, forced_rx) = tokio::sync::oneshot::channel::<&'static str>();
    tokio::spawn(async move {
        shutdown_signal().await;
        tracing::info!("shutting down");
        shutdown_state.jobs.cancel_all();
        let _ = stop_tx.send(true);
        // Graceful shutdown waits for open responses (an SSE stream, a long calculation); a second Ctrl-C or
        // SHUTDOWN_GRACE ends it.
        let reason = tokio::select! {
            _ = shutdown_signal() => "second Ctrl-C",
            _ = tokio::time::sleep(SHUTDOWN_GRACE) => "grace period over",
        };
        let _ = forced_tx.send(reason);
    });
    let drain = async {
        while let Some(res) = servers.join_next().await {
            res.context("server task")?.context("serving")?;
        }
        anyhow::Ok(())
    };
    tokio::select! {
        res = drain => res,
        Ok(reason) = forced_rx => {
            tracing::warn!(reason, "open connections dropped at shutdown");
            Ok(())
        }
    }
}

/// How long the graceful shutdown of server-api.md §1.2 step 7 waits for open responses before it drops them.
pub const SHUTDOWN_GRACE: std::time::Duration = std::time::Duration::from_secs(5);

/// The startup line of server-api.md §1.2 step 5: `warframe-dps <version> — http://127.0.0.1:<port>/ (data
/// <data_version>)`; without data the parenthesis says `no data loaded`.
pub fn banner(addr: SocketAddr, data_version: Option<&str>) -> String {
    let data = match data_version {
        Some(v) => format!("data {v}"),
        None => "no data loaded".to_owned(),
    };
    format!(
        "warframe-dps {} — http://{addr}/ ({data})",
        env!("CARGO_PKG_VERSION")
    )
}

/// The warning of server-api.md §1.2 step 4 for `--listen ADDR` (LAN use is opt-in): printed to stderr when the
/// address is not a loopback address; `None` for loopback or without `--listen`.
pub fn listen_warning(listen: Option<std::net::IpAddr>) -> Option<String> {
    let ip = listen.filter(|ip| !ip.is_loopback())?;
    Some(format!(
        "warning: --listen {ip}: the server is reachable from other machines on the network; \
         it has no authentication (server-api.md §12.3)"
    ))
}

/// Resolves on Ctrl-C; never, when the signal cannot be installed.
async fn shutdown_signal() {
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_names_the_url() {
        let v4 = banner("127.0.0.1:7878".parse().unwrap(), Some("2026.11.27"));
        assert_eq!(
            v4,
            format!(
                "warframe-dps {} — http://127.0.0.1:7878/ (data 2026.11.27)",
                env!("CARGO_PKG_VERSION")
            )
        );
        assert!(
            banner("[::1]:7879".parse().unwrap(), None)
                .contains("http://[::1]:7879/ (no data loaded)")
        );
    }

    #[test]
    fn listen_warns_for_non_loopback_addresses() {
        assert_eq!(listen_warning(None), None);
        assert_eq!(listen_warning(Some("127.0.0.1".parse().unwrap())), None);
        assert_eq!(listen_warning(Some("::1".parse().unwrap())), None);
        for lan in ["0.0.0.0", "192.168.1.20", "::"] {
            let w = listen_warning(Some(lan.parse().unwrap())).expect(lan);
            assert!(
                w.starts_with("warning: --listen ") && w.contains(lan),
                "{w}"
            );
        }
    }
}
