//! The middleware of server-api.md §11 and §12.3 and the fallbacks of §3 (`GET /*`, 404 `api.not_found`) on a router
//! that needs no game data (work-breakdown.md T11 acceptance: 421/403/413 security tests, placeholder page served
//! without `frontend/dist`). The same checks on the real router are in `tests/routes.rs` (they need T04's loaders).

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use axum::response::Response;
use axum::routing::{get, post};
use http_body_util::BodyExt;
use tower::ServiceExt;
use wfd_model::MsgArg;
use wfd_model::api::ErrorResponse;
use wfd_server::error::{JSON_CONTENT_TYPE, ok_json};
use wfd_server::extract::ApiJson;
use wfd_server::security::{BODY_LIMIT, HostPolicy, secure};
use wfd_server::web;

async fn echo(ApiJson(v): ApiJson<serde_json::Value>) -> Response {
    ok_json(&v)
}

async fn boom() -> &'static str {
    panic!("handler bug")
}

fn app() -> Router {
    let r = Router::new()
        .route("/api/echo", post(echo))
        .route("/api/boom", get(boom))
        .fallback(web::fallback)
        .method_not_allowed_fallback(web::method_not_allowed);
    secure(r, Arc::new(HostPolicy::new(7878, None)))
}

async fn send(req: Request<Body>) -> (StatusCode, HeaderMap, Vec<u8>) {
    let res = app().oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, headers, body)
}

fn req(method: &str, uri: &str, host: Option<&str>) -> axum::http::request::Builder {
    let b = Request::builder()
        .method(Method::from_bytes(method.as_bytes()).unwrap())
        .uri(uri);
    match host {
        Some(h) => b.header(header::HOST, h),
        None => b,
    }
}

fn error(body: &[u8]) -> ErrorResponse {
    serde_json::from_slice(body).unwrap_or_else(|e| {
        panic!(
            "not an ErrorResponse ({e}): {:?}",
            String::from_utf8_lossy(body)
        )
    })
}

#[tokio::test]
async fn foreign_hosts_are_misdirected() {
    for host in [
        Some("rebind.example:7878"),
        Some("127.0.0.1:7879"),
        Some("192.168.1.20:7878"),
        Some("localhost"),
        None,
    ] {
        let (status, headers, body) =
            send(req("GET", "/api/echo", host).body(Body::empty()).unwrap()).await;
        assert_eq!(status, StatusCode::MISDIRECTED_REQUEST, "{host:?}");
        assert_eq!(headers[header::CONTENT_TYPE], JSON_CONTENT_TYPE);
        let e = error(&body);
        assert_eq!(e.error.key.as_str(), "api.bad_host", "{host:?}");
        assert_eq!(
            e.error.args.get("host"),
            Some(&MsgArg::Str(host.unwrap_or_default().into()))
        );
    }
    for host in ["127.0.0.1:7878", "localhost:7878", "[::1]:7878"] {
        let (status, _, body) = send(
            req("POST", "/api/echo", Some(host))
                .body(Body::from("[1]"))
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{host}");
        assert_eq!(body, b"[1]");
    }
}

#[tokio::test]
async fn foreign_origins_are_forbidden_on_non_get_requests() {
    let post = |origin: Option<&str>| {
        let mut b = req("POST", "/api/echo", Some("127.0.0.1:7878"));
        if let Some(o) = origin {
            b = b.header(header::ORIGIN, o);
        }
        b.body(Body::from("{}")).unwrap()
    };
    for origin in [
        "http://evil.example",
        "http://127.0.0.1:7879",
        "https://127.0.0.1:7878",
        "null",
    ] {
        let (status, _, body) = send(post(Some(origin))).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{origin}");
        let e = error(&body);
        assert_eq!(e.error.key.as_str(), "api.bad_origin");
        assert_eq!(
            e.error.args.get("origin"),
            Some(&MsgArg::Str(origin.into()))
        );
    }
    assert_eq!(
        send(post(Some("http://127.0.0.1:7878"))).await.0,
        StatusCode::OK
    );
    assert_eq!(send(post(None)).await.0, StatusCode::OK);
    // GET requests are not checked (a page on another origin can only read what CORS allows, and no CORS headers
    // are sent).
    let (status, headers, _) = send(
        req("GET", "/", Some("127.0.0.1:7878"))
            .header(header::ORIGIN, "http://evil.example")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).is_none());
}

#[tokio::test]
async fn bodies_over_one_megabyte_are_rejected_as_json() {
    let big = format!("[\"{}\"]", "x".repeat(BODY_LIMIT));
    // With Content-Length: tower-http answers before the handler; the JSON form replaces its empty body.
    let with_length = req("POST", "/api/echo", Some("127.0.0.1:7878"))
        .header(header::CONTENT_LENGTH, big.len())
        .body(Body::from(big.clone()))
        .unwrap();
    // Without Content-Length (a streamed body of unknown size): the extractor stops at the limit.
    let (mut tx, body) =
        http_body_util::channel::Channel::<axum::body::Bytes, std::io::Error>::new(4);
    let chunks: Vec<axum::body::Bytes> = big
        .as_bytes()
        .chunks(64 * 1024)
        .map(axum::body::Bytes::copy_from_slice)
        .collect();
    tokio::spawn(async move {
        for c in chunks {
            if tx.send_data(c).await.is_err() {
                break;
            }
        }
    });
    let streamed = req("POST", "/api/echo", Some("127.0.0.1:7878"))
        .body(Body::new(body))
        .unwrap();
    for r in [with_length, streamed] {
        let (status, headers, body) = send(r).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(headers[header::CONTENT_TYPE], JSON_CONTENT_TYPE);
        let e = error(&body);
        assert_eq!(e.error.key.as_str(), "api.payload_too_large");
        assert_eq!(
            e.error.args.get("limit"),
            Some(&MsgArg::Num(BODY_LIMIT as f64))
        );
    }
    // Just under the limit passes.
    let ok = format!("[\"{}\"]", "x".repeat(BODY_LIMIT - 10));
    let (status, _, _) = send(
        req("POST", "/api/echo", Some("127.0.0.1:7878"))
            .body(Body::from(ok))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_panicking_handler_is_an_internal_error_with_an_id() {
    let (status, headers, body) = send(
        req("GET", "/api/boom", Some("127.0.0.1:7878"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(headers[header::CONTENT_TYPE], JSON_CONTENT_TYPE);
    let e = error(&body);
    assert_eq!(e.error.key.as_str(), "api.internal");
    let Some(MsgArg::Str(id)) = e.error.args.get("error_id") else {
        panic!("error_id missing: {e:?}")
    };
    assert!(id.starts_with("e-") && id.len() == 14, "{id}");
}

/// Without `frontend/dist` (as in `cargo test`) every non-`/api` GET path serves the placeholder page; unknown `/api`
/// paths and non-GET requests outside `/api` are 404 `api.not_found` as JSON.
#[tokio::test]
async fn placeholder_page_and_unknown_routes() {
    for uri in ["/", "/optimizer", "/data", "/about"] {
        let (status, headers, body) = send(
            req("GET", uri, Some("127.0.0.1:7878"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert_eq!(headers[header::CONTENT_TYPE], "text/html; charset=utf-8");
        assert_eq!(headers[header::CACHE_CONTROL], "no-cache");
        let text = String::from_utf8(body).unwrap();
        if web::is_placeholder() {
            assert!(text.contains(web::PLACEHOLDER_MARKER), "{uri}");
            assert!(text.contains("npm --prefix frontend run build"), "{uri}");
        } else {
            assert!(text.contains("<html"), "{uri}");
        }
    }
    for (method, uri) in [
        ("GET", "/api"),
        ("GET", "/api/nope"),
        ("POST", "/not-api"),
        ("DELETE", "/"),
        ("GET", "/api/echo"),
    ] {
        let (status, headers, body) = send(
            req(method, uri, Some("127.0.0.1:7878"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}");
        assert_eq!(headers[header::CONTENT_TYPE], JSON_CONTENT_TYPE);
        let e = error(&body);
        assert_eq!(e.error.key.as_str(), "api.not_found");
        assert_eq!(
            e.error.args.get("id"),
            Some(&MsgArg::Str(format!("{method} {uri}").into()))
        );
    }
}
