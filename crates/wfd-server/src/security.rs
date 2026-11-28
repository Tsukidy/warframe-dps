//! Middleware of every request (server-api.md §11, §12.2, §12.3). Owner: T11.
//!
//! From the outside in: `TraceLayer` (a span per request: method, path, status, latency), `CatchPanicLayer` (a panic
//! becomes 500 `api.internal { error_id }`, logged with the id), the JSON form of 413 (tower-http's limit answers with
//! an empty body), the Host and Origin guard, and the 1 MB body limit (`RequestBodyLimitLayer`; [`ApiJson`] reports a
//! chunked body over the limit as 413 too).
//!
//! - `Host` must be `127.0.0.1:<port>`, `localhost:<port>` or `[::1]:<port>` (defeats DNS rebinding); otherwise 421
//!   `api.bad_host`. With `--listen ADDR` on a non-loopback address (opt-in LAN use, §1.2 step 4) any IP-literal host
//!   on the port is accepted too: DNS rebinding needs a host name, and the LAN address the browser uses is not known
//!   in advance (CONTRACTS.md, T11).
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
use tower_http::trace::TraceLayer;

use crate::error::{ApiError, JSON_CONTENT_TYPE, new_error_id};

/// Request body limit: 1 MB (server-api.md §12.3).
pub const BODY_LIMIT: usize = 1 << 20;

/// Which `Host` values the server answers (module doc). The port is the bound port: [`crate::serve`] sets it once the
/// listener is bound ([`HostPolicy::set_port`]); before that it is the configured port.
#[derive(Debug)]
pub struct HostPolicy {
    port: AtomicU16,
    lan: bool,
}

impl HostPolicy {
    /// A policy for `port`; `listen` is the `--listen` address (a non-loopback one also allows IP-literal hosts).
    pub fn new(port: u16, listen: Option<IpAddr>) -> Self {
        HostPolicy {
            port: AtomicU16::new(port),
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
        matches!(name.as_str(), "127.0.0.1" | "localhost" | "[::1]")
            || (self.lan
                && name
                    .trim_start_matches('[')
                    .trim_end_matches(']')
                    .parse::<IpAddr>()
                    .is_ok())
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
        .layer(TraceLayer::new_for_http())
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
}
