//! The polite HTTP client (pipeline.md §3.1, after the `PoliteClient` of warframe-connector, `DS:pe` part 2).

use super::{USER_AGENT, is_allowed_host};
use crate::{DatagenError, check_cancel};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

/// The rules of pipeline.md §3.1 as numbers (tests shorten the waits).
#[derive(Debug, Clone, PartialEq)]
pub struct ClientOptions {
    /// Minimum spacing of two requests to one host (§3.1 "at most one request per second per host").
    pub min_interval: Duration,
    /// Retries after the first attempt (§3.1 "at most 3").
    pub max_retries: u32,
    /// Longest `Retry-After` honoured; a longer one is waited for this long (§3.1 "up to 60 s").
    pub max_retry_after: Duration,
    /// Waits without `Retry-After` (§3.1 "exponential back-off 2-4-8 s").
    pub backoff: [Duration; 3],
    /// Connect timeout (§3.1 "connect 10 s").
    pub connect_timeout: Duration,
    /// Read timeout (§3.1 "read 60 s"): the wait for the response headers, and for each read of the body (an idle
    /// timeout: a large body on a slow link is fine as long as data keeps arriving).
    pub read_timeout: Duration,
    /// Longest time to receive one whole body (a guard against a body trickled forever; far above what the largest
    /// input, about 6 MB, needs on a slow link).
    pub max_body_time: Duration,
    /// Largest body accepted (the biggest input, `Modular/data/kitgun` or `Mods.json`, is under 8 MB).
    pub max_body: u64,
    /// Redirects followed, each to an allowed host only.
    pub max_redirects: u32,
}

impl Default for ClientOptions {
    fn default() -> Self {
        ClientOptions {
            min_interval: Duration::from_secs(1),
            max_retries: 3,
            max_retry_after: Duration::from_secs(60),
            backoff: [2, 4, 8].map(Duration::from_secs),
            connect_timeout: Duration::from_secs(10),
            read_timeout: Duration::from_secs(60),
            max_body_time: Duration::from_secs(15 * 60),
            max_body: 256 << 20,
            max_redirects: 5,
        }
    }
}

/// A response the client accepted: `200` with its body, or `304 Not Modified` with an empty body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    /// The status (200 or 304).
    pub status: u16,
    /// `ETag`.
    pub etag: Option<String>,
    /// `Last-Modified`.
    pub last_modified: Option<String>,
    /// The body (empty for 304).
    pub body: Vec<u8>,
}

/// Counters of what the client did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClientStats {
    /// HTTP requests sent (retries included).
    pub requests: u32,
    /// Responses with a body.
    pub downloaded: u32,
    /// `304 Not Modified` responses.
    pub not_modified: u32,
    /// Body bytes received.
    pub bytes: u64,
}

struct State {
    negative: BTreeSet<String>,
    stats: ClientStats,
}

/// The turn-taking of pipeline.md §3.1 ("one request at a time per host; at most one request per second per host"),
/// shared by every [`PoliteClient`] of the process ([`PoliteClient::new`]), so two clients, or two threads using one
/// client, never ask a host at the same time or within the minimum spacing.
#[derive(Debug, Default)]
pub(crate) struct HostGate {
    hosts: Mutex<BTreeMap<String, Arc<HostSlot>>>,
    /// Tests: when each turn was taken, by host (the send times §3.1 spaces; a mock server's receive stamps can be
    /// late under load, so the spacing tests read these; CONTRACTS.md "T19").
    #[cfg(test)]
    pub(crate) sent: Mutex<Vec<(String, Instant)>>,
}

#[derive(Debug, Default)]
struct HostSlot {
    state: Mutex<SlotState>,
    freed: Condvar,
}

#[derive(Debug, Default)]
struct SlotState {
    /// A request to the host is in flight (from its turn to the end of its body).
    busy: bool,
    /// When the last request to the host was sent.
    last: Option<Instant>,
}

/// A host's turn: while it lives no other request goes to that host; dropping it frees the host.
struct Turn {
    slot: Arc<HostSlot>,
}

impl Drop for Turn {
    fn drop(&mut self) {
        let mut st = self.slot.state.lock().unwrap_or_else(|e| e.into_inner());
        st.busy = false;
        drop(st);
        self.slot.freed.notify_one();
    }
}

impl HostGate {
    /// The gate of the process.
    fn process() -> Arc<HostGate> {
        static GATE: OnceLock<Arc<HostGate>> = OnceLock::new();
        Arc::clone(GATE.get_or_init(Default::default))
    }

    /// Waits until no request to `host` is in flight and `min_interval` has passed since the last one was sent, then
    /// takes the turn (cancellable every 50 ms).
    fn turn(
        &self,
        host: &str,
        min_interval: Duration,
        cancel: &AtomicBool,
    ) -> Result<Turn, DatagenError> {
        let slot = Arc::clone(
            self.hosts
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .entry(host.to_owned())
                .or_default(),
        );
        let mut st = slot.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            check_cancel(cancel)?;
            if !st.busy {
                let wait = st
                    .last
                    .map(|t| min_interval.saturating_sub(t.elapsed()))
                    .unwrap_or_default();
                if wait.is_zero() {
                    break;
                }
                // Not busy, but too soon: sleep without holding the lock, then look again.
                drop(st);
                sleep_cancellable(wait.min(Duration::from_millis(50)), cancel)?;
                st = slot.state.lock().unwrap_or_else(|e| e.into_inner());
                continue;
            }
            st = slot
                .freed
                .wait_timeout(st, Duration::from_millis(50))
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        st.busy = true;
        let now = Instant::now();
        st.last = Some(now);
        drop(st);
        #[cfg(test)]
        self.sent
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((host.to_owned(), now));
        Ok(Turn { slot })
    }
}

/// The only way the pipeline reaches the network (pipeline.md §3.1): hosts of [`super::ALLOWED_HOSTS`] only, over
/// HTTPS; one request at a time per host and at most one per second per host, across every client and thread of the
/// process (the clients of [`PoliteClient::new`] share one per-host gate, so the server's repeated checks and
/// refreshes are spaced too); retries on 429, 503, 509 and connection errors, including a connection lost while the
/// body is read (at most 3; `Retry-After` up to 60 s, else 2-4-8 s); every other 4xx fails at once, a 404 is
/// remembered for the client's life (one client per run: [`super::fetch_sources`] and [`super::check_updates`] make
/// a new one per call); the User-Agent [`USER_AGENT`]; connect 10 s, read 60 s (headers, and each read of the body);
/// cancellation checked before every request and during every wait. Proxies come from the environment (`HTTPS_PROXY`, `NO_PROXY`); the TLS roots are
/// those of `SSL_CERT_FILE` when it names a PEM bundle, else the bundled WebPKI roots.
pub struct PoliteClient {
    agent: ureq::Agent,
    opts: ClientOptions,
    gate: Arc<HostGate>,
    /// Extra hosts reachable over plain HTTP: test servers only.
    test_hosts: Vec<String>,
    state: Mutex<State>,
}

impl std::fmt::Debug for PoliteClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PoliteClient")
            .field("opts", &self.opts)
            .finish_non_exhaustive()
    }
}

impl PoliteClient {
    /// The client of pipeline.md §3.1.
    pub fn new() -> Result<PoliteClient, DatagenError> {
        Self::with_options(ClientOptions::default())
    }

    /// The client with other waits and limits (the allow-list is always that of §3.1).
    pub fn with_options(opts: ClientOptions) -> Result<PoliteClient, DatagenError> {
        let tls = tls_config()?;
        let agent = agent(&opts, tls, ureq::Proxy::try_from_env());
        Ok(PoliteClient {
            agent,
            opts,
            gate: HostGate::process(),
            test_hosts: Vec::new(),
            state: Mutex::new(State {
                negative: BTreeSet::new(),
                stats: ClientStats::default(),
            }),
        })
    }

    /// A client for a local test server: `hosts` (`127.0.0.1:port`) are reachable over plain HTTP, no proxy; its own
    /// gate (tests run in parallel).
    #[cfg(test)]
    pub(crate) fn for_test(opts: ClientOptions, hosts: &[String]) -> PoliteClient {
        Self::for_test_with_gate(opts, hosts, Arc::default())
    }

    /// [`Self::for_test`] sharing `gate` with other clients.
    #[cfg(test)]
    pub(crate) fn for_test_with_gate(
        opts: ClientOptions,
        hosts: &[String],
        gate: Arc<HostGate>,
    ) -> PoliteClient {
        let agent = agent(&opts, ureq::tls::TlsConfig::default(), None);
        PoliteClient {
            agent,
            opts,
            gate,
            test_hosts: hosts.to_vec(),
            state: Mutex::new(State {
                negative: BTreeSet::new(),
                stats: ClientStats::default(),
            }),
        }
    }

    /// Whether `other` takes its turns at the same per-host gate.
    #[cfg(test)]
    pub(crate) fn shares_gate_with(&self, other: &PoliteClient) -> bool {
        Arc::ptr_eq(&self.gate, &other.gate)
    }

    /// What the client did so far.
    pub fn stats(&self) -> ClientStats {
        self.lock().stats
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `GET url`: the body of a 200. A 404 is [`DatagenError::Fetch`] with status `404` (and is not asked again in
    /// this client's life); any status other than 200 and the retried ones fails at once.
    pub fn get(&self, url: &str, cancel: &AtomicBool) -> Result<HttpResponse, DatagenError> {
        self.request(url, None, cancel)
    }

    /// `GET url` with `If-None-Match: etag`: a 304 is a [`HttpResponse`] with status 304 and no body.
    pub fn get_if_none_match(
        &self,
        url: &str,
        etag: Option<&str>,
        cancel: &AtomicBool,
    ) -> Result<HttpResponse, DatagenError> {
        self.request(url, etag, cancel)
    }

    /// The host of `url` when the client may contact it: `https` and a host of the allow-list, or a test host.
    fn check_url(&self, url: &str) -> Result<String, DatagenError> {
        let (scheme, rest) = url.split_once("://").ok_or_else(|| DatagenError::Fetch {
            host: "".into(),
            url: url.into(),
            status: "not an absolute URL".into(),
        })?;
        let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let host = authority.rsplit('@').next().unwrap_or_default();
        let test = self.test_hosts.iter().any(|h| h == host);
        let name = host.split(':').next().unwrap_or_default();
        let ok = (scheme == "https" && is_allowed_host(name) && !host.contains(':'))
            || (scheme == "http" && test);
        if ok {
            Ok(host.to_ascii_lowercase())
        } else {
            Err(DatagenError::HostNotAllowed { host: host.into() })
        }
    }

    fn request(
        &self,
        url: &str,
        etag: Option<&str>,
        cancel: &AtomicBool,
    ) -> Result<HttpResponse, DatagenError> {
        let mut url = url.to_owned();
        for _ in 0..=self.opts.max_redirects {
            match self.request_once(&url, etag, cancel)? {
                Outcome::Done(r) => return Ok(r),
                Outcome::Redirect(to) => url = to,
            }
        }
        Err(DatagenError::Fetch {
            host: self.check_url(&url).unwrap_or_default().into(),
            url: url.into(),
            status: "too many redirects".into(),
        })
    }

    fn request_once(
        &self,
        url: &str,
        etag: Option<&str>,
        cancel: &AtomicBool,
    ) -> Result<Outcome, DatagenError> {
        let host = self.check_url(url)?;
        if self.lock().negative.contains(url) {
            return Err(fetch_error(&host, url, "404"));
        }
        let mut attempt = 0u32;
        loop {
            check_cancel(cancel)?;
            let turn = self.gate.turn(&host, self.opts.min_interval, cancel)?;
            let mut req = self.agent.get(url);
            if let Some(e) = etag {
                req = req.header("If-None-Match", e);
            }
            let result = req.call();
            self.lock().stats.requests += 1;
            let retry_wait = match result {
                Ok(mut resp) => {
                    let status = resp.status().as_u16();
                    let header = |name: &str| {
                        resp.headers()
                            .get(name)
                            .and_then(|v| v.to_str().ok())
                            .map(str::to_owned)
                    };
                    match status {
                        200 => {
                            let (etag, last_modified) = (header("etag"), header("last-modified"));
                            match resp
                                .body_mut()
                                .with_config()
                                .limit(self.opts.max_body)
                                .read_to_vec()
                            {
                                Ok(body) => {
                                    let mut st = self.lock();
                                    st.stats.downloaded += 1;
                                    st.stats.bytes += body.len() as u64;
                                    return Ok(Outcome::Done(HttpResponse {
                                        status,
                                        etag,
                                        last_modified,
                                        body,
                                    }));
                                }
                                // The connection broke or stalled while the body arrived: a connection error.
                                Err(e)
                                    if is_connection_error(&e)
                                        && attempt < self.opts.max_retries =>
                                {
                                    self.backoff(attempt)
                                }
                                Err(e) => {
                                    return Err(fetch_error(
                                        &host,
                                        url,
                                        &format!("reading the body: {e}"),
                                    ));
                                }
                            }
                        }
                        304 => {
                            self.lock().stats.not_modified += 1;
                            return Ok(Outcome::Done(HttpResponse {
                                status,
                                etag: header("etag").or_else(|| etag.map(str::to_owned)),
                                last_modified: header("last-modified"),
                                body: Vec::new(),
                            }));
                        }
                        301 | 302 | 303 | 307 | 308 => {
                            let to = header("location").ok_or_else(|| {
                                fetch_error(&host, url, &format!("{status} without Location"))
                            })?;
                            return Ok(Outcome::Redirect(resolve_location(url, &to)));
                        }
                        429 | 503 | 509 => {
                            let after = header("retry-after").and_then(|v| retry_after(&v));
                            if attempt >= self.opts.max_retries {
                                return Err(fetch_error(&host, url, &status.to_string()));
                            }
                            after
                                .map_or(self.backoff(attempt), |d| d.min(self.opts.max_retry_after))
                        }
                        404 => {
                            self.lock().negative.insert(url.to_owned());
                            return Err(fetch_error(&host, url, "404"));
                        }
                        other => return Err(fetch_error(&host, url, &other.to_string())),
                    }
                }
                Err(e) if is_connection_error(&e) => {
                    if attempt >= self.opts.max_retries {
                        return Err(fetch_error(&host, url, &e.to_string()));
                    }
                    self.backoff(attempt)
                }
                Err(e) => return Err(fetch_error(&host, url, &e.to_string())),
            };
            // The host is free while this request waits for its retry.
            drop(turn);
            attempt += 1;
            sleep_cancellable(retry_wait, cancel)?;
        }
    }

    /// The back-off before retry `attempt + 1` (pipeline.md §3.1 "2-4-8 s").
    pub(crate) fn backoff(&self, attempt: u32) -> Duration {
        let b = &self.opts.backoff;
        b[(attempt as usize).min(b.len() - 1)]
    }
}

enum Outcome {
    Done(HttpResponse),
    Redirect(String),
}

fn agent(
    opts: &ClientOptions,
    tls: ureq::tls::TlsConfig,
    proxy: Option<ureq::Proxy>,
) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .user_agent(USER_AGENT)
        .timeout_connect(Some(opts.connect_timeout))
        .timeout_recv_response(Some(opts.read_timeout))
        // §3.1 "read 60 s" is per read (an idle timeout), not a budget for the whole body: `timeout_recv_body` is the
        // total, so it gets the generous `max_body_time` and `timeout_per_read` the 60 s.
        .timeout_per_read(Some(opts.read_timeout))
        .timeout_recv_body(Some(opts.max_body_time))
        .tls_config(tls)
        .proxy(proxy)
        .build();
    ureq::Agent::new_with_config(config)
}

/// TLS roots: the PEM bundle of `SSL_CERT_FILE` when set (a proxy that re-terminates TLS publishes its CA there),
/// else the bundled WebPKI roots.
fn tls_config() -> Result<ureq::tls::TlsConfig, DatagenError> {
    let Some(path) = std::env::var_os("SSL_CERT_FILE") else {
        return Ok(ureq::tls::TlsConfig::default());
    };
    let path = std::path::PathBuf::from(path);
    let pem = match std::fs::read(&path) {
        Ok(p) => p,
        Err(_) => return Ok(ureq::tls::TlsConfig::default()),
    };
    let certs: Vec<_> = ureq::tls::parse_pem(&pem)
        .filter_map(|item| match item {
            Ok(ureq::tls::PemItem::Certificate(c)) => Some(c),
            _ => None,
        })
        .collect();
    if certs.is_empty() {
        return Ok(ureq::tls::TlsConfig::default());
    }
    Ok(ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::new_with_certs(&certs))
        .build())
}

fn is_connection_error(e: &ureq::Error) -> bool {
    matches!(
        e,
        ureq::Error::Io(_)
            | ureq::Error::Timeout(_)
            | ureq::Error::HostNotFound
            | ureq::Error::ConnectionFailed
            | ureq::Error::BodyStalled
    )
}

fn fetch_error(host: &str, url: &str, status: &str) -> DatagenError {
    DatagenError::Fetch {
        host: host.into(),
        url: url.into(),
        status: status.into(),
    }
}

/// `Retry-After`: delay seconds or an HTTP date.
fn retry_after(v: &str) -> Option<Duration> {
    if let Ok(s) = v.trim().parse::<u64>() {
        return Some(Duration::from_secs(s));
    }
    let at = super::time::parse_http_date(v)?;
    Some(at.duration_since(SystemTime::now()).unwrap_or_default())
}

/// An absolute redirect target: `Location` as given when absolute, else resolved against the request's origin.
fn resolve_location(url: &str, location: &str) -> String {
    if location.contains("://") {
        return location.to_owned();
    }
    let (scheme, rest) = url.split_once("://").unwrap_or(("https", url));
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if location.starts_with('/') {
        format!("{scheme}://{host}{location}")
    } else {
        let base = url.rsplit_once('/').map_or(url, |(b, _)| b);
        format!("{base}/{location}")
    }
}

/// Sleeps `d` in slices of at most 50 ms, returning [`DatagenError::Cancelled`] as soon as `cancel` is set.
pub fn sleep_cancellable(d: Duration, cancel: &AtomicBool) -> Result<(), DatagenError> {
    let end = Instant::now() + d;
    loop {
        check_cancel(cancel)?;
        let now = Instant::now();
        if now >= end {
            return Ok(());
        }
        std::thread::sleep((end - now).min(Duration::from_millis(50)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_list_and_scheme() {
        let c = PoliteClient::new().unwrap();
        for ok in [
            "https://wiki.warframe.com/api.php?x=1",
            "https://content.warframe.com/PublicExport/index_en.txt.lzma",
            "https://raw.githubusercontent.com/WFCD/warframe-items/v1/data/json/Mods.json",
            "https://registry.npmjs.org/@wfcd/items",
        ] {
            assert!(c.check_url(ok).is_ok(), "{ok}");
        }
        for bad in [
            "http://wiki.warframe.com/api.php",
            "https://api.github.com/repos",
            "https://origin.warframe.com/PublicExport/index_en.txt.lzma",
            "https://wiki.warframe.com.evil.example/x",
            "https://user@evil.example/",
            "https://wiki.warframe.com:8443/x",
            "http://127.0.0.1:8080/x",
        ] {
            assert!(
                matches!(c.check_url(bad), Err(DatagenError::HostNotAllowed { .. })),
                "{bad}"
            );
        }
        let cancel = AtomicBool::new(false);
        assert!(matches!(
            c.get("https://api.github.com/", &cancel),
            Err(DatagenError::HostNotAllowed { .. })
        ));
        assert_eq!(c.stats().requests, 0, "a refused host is never contacted");
    }

    #[test]
    fn retry_after_forms_and_locations() {
        assert_eq!(retry_after("7"), Some(Duration::from_secs(7)));
        assert_eq!(
            retry_after("Wed, 21 Oct 2015 07:28:00 GMT"),
            Some(Duration::ZERO)
        );
        assert_eq!(retry_after("soon"), None);
        assert_eq!(resolve_location("https://a.b/x/y?z", "/q"), "https://a.b/q");
        assert_eq!(resolve_location("https://a.b/x/y", "w"), "https://a.b/x/w");
        assert_eq!(
            resolve_location("https://a.b/x", "https://c.d/e"),
            "https://c.d/e"
        );
    }
}
