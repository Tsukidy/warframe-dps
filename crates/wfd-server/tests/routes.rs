//! The route table (server-api.md §3) and every route on the fixture bundle (work-breakdown.md T11 acceptance):
//! the routes backed by `wfd-data` answer, the calculation, optimizer, build-code and refresh routes are 501
//! `api.not_implemented` until T34 ([`RouteSpec::wired_by`]), requests that match no row are 404 `api.not_found` as
//! JSON (§2), the embedded frontend (or its placeholder) answers every other GET path, and the security checks of
//! §12.3 run on the real router.
//!
//! The route table, the 501 routes, the fallbacks and the middleware never read game data: those tests run on the real
//! router with [`AppState::without_data`] (a handler that reads data would answer 500). The tests of the routes backed
//! by `wfd-data` need a `GameData`, which only T04's loaders create (`from_json_dir` of `data/fixtures/mini`): those
//! are `#[ignore = "T04 …"]` until T04 is merged.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use tower::ServiceExt;
use wfd_data::GameData;
use wfd_model::MsgArg;
use wfd_model::api::{ErrorResponse, JobState};
use wfd_server::bundles::BundleIdentity;
use wfd_server::error::JSON_CONTENT_TYPE;
use wfd_server::routes::{ROUTES, RouteSpec};
use wfd_server::{AppState, Config, router};

fn repo(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

/// The `(method, path)` rows of the route table of server-api.md §3, in document order.
fn documented_routes() -> Vec<(String, String)> {
    let text =
        std::fs::read_to_string(repo("docs/architecture/server-api.md")).expect("server-api.md");
    let section = text
        .split("\n## 3. Route table\n")
        .nth(1)
        .and_then(|s| s.split("\n## ").next())
        .expect("section 3");
    let mut rows = Vec::new();
    for line in section.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // | Method | Path | Request | Response |  → ["", method, path, request, response, ""]
        if cells.len() < 4 || !matches!(cells[1], "GET" | "POST" | "PUT" | "PATCH" | "DELETE") {
            continue;
        }
        let path = cells[2].trim_matches('`');
        rows.push((cells[1].to_owned(), path.to_owned()));
    }
    rows
}

#[test]
fn route_table_matches_server_api_section_3() {
    let documented = documented_routes();
    assert!(documented.len() >= 25, "parsed {} rows", documented.len());
    let ours: Vec<(String, String)> = ROUTES
        .iter()
        .map(|r| (r.method.to_owned(), r.path.to_owned()))
        .collect();
    assert_eq!(ours, documented);
}

/// work-breakdown.md §8: T34 owns `routes/{calc,timeline,explain,build,optimize,data,img}.rs`, T11 the rest; T11 wires
/// the `wfd-data` routes (T02d-2: data status and images in T34's files).
#[test]
fn route_modules_have_their_section_8_owners() {
    const T34: &[&str] = &[
        "calc", "timeline", "explain", "build", "optimize", "data", "img",
    ];
    for r in ROUTES {
        let owner = if T34.contains(&r.module) {
            "T34"
        } else {
            "T11"
        };
        assert_eq!(r.owner, owner, "{}", r.name());
        assert!(matches!(r.wired_by, "T11" | "T34"), "{}", r.name());
    }
    let unique: BTreeSet<_> = ROUTES.iter().map(|r| (r.method, r.path)).collect();
    assert_eq!(unique.len(), ROUTES.len(), "duplicate route rows");
    let t11: Vec<String> = ROUTES
        .iter()
        .filter(|r| r.wired_by == "T11")
        .map(RouteSpec::name)
        .collect();
    assert_eq!(
        t11,
        [
            "GET /api/meta",
            "GET /api/catalog",
            "GET /api/weapons/{key}",
            "GET /api/items/{key}",
            "GET /api/enemies/{key}",
            "GET /api/schema",
            "POST /api/candidates",
            "GET /api/data/status",
            "GET /api/img/{key}",
            "GET /*",
        ]
    );
}

// ---------------------------------------------------------------------------------------------------------------
// The router on the fixture bundle
// ---------------------------------------------------------------------------------------------------------------

/// A fresh data directory per test (bundles, images).
fn temp_data_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wfd-server-routes-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn fixture_data() -> GameData {
    GameData::from_json_dir(&repo("data/fixtures/mini")).expect("fixture bundle")
}

fn test_config(name: &str) -> Config {
    Config {
        images_fetch: false,
        log_file: false,
        interactive_threads: 2,
        optimizer_threads: 1,
        data_dir: Some(temp_data_dir(name)),
        ..Config::default()
    }
}

fn fixture_state(name: &str) -> Arc<AppState> {
    Arc::new(
        AppState::new(
            test_config(name),
            fixture_data(),
            BundleIdentity::embedded(),
        )
        .unwrap(),
    )
}

/// The real router's state without game data (module doc).
fn bare_state(name: &str) -> Arc<AppState> {
    Arc::new(AppState::without_data(test_config(name)).unwrap())
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Reply {
    fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or_else(|e| {
            panic!(
                "{}: body is not JSON ({e}): {:?}",
                self.status,
                String::from_utf8_lossy(&self.body)
            )
        })
    }
    fn error(&self) -> ErrorResponse {
        serde_json::from_slice(&self.body).unwrap_or_else(|e| {
            panic!(
                "{}: body is not an ErrorResponse ({e}): {:?}",
                self.status,
                String::from_utf8_lossy(&self.body)
            )
        })
    }
    fn content_type(&self) -> Option<&str> {
        self.headers
            .get(header::CONTENT_TYPE)
            .map(|v| v.to_str().unwrap())
    }
}

async fn send(app: &axum::Router, req: Request<Body>) -> Reply {
    let response = app.clone().oneshot(req).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let body = response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec();
    Reply {
        status,
        headers,
        body,
    }
}

fn request(method: &str, uri: &str, body: Option<&str>) -> Request<Body> {
    let mut b = Request::builder()
        .method(Method::from_bytes(method.as_bytes()).unwrap())
        .uri(uri)
        .header(header::HOST, "127.0.0.1:7878");
    if body.is_some() {
        b = b.header(header::CONTENT_TYPE, "application/json");
    }
    b.body(body.map_or_else(Body::empty, |s| Body::from(s.to_owned())))
        .unwrap()
}

/// A concrete URI for a path template.
fn concrete(path: &str) -> String {
    match path {
        "/*" => "/".to_owned(),
        p => p.replace("{key}", "1204").replace("{job}", "opt-7f3a9c"),
    }
}

fn route_arg(body: &ErrorResponse) -> Option<&str> {
    match body.error.args.get("route") {
        Some(MsgArg::Str(s)) => Some(s),
        _ => None,
    }
}

fn braton_input() -> serde_json::Value {
    let text = std::fs::read_to_string(repo(
        "data/fixtures/scenarios/braton_prime_lancer_l100_sp.json",
    ))
    .unwrap();
    serde_json::from_str(&text).unwrap()
}

#[tokio::test]
async fn t34_routes_answer_501_until_wired() {
    let app = router(bare_state("t34"));
    let mut listed = Vec::new();
    for r in ROUTES.iter().filter(|r| r.wired_by == "T34") {
        let body = (r.method == "POST").then_some("{}");
        let reply = send(&app, request(r.method, &concrete(r.path), body)).await;
        assert_eq!(reply.status, StatusCode::NOT_IMPLEMENTED, "{}", r.name());
        assert_eq!(
            reply.content_type(),
            Some(JSON_CONTENT_TYPE),
            "{}",
            r.name()
        );
        let e = reply.error();
        assert_eq!(e.error.key.as_str(), "api.not_implemented", "{}", r.name());
        assert_eq!(route_arg(&e), Some(r.name().as_str()));
        assert!(e.issues.is_empty());
        listed.push(r.name());
    }
    assert_eq!(listed.len(), 15, "{listed:#?}");
}

#[tokio::test]
#[ignore = "T04: GameData::from_json_dir of the fixture bundle"]
async fn meta_names_the_app_and_the_bundle() {
    let app = router(fixture_state("meta"));
    let reply = send(&app, request("GET", "/api/meta", None)).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.content_type(), Some(JSON_CONTENT_TYPE));
    let meta: wfd_model::api::Meta = serde_json::from_slice(&reply.body).unwrap();
    let v = reply.json();
    assert_eq!(v["app_id"], "warframe-dps");
    assert_eq!(meta.app_version.as_ref(), env!("CARGO_PKG_VERSION"));
    assert_eq!(meta.api_version, wfd_model::api::API_VERSION);
    assert_eq!(meta.data_version.as_ref(), "fixture-mini.5");
    assert_eq!(meta.schema_version, wfd_model::BUNDLE_SCHEMA_VERSION);
    assert_eq!(meta.bundle.id.as_ref(), "embedded");
    assert_eq!(v["bundle"]["source"], "embedded");
    assert_eq!(meta.config.interactive_threads, 2);
    assert_eq!(meta.config.optimizer_threads, 1);
    assert!(!meta.config.images_fetch);
    assert_eq!(meta.features.refresh, cfg!(feature = "refresh"));
    assert!(!meta.local_keys);
}

#[tokio::test]
#[ignore = "T04: GameData::from_json_dir of the fixture bundle"]
async fn catalogue_and_details_are_cached_by_data_version() {
    let app = router(fixture_state("catalog"));
    let reply = send(&app, request("GET", "/api/catalog", None)).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.headers[header::ETAG], "\"fixture-mini.5\"");
    let catalog = reply.json();
    assert_eq!(catalog["data_version"], "fixture-mini.5");
    assert!(
        catalog["weapons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w["key"] == 1204)
    );
    for uri in [
        "/api/catalog",
        "/api/weapons/1204",
        "/api/items/3301",
        "/api/enemies/9001",
    ] {
        let mut req = request("GET", uri, None);
        req.headers_mut()
            .insert(header::IF_NONE_MATCH, "\"fixture-mini.5\"".parse().unwrap());
        let r = send(&app, req).await;
        assert_eq!(r.status, StatusCode::NOT_MODIFIED, "{uri}");
        assert!(r.body.is_empty(), "{uri}");
    }
    for (uri, key) in [
        ("/api/weapons/1204", 1204),
        ("/api/items/3301", 3301),
        ("/api/enemies/9001", 9001),
    ] {
        let r = send(&app, request("GET", uri, None)).await;
        assert_eq!(r.status, StatusCode::OK, "{uri}");
        assert_eq!(r.headers[header::ETAG], "\"fixture-mini.5\"", "{uri}");
        assert_eq!(r.json()["key"], key, "{uri}");
    }
    // Unknown keys and non-key segments: 404 with the entity kind.
    for (uri, what) in [
        ("/api/weapons/9001", "weapon"),
        ("/api/items/4000000000", "item"),
        ("/api/enemies/1204", "enemy"),
        ("/api/weapons/braton", "weapon"),
    ] {
        let r = send(&app, request("GET", uri, None)).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}");
        let e = r.error();
        assert_eq!(e.error.key.as_str(), "api.not_found");
        assert_eq!(
            e.error.args.get("what"),
            Some(&MsgArg::Str(what.into())),
            "{uri}"
        );
    }
}

#[tokio::test]
#[ignore = "T04: GameData::from_json_dir of the fixture bundle"]
async fn schema_and_candidates() {
    let app = router(fixture_state("schema"));
    let r = send(&app, request("GET", "/api/schema", None)).await;
    assert_eq!(r.status, StatusCode::OK);
    let schema: wfd_model::api::ScenarioSchema = serde_json::from_slice(&r.body).unwrap();
    assert!(!schema.toggles.is_empty());

    let req = serde_json::json!({ "input": braton_input(), "slot": "gen0" }).to_string();
    let r = send(&app, request("POST", "/api/candidates", Some(&req))).await;
    assert_eq!(r.status, StatusCode::OK);
    let list: Vec<wfd_model::api::Candidate> = serde_json::from_slice(&r.body).unwrap();
    assert!(!list.is_empty());

    // Malformed bodies: 400 api.bad_json with the position.
    for body in [
        "{",
        "{\"input\": 1, \"slot\": \"gen0\"}",
        "{\"slot\": \"gen0\", \"x\": 1}",
    ] {
        let r = send(&app, request("POST", "/api/candidates", Some(body))).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{body}");
        let e = r.error();
        assert_eq!(e.error.key.as_str(), "api.bad_json", "{body}");
        assert!(e.error.args.contains_key("line") && e.error.args.contains_key("column"));
    }
}

#[tokio::test]
#[ignore = "T04: GameData::from_json_dir of the fixture bundle"]
async fn data_status_lists_the_active_bundle() {
    let state = fixture_state("status");
    let app = router(state.clone());
    let r = send(&app, request("GET", "/api/data/status", None)).await;
    assert_eq!(r.status, StatusCode::OK);
    let st: wfd_model::api::DataStatus = serde_json::from_slice(&r.body).unwrap();
    assert_eq!(st.active.id.as_ref(), "embedded");
    assert_eq!(st.active.data_version.as_ref(), "fixture-mini.5");
    assert!(st.bundles.is_empty());
    assert!(st.refresh_job.is_none());
    // A running refresh job is named; a file that is not a bundle is skipped.
    let job = state.jobs.refresh.start().unwrap();
    std::fs::create_dir_all(state.data_dir.join("bundles")).unwrap();
    std::fs::write(
        state.data_dir.join("bundles/wfdata-x-00000000.bin"),
        b"not a bundle",
    )
    .unwrap();
    let r = send(&app, request("GET", "/api/data/status", None)).await;
    let st: wfd_model::api::DataStatus = serde_json::from_slice(&r.body).unwrap();
    assert_eq!(st.refresh_job.as_deref(), Some(&*job.id));
    assert!(st.bundles.is_empty());
    job.finish(JobState::Cancelled, None, None);
}

#[tokio::test]
#[ignore = "T04: GameData::from_json_dir of the fixture bundle"]
async fn images_come_from_the_disk_cache_only() {
    let state = fixture_state("img");
    let app = router(state.clone());
    let data = state.snapshot();
    let (key, texture) = data
        .bundle()
        .stable_keys
        .iter()
        .find_map(|(k, _)| data.image_path(*k).map(|t| (*k, t.to_owned())))
        .expect("a fixture record with a texture");
    let uri = format!("/api/img/{}", key.0);
    let r = send(&app, request("GET", &uri, None)).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "not cached, fetching off");
    let path = wfd_server::routes::img::cache_path(&state.data_dir, &texture);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"\x89PNG fixture").unwrap();
    let r = send(&app, request("GET", &uri, None)).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.content_type(), Some("image/png"));
    assert_eq!(
        r.headers[header::CACHE_CONTROL],
        "max-age=31536000, immutable"
    );
    assert_eq!(r.body, b"\x89PNG fixture");
    for uri in ["/api/img/4000000000", "/api/img/9001", "/api/img/x"] {
        let r = send(&app, request("GET", uri, None)).await;
        assert_eq!(r.status, StatusCode::NO_CONTENT, "{uri}");
    }
}

#[tokio::test]
async fn spa_paths_and_unknown_routes() {
    let app = router(bare_state("spa"));
    for uri in ["/", "/optimizer", "/data", "/about"] {
        let r = send(&app, request("GET", uri, None)).await;
        assert_eq!(r.status, StatusCode::OK, "{uri}");
        assert_eq!(r.content_type(), Some("text/html; charset=utf-8"), "{uri}");
        assert_eq!(r.headers[header::CACHE_CONTROL], "no-cache", "{uri}");
    }
    for (method, uri) in [
        ("GET", "/api"),
        ("GET", "/api/nope"),
        ("POST", "/api/weapons"),
        ("DELETE", "/api/meta/x"),
        ("POST", "/not-api"),
        ("DELETE", "/"),
    ] {
        assert_unknown_route(method, uri, &send(&app, request(method, uri, None)).await);
    }
    // A path of the route table with a method its row does not list: the same JSON 404, with `Allow`.
    for (method, uri, allowed) in [
        ("GET", "/api/calc", "POST"),
        ("PUT", "/api/meta", "GET"),
        ("GET", "/api/optimize", "POST"),
        ("POST", "/api/optimize/opt-7f3a9c", "DELETE"),
        ("DELETE", "/api/data/status", "GET"),
    ] {
        let r = send(&app, request(method, uri, None)).await;
        assert_unknown_route(method, uri, &r);
        let allow = r
            .headers
            .get(header::ALLOW)
            .map(|v| v.to_str().unwrap())
            .unwrap_or_default();
        assert!(allow.contains(allowed), "{method} {uri}: Allow {allow:?}");
    }
}

fn assert_unknown_route(method: &str, uri: &str, r: &Reply) {
    assert_eq!(r.status, StatusCode::NOT_FOUND, "{method} {uri}");
    assert_eq!(r.content_type(), Some(JSON_CONTENT_TYPE), "{method} {uri}");
    let e = r.error();
    assert_eq!(e.error.key.as_str(), "api.not_found", "{method} {uri}");
    assert_eq!(e.error.args.get("what"), Some(&MsgArg::Str("route".into())));
    assert_eq!(
        e.error.args.get("id"),
        Some(&MsgArg::Str(format!("{method} {uri}").into())),
        "{method} {uri}"
    );
}

/// server-api.md §12.3 on the real router, on routes that read no data: 421 for a foreign Host, 403 for a foreign
/// Origin on a non-GET request, 413 above 1 MB (with and without `Content-Length`), 400 for a malformed body, the
/// key checks that come before any data access, and a handler panic as 500.
#[tokio::test]
async fn security_and_request_checks_without_data() {
    let app = router(bare_state("security-bare"));
    for host in ["rebind.example:7878", "127.0.0.1:7879", "localhost:5173"] {
        let mut req = request("GET", "/api/meta", None);
        req.headers_mut()
            .insert(header::HOST, host.parse().unwrap());
        let r = send(&app, req).await;
        assert_eq!(r.status, StatusCode::MISDIRECTED_REQUEST, "{host}");
        assert_eq!(r.error().error.key.as_str(), "api.bad_host");
    }
    for origin in ["http://evil.example", "http://localhost:5173", "null"] {
        let mut req = request("POST", "/api/calc", Some("{}"));
        req.headers_mut()
            .insert(header::ORIGIN, origin.parse().unwrap());
        let r = send(&app, req).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{origin}");
        assert_eq!(r.error().error.key.as_str(), "api.bad_origin");
    }
    for origin in [None, Some("http://127.0.0.1:7878")] {
        let mut req = request("POST", "/api/calc", Some("{}"));
        if let Some(o) = origin {
            req.headers_mut().insert(header::ORIGIN, o.parse().unwrap());
        }
        assert_eq!(
            send(&app, req).await.status,
            StatusCode::NOT_IMPLEMENTED,
            "{origin:?}"
        );
    }

    let big = format!(
        "{{\"pad\": \"{}\"}}",
        "x".repeat(wfd_server::security::BODY_LIMIT)
    );
    for with_length in [true, false] {
        let mut req = request("POST", "/api/candidates", Some(&big));
        if with_length {
            req.headers_mut().insert(
                header::CONTENT_LENGTH,
                big.len().to_string().parse().unwrap(),
            );
        }
        let r = send(&app, req).await;
        assert_eq!(
            r.status,
            StatusCode::PAYLOAD_TOO_LARGE,
            "length {with_length}"
        );
        assert_eq!(r.content_type(), Some(JSON_CONTENT_TYPE));
        assert_eq!(r.error().error.key.as_str(), "api.payload_too_large");
    }
    // Malformed bodies: 400 api.bad_json with the position (the body is read before the data).
    for body in [
        "{",
        "{\"input\": 1, \"slot\": \"gen0\"}",
        "{\"slot\": \"gen0\", \"x\": 1}",
    ] {
        let r = send(&app, request("POST", "/api/candidates", Some(body))).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{body}");
        let e = r.error();
        assert_eq!(e.error.key.as_str(), "api.bad_json", "{body}");
        assert!(e.error.args.contains_key("line") && e.error.args.contains_key("column"));
    }
    // Keys that are not StableKeys: 404 with the entity kind for details, 204 for images (T11-3).
    for (uri, what) in [
        ("/api/weapons/braton", "weapon"),
        ("/api/items/x", "item"),
        ("/api/enemies/-1", "enemy"),
    ] {
        let r = send(&app, request("GET", uri, None)).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}");
        let e = r.error();
        assert_eq!(e.error.key.as_str(), "api.not_found");
        assert_eq!(
            e.error.args.get("what"),
            Some(&MsgArg::Str(what.into())),
            "{uri}"
        );
    }
    let r = send(&app, request("GET", "/api/img/x", None)).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    // A handler that panics (here: it reads data this state does not have) answers 500 api.internal.
    let r = send(&app, request("GET", "/api/meta", None)).await;
    assert_eq!(r.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(r.content_type(), Some(JSON_CONTENT_TYPE));
    assert_eq!(r.error().error.key.as_str(), "api.internal");
}

/// The Vite dev server's proxy (server-api.md §10 "Development"; CONTRACTS.md T11-9): a request it forwards with the
/// target's `Host` and `Origin` (`changeOrigin: true`, `headers: { origin: target }`) passes the checks; one forwarded
/// with the dev server's own `Host` or `Origin` does not.
#[tokio::test]
async fn vite_proxy_requests_need_the_targets_host_and_origin() {
    let app = router(bare_state("vite"));
    let proxied = |host: &str, origin: &str| {
        let mut req = request("POST", "/api/calc", Some("{}"));
        req.headers_mut()
            .insert(header::HOST, host.parse().unwrap());
        req.headers_mut()
            .insert(header::ORIGIN, origin.parse().unwrap());
        req
    };
    let r = send(&app, proxied("127.0.0.1:7878", "http://127.0.0.1:7878")).await;
    assert_eq!(
        r.status,
        StatusCode::NOT_IMPLEMENTED,
        "rewritten Host and Origin"
    );
    let r = send(&app, proxied("localhost:5173", "http://localhost:5173")).await;
    assert_eq!(
        r.status,
        StatusCode::MISDIRECTED_REQUEST,
        "changeOrigin: false"
    );
    let r = send(&app, proxied("127.0.0.1:7878", "http://localhost:5173")).await;
    assert_eq!(
        r.status,
        StatusCode::FORBIDDEN,
        "changeOrigin: true, Origin kept"
    );
}

/// server-api.md §12.3 on the real router with data: a same-origin POST to a data route answers.
#[tokio::test]
#[ignore = "T04: GameData::from_json_dir of the fixture bundle"]
async fn security_checks_on_the_router() {
    let app = router(fixture_state("security"));
    let mut req = request("GET", "/api/meta", None);
    req.headers_mut()
        .insert(header::HOST, "rebind.example:7878".parse().unwrap());
    let r = send(&app, req).await;
    assert_eq!(r.status, StatusCode::MISDIRECTED_REQUEST);
    assert_eq!(r.error().error.key.as_str(), "api.bad_host");

    let body = serde_json::json!({ "input": braton_input(), "slot": "gen0" }).to_string();
    let mut req = request("POST", "/api/candidates", Some(&body));
    req.headers_mut()
        .insert(header::ORIGIN, "http://evil.example".parse().unwrap());
    let r = send(&app, req).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert_eq!(r.error().error.key.as_str(), "api.bad_origin");
    let mut req = request("POST", "/api/candidates", Some(&body));
    req.headers_mut()
        .insert(header::ORIGIN, "http://127.0.0.1:7878".parse().unwrap());
    assert_eq!(send(&app, req).await.status, StatusCode::OK);

    let big = format!(
        "{{\"pad\": \"{}\"}}",
        "x".repeat(wfd_server::security::BODY_LIMIT)
    );
    let r = send(&app, request("POST", "/api/candidates", Some(&big))).await;
    assert_eq!(r.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(r.content_type(), Some(JSON_CONTENT_TYPE));
    assert_eq!(r.error().error.key.as_str(), "api.payload_too_large");
}
