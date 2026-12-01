//! `GET /api/meta` (server-api.md §5.1): `Meta` (app id, versions, bundle, sources, licences, coverage, config,
//! features). The single-instance check of §1.2 step 4 reads `app_id = "warframe-dps"` from it.
//!
//! Owner: T11 (skeleton by T02d).

use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::response::Response;
use axum::routing::get;
use wfd_model::api::{
    API_VERSION, AppId, BundleInfo, ConfigInfo, Features, LicenceInfo, Meta, SourceInfo,
};

use crate::error::ok_json;
use crate::state::AppState;

/// The routes of this module.
pub fn routes() -> Router<Arc<AppState>> {
    Router::new().route("/api/meta", get(meta))
}

/// `GET /api/meta` → `Meta`.
pub async fn meta(State(state): State<Arc<AppState>>) -> Response {
    ok_json(&build_meta(&state))
}

/// The `Meta` of the active bundle and the configuration.
pub fn build_meta(state: &AppState) -> Meta {
    let active = state.active();
    let bundle = &active.bundle;
    let b = active.data.bundle();
    let m = &b.manifest;
    let threads = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    Meta {
        app_id: AppId::WarframeDps,
        app_version: env!("CARGO_PKG_VERSION").into(),
        api_version: API_VERSION,
        schema_version: m.schema_version,
        data_version: m.data_version.clone(),
        game_baseline: m.game_baseline.clone(),
        bundle: BundleInfo {
            id: bundle.id.clone(),
            source: bundle.source,
            created_at: m.created_at.clone(),
        },
        sources: m
            .sources
            .iter()
            .map(|s| SourceInfo {
                source: s.source.clone(),
                revision: s.revision.clone(),
                fetched_at: s.timestamp.clone(),
            })
            .collect(),
        licences: m
            .licences
            .iter()
            .map(|l| LicenceInfo {
                source: l.source.clone(),
                licence: l.licence.clone(),
                url: l.url.clone(),
                attribution: l.attribution.clone(),
            })
            .collect(),
        coverage: m.coverage.clone(),
        config: ConfigInfo {
            optimizer_threads: threads(state.config.optimizer_threads),
            interactive_threads: threads(state.config.interactive_threads),
            mc_runs_default: state.config.mc_runs_default,
            images_fetch: state.config.images_fetch,
        },
        local_keys: b.stable_keys.iter().any(|(k, _)| k.is_local()),
        features: Features {
            refresh: cfg!(feature = "refresh"),
        },
    }
}
