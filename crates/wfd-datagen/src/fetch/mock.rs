//! A local HTTP server for the fetch tests (no network): a tiny HTTP/1.1 responder on `127.0.0.1`, and
//! [`FakeUpstream`], which serves the four upstream endpoints of pipeline.md §3.2 from memory.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// A request the server received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MockRequest {
    /// Path and query, as sent.
    pub target: String,
    /// Header name (lowercase) → value.
    pub headers: BTreeMap<String, String>,
    /// When the server read it.
    pub at: Instant,
}

impl MockRequest {
    /// The path without the query.
    pub fn path(&self) -> &str {
        self.target.split('?').next().unwrap_or_default()
    }

    /// The decoded query parameters.
    pub fn query(&self) -> BTreeMap<String, String> {
        self.target
            .split_once('?')
            .map(|(_, q)| q)
            .unwrap_or_default()
            .split('&')
            .filter(|kv| !kv.is_empty())
            .map(|kv| {
                let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
                (decode(k), decode(v))
            })
            .collect()
    }
}

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(x) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(x);
            i += 3;
            continue;
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A response to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MockResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// Close the connection without answering (a connection reset as the client sees it).
    pub hang_up: bool,
    /// Send the body in pieces of this many bytes with this pause before each.
    pub trickle: Option<(usize, Duration)>,
}

impl MockResponse {
    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        MockResponse {
            status: 200,
            headers: Vec::new(),
            body: body.into(),
            hang_up: false,
            trickle: None,
        }
    }
    pub fn status(status: u16) -> Self {
        MockResponse {
            status,
            headers: Vec::new(),
            body: Vec::new(),
            hang_up: false,
            trickle: None,
        }
    }
    /// A response that closes the connection without a status line.
    pub fn hang_up() -> Self {
        MockResponse {
            hang_up: true,
            ..Self::status(500)
        }
    }
    /// The body sent `chunk` bytes at a time, each after `pause`.
    pub fn trickled(mut self, chunk: usize, pause: Duration) -> Self {
        self.trickle = Some((chunk.max(1), pause));
        self
    }
    pub fn header(mut self, k: &str, v: &str) -> Self {
        self.headers.push((k.into(), v.into()));
        self
    }
}

type Handler = dyn Fn(&MockRequest) -> MockResponse + Send + Sync;

/// The server; it stops when dropped.
pub(crate) struct MockServer {
    addr: String,
    requests: Arc<Mutex<Vec<MockRequest>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl MockServer {
    pub fn start(
        handler: impl Fn(&MockRequest) -> MockResponse + Send + Sync + 'static,
    ) -> MockServer {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let handler: Arc<Handler> = Arc::new(handler);
        let thread = {
            let (requests, stop) = (Arc::clone(&requests), Arc::clone(&stop));
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = stream else { continue };
                    // One thread per connection, so a slow answer does not hold up the next request.
                    let (handler, requests) = (Arc::clone(&handler), Arc::clone(&requests));
                    std::thread::spawn(move || serve(stream, &*handler, &requests));
                }
            })
        };
        MockServer {
            addr,
            requests,
            stop,
            thread: Some(thread),
        }
    }

    /// `127.0.0.1:port`.
    pub fn host(&self) -> String {
        self.addr.clone()
    }

    /// `http://127.0.0.1:port<path>`.
    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }

    /// The requests so far.
    pub fn requests(&self) -> Vec<MockRequest> {
        self.requests.lock().unwrap().clone()
    }

    /// Forgets the requests so far.
    pub fn clear(&self) {
        self.requests.lock().unwrap().clear();
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(&self.addr);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn serve(mut stream: TcpStream, handler: &Handler, requests: &Mutex<Vec<MockRequest>>) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    let text = String::from_utf8_lossy(&buf);
    let mut lines = text.split("\r\n");
    let target = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .unwrap_or("/")
        .to_owned();
    let headers = lines
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_owned()))
        .collect();
    let req = MockRequest {
        target,
        headers,
        at: Instant::now(),
    };
    requests.lock().unwrap().push(req.clone());
    let resp = handler(&req);
    if resp.hang_up {
        let _ = stream.shutdown(std::net::Shutdown::Both);
        return;
    }
    let mut head = format!(
        "HTTP/1.1 {} X\r\nContent-Length: {}\r\nConnection: close\r\n",
        resp.status,
        resp.body.len()
    );
    for (k, v) in &resp.headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    match resp.trickle {
        None => {
            let _ = stream.write_all(&resp.body);
        }
        Some((chunk, pause)) => {
            for piece in resp.body.chunks(chunk) {
                let _ = stream.flush();
                std::thread::sleep(pause);
                if stream.write_all(piece).is_err() {
                    return;
                }
            }
        }
    }
    let _ = stream.flush();
}

/// One revision of a fake wiki module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FakeRevision {
    pub revid: u32,
    pub timestamp: String,
    pub content: String,
}

/// The state behind [`FakeUpstream`]; tests change it between runs.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeState {
    /// Title → revisions, oldest first (the last one is the latest).
    pub wiki: BTreeMap<String, Vec<FakeRevision>>,
    /// At most this many pages with content per API answer (the result-size limit); `None` = all.
    pub content_limit: Option<usize>,
    /// Answer the next N API calls with `maxlag`.
    pub maxlag: u32,
    /// The decompressed index text and its ETag and Last-Modified.
    pub index_text: String,
    pub index_etag: String,
    pub index_last_modified: String,
    /// Index line → manifest bytes.
    pub manifests: BTreeMap<String, Vec<u8>>,
    /// Tag → file → bytes.
    pub wfcd: BTreeMap<String, BTreeMap<String, Vec<u8>>>,
    /// The npm `latest` version.
    pub npm_latest: String,
}

/// Fake upstream on a [`MockServer`]: `/api.php` (MediaWiki), `/pe/` (Public Export), `/wfcd/` (raw files),
/// `/npm/dist-tags`.
pub(crate) struct FakeUpstream {
    pub state: Arc<Mutex<FakeState>>,
    pub server: MockServer,
}

impl FakeUpstream {
    /// A fake with every module of `WIKI_MODULES` (revid 1000 + i), every manifest of `PE_MANIFESTS`, every WFCD file
    /// at `v1.0.0`.
    pub fn start() -> FakeUpstream {
        let mut st = FakeState::default();
        for (i, t) in crate::wiki::WIKI_MODULES.iter().enumerate() {
            st.wiki.insert(
                (*t).to_owned(),
                vec![FakeRevision {
                    revid: 1000 + i as u32,
                    timestamp: "2026-11-20T00:00:00Z".into(),
                    content: format!("return {{ n = {i} }}"),
                }],
            );
        }
        let mut lines = Vec::new();
        for (i, m) in crate::pe::PE_MANIFESTS.iter().enumerate() {
            let line = format!("{m}!00_hash{i}+x");
            st.manifests
                .insert(line.clone(), format!("{{\"m\": {i}}}").into_bytes());
            lines.push(line);
        }
        lines.push("ExportOther_en.json!00_other".into());
        st.index_text = lines.join("\r\n") + "\r\n";
        st.index_etag = "\"etag-1\"".into();
        st.index_last_modified = "Wed, 28 Oct 2026 17:14:19 GMT".into();
        let files = crate::wfcd::WFCD_FILES
            .iter()
            .map(|f| ((*f).to_owned(), format!("[\"{f}\"]").into_bytes()))
            .collect();
        st.wfcd.insert("v1.0.0".into(), files);
        st.npm_latest = "1.0.0".into();
        let state = Arc::new(Mutex::new(st));
        let s2 = Arc::clone(&state);
        let server = MockServer::start(move |req| handle(&mut s2.lock().unwrap(), req));
        FakeUpstream { state, server }
    }

    /// The endpoints of this fake.
    pub fn upstream(&self) -> super::Upstream {
        super::Upstream {
            wiki_api: self.server.url("/api.php"),
            wiki_pages: self.server.url("/w/"),
            pe_base: self.server.url("/pe/"),
            wfcd_raw_base: self.server.url("/wfcd/"),
            npm_dist_tags: self.server.url("/npm/dist-tags"),
        }
    }

    /// A polite client for this fake with short waits.
    pub fn client(&self) -> super::PoliteClient {
        super::PoliteClient::for_test(fast_options(), &[self.server.host()])
    }

    /// Adds a new latest revision of `title`.
    pub fn bump(&self, title: &str, content: &str) -> u32 {
        let mut st = self.state.lock().unwrap();
        let revs = st.wiki.get_mut(title).unwrap();
        let revid = revs.last().unwrap().revid + 100;
        revs.push(FakeRevision {
            revid,
            timestamp: "2026-11-27T00:00:00Z".into(),
            content: content.into(),
        });
        revid
    }

    /// Requests whose path starts with `prefix`.
    pub fn count(&self, prefix: &str) -> usize {
        self.server
            .requests()
            .iter()
            .filter(|r| r.path().starts_with(prefix))
            .count()
    }
}

/// Client options for tests: no spacing, millisecond back-off.
pub(crate) fn fast_options() -> super::ClientOptions {
    super::ClientOptions {
        min_interval: std::time::Duration::ZERO,
        backoff: [std::time::Duration::from_millis(5); 3],
        ..Default::default()
    }
}

fn json(v: serde_json::Value) -> MockResponse {
    MockResponse::ok(serde_json::to_vec(&v).unwrap()).header("Content-Type", "application/json")
}

fn handle(st: &mut FakeState, req: &MockRequest) -> MockResponse {
    let path = req.path().to_owned();
    if path == "/api.php" {
        return api(st, req);
    }
    if path == "/npm/dist-tags" {
        return json(serde_json::json!({ "latest": st.npm_latest }));
    }
    if path == "/pe/index_en.txt.lzma" {
        if req.headers.get("if-none-match") == Some(&st.index_etag) {
            return MockResponse::status(304).header("ETag", &st.index_etag);
        }
        let mut lz = Vec::new();
        lzma_rs::lzma_compress(&mut std::io::Cursor::new(st.index_text.as_bytes()), &mut lz)
            .unwrap();
        return MockResponse::ok(lz)
            .header("ETag", &st.index_etag)
            .header("Last-Modified", &st.index_last_modified);
    }
    if let Some(line) = path.strip_prefix("/pe/Manifest/") {
        return st
            .manifests
            .get(line)
            .map_or(MockResponse::status(404), |b| MockResponse::ok(b.clone()));
    }
    if let Some(rest) = path.strip_prefix("/wfcd/") {
        let mut parts = rest.splitn(2, "/data/json/");
        let (tag, file) = (
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
        );
        return st
            .wfcd
            .get(tag)
            .and_then(|f| f.get(file))
            .map_or(MockResponse::status(404), |b| MockResponse::ok(b.clone()));
    }
    MockResponse::status(404)
}

fn api(st: &mut FakeState, req: &MockRequest) -> MockResponse {
    let q = req.query();
    assert_eq!(
        q.get("maxlag").map(String::as_str),
        Some("5"),
        "maxlag=5 on every API call (pipeline.md §3.1)"
    );
    assert_eq!(q.get("formatversion").map(String::as_str), Some("2"));
    if st.maxlag > 0 {
        st.maxlag -= 1;
        return json(
            serde_json::json!({ "error": { "code": "maxlag", "info": "Waiting for a replica: 6 seconds lagged" } }),
        );
    }
    let with_content = q.get("rvprop").is_some_and(|p| p.contains("content"));
    let mut pages = Vec::new();
    let mut badrevids = serde_json::Map::new();
    let mut emitted = 0usize;
    let mut truncated = false;
    let mut page = |title: &str, rev: &FakeRevision, pages: &mut Vec<serde_json::Value>| {
        let mut r =
            serde_json::json!({ "revid": rev.revid, "parentid": 0, "timestamp": rev.timestamp });
        if with_content {
            if st.content_limit.is_some_and(|l| emitted >= l) {
                truncated = true;
                pages.push(serde_json::json!({ "pageid": 1, "ns": 828, "title": title }));
                return;
            }
            emitted += 1;
            r["slots"] = serde_json::json!({ "main": { "contentmodel": "Scribunto", "content": rev.content } });
        }
        pages.push(serde_json::json!({ "pageid": 1, "ns": 828, "title": title, "revisions": [r] }));
    };
    if let Some(ids) = q.get("revids") {
        for id in ids.split('|') {
            let id: u32 = id.parse().unwrap();
            let found = st.wiki.iter().find_map(|(t, revs)| {
                revs.iter()
                    .find(|r| r.revid == id)
                    .map(|r| (t.clone(), r.clone()))
            });
            match found {
                Some((t, r)) => page(&t, &r, &mut pages),
                None => {
                    badrevids.insert(
                        id.to_string(),
                        serde_json::json!({ "revid": id, "missing": true }),
                    );
                }
            }
        }
    } else if let Some(titles) = q.get("titles") {
        for t in titles.split('|') {
            match st.wiki.get(t).and_then(|r| r.last()).cloned() {
                Some(r) => page(t, &r, &mut pages),
                None => pages.push(serde_json::json!({ "ns": 828, "title": t, "missing": true })),
            }
        }
    }
    let mut out = serde_json::json!({ "batchcomplete": !truncated, "query": { "pages": pages } });
    if !badrevids.is_empty() {
        out["query"]["badrevids"] = serde_json::Value::Object(badrevids);
    }
    if truncated {
        out["continue"] = serde_json::json!({ "rvcontinue": "x", "continue": "||" });
        out["warnings"] = serde_json::json!({ "result": { "warnings": "This result was truncated because it would otherwise be larger than the limit of 8,388,608 bytes." } });
    }
    json(out)
}
