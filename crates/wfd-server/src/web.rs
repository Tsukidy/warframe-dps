//! Static frontend and the fallbacks of the router (server-api.md §3 `GET /*`, §10). Owner: T11 (skeleton by T02d).
//!
//! `build.rs` copies `frontend/dist/` into `$OUT_DIR/web/`, or writes a placeholder `index.html` there that says how to
//! build the frontend; [`WEB`] embeds that directory. Hashed assets (`/assets/*`) get `Cache-Control: public,
//! max-age=31536000, immutable`; `index.html` and every other file `no-cache`. MIME types come from `mime_guess`. Any
//! non-`/api` GET path that is not a file answers `index.html` (SPA routing: `/`, `/optimizer`, `/data`, `/about`).
//!
//! A request that matches no route of §3 (an unknown `/api` path, a known path with a method the route table does not
//! list, or a non-GET request outside `/api`) is 404 `api.not_found` with `what = "route"` and `id = "METHOD path"`, as
//! JSON like every other error (§2; 405 is not one of the status codes of §2). For a method mismatch axum still sets
//! the `Allow` header.

use axum::http::{HeaderValue, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use include_dir::{Dir, include_dir};

use crate::error::ApiError;

/// The route-table row this module serves (server-api.md §3).
pub const STATIC_ROUTE: &str = "GET /*";

/// The embedded frontend (or the placeholder page; module doc).
pub static WEB: Dir<'static> = include_dir!("$OUT_DIR/web");

/// The marker comment of the placeholder page `build.rs` writes when `frontend/dist` is missing.
pub const PLACEHOLDER_MARKER: &str = "<!-- warframe-dps:placeholder -->";

/// `Cache-Control` of hashed assets.
pub const IMMUTABLE: &str = "public, max-age=31536000, immutable";

/// The binary embeds the placeholder page instead of a frontend build (`cargo xtask dist-smoke` fails on it, §10).
pub fn is_placeholder() -> bool {
    WEB.get_file("index.html")
        .and_then(|f| f.contents_utf8())
        .is_some_and(|t| t.contains(PLACEHOLDER_MARKER))
}

/// The response for a non-`/api` path: the embedded file, or `index.html` when there is none (module doc).
pub fn static_response(path: &str) -> Response {
    static_response_from(&WEB, path)
}

/// [`static_response`] over another embedded directory (tests).
pub fn static_response_from(web: &'static Dir<'static>, path: &str) -> Response {
    let rel = path.trim_start_matches('/');
    let file = (!rel.is_empty() && !rel.ends_with('/'))
        .then(|| web.get_file(rel))
        .flatten();
    let (file, rel) = match file {
        Some(f) => (f, rel),
        None => match web.get_file("index.html") {
            Some(f) => (f, "index.html"),
            None => return ApiError::not_found("route", format!("GET {path}")).into_response(),
        },
    };
    let mime = mime_guess::from_path(rel).first_or_octet_stream();
    let content_type = if mime.type_() == mime_guess::mime::TEXT
        || mime.subtype() == mime_guess::mime::JAVASCRIPT
    {
        format!("{mime}; charset=utf-8")
    } else {
        mime.to_string()
    };
    let cache = if rel.starts_with("assets/") {
        IMMUTABLE
    } else {
        "no-cache"
    };
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_str(&content_type)
                    .unwrap_or(HeaderValue::from_static("application/octet-stream")),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
        ],
        file.contents(),
    )
        .into_response()
}

/// Fallback of the router for paths no route matches: unknown `/api` paths and non-GET requests are 404; other GET
/// (and HEAD) paths are the embedded frontend.
pub async fn fallback(method: Method, uri: Uri) -> Response {
    let path = uri.path();
    let api = path == "/api" || path.starts_with("/api/");
    if !api && (method == Method::GET || method == Method::HEAD) {
        static_response(path)
    } else {
        unknown_route(&method, path).into_response()
    }
}

/// Fallback for a path of the route table requested with a method its row does not list (`GET /api/calc`,
/// `PUT /api/meta`): 404 `api.not_found`, `what = "route"`.
pub async fn method_not_allowed(method: Method, uri: Uri) -> ApiError {
    unknown_route(&method, uri.path())
}

/// 404 `api.not_found` with `what = "route"` and `id = "METHOD path"` (the form of `api.not_implemented`'s `route`).
pub fn unknown_route(method: &Method, path: &str) -> ApiError {
    ApiError::not_found("route", format!("{method} {path}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_html_is_always_embedded() {
        let index = WEB.get_file("index.html").expect("index.html embedded");
        assert!(!index.contents().is_empty());
        // Without frontend/dist (no Node in `cargo test`), the placeholder says how to build the frontend.
        let dist =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../frontend/dist/index.html");
        assert_eq!(is_placeholder(), !dist.is_file());
        if is_placeholder() {
            let text = index.contents_utf8().unwrap();
            assert!(text.contains("npm --prefix frontend run build"), "{text}");
        }
    }

    #[test]
    fn spa_paths_answer_index_html_without_caching() {
        for path in [
            "/",
            "/optimizer",
            "/data/",
            "/about",
            "/assets/missing-1a2b.js",
        ] {
            let r = static_response(path);
            assert_eq!(r.status(), StatusCode::OK, "{path}");
            assert_eq!(
                r.headers()[header::CONTENT_TYPE],
                "text/html; charset=utf-8",
                "{path}"
            );
            assert_eq!(r.headers()[header::CACHE_CONTROL], "no-cache", "{path}");
        }
    }

    /// A frontend build's layout (`tests/fixtures/web`, as `vite build` writes it): hashed assets are immutable.
    #[test]
    fn hashed_assets_are_immutable() {
        static DIST: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/tests/fixtures/web");
        let r = static_response_from(&DIST, "/assets/index-1a2b3c.js");
        assert_eq!(r.headers()[header::CACHE_CONTROL], IMMUTABLE);
        assert_eq!(
            r.headers()[header::CONTENT_TYPE],
            "text/javascript; charset=utf-8"
        );
        let r = static_response_from(&DIST, "/assets/index-4d5e6f.css");
        assert_eq!(r.headers()[header::CACHE_CONTROL], IMMUTABLE);
        assert_eq!(r.headers()[header::CONTENT_TYPE], "text/css; charset=utf-8");
        let r = static_response_from(&DIST, "/favicon.svg");
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-cache");
        assert_eq!(r.headers()[header::CONTENT_TYPE], "image/svg+xml");
        let r = static_response_from(&DIST, "/optimizer");
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-cache");
        assert_eq!(
            r.headers()[header::CONTENT_TYPE],
            "text/html; charset=utf-8"
        );
    }
}
