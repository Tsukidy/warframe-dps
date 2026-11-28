//! Middleware of every request (server-api.md §11, §12.2, §12.3). Owner: T11.
//!
//! From the outside in: `TraceLayer` (a span per request at `info`, §12.2: method, path, status, latency), `CatchPanicLayer` (a panic
//! becomes 500 `api.internal { error_id }`, logged with the id), the JSON form of 413 (tower-http's limit answers with
//! an empty body), the Host and Origin guard, and the 1 MB body limit (`RequestBodyLimitLayer`; [`ApiJson`] reports a
//! chunked body over the limit as 413 too).
//!
//! - `Host` must be `127.0.0.1:<port>`, `localhost:<port>` or `[::1]:<port>` (defeats DNS rebinding); otherwise 421
//!   `api.bad_host`. The `--listen` address itself (`--listen 127.0.0.2` prints and opens `http://127.0.0.2:<port>/`)
//!   is accepted too. With `--listen ADDR` on a non-loopback address (opt-in LAN use, §1.2 step 4) any IP-literal host
//!   on the port is accepted: DNS rebinding needs a host name, and the LAN address the browser uses is not known in
//!   advance (CONTRACTS.md, T11-2).
//!
//! The Vite dev server (`npm run dev`, server-api.md §10 "Development") reaches these checks through its proxy, which
//! must therefore forward `/api` with the target's `Host` and `Origin` (CONTRACTS.md, T11-9).
//! - Non-GET requests (HEAD counts as GET) must carry no `Origin` or the same origin, `http://<Host>`; otherwise 403
//!   `api.bad_origin`. No CORS headers are sent.
//!
//! [`ApiJson`]: crate::extract::ApiJson

use std::any::Any;
use std::net::IpAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU16, Ordering};

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::error::{ApiError, JSON_CONTENT_TYPE, new_error_id};

/// Request body limit: 1 MB (server-api.md §12.3).
pub const BODY_LIMIT: usize = 1 << 20;

/// Which `Host` values the server answers (module doc). The port is the bound port: [`crate::serve`] sets it once the
/// listener is bound ([`HostPolicy::set_port`]); before that it is the configured port.
#[derive(Debug)]
pub struct HostPolicy {
    port: AtomicU16,
    listen: Option<IpAddr>,
    lan: bool,
}

impl HostPolicy {
    /// A policy for `port`; `listen` is the `--listen` address (allowed as a host itself; a non-loopback one also
    /// allows every IP-literal host).
    pub fn new(port: u16, listen: Option<IpAddr>) -> Self {
        HostPolicy {
            port: AtomicU16::new(port),
            listen,
            lan: listen.is_some_and(|ip| !ip.is_loopback()),
        }
    }

    /// Records the bound port.
    pub fn set_port(&self, port: u16) {
        self.port.store(port, Ordering::Relaxed);
    }

    /// The port hosts must name.
    pub fn port(&self) -> u16 {
        self.port.load(Ordering::Relaxed)
    }

    /// Whether a `Host` header value is one of this server's addresses.
    pub fn allows_host(&self, host: &str) -> bool {
        let Some((name, port)) = split_host(host) else {
            return false;
        };
        if port != self.port() {
            return false;
        }
        let name = name.to_ascii_lowercase();
        if matches!(name.as_str(), "127.0.0.1" | "localhost" | "[::1]") {
            return true;
        }
        // An IP literal: IPv6 only in brackets (`split_host` refuses a bare one).
        let ip = match name.strip_prefix('[') {
            Some(v6) => v6.strip_suffix(']').and_then(|a| a.parse::<IpAddr>().ok()),
            None => name.parse::<std::net::Ipv4Addr>().ok().map(IpAddr::V4),
        };
        ip.is_some_and(|ip| self.lan || Some(ip) == self.listen)
    }
}

/// `host[:port]` → (host, port); a missing port is 80 (RFC 9110 §4.2.1). IPv6 literals keep their brackets.
fn split_host(host: &str) -> Option<(&str, u16)> {
    let host = host.trim();
    if host.is_empty() {
        return None;
    }
    let (name, port) = if host.starts_with('[') {
        let end = host.find(']')?;
        let (name, rest) = host.split_at(end + 1);
        match rest {
            "" => (name, None),
            r => (name, Some(r.strip_prefix(':')?)),
        }
    } else {
        match host.rsplit_once(':') {
            Some((n, p)) if !n.contains(':') => (n, Some(p)),
            Some(_) => return None,
            None => (host, None),
        }
    };
    let port = match port {
        Some(p) => p.parse().ok()?,
        None => 80,
    };
    Some((name, port))
}

/// Wraps a router (with its state) in the middleware of the module doc.
pub fn secure(router: Router, policy: Arc<HostPolicy>) -> Router {
    router
        .layer(RequestBodyLimitLayer::new(BODY_LIMIT))
        .layer(middleware::from_fn_with_state(policy, guard))
        .layer(middleware::map_response(json_payload_too_large))
        .layer(CatchPanicLayer::custom(panic_response))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
}

/// The Host and Origin checks (module doc).
async fn guard(State(policy): State<Arc<HostPolicy>>, req: Request, next: Next) -> Response {
    let host = req
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
        .or_else(|| req.uri().authority().map(|a| a.as_str().to_owned()));
    let Some(host) = host.filter(|h| policy.allows_host(h)) else {
        let shown = req
            .headers()
            .get(header::HOST)
            .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
            .unwrap_or_default();
        return ApiError::bad_host(&shown).into_response();
    };
    if req.method() != Method::GET
        && req.method() != Method::HEAD
        && let Some(origin) = req.headers().get(header::ORIGIN)
    {
        let origin = String::from_utf8_lossy(origin.as_bytes()).into_owned();
        if !origin.eq_ignore_ascii_case(&format!("http://{host}")) {
            return ApiError::bad_origin(&origin).into_response();
        }
    }
    next.run(req).await
}

/// tower-http's 413 carries no body; every non-2xx response of the API is JSON (server-api.md §2).
async fn json_payload_too_large(res: Response) -> Response {
    let json = res
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|v| v.as_bytes() == JSON_CONTENT_TYPE.as_bytes());
    if res.status() == StatusCode::PAYLOAD_TOO_LARGE && !json {
        ApiError::payload_too_large(BODY_LIMIT).into_response()
    } else {
        res
    }
}

/// 500 `api.internal { error_id }` for a panicking handler, logged with the id (server-api.md §11).
fn panic_response(err: Box<dyn Any + Send + 'static>) -> Response {
    let message = err
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| err.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-string panic payload".to_owned());
    let error_id = new_error_id();
    tracing::error!(error_id, panic = %message, "handler panicked");
    ApiError::internal(&error_id).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_hosts_on_the_bound_port() {
        let p = HostPolicy::new(7878, None);
        for ok in [
            "127.0.0.1:7878",
            "localhost:7878",
            "LOCALHOST:7878",
            "[::1]:7878",
        ] {
            assert!(p.allows_host(ok), "{ok}");
        }
        for bad in [
            "127.0.0.1:7879",
            "127.0.0.1",
            "evil.example:7878",
            "localhost.evil.example:7878",
            "192.168.1.20:7878",
            "[::1]",
            "[::1]x:7878",
            "::1:7878",
            "",
        ] {
            assert!(!p.allows_host(bad), "{bad}");
        }
        p.set_port(40001);
        assert_eq!(p.port(), 40001);
        assert!(p.allows_host("127.0.0.1:40001") && !p.allows_host("127.0.0.1:7878"));
    }

    #[test]
    fn lan_listening_allows_ip_literals_only() {
        let p = HostPolicy::new(7878, Some("0.0.0.0".parse().unwrap()));
        assert!(p.allows_host("192.168.1.20:7878"));
        assert!(p.allows_host("[fe80::1]:7878"));
        assert!(!p.allows_host("rebind.example:7878"));
        assert!(!p.allows_host("192.168.1.20:80"));
        let p = HostPolicy::new(7878, Some("127.0.0.1".parse().unwrap()));
        assert!(!p.allows_host("192.168.1.20:7878"));
    }

    /// §12.2: every request leaves an `info` record with method, path, status and latency (the default `log.level`).
    #[tokio::test(flavor = "current_thread")]
    async fn requests_are_logged_at_info() {
        use std::io::Write;
        use tower::ServiceExt;
        use tracing_subscriber::layer::SubscriberExt;

        #[derive(Clone, Default)]
        struct Buf(Arc<std::sync::Mutex<Vec<u8>>>);
        impl Write for Buf {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(b);
                Ok(b.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let buf = Buf::default();
        let writer = buf.clone();
        let subscriber = tracing_subscriber::registry()
            .with(tracing_subscriber::EnvFilter::new("info"))
            .with(
                tracing_subscriber::fmt::layer()
                    .with_ansi(false)
                    .with_writer(move || writer.clone()),
            );
        let _guard = tracing::subscriber::set_default(subscriber);
        let app = secure(
            Router::new().route("/api/ping", axum::routing::get(|| async { "pong" })),
            Arc::new(HostPolicy::new(7878, None)),
        );
        let req = axum::http::Request::get("/api/ping")
            .header(header::HOST, "127.0.0.1:7878")
            .body(axum::body::Body::empty())
            .unwrap();
        assert_eq!(app.oneshot(req).await.unwrap().status(), StatusCode::OK);
        let log = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
        assert!(log.contains("INFO"), "{log}");
        assert!(
            log.contains("method=GET") && log.contains("uri=/api/ping"),
            "{log}"
        );
        assert!(
            log.contains("status=200") && log.contains("latency="),
            "{log}"
        );
    }

    /// `--listen 127.0.0.2`: the printed URL's host is accepted, other loopback addresses are not.
    #[test]
    fn the_listen_address_is_a_host() {
        let p = HostPolicy::new(7878, Some("127.0.0.2".parse().unwrap()));
        assert!(p.allows_host("127.0.0.2:7878"));
        assert!(p.allows_host("127.0.0.1:7878") && p.allows_host("localhost:7878"));
        assert!(!p.allows_host("127.0.0.3:7878"));
        assert!(!p.allows_host("127.0.0.2:7879"));
        let p = HostPolicy::new(7878, Some("::1".parse().unwrap()));
        assert!(p.allows_host("[::1]:7878") && !p.allows_host("[::2]:7878"));
        assert!(!HostPolicy::new(7878, None).allows_host("127.0.0.2:7878"));
    }
}
