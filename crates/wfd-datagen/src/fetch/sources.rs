//! The three fetchers (pipeline.md §3.2): newest inputs ([`LockMode::Latest`](crate::LockMode::Latest)) and pinned
//! inputs (the lock file: wiki by revid, Public Export by content hash, WFCD at the tag).

use super::cache::{SourceCache, StoreMeta, sha256_hex, strip_sha};
use super::client::{PoliteClient, sleep_cancellable};
use super::lock::{PePin, SourcesLock, WfcdPin, WikiPin};
use super::time::http_date_to_rfc3339;
use crate::pe::{PE_INDEX, PE_MANIFESTS, PeIndex};
use crate::wfcd::{WFCD_FILES, tag_of_version};
use crate::wiki::{WIKI_MODULES, cache_file_name};
use crate::{DatagenError, PipelineStep, Progress, SourceKind, check_cancel};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use wfd_model::message::DataKey;

/// The upstream endpoints (pipeline.md §3.2). [`Upstream::default`] is the real one; tests point it at a local
/// server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upstream {
    /// The MediaWiki API (`https://wiki.warframe.com/api.php`).
    pub wiki_api: String,
    /// Canonical page URLs of module revisions (`https://wiki.warframe.com/w/`; cache index keys only).
    pub wiki_pages: String,
    /// The Public Export base (`https://content.warframe.com/PublicExport/`).
    pub pe_base: String,
    /// WFCD raw files (`https://raw.githubusercontent.com/WFCD/warframe-items/`).
    pub wfcd_raw_base: String,
    /// The npm dist-tags of `@wfcd/items`.
    pub npm_dist_tags: String,
}

impl Default for Upstream {
    fn default() -> Self {
        Upstream {
            wiki_api: crate::wiki::WIKI_API_URL.into(),
            wiki_pages: "https://wiki.warframe.com/w/".into(),
            pe_base: crate::pe::PE_BASE_URL.into(),
            wfcd_raw_base: crate::wfcd::WFCD_RAW_BASE.into(),
            npm_dist_tags: crate::wfcd::WFCD_DIST_TAGS_URL.into(),
        }
    }
}

/// Titles per MediaWiki query (pipeline.md §3.1 "≤ 50 titles per request").
pub const WIKI_BATCH: usize = 50;

/// What one fetch run uses and counts.
pub(crate) struct Ctx<'a> {
    pub client: &'a PoliteClient,
    pub up: &'a Upstream,
    pub cache: &'a mut SourceCache,
    pub progress: &'a dyn Progress,
    pub cancel: &'a AtomicBool,
    pub offline: bool,
    /// The lock file the pins come from (named in [`DatagenError::Lock`]).
    pub lock_path: std::path::PathBuf,
    /// Inputs that were already in the cache (or answered 304).
    pub unchanged: u32,
    /// Inputs handled so far, for progress.
    pub done: u32,
    /// Inputs of the run, for progress.
    pub total: u32,
}

impl Ctx<'_> {
    fn tick(&mut self) {
        self.done += 1;
        self.progress
            .step(PipelineStep::Fetch, self.done, self.total);
    }

    fn log_fetched(&self, kind: SourceKind, count: usize) {
        self.progress.message(
            DataKey::LogFetched
                .message()
                .arg("source", kind.as_str())
                .arg("count", i32::try_from(count).unwrap_or(i32::MAX)),
        );
    }

    fn offline_err(what: &str) -> DatagenError {
        DatagenError::Offline { what: what.into() }
    }
}

/// Percent-encodes a query component (RFC 3986 unreserved characters kept).
pub fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A MediaWiki API URL: `format=json&formatversion=2&maxlag=5` and the given parameters.
fn api_url(base: &str, params: &[(&str, &str)]) -> String {
    let mut q = String::from("format=json&formatversion=2&maxlag=5");
    for (k, v) in params {
        q.push('&');
        q.push_str(k);
        q.push('=');
        q.push_str(&encode(v));
    }
    format!("{base}?{q}")
}

/// One MediaWiki API call; a `maxlag` refusal is waited out and retried (at most 3 times), any other API error is
/// [`DatagenError::Fetch`] with its code.
fn api(
    client: &PoliteClient,
    up: &Upstream,
    params: &[(&str, &str)],
    cancel: &AtomicBool,
) -> Result<serde_json::Value, DatagenError> {
    let url = api_url(&up.wiki_api, params);
    let host = host_of(&url);
    for attempt in 0..=3 {
        let resp = client.get(&url, cancel)?;
        let v: serde_json::Value =
            serde_json::from_slice(&resp.body).map_err(|e| DatagenError::Parse {
                file: "MediaWiki API response".into(),
                detail: e.to_string(),
            })?;
        match v.pointer("/error/code").and_then(serde_json::Value::as_str) {
            None => return Ok(v),
            // A lagged replica: wait as for a 503 (pipeline.md §3.1 back-off) and ask again.
            Some("maxlag") if attempt < 3 => sleep_cancellable(client.backoff(attempt), cancel)?,
            Some(code) => {
                return Err(DatagenError::Fetch {
                    host: host.into(),
                    url: url.into(),
                    status: format!("API error {code}").into(),
                });
            }
        }
    }
    unreachable!("the last attempt returns")
}

fn host_of(url: &str) -> &str {
    url.split_once("://")
        .map_or(url, |(_, r)| r.split(['/', '?']).next().unwrap_or(r))
}

/// One revision of a page as the API returns it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Revision {
    pub title: String,
    pub revid: u32,
    pub timestamp: Option<String>,
    pub content: Option<String>,
}

/// The revisions of an API `query` result (`formatversion=2`): every page's revisions, and the titles of missing
/// pages.
fn revisions(v: &serde_json::Value) -> (Vec<Revision>, Vec<String>) {
    let mut out = Vec::new();
    let mut missing = Vec::new();
    for page in v
        .pointer("/query/pages")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
    {
        let title = page
            .get("title")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if page.get("missing").is_some() || page.get("invalid").is_some() {
            missing.push(title);
            continue;
        }
        for r in page
            .get("revisions")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(revid) = r.get("revid").and_then(serde_json::Value::as_u64) else {
                continue;
            };
            out.push(Revision {
                title: title.clone(),
                revid: revid as u32,
                timestamp: r
                    .get("timestamp")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
                content: r
                    .pointer("/slots/main/content")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
            });
        }
    }
    (out, missing)
}

/// The latest revision ids and timestamps of `titles` (pipeline.md §3.2: one `prop=revisions&rvprop=ids|timestamp`
/// query per 50 titles). A missing page is [`DatagenError::Fetch`] naming it.
pub(crate) fn wiki_latest_revids(
    client: &PoliteClient,
    up: &Upstream,
    titles: &[&str],
    cancel: &AtomicBool,
) -> Result<BTreeMap<String, Revision>, DatagenError> {
    let mut out = BTreeMap::new();
    for batch in titles.chunks(WIKI_BATCH) {
        check_cancel(cancel)?;
        let joined = batch.join("|");
        let v = api(
            client,
            up,
            &[
                ("action", "query"),
                ("prop", "revisions"),
                ("rvprop", "ids|timestamp"),
                ("titles", &joined),
            ],
            cancel,
        )?;
        let (revs, missing) = revisions(&v);
        if let Some(t) = missing.first() {
            return Err(DatagenError::Fetch {
                host: host_of(&up.wiki_api).into(),
                url: up.wiki_api.clone().into(),
                status: format!("page {t} does not exist").into(),
            });
        }
        for r in revs {
            out.insert(r.title.clone(), r);
        }
    }
    for t in titles {
        if !out.contains_key(*t) {
            return Err(DatagenError::Fetch {
                host: host_of(&up.wiki_api).into(),
                url: up.wiki_api.clone().into(),
                status: format!("no revision for {t}").into(),
            });
        }
    }
    Ok(out)
}

/// Fetches content in batches of at most [`WIKI_BATCH`] keys; a batch whose answer lacks the content of some keys
/// (the API result-size limit, pipeline.md §3.2) is retried for those keys in halves, down to one key.
/// `query(keys)` returns the revisions it got; `key_of` maps a revision back to its key.
fn halving_batches<K: Clone + Ord + std::fmt::Debug>(
    keys: Vec<K>,
    cancel: &AtomicBool,
    mut query: impl FnMut(&[K]) -> Result<Vec<Revision>, DatagenError>,
    key_of: impl Fn(&Revision) -> K,
    mut on_revision: impl FnMut(&K, Revision) -> Result<(), DatagenError>,
) -> Result<(), DatagenError> {
    let mut work: Vec<Vec<K>> = keys.chunks(WIKI_BATCH).rev().map(<[K]>::to_vec).collect();
    while let Some(batch) = work.pop() {
        check_cancel(cancel)?;
        let mut got: BTreeMap<K, Revision> = BTreeMap::new();
        for r in query(&batch)? {
            if r.content.is_some() {
                got.insert(key_of(&r), r);
            }
        }
        let lacking: Vec<K> = batch
            .iter()
            .filter(|k| !got.contains_key(*k))
            .cloned()
            .collect();
        for (k, r) in got {
            if batch.contains(&k) {
                on_revision(&k, r)?;
            }
        }
        if lacking.is_empty() {
            continue;
        }
        if lacking.len() == 1 && batch.len() == 1 {
            return Err(DatagenError::Parse {
                file: "MediaWiki API response".into(),
                detail: format!("no content returned for {:?}", lacking[0]),
            });
        }
        let mid = lacking.len().div_ceil(2);
        let (a, b) = lacking.split_at(mid);
        if !b.is_empty() {
            work.push(b.to_vec());
        }
        work.push(a.to_vec());
    }
    Ok(())
}

/// The canonical URL of a module revision (the cache index key).
fn wiki_url(up: &Upstream, title: &str, revid: u32) -> String {
    format!("{}{}?oldid={revid}", up.wiki_pages, title.replace(' ', "_"))
}

/// `wiki` with [`LockMode::Latest`](crate::LockMode::Latest): the latest revision of every module of
/// [`WIKI_MODULES`]; only changed ones are downloaded (by title, pipeline.md §3.2).
pub(crate) fn wiki_latest(
    ctx: &mut Ctx<'_>,
    cached: Option<&SourcesLock>,
) -> Result<BTreeMap<String, WikiPin>, DatagenError> {
    if ctx.offline {
        let lock = cached
            .filter(|l| l.has(SourceKind::Wiki))
            .ok_or_else(|| Ctx::offline_err("the wiki modules"))?;
        wiki_pinned(ctx, &lock.wiki)?;
        return Ok(lock.wiki.clone());
    }
    let latest = wiki_latest_revids(ctx.client, ctx.up, &WIKI_MODULES, ctx.cancel)?;
    let mut pins = BTreeMap::new();
    let mut need = Vec::new();
    for title in WIKI_MODULES {
        let r = &latest[title];
        let url = wiki_url(ctx.up, title, r.revid);
        let sha = ctx.cache.entry(&url).map(|e| e.sha256.clone());
        match sha.and_then(|s| {
            ctx.cache
                .read_verified(
                    &format!("wiki/{}", cache_file_name(title, r.revid)),
                    Some(&s),
                )
                .ok()
                .flatten()
                .map(|_| s)
        }) {
            Some(sha) => {
                pins.insert(
                    title.to_owned(),
                    WikiPin {
                        revid: r.revid,
                        timestamp: r.timestamp.clone(),
                        sha256: Some(format!("sha256:{}", strip_sha(&sha))),
                    },
                );
                ctx.unchanged += 1;
                ctx.tick();
            }
            None => need.push(title.to_owned()),
        }
    }
    let (client, up, cancel) = (ctx.client, ctx.up, ctx.cancel);
    let mut fetched = Vec::new();
    halving_batches(
        need,
        cancel,
        |batch| {
            let joined = batch.join("|");
            let v = api(
                client,
                up,
                &[
                    ("action", "query"),
                    ("prop", "revisions"),
                    ("rvprop", "content|timestamp|ids"),
                    ("rvslots", "main"),
                    ("titles", &joined),
                ],
                cancel,
            )?;
            Ok(revisions(&v).0)
        },
        |r| r.title.clone(),
        |_, r| {
            fetched.push(r);
            Ok(())
        },
    )?;
    for r in fetched {
        let text = r.content.unwrap_or_default();
        let url = wiki_url(ctx.up, &r.title, r.revid);
        let sha = ctx.cache.store(
            &url,
            &format!("wiki/{}", cache_file_name(&r.title, r.revid)),
            text.as_bytes(),
            StoreMeta {
                revid: Some(r.revid),
                ..Default::default()
            },
        )?;
        pins.insert(
            r.title.clone(),
            WikiPin {
                revid: r.revid,
                timestamp: r.timestamp,
                sha256: Some(format!("sha256:{sha}")),
            },
        );
        ctx.tick();
    }
    ctx.log_fetched(SourceKind::Wiki, pins.len());
    Ok(pins)
}

/// The pinned wiki modules (pipeline.md §3.3: by revision id). A revision the wiki no longer serves is
/// [`DatagenError::LockInputGone`]; a text whose SHA-256 differs from the lock, or a revision of another page, is
/// [`DatagenError::Lock`].
pub(crate) fn wiki_pinned(
    ctx: &mut Ctx<'_>,
    pins: &BTreeMap<String, WikiPin>,
) -> Result<(), DatagenError> {
    let mut need: Vec<u32> = Vec::new();
    let mut by_revid: BTreeMap<u32, (&str, &WikiPin)> = BTreeMap::new();
    for (title, pin) in pins {
        let rel = format!("wiki/{}", cache_file_name(title, pin.revid));
        if ctx
            .cache
            .read_verified(&rel, pin.sha256.as_deref())?
            .is_some()
        {
            ctx.unchanged += 1;
            ctx.tick();
        } else if ctx.offline {
            return Err(Ctx::offline_err(title));
        } else {
            need.push(pin.revid);
            by_revid.insert(pin.revid, (title, pin));
        }
    }
    let (client, up, cancel) = (ctx.client, ctx.up, ctx.cancel);
    let mut got: Vec<Revision> = Vec::new();
    halving_batches(
        need,
        cancel,
        |batch| {
            let ids: Vec<String> = batch.iter().map(u32::to_string).collect();
            let joined = ids.join("|");
            let v = api(
                client,
                up,
                &[
                    ("action", "query"),
                    ("prop", "revisions"),
                    ("revids", &joined),
                    ("rvprop", "content|ids|timestamp"),
                    ("rvslots", "main"),
                ],
                cancel,
            )?;
            if let Some(bad) = v
                .pointer("/query/badrevids")
                .and_then(serde_json::Value::as_object)
                && let Some(id) = bad
                    .keys()
                    .filter_map(|k| k.parse::<u32>().ok())
                    .find(|id| batch.contains(id))
            {
                let (title, _) = by_revid[&id];
                return Err(DatagenError::LockInputGone {
                    kind: SourceKind::Wiki,
                    file: title.into(),
                    locked: id.to_string().into(),
                });
            }
            Ok(revisions(&v).0)
        },
        |r| r.revid,
        |_, r| {
            got.push(r);
            Ok(())
        },
    )?;
    for r in got {
        let (title, pin) = by_revid[&r.revid];
        if r.title != title {
            return Err(DatagenError::Lock {
                path: ctx.lock_path.clone(),
                detail: format!("revision {} belongs to {}, not {title}", r.revid, r.title),
            });
        }
        let text = r.content.unwrap_or_default();
        if let Some(want) = &pin.sha256 {
            let sha = sha256_hex(text.as_bytes());
            if strip_sha(want) != sha {
                return Err(DatagenError::Lock {
                    path: ctx.lock_path.clone(),
                    detail: format!(
                        "{title} at {}: SHA-256 {sha} differs from the lock",
                        r.revid
                    ),
                });
            }
        }
        ctx.cache.store(
            &wiki_url(ctx.up, title, r.revid),
            &format!("wiki/{}", cache_file_name(title, r.revid)),
            text.as_bytes(),
            StoreMeta {
                revid: Some(r.revid),
                ..Default::default()
            },
        )?;
        ctx.tick();
    }
    ctx.log_fetched(SourceKind::Wiki, pins.len());
    Ok(())
}

/// The Public Export index and the manifests it names (pipeline.md §3.2): a conditional GET of the index by `ETag`,
/// then each manifest of [`PE_MANIFESTS`] not already cached, by its index line verbatim.
pub(crate) fn pe_latest(
    ctx: &mut Ctx<'_>,
    cached: Option<&SourcesLock>,
) -> Result<PePin, DatagenError> {
    if ctx.offline {
        let pin = cached
            .and_then(|l| l.pe.clone())
            .ok_or_else(|| Ctx::offline_err(PE_INDEX))?;
        pe_pinned(ctx, &pin)?;
        return Ok(pin);
    }
    let (bytes, etag, last_modified) = fetch_index(ctx)?;
    let index = PeIndex::from_lzma(&bytes)?;
    // No build label: the index carries none and DE's is on no allowed host (request T05-R1); the index time is
    // recorded instead and `PePin::label` shows it as such.
    let mut pin = PePin {
        build_label: None,
        index_etag: etag,
        index_last_modified: last_modified.as_deref().and_then(http_date_to_rfc3339),
        ..Default::default()
    };
    for name in PE_MANIFESTS {
        let entry = index.get(name).ok_or_else(|| DatagenError::Parse {
            file: PE_INDEX.into(),
            detail: format!("the index lists no {name}"),
        })?;
        let sha = pe_manifest(ctx, name, &entry.hash, None, false)?;
        pin.manifests
            .insert(name.to_owned(), entry.hash.to_string());
        pin.sha256.insert(name.to_owned(), format!("sha256:{sha}"));
    }
    ctx.log_fetched(SourceKind::Pe, PE_MANIFESTS.len());
    Ok(pin)
}

/// The index bytes with their `ETag` and `Last-Modified`.
pub(crate) type IndexFile = (Vec<u8>, Option<String>, Option<String>);

/// The index file: `(bytes, etag, last_modified)`, from the network (`If-None-Match` with the cached `ETag`) or, on a
/// 304, from the cache.
pub(crate) fn fetch_index(ctx: &mut Ctx<'_>) -> Result<IndexFile, DatagenError> {
    let url = format!("{}{PE_INDEX}", ctx.up.pe_base);
    let rel = format!("pe/{PE_INDEX}");
    let cached = ctx.cache.entry(&url).cloned();
    let cached_bytes = match &cached {
        Some(e) => ctx.cache.read_verified(&rel, Some(&e.sha256))?,
        None => None,
    };
    let etag = cached_bytes
        .as_ref()
        .and(cached.as_ref())
        .and_then(|e| e.etag.clone());
    let resp = ctx
        .client
        .get_if_none_match(&url, etag.as_deref(), ctx.cancel)?;
    ctx.tick();
    if resp.status == 304
        && let (Some(bytes), Some(e)) = (cached_bytes, cached)
    {
        ctx.unchanged += 1;
        return Ok((bytes, e.etag, e.last_modified));
    }
    ctx.cache.store(
        &url,
        &rel,
        &resp.body,
        StoreMeta {
            etag: resp.etag.clone(),
            last_modified: resp.last_modified.clone(),
            revid: None,
        },
    )?;
    Ok((resp.body, resp.etag, resp.last_modified))
}

/// One manifest by name and content hash; returns its SHA-256. Cached manifests are never fetched again (the URL is
/// content-addressed). With `pinned`, a 404 is [`DatagenError::LockInputGone`] and a SHA-256 other than `sha256` is
/// [`DatagenError::Lock`].
fn pe_manifest(
    ctx: &mut Ctx<'_>,
    name: &str,
    hash: &str,
    sha256: Option<&str>,
    pinned: bool,
) -> Result<String, DatagenError> {
    let line = format!("{name}!{hash}");
    let rel = format!("pe/{line}");
    if let Some(bytes) = ctx.cache.read_verified(&rel, sha256)? {
        ctx.unchanged += 1;
        ctx.tick();
        return Ok(sha256_hex(&bytes));
    }
    if ctx.offline {
        return Err(Ctx::offline_err(&line));
    }
    let url = format!("{}Manifest/{line}", ctx.up.pe_base);
    let resp = match ctx.client.get(&url, ctx.cancel) {
        Err(DatagenError::Fetch { status, .. }) if pinned && &*status == "404" => {
            return Err(DatagenError::LockInputGone {
                kind: SourceKind::Pe,
                file: name.into(),
                locked: hash.into(),
            });
        }
        other => other?,
    };
    let sha = sha256_hex(&resp.body);
    if let Some(want) = sha256
        && strip_sha(want) != sha
    {
        return Err(DatagenError::Lock {
            path: ctx.lock_path.clone(),
            detail: format!("{line}: SHA-256 {sha} differs from the lock"),
        });
    }
    ctx.cache.store(
        &url,
        &rel,
        &resp.body,
        StoreMeta {
            etag: resp.etag,
            last_modified: resp.last_modified,
            revid: None,
        },
    )?;
    ctx.tick();
    Ok(sha)
}

/// The pinned manifests (pipeline.md §3.3: by content hash, checked by SHA-256).
pub(crate) fn pe_pinned(ctx: &mut Ctx<'_>, pin: &PePin) -> Result<(), DatagenError> {
    for (name, hash) in &pin.manifests {
        pe_manifest(
            ctx,
            name,
            hash,
            pin.sha256.get(name).map(String::as_str),
            true,
        )?;
    }
    ctx.log_fetched(SourceKind::Pe, pin.manifests.len());
    Ok(())
}

/// The newest WFCD release (pipeline.md §3.2: npm `dist-tags.latest`; the git tag is `v` + version).
pub(crate) fn wfcd_latest_tag(
    client: &PoliteClient,
    up: &Upstream,
    cancel: &AtomicBool,
) -> Result<String, DatagenError> {
    let resp = client.get(&up.npm_dist_tags, cancel)?;
    let v: serde_json::Value =
        serde_json::from_slice(&resp.body).map_err(|e| DatagenError::Parse {
            file: "npm dist-tags".into(),
            detail: e.to_string(),
        })?;
    let latest = v
        .get("latest")
        .or_else(|| v.pointer("/dist-tags/latest"))
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| DatagenError::Parse {
            file: "npm dist-tags".into(),
            detail: "no `latest` tag".into(),
        })?;
    Ok(tag_of_version(latest))
}

/// The WFCD files at the newest tag.
pub(crate) fn wfcd_latest(
    ctx: &mut Ctx<'_>,
    cached: Option<&SourcesLock>,
) -> Result<WfcdPin, DatagenError> {
    if ctx.offline {
        let pin = cached
            .and_then(|l| l.wfcd.clone())
            .ok_or_else(|| Ctx::offline_err("the WFCD files"))?;
        wfcd_pinned(ctx, &pin)?;
        return Ok(pin);
    }
    let tag = wfcd_latest_tag(ctx.client, ctx.up, ctx.cancel)?;
    let mut pin = WfcdPin {
        tag: tag.clone(),
        files: BTreeMap::new(),
    };
    for file in WFCD_FILES {
        let url = wfcd_url(ctx.up, &tag, file);
        let known = ctx.cache.entry(&url).map(|e| e.sha256.clone());
        let sha = wfcd_file(ctx, &tag, file, known.as_deref(), false)?;
        pin.files.insert(file.to_owned(), format!("sha256:{sha}"));
    }
    ctx.log_fetched(SourceKind::Wfcd, WFCD_FILES.len());
    Ok(pin)
}

fn wfcd_url(up: &Upstream, tag: &str, file: &str) -> String {
    format!("{}{tag}/data/json/{file}", up.wfcd_raw_base)
}

/// One WFCD file at a tag; returns its SHA-256. With `pinned`, a 404 is [`DatagenError::LockInputGone`] and a
/// SHA-256 other than `sha256` is [`DatagenError::Lock`].
fn wfcd_file(
    ctx: &mut Ctx<'_>,
    tag: &str,
    file: &str,
    sha256: Option<&str>,
    pinned: bool,
) -> Result<String, DatagenError> {
    let rel = format!("wfcd/{tag}/{file}");
    if (sha256.is_some() || pinned)
        && let Some(bytes) = ctx.cache.read_verified(&rel, sha256)?
    {
        ctx.unchanged += 1;
        ctx.tick();
        return Ok(sha256_hex(&bytes));
    }
    if ctx.offline {
        return Err(Ctx::offline_err(&rel));
    }
    let url = wfcd_url(ctx.up, tag, file);
    let resp = match ctx.client.get(&url, ctx.cancel) {
        Err(DatagenError::Fetch { status, .. }) if pinned && &*status == "404" => {
            return Err(DatagenError::LockInputGone {
                kind: SourceKind::Wfcd,
                file: file.into(),
                locked: tag.into(),
            });
        }
        other => other?,
    };
    let sha = sha256_hex(&resp.body);
    if pinned
        && let Some(want) = sha256
        && strip_sha(want) != sha
    {
        return Err(DatagenError::Lock {
            path: ctx.lock_path.clone(),
            detail: format!("{rel}: SHA-256 {sha} differs from the lock"),
        });
    }
    ctx.cache.store(
        &url,
        &rel,
        &resp.body,
        StoreMeta {
            etag: resp.etag,
            last_modified: resp.last_modified,
            revid: None,
        },
    )?;
    ctx.tick();
    Ok(sha)
}

/// The pinned WFCD files (pipeline.md §3.3: at the tag, checked by SHA-256).
pub(crate) fn wfcd_pinned(ctx: &mut Ctx<'_>, pin: &WfcdPin) -> Result<(), DatagenError> {
    for (file, sha) in &pin.files {
        wfcd_file(ctx, &pin.tag, file, Some(sha), true)?;
    }
    ctx.log_fetched(SourceKind::Wfcd, pin.files.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_components_are_percent_encoded() {
        assert_eq!(
            encode("Module:Weapons/data/primary|Module:X"),
            "Module%3AWeapons%2Fdata%2Fprimary%7CModule%3AX"
        );
        assert_eq!(encode("content|ids"), "content%7Cids");
        let url = api_url("https://wiki.warframe.com/api.php", &[("action", "query")]);
        assert_eq!(
            url,
            "https://wiki.warframe.com/api.php?format=json&formatversion=2&maxlag=5&action=query"
        );
    }
}
