//! `GET /api/img/{key}` (server-api.md §10): image of the weapon, item or frame with that StableKey, from the disk cache
//! `<data_dir>/images/<sha256 of textureLocation>.png`, fetched once from the Public Export when `images.fetch` is on;
//! 204 when unavailable. No client-supplied path reaches the file system or the network: the key selects a
//! `textureLocation` of the active bundle, and the file name is its hash.
//!
//! Owner: T34 (skeleton by T02d). Written by T11 before T34 starts (work-breakdown.md T11; CONTRACTS.md T02d-2): the
//! disk-cache lookup, 204 otherwise (an unknown key or a record without a texture included). T34 adds the fetch from
//! `content.warframe.com` through the polite client when `images.fetch` is on (tests run with it off).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use sha2::{Digest, Sha256};
use wfd_model::StableKey;

use crate::state::AppState;

/// `Cache-Control` of a served image (§10).
pub const IMAGE_CACHE_CONTROL: &str = "max-age=31536000, immutable";

/// The routes of this module.
pub fn routes() -> Router<Arc<AppState>> {
    Router::new().route("/api/img/{key}", get(image))
}

/// `<data_dir>/images/<sha256 hex of textureLocation>.png`.
pub fn cache_path(data_dir: &Path, texture_location: &str) -> PathBuf {
    let digest = Sha256::digest(texture_location.as_bytes());
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    data_dir.join("images").join(format!("{hex}.png"))
}

/// `GET /api/img/{key}`: the cached image, else 204.
pub async fn image(State(state): State<Arc<AppState>>, UrlPath(key): UrlPath<String>) -> Response {
    let Ok(key) = key.parse::<u32>().map(StableKey) else {
        return StatusCode::NO_CONTENT.into_response();
    };
    let data = state.snapshot();
    let Some(texture) = data.image_path(key) else {
        return StatusCode::NO_CONTENT.into_response();
    };
    let path = cache_path(&state.data_dir, texture);
    match tokio::task::spawn_blocking(move || std::fs::read(path)).await {
        Ok(Ok(bytes)) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, HeaderValue::from_static("image/png")),
                (
                    header::CACHE_CONTROL,
                    HeaderValue::from_static(IMAGE_CACHE_CONTROL),
                ),
            ],
            bytes,
        )
            .into_response(),
        // Not cached; fetching (images.fetch) is T34's.
        _ => StatusCode::NO_CONTENT.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_file_is_named_by_the_texture_hash() {
        let p = cache_path(
            Path::new("/d"),
            "/Lotus/Interface/Icons/Store/BratonPrime.png",
        );
        let name = p.file_name().unwrap().to_str().unwrap();
        assert!(p.starts_with("/d/images"));
        assert_eq!(name.len(), 64 + 4);
        assert!(name.ends_with(".png"));
        // sha256("") as a fixed point of the scheme.
        assert_eq!(
            cache_path(Path::new("/d"), "").file_name().unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855.png"
        );
    }
}
