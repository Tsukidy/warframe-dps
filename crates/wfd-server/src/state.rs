//! Shared server state (server-api.md §11). Owner: T11 (skeleton by T02d).
//!
//! The active bundle and its identity are one value ([`Active`]), swapped as a whole: a request or job takes a snapshot
//! ([`AppState::snapshot`], [`AppState::active`]) and keeps it while a refresh activates another bundle (pipeline.md
//! §9.2 "Activate"), so the data and the identity it reports always belong together. The pools follow AD-15: `interactive` runs the MC
//! work of `/api/calc` (split into at most 2 chunks while an optimizer job runs, `interactive_threads` chunks otherwise,
//! [`AppState::mc_chunks`]); `optimizer` runs one optimizer job at a time.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use arc_swap::ArcSwapOption;
use wfd_data::GameData;
use wfd_engine::CancelToken;

use crate::bundles::BundleIdentity;
use crate::config::Config;
use crate::jobs::JobRegistry;
use crate::security::HostPolicy;

/// MC chunks of a calculation while an optimizer job runs (AD-15).
pub const MC_CHUNKS_DURING_OPTIMIZE: usize = 2;

/// The active bundle: its data and where it came from, swapped as one value ([`AppState::activate`]).
#[derive(Debug)]
pub struct Active {
    /// The loaded bundle.
    pub data: Arc<GameData>,
    /// Where it came from (`Meta.bundle`, `DataStatus.active`).
    pub bundle: BundleIdentity,
}

/// State shared by every handler (`axum::extract::State<Arc<AppState>>`).
pub struct AppState {
    /// The active bundle (swapped by activation; readers keep their snapshot). `None` only in a state built by
    /// [`AppState::without_data`].
    active: ArcSwapOption<Active>,
    /// `interactive_threads` threads: MC runs of `/api/calc` (AD-15).
    pub interactive: rayon::ThreadPool,
    /// `optimizer_threads` threads: the optimizer job (AD-15).
    pub optimizer: rayon::ThreadPool,
    /// Optimizer and data-refresh jobs.
    pub jobs: JobRegistry,
    /// The configuration the server was started with.
    pub config: Config,
    /// HTTP client for images and data refresh only (server-api.md §11, §12.1).
    pub http: ureq::Agent,
    /// The `Host` values the server answers ([`crate::security`]).
    pub host: Arc<HostPolicy>,
    /// The resolved data directory ([`Config::data_dir`]).
    pub data_dir: PathBuf,
}

impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState")
            .field("active", &*self.active.load())
            .field("interactive", &self.interactive.current_num_threads())
            .field("optimizer", &self.optimizer.current_num_threads())
            .field("jobs", &self.jobs)
            .field("config", &self.config)
            .field("data_dir", &self.data_dir)
            .finish_non_exhaustive()
    }
}

impl AppState {
    /// State for a configuration and the loaded data (server-api.md §1.2 step 3): the two pools, an empty job
    /// registry, the HTTP agent and the host policy of the configured port.
    pub fn new(config: Config, data: GameData, bundle: BundleIdentity) -> anyhow::Result<Self> {
        let state = AppState::without_data(config)?;
        state.activate(data, bundle);
        Ok(state)
    }

    /// A state without game data, for tests of what never reads it (the 501 routes, the fallbacks, the middleware)
    /// while no `GameData` can be built (before T04's loaders). Every handler that reads data panics on it
    /// ([`AppState::active`]), which the middleware answers with 500 `api.internal`. Not used by [`crate::serve`].
    #[doc(hidden)]
    pub fn without_data(config: Config) -> anyhow::Result<Self> {
        let interactive = rayon::ThreadPoolBuilder::new()
            .num_threads(config.interactive_threads.max(1))
            .thread_name(|i| format!("wfd-interactive-{i}"))
            .build()
            .context("building the interactive thread pool")?;
        let optimizer = rayon::ThreadPoolBuilder::new()
            .num_threads(config.optimizer_threads.max(1))
            .thread_name(|i| format!("wfd-optimizer-{i}"))
            .build()
            .context("building the optimizer thread pool")?;
        let http = ureq::Agent::config_builder()
            .user_agent(concat!("warframe-dps/", env!("CARGO_PKG_VERSION")))
            .timeout_global(Some(Duration::from_secs(120)))
            .build()
            .new_agent();
        Ok(AppState {
            active: ArcSwapOption::empty(),
            interactive,
            optimizer,
            jobs: JobRegistry::new(),
            host: Arc::new(HostPolicy::new(config.port, config.listen)),
            data_dir: config.data_dir(),
            http,
            config,
        })
    }

    /// The active bundle with its identity, kept by the caller for the whole request or job.
    ///
    /// # Panics
    ///
    /// On a state built by [`AppState::without_data`] (tests only).
    pub fn active(&self) -> Arc<Active> {
        self.active
            .load_full()
            .expect("AppState::without_data: this route reads game data")
    }

    /// The active bundle's data, kept by the caller for the whole request or job ([`AppState::active`]).
    pub fn snapshot(&self) -> Arc<GameData> {
        self.active().data.clone()
    }

    /// Makes another bundle active (pipeline.md §9.2 "Activate", "Rollback"): data and identity in one store, so a
    /// reader sees both old or both new; in-flight snapshots are unaffected.
    pub fn activate(&self, data: GameData, bundle: BundleIdentity) {
        self.active.store(Some(Arc::new(Active {
            data: Arc::new(data),
            bundle,
        })));
    }

    /// The number of chunks an MC run of `/api/calc` is split into (AD-15; results do not depend on it, I-5).
    pub fn mc_chunks(&self) -> usize {
        if self.jobs.optimizer.running().is_some() {
            MC_CHUNKS_DURING_OPTIMIZE.min(self.config.interactive_threads.max(1))
        } else {
            self.config.interactive_threads.max(1)
        }
    }

    /// Runs interactive work (`/api/calc`, `/api/timeline`, `/api/explain`; server-api.md §11) on a blocking thread
    /// with the interactive pool installed, so rayon work inside `f` uses it. The token is set when the request future
    /// is dropped ([`crate::cancel::spawn_cancellable`]).
    pub async fn run_interactive<T, F>(self: &Arc<Self>, f: F) -> T
    where
        T: Send + 'static,
        F: FnOnce(&AppState, CancelToken) -> T + Send + 'static,
    {
        let state = Arc::clone(self);
        crate::cancel::spawn_cancellable(move |token| {
            let s = &*state;
            s.interactive.install(|| f(s, token))
        })
        .await
    }
}
