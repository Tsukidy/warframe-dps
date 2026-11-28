//! Shared server state (server-api.md §11). Owner: T11 (skeleton by T02d).
//!
//! `data` is the active bundle: a request or job takes a snapshot ([`AppState::snapshot`]) and keeps it while a
//! refresh activates another bundle (pipeline.md §9.2 "Activate"). The pools follow AD-15: `interactive` runs the MC
//! work of `/api/calc` (split into at most 2 chunks while an optimizer job runs, `interactive_threads` chunks otherwise,
//! [`AppState::mc_chunks`]); `optimizer` runs one optimizer job at a time.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use arc_swap::ArcSwap;
use wfd_data::GameData;
use wfd_engine::CancelToken;

use crate::bundles::BundleIdentity;
use crate::config::Config;
use crate::jobs::JobRegistry;
use crate::security::HostPolicy;

/// MC chunks of a calculation while an optimizer job runs (AD-15).
pub const MC_CHUNKS_DURING_OPTIMIZE: usize = 2;

/// State shared by every handler (`axum::extract::State<Arc<AppState>>`).
pub struct AppState {
    /// The active bundle (swapped by activation; readers keep their snapshot).
    pub data: ArcSwap<GameData>,
    /// Where the active bundle came from; swapped together with `data` ([`AppState::activate`]).
    pub bundle: ArcSwap<BundleIdentity>,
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
            .field("data", &*self.data.load())
            .field("bundle", &*self.bundle.load())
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
            data: ArcSwap::from_pointee(data),
            bundle: ArcSwap::from_pointee(bundle),
            interactive,
            optimizer,
            jobs: JobRegistry::new(),
            host: Arc::new(HostPolicy::new(config.port, config.listen)),
            data_dir: config.data_dir(),
            http,
            config,
        })
    }

    /// The active bundle, kept by the caller for the whole request or job.
    pub fn snapshot(&self) -> Arc<GameData> {
        self.data.load_full()
    }

    /// Makes another bundle active (pipeline.md §9.2 "Activate", "Rollback"); in-flight snapshots are unaffected.
    pub fn activate(&self, data: GameData, bundle: BundleIdentity) {
        self.bundle.store(Arc::new(bundle));
        self.data.store(Arc::new(data));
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
