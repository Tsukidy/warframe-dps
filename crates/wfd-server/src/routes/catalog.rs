//! Catalogue, detail, schema and candidate routes (server-api.md §5.2-§5.7), backed by `wfd-data` (`GameData::catalog`,
//! `weapon_detail`, `item_detail`, `enemy_detail`, `schema`, `candidates`). Catalogue and detail routes send
//! `ETag: "<data_version>"` and answer 304 to a matching `If-None-Match` (§2 "Caching"); an unknown key (or a path
//! segment that is not a key) is 404 `api.not_found` with `what` = `weapon`, `item` or `enemy`.
//!
//! Owner: T11 (skeleton by T02d).

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde::Serialize;
use wfd_model::StableKey;
use wfd_model::api::CandidatesRequest;

use crate::error::{ApiError, ok_json};
use crate::extract::ApiJson;
use crate::state::AppState;

/// The routes of this module.
pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/catalog", get(catalog))
        .route("/api/weapons/{key}", get(weapon))
        .route("/api/items/{key}", get(item))
        .route("/api/enemies/{key}", get(enemy))
        .route("/api/schema", get(schema))
        .route("/api/candidates", post(candidates))
}

/// The ETag of the catalogue and detail routes: the quoted data version.
pub fn etag(data_version: &str) -> String {
    format!("\"{data_version}\"")
}

/// `If-None-Match` names the ETag (a list, a weak validator or `*` included).
fn not_modified(headers: &HeaderMap, tag: &str) -> bool {
    headers
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(|t| t.trim().trim_start_matches("W/"))
        .any(|t| t == tag || t == "*")
}

/// A cacheable JSON response: 304 when the client has it, else 200 with the ETag.
fn cached<T: Serialize>(
    headers: &HeaderMap,
    data_version: &str,
    value: impl FnOnce() -> T,
) -> Response {
    let tag = etag(data_version);
    let value_header = HeaderValue::from_str(&tag).ok();
    let mut res = if not_modified(headers, &tag) {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        ok_json(&value())
    };
    if let Some(v) = value_header {
        res.headers_mut().insert(header::ETAG, v);
    }
    res
}

fn parse_key(raw: &str, what: &str) -> Result<StableKey, ApiError> {
    raw.parse::<u32>()
        .map(StableKey)
        .map_err(|_| ApiError::not_found(what, raw))
}

/// `GET /api/catalog` → `Catalog` (§5.2).
pub async fn catalog(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let data = state.snapshot();
    let dv = data.bundle().manifest.data_version.clone();
    cached(&headers, &dv, || data.catalog())
}

/// `GET /api/weapons/{key}` → `WeaponDetail` (§5.3).
pub async fn weapon(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let k = parse_key(&key, "weapon")?;
    let data = state.snapshot();
    let detail = data
        .weapon_detail(k)
        .ok_or_else(|| ApiError::not_found("weapon", k.0))?;
    Ok(cached(
        &headers,
        &data.bundle().manifest.data_version,
        || detail,
    ))
}

/// `GET /api/items/{key}` → `ItemDetail` (§5.4).
pub async fn item(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let k = parse_key(&key, "item")?;
    let data = state.snapshot();
    let detail = data
        .item_detail(k)
        .ok_or_else(|| ApiError::not_found("item", k.0))?;
    Ok(cached(
        &headers,
        &data.bundle().manifest.data_version,
        || detail,
    ))
}

/// `GET /api/enemies/{key}` → `EnemyDetail` (§5.5).
pub async fn enemy(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let k = parse_key(&key, "enemy")?;
    let data = state.snapshot();
    let detail = data
        .enemy_detail(k)
        .ok_or_else(|| ApiError::not_found("enemy", k.0))?;
    Ok(cached(
        &headers,
        &data.bundle().manifest.data_version,
        || detail,
    ))
}

/// `GET /api/schema` → `ScenarioSchema` (§5.6).
pub async fn schema(State(state): State<Arc<AppState>>) -> Response {
    ok_json(&state.snapshot().schema())
}

/// `POST /api/candidates`: `CandidatesRequest` → `Candidate[]` (§5.7; legality is `wfd-data::legality`).
pub async fn candidates(
    State(state): State<Arc<AppState>>,
    ApiJson(req): ApiJson<CandidatesRequest>,
) -> Response {
    let data = state.snapshot();
    let list = data.candidates(
        &req.input,
        req.slot,
        req.query.as_deref(),
        req.stat.as_deref(),
    );
    ok_json(&list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_none_match_forms() {
        let tag = etag("2026.11.27+1a2b3c4d");
        assert_eq!(tag, "\"2026.11.27+1a2b3c4d\"");
        let mut h = HeaderMap::new();
        assert!(!not_modified(&h, &tag));
        for v in [
            "\"2026.11.27+1a2b3c4d\"",
            "W/\"2026.11.27+1a2b3c4d\"",
            "\"old\", \"2026.11.27+1a2b3c4d\"",
            "*",
        ] {
            h.insert(header::IF_NONE_MATCH, HeaderValue::from_static(v));
            assert!(not_modified(&h, &tag), "{v}");
        }
        h.insert(header::IF_NONE_MATCH, HeaderValue::from_static("\"old\""));
        assert!(!not_modified(&h, &tag));
        let r = cached(&h, "dv", || 1);
        assert_eq!(r.status(), StatusCode::OK);
        assert_eq!(r.headers()[header::ETAG], "\"dv\"");
        h.insert(header::IF_NONE_MATCH, HeaderValue::from_static("\"dv\""));
        let r = cached(&h, "dv", || -> u8 { unreachable!("not built for a 304") });
        assert_eq!(r.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(r.headers()[header::ETAG], "\"dv\"");
    }

    #[test]
    fn keys_parse_or_are_not_found() {
        assert_eq!(parse_key("1204", "weapon").unwrap(), StableKey(1204));
        let e = parse_key("abc", "item").unwrap_err();
        assert_eq!(e.status, StatusCode::NOT_FOUND);
        assert_eq!(e.body.error.key.as_str(), "api.not_found");
    }
}
