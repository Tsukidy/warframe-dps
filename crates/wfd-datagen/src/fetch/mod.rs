//! Fetch stage (pipeline.md §3): the polite client, the source cache and the lock file. Owner: T05
//! (work-breakdown.md §8); skeleton by T02c with the signatures the data tasks and the server share.
//!
//! - [`PoliteClient`] ([`client`], §3.1): allowed hosts only, one request per second per host, retries on 429/503/509
//!   with `Retry-After`, conditional requests, cancellation between requests; `maxlag=5` on every MediaWiki call.
//! - [`SourceCache`] ([`cache`], §3.3): the layout and its `index.json`.
//! - [`SourcesLock`] ([`lock`], §3.3): `data/sources.lock.toml` read and write.
//! - The three fetchers ([`sources`], §3.2), WFCD version discovery through `registry.npmjs.org`, `fetch --from-lock`
//!   ([`fetch_from_lock`]) and "Check for updates" ([`check_updates`], §9.2).
//! - [`read_inputs`]: the inputs a build reads from the cache ([`SourceInputs`], parsed with
//!   [`SourceInputs::parse`]); `build()` (T18) never touches the network.

pub mod cache;
pub mod cli;
pub mod client;
pub mod lock;
pub mod sources;
pub mod time;

#[cfg(test)]
pub(crate) mod mock;

pub use cache::SourceCache;
pub use client::{ClientOptions, ClientStats, HttpResponse, PoliteClient};
pub use lock::{PePin, SourcesLock, WfcdPin, WikiPin};
pub use sources::Upstream;

use crate::pe::{PE_INDEX, PE_MANIFESTS, PeIndex, PeRecords, index_label};
use crate::wfcd::{WFCD_FILES, WfcdRecords};
use crate::wiki::{WIKI_MODULES, WikiRecords, WikiSource, cache_file_name};
use crate::{DatagenError, LockMode, LuaLimits, PipelineConfig, Progress, Report, SourceKind};
use cache::LATEST_LOCK_FILE;
use serde::{Deserialize, Serialize};
use sources::Ctx;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use wfd_model::api::DataCheck;
use wfd_model::{Manifest, SourceStamp};

/// The id of the stamp that carries DE's `buildLabel` when a lock pins one ([`stamps`]).
pub const PE_BUILD_LABEL: &str = "buildLabel";

/// The User-Agent of every request (pipeline.md §3.1): no personal data, no contact address.
pub const USER_AGENT: &str = concat!(
    "warframe-dps-datagen/",
    env!("CARGO_PKG_VERSION"),
    " (local non-commercial tool)"
);

/// The only hosts the pipeline contacts (pipeline.md §3.1): wiki Lua modules, Public Export manifests and item images,
/// WFCD files at a tag, WFCD version discovery.
pub const ALLOWED_HOSTS: [&str; 4] = [
    "wiki.warframe.com",
    "content.warframe.com",
    "raw.githubusercontent.com",
    "registry.npmjs.org",
];

/// `true` when `host` is one of [`ALLOWED_HOSTS`] (exact name, ASCII case-insensitive).
pub fn is_allowed_host(host: &str) -> bool {
    ALLOWED_HOSTS.iter().any(|h| h.eq_ignore_ascii_case(host))
}

/// What a fetch did (CLI summary, server log). Its `inputs` become `Manifest.sources` of the bundle built from them.
/// `#[non_exhaustive]`: a field added later does not break callers outside this crate.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FetchReport {
    /// Every input in the cache after the fetch with its revision: wiki module title + revid + timestamp, Public
    /// Export manifest name + content hash, WFCD file name + tag and SHA-256 ([`stamps`]). Listed are the sources this
    /// fetch restored or fetched, and the other sources of the lock only when the cache holds every one of their
    /// inputs with the pinned SHA-256. The Public Export entries include the index stamp (`ETag`, `Last-Modified`)
    /// that names the version the manifests belong to, also when the index file itself was not needed.
    pub inputs: Vec<SourceStamp>,
    /// Requests that downloaded a body.
    pub downloaded: u32,
    /// Inputs that were already current (same revid or hash, `304 Not Modified`).
    pub unchanged: u32,
    /// Bytes downloaded.
    pub bytes: u64,
    /// Public Export label, when this fetch read the index ([`PePin::label`]): DE's `buildLabel` when the lock pins
    /// one, else the stand-in `index-<Last-Modified>` ([`crate::pe::index_label`]), which is the index time and not
    /// DE's label (the index carries none; request T05-R1). `None` for `--from-lock`, which never reads the index.
    pub build_label: Option<Box<str>>,
    /// The WFCD tag of the fetched files.
    pub wfcd_tag: Option<Box<str>>,
    /// The lock file was written (`fetch --update-lock`).
    pub lock_written: bool,
}

/// `fetch` with [`LockMode::Pinned`] or [`LockMode::Latest`]
/// (called by [`crate::fetch()`]): fills the cache with the pinned or the newest inputs of the sources selected by
/// [`PipelineConfig::only`]; with `update_lock`, writes the new pins.
pub fn fetch_sources(
    cfg: &PipelineConfig,
    progress: &dyn Progress,
    cancel: &AtomicBool,
) -> Result<FetchReport, DatagenError> {
    let client = PoliteClient::new()?;
    fetch_sources_with(cfg, &client, &Upstream::default(), progress, cancel)
}

/// `fetch --from-lock` (pipeline.md §3.3): fills an empty cache with exactly the inputs of the lock file, wiki modules
/// by revision id, Public Export manifests by content hash, WFCD files at the locked tag, each checked against the lock
/// (revid, hash, SHA-256). An input that is no longer served is [`DatagenError::LockInputGone`]. Inputs already in the
/// cache with the locked SHA-256 are kept, so a rerun after an interruption downloads only the rest.
pub fn fetch_from_lock(
    cfg: &PipelineConfig,
    p: &dyn Progress,
    cancel: &AtomicBool,
) -> Result<FetchReport, DatagenError> {
    let client = PoliteClient::new()?;
    fetch_from_lock_with(cfg, &client, &Upstream::default(), p, cancel)
}

/// "Check for updates" (`POST /api/data/check`, pipeline.md §9.2): asks the Public Export index (`If-None-Match` with
/// the `ETag` of the active index stamp; a 304 is "unchanged" and downloads nothing), the wiki revids and the npm
/// registry (3 requests) whether anything changed since the inputs of `active` (`Manifest.sources`, in the form of
/// [`FetchReport::inputs`]). `DataCheck.pe_build_label` is [`PePin::label`]'s: DE's label only when the active bundle
/// pins one and the index is unchanged, else the stand-in `index-<Last-Modified>` (request T05-R1). Each call uses a
/// new client (its own 404 memory) whose requests share the process-wide per-host spacing of [`PoliteClient::new`],
/// so repeated checks and a concurrent refresh never ask a host more than once per second. Addition to pipeline.md §2 for the server (CONTRACTS.md T02c, request T02c-R3); called
/// by T34's route. With [`PipelineConfig::offline`] it is [`DatagenError::Offline`].
pub fn check_updates(
    cfg: &PipelineConfig,
    active: &Manifest,
    cancel: &AtomicBool,
) -> Result<DataCheck, DatagenError> {
    let client = PoliteClient::new()?;
    check_updates_with(cfg, active, &client, &Upstream::default(), cancel)
}

/// The sources a fetch touches ([`PipelineConfig::only`], else all three).
fn selected(cfg: &PipelineConfig) -> Vec<SourceKind> {
    cfg.only
        .map_or_else(|| SourceKind::ALL.to_vec(), |k| vec![k])
}

/// The lock file of a locked run.
fn lock_path(cfg: &PipelineConfig) -> Result<&Path, DatagenError> {
    cfg.lock_file
        .as_deref()
        .ok_or_else(|| DatagenError::Config {
            detail: format!(
                "LockMode::{:?} reads the lock file, but there is none",
                cfg.lock
            ),
        })
}

/// The newest inputs the cache holds (`latest.lock.toml`), if a Latest fetch wrote it.
fn cached_latest(cache_dir: &Path) -> Result<Option<SourcesLock>, DatagenError> {
    let path = cache_dir.join(LATEST_LOCK_FILE);
    if path.exists() {
        SourcesLock::read(&path).map(Some)
    } else {
        Ok(None)
    }
}

fn ctx<'a>(
    cfg: &PipelineConfig,
    client: &'a PoliteClient,
    up: &'a Upstream,
    cache: &'a mut SourceCache,
    progress: &'a dyn Progress,
    cancel: &'a AtomicBool,
    total: u32,
) -> Ctx<'a> {
    Ctx {
        client,
        up,
        cache,
        progress,
        cancel,
        offline: cfg.offline,
        lock_path: cfg
            .lock_file
            .clone()
            .unwrap_or_else(|| PathBuf::from(crate::LOCK_FILE)),
        unchanged: 0,
        done: 0,
        total,
    }
}

/// The inputs a lock pins for `kinds`.
fn pinned_count(lock: &SourcesLock, kinds: &[SourceKind]) -> u32 {
    let n = kinds
        .iter()
        .map(|k| match k {
            SourceKind::Wiki => lock.wiki.len(),
            SourceKind::Pe => lock.pe.as_ref().map_or(0, |p| p.manifests.len()),
            SourceKind::Wfcd => lock.wfcd.as_ref().map_or(0, |w| w.files.len()),
        })
        .sum::<usize>();
    n as u32
}

/// Restores the pinned inputs of `kinds`; a source the lock does not pin is [`DatagenError::Lock`].
fn restore(
    ctx: &mut Ctx<'_>,
    lock: &SourcesLock,
    kinds: &[SourceKind],
) -> Result<(), DatagenError> {
    for k in kinds {
        if !lock.has(*k) {
            return Err(DatagenError::Lock {
                path: ctx.lock_path.clone(),
                detail: format!("no [{}] pins", k.as_str()),
            });
        }
        match k {
            SourceKind::Wiki => sources::wiki_pinned(ctx, &lock.wiki)?,
            SourceKind::Pe => sources::pe_pinned(ctx, lock.pe.as_ref().expect("checked"))?,
            SourceKind::Wfcd => sources::wfcd_pinned(ctx, lock.wfcd.as_ref().expect("checked"))?,
        }
        ctx.cache.save_index()?;
    }
    Ok(())
}

pub(crate) fn fetch_from_lock_with(
    cfg: &PipelineConfig,
    client: &PoliteClient,
    up: &Upstream,
    progress: &dyn Progress,
    cancel: &AtomicBool,
) -> Result<FetchReport, DatagenError> {
    let lock = SourcesLock::read(lock_path(cfg)?)?;
    let kinds = selected(cfg);
    let mut cache = SourceCache::open(&cfg.cache_dir)?;
    let before = client.stats();
    let mut c = ctx(
        cfg,
        client,
        up,
        &mut cache,
        progress,
        cancel,
        pinned_count(&lock, &kinds),
    );
    let result = restore(&mut c, &lock, &kinds);
    let unchanged = c.unchanged;
    cache.save_index()?;
    result?;
    let held = held_inputs(&lock, &kinds, &cache)?;
    Ok(report(&held, None, client, before, unchanged, false))
}

/// The part of `lock` the cache verifiably holds: the sources of `kinds` (just restored or fetched, each input checked)
/// and every other source whose inputs are all in the cache with the pinned SHA-256.
fn held_inputs(
    lock: &SourcesLock,
    kinds: &[SourceKind],
    cache: &SourceCache,
) -> Result<SourcesLock, DatagenError> {
    let mut keep = kinds.to_vec();
    for k in SourceKind::ALL {
        if !kinds.contains(&k) && lock.has(k) && cache_holds(lock, k, cache)? {
            keep.push(k);
        }
    }
    Ok(SourcesLock::default().merged(lock, &keep))
}

/// Whether the cache holds every input `lock` pins for `kind`, each with its pinned SHA-256.
fn cache_holds(
    lock: &SourcesLock,
    kind: SourceKind,
    cache: &SourceCache,
) -> Result<bool, DatagenError> {
    let has = |rel: String, sha: Option<&str>| -> Result<bool, DatagenError> {
        Ok(sha.is_some() && cache.read_verified(&rel, sha)?.is_some())
    };
    Ok(match kind {
        SourceKind::Wiki => {
            let mut all = !lock.wiki.is_empty();
            for (title, pin) in &lock.wiki {
                all = all
                    && has(
                        format!("wiki/{}", cache_file_name(title, pin.revid)),
                        pin.sha256.as_deref(),
                    )?;
            }
            all
        }
        SourceKind::Pe => {
            let Some(pe) = &lock.pe else { return Ok(false) };
            let mut all = true;
            for (name, hash) in &pe.manifests {
                all = all
                    && has(
                        format!("pe/{name}!{hash}"),
                        pe.sha256.get(name).map(String::as_str),
                    )?;
            }
            all
        }
        SourceKind::Wfcd => {
            let Some(w) = &lock.wfcd else {
                return Ok(false);
            };
            let mut all = true;
            for (file, sha) in &w.files {
                all = all && has(format!("wfcd/{}/{file}", w.tag), Some(sha))?;
            }
            all
        }
    })
}

pub(crate) fn fetch_sources_with(
    cfg: &PipelineConfig,
    client: &PoliteClient,
    up: &Upstream,
    progress: &dyn Progress,
    cancel: &AtomicBool,
) -> Result<FetchReport, DatagenError> {
    if cfg.lock != LockMode::Latest {
        // Pinned: the locked inputs the cache lacks (the same restore as `--from-lock`).
        return fetch_from_lock_with(cfg, client, up, progress, cancel);
    }
    let kinds = selected(cfg);
    let mut cache = SourceCache::open(&cfg.cache_dir)?;
    let prev = cached_latest(&cfg.cache_dir)?;
    let before = client.stats();
    let total = kinds
        .iter()
        .map(|k| match k {
            SourceKind::Wiki => WIKI_MODULES.len(),
            SourceKind::Pe => PE_MANIFESTS.len() + 1,
            SourceKind::Wfcd => WFCD_FILES.len(),
        })
        .sum::<usize>() as u32;
    let mut c = ctx(cfg, client, up, &mut cache, progress, cancel, total);
    let mut newer = SourcesLock::default();
    let result = (|| -> Result<(), DatagenError> {
        for k in &kinds {
            match k {
                SourceKind::Wiki => newer.wiki = sources::wiki_latest(&mut c, prev.as_ref())?,
                SourceKind::Pe => newer.pe = Some(sources::pe_latest(&mut c, prev.as_ref())?),
                SourceKind::Wfcd => newer.wfcd = Some(sources::wfcd_latest(&mut c, prev.as_ref())?),
            }
            c.cache.save_index()?;
        }
        Ok(())
    })();
    let unchanged = c.unchanged;
    cache.save_index()?;
    result?;
    let latest = prev.unwrap_or_default().merged(&newer, &kinds);
    latest.write(&cfg.cache_dir.join(LATEST_LOCK_FILE))?;
    // The index was read (or confirmed by a 304) only by an online fetch of the Public Export.
    let label = if kinds.contains(&SourceKind::Pe) && !cfg.offline {
        newer.pe.as_ref().and_then(PePin::label)
    } else {
        None
    };
    let mut lock_written = false;
    if cfg.update_lock {
        let path = lock_path(cfg)?;
        let old = if path.exists() {
            SourcesLock::read(path)?
        } else {
            SourcesLock::default()
        };
        old.merged(&newer, &kinds).write(path)?;
        lock_written = true;
    }
    let held = held_inputs(&latest, &kinds, &cache)?;
    Ok(report(
        &held,
        label,
        client,
        before,
        unchanged,
        lock_written,
    ))
}

fn report(
    held: &SourcesLock,
    build_label: Option<String>,
    client: &PoliteClient,
    before: ClientStats,
    unchanged: u32,
    lock_written: bool,
) -> FetchReport {
    let after = client.stats();
    FetchReport {
        inputs: stamps(held),
        downloaded: after.downloaded - before.downloaded,
        unchanged,
        bytes: after.bytes - before.bytes,
        build_label: build_label.map(Into::into),
        wfcd_tag: held.wfcd.as_ref().map(|w| w.tag.as_str().into()),
        lock_written,
    }
}

/// The source stamps of a lock (`FetchReport::inputs`, `Manifest.sources`): wiki module title + revid + timestamp;
/// the Public Export index (`index_en.txt.lzma` + its `ETag`, with its `Last-Modified` as the timestamp; what
/// [`check_updates`] sends as `If-None-Match`), DE's `buildLabel` (`buildLabel` + the label) only when the lock pins
/// one, and each manifest + content hash; each WFCD file + `<tag>@sha256:<hex>`.
pub fn stamps(lock: &SourcesLock) -> Vec<SourceStamp> {
    let stamp =
        |source: SourceKind, id: &str, revision: String, timestamp: Option<&str>| SourceStamp {
            source: source.as_str().into(),
            id: id.into(),
            revision: revision.into(),
            timestamp: timestamp.map(Into::into),
        };
    let mut out = Vec::new();
    for (title, pin) in &lock.wiki {
        out.push(stamp(
            SourceKind::Wiki,
            title,
            pin.revid.to_string(),
            pin.timestamp.as_deref(),
        ));
    }
    if let Some(pe) = &lock.pe {
        if pe.index_etag.is_some() || pe.index_last_modified.is_some() {
            out.push(stamp(
                SourceKind::Pe,
                PE_INDEX,
                pe.index_etag.clone().unwrap_or_default(),
                pe.index_last_modified.as_deref(),
            ));
        }
        if let Some(label) = &pe.build_label {
            out.push(stamp(SourceKind::Pe, PE_BUILD_LABEL, label.clone(), None));
        }
        for (name, hash) in &pe.manifests {
            out.push(stamp(SourceKind::Pe, name, hash.clone(), None));
        }
    }
    if let Some(w) = &lock.wfcd {
        for (file, sha) in &w.files {
            out.push(stamp(
                SourceKind::Wfcd,
                file,
                format!("{}@{sha}", w.tag),
                None,
            ));
        }
    }
    out
}

pub(crate) fn check_updates_with(
    cfg: &PipelineConfig,
    active: &Manifest,
    client: &PoliteClient,
    up: &Upstream,
    cancel: &AtomicBool,
) -> Result<DataCheck, DatagenError> {
    if cfg.offline {
        return Err(DatagenError::Offline {
            what: "the upstream revisions (check for updates)".into(),
        });
    }
    let active_of = |kind: SourceKind| -> BTreeMap<&str, &str> {
        active
            .sources
            .iter()
            .filter(|s| &*s.source == kind.as_str())
            .map(|s| (&*s.id, &*s.revision))
            .collect()
    };
    let wiki_active = active_of(SourceKind::Wiki);
    let latest = sources::wiki_latest_revids(client, up, &WIKI_MODULES, cancel)?;
    let wiki_changed_modules: Vec<Box<str>> = WIKI_MODULES
        .iter()
        .filter(|t| wiki_active.get(**t).copied() != Some(latest[**t].revid.to_string().as_str()))
        .map(|t| Box::from(*t))
        .collect();

    // The index by ETag (pipeline.md §9.2 "asks the PE index (ETag)"): a 304 means the active manifests are current.
    let pe_active = active_of(SourceKind::Pe);
    let index_stamp = active
        .sources
        .iter()
        .find(|s| &*s.source == SourceKind::Pe.as_str() && &*s.id == PE_INDEX);
    let active_etag = index_stamp.map(|s| &*s.revision).filter(|e| !e.is_empty());
    let resp =
        client.get_if_none_match(&format!("{}{PE_INDEX}", up.pe_base), active_etag, cancel)?;
    let pe_changed = if resp.status == 304 {
        false
    } else {
        let index = PeIndex::from_lzma(&resp.body)?;
        PE_MANIFESTS
            .iter()
            .any(|m| index.get(m).map(|e| &*e.hash) != pe_active.get(m).copied())
    };
    // DE's label when the active bundle pins one and the index is unchanged; else the index time (request T05-R1).
    let index_time = resp
        .last_modified
        .as_deref()
        .and_then(time::http_date_to_rfc3339)
        .or_else(|| {
            (resp.status == 304)
                .then(|| index_stamp.and_then(|s| s.timestamp.as_deref().map(String::from)))
                .flatten()
        });
    let pinned_label = pe_active
        .get(PE_BUILD_LABEL)
        .filter(|_| resp.status == 304)
        .map(|l| Box::<str>::from(*l));
    let pe_build_label = pinned_label
        .or_else(|| index_time.as_deref().and_then(index_label))
        .unwrap_or_default();

    let tag = sources::wfcd_latest_tag(client, up, cancel)?;
    let wfcd_active = active_of(SourceKind::Wfcd);
    let wfcd_changed = WFCD_FILES
        .iter()
        .any(|f| wfcd_active.get(f).and_then(|r| r.split('@').next()) != Some(tag.as_str()));

    Ok(DataCheck {
        changed: !wiki_changed_modules.is_empty() || pe_changed || wfcd_changed,
        pe_build_label,
        wiki_changed_modules,
        wfcd_latest_tag: tag.into(),
        checked_at: time::now_rfc3339().into(),
    })
}

/// The raw inputs of a build, read from the cache ([`read_inputs`]).
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct SourceInputs {
    /// The pins the inputs were read by.
    pub lock: SourcesLock,
    /// The wiki modules, in title order.
    pub wiki: Vec<WikiSource>,
    /// Public Export manifest name → bytes.
    pub pe: BTreeMap<Box<str>, Vec<u8>>,
    /// WFCD file name → bytes.
    pub wfcd: BTreeMap<Box<str>, Vec<u8>>,
}

/// The parsed records of the three sources.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ParsedSources {
    /// The wiki modules.
    pub wiki: WikiRecords,
    /// The Public Export manifests.
    pub pe: PeRecords,
    /// The WFCD files.
    pub wfcd: WfcdRecords,
}

/// The inputs a build reads (pipeline.md §2 "parse: cache → typed wire records"), without the network:
/// [`LockMode::Pinned`] and [`LockMode::FromLock`] read the inputs of the lock file, [`LockMode::Latest`] the newest the
/// cache holds (`latest.lock.toml` of the last Latest fetch). Each file is checked against its SHA-256; a missing (or
/// changed) input is [`DatagenError::Offline`] naming it.
pub fn read_inputs(cfg: &PipelineConfig) -> Result<SourceInputs, DatagenError> {
    let lock = match cfg.lock {
        LockMode::Pinned | LockMode::FromLock => SourcesLock::read(lock_path(cfg)?)?,
        LockMode::Latest => {
            cached_latest(&cfg.cache_dir)?.ok_or_else(|| DatagenError::Offline {
                what: format!("{LATEST_LOCK_FILE} (the newest inputs; run fetch first)").into(),
            })?
        }
    };
    let path = match (cfg.lock, &cfg.lock_file) {
        (LockMode::Pinned | LockMode::FromLock, Some(p)) => p.clone(),
        _ => cfg.cache_dir.join(LATEST_LOCK_FILE),
    };
    for k in SourceKind::ALL {
        if !lock.has(k) {
            return Err(DatagenError::Lock {
                path,
                detail: format!("no [{}] pins", k.as_str()),
            });
        }
    }
    let cache = SourceCache::open(&cfg.cache_dir)?;
    let get = |rel: &str, sha: Option<&str>| -> Result<Vec<u8>, DatagenError> {
        cache
            .read_verified(rel, sha)?
            .ok_or_else(|| DatagenError::Offline { what: rel.into() })
    };
    let mut inputs = SourceInputs {
        lock: lock.clone(),
        ..Default::default()
    };
    for (title, pin) in &lock.wiki {
        let bytes = get(
            &format!("wiki/{}", cache_file_name(title, pin.revid)),
            pin.sha256.as_deref(),
        )?;
        let text = String::from_utf8(bytes).map_err(|_| DatagenError::Parse {
            file: title.as_str().into(),
            detail: "not UTF-8".into(),
        })?;
        inputs.wiki.push(WikiSource {
            title: title.as_str().into(),
            revid: pin.revid,
            text,
        });
    }
    let pe = lock.pe.as_ref().expect("checked");
    for (name, hash) in &pe.manifests {
        let bytes = get(
            &format!("pe/{name}!{hash}"),
            pe.sha256.get(name).map(String::as_str),
        )?;
        inputs.pe.insert(name.as_str().into(), bytes);
    }
    let wfcd = lock.wfcd.as_ref().expect("checked");
    for (file, sha) in &wfcd.files {
        let bytes = get(&format!("wfcd/{}/{file}", wfcd.tag), Some(sha))?;
        inputs.wfcd.insert(file.as_str().into(), bytes);
    }
    Ok(inputs)
}

impl SourceInputs {
    /// Parses the three sources: the wiki modules in the sandbox ([`WikiRecords::parse`]), the Public Export manifests
    /// ([`PeRecords::parse`], with the lock's build label and hashes), the WFCD files ([`WfcdRecords::parse`]).
    /// Unknown fields are counted in `report`.
    pub fn parse(
        &self,
        limits: &LuaLimits,
        report: &mut Report,
    ) -> Result<ParsedSources, DatagenError> {
        let wiki = WikiRecords::parse(&self.wiki, limits, report)?;
        let mut pe = PeRecords::parse(&self.pe, report)?;
        if let Some(pin) = &self.lock.pe {
            pe.build_label = pin.label().map(Into::into);
            pe.hashes = pin
                .manifests
                .iter()
                .map(|(k, v)| (k.as_str().into(), v.as_str().into()))
                .collect();
        }
        let wfcd = WfcdRecords::parse(
            self.lock.wfcd.as_ref().map(|w| w.tag.as_str()),
            &self.wfcd,
            report,
        )?;
        Ok(ParsedSources { wiki, pe, wfcd })
    }

    /// The source stamps of these inputs ([`stamps`]).
    pub fn stamps(&self) -> Vec<SourceStamp> {
        stamps(&self.lock)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::mock::{FakeUpstream, MockResponse, MockServer, fast_options};
    use super::*;
    use crate::NoProgress;
    use crate::tests::{code_spans, pipeline_md, table_cell};
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    /// A fresh directory under the system temporary directory (removed by the caller).
    pub(crate) fn temp_dir(name: &str) -> PathBuf {
        use std::sync::atomic::AtomicU32;
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "wfd-datagen-{name}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A developer configuration whose cache and lock live in `dir`.
    fn config(dir: &Path, lock: LockMode) -> PipelineConfig {
        let mut cfg = PipelineConfig::developer(dir);
        cfg.cache_dir = dir.join("cache");
        cfg.lock_file = Some(dir.join("sources.lock.toml"));
        cfg.lock = lock;
        cfg
    }

    fn client_for(server: &MockServer) -> PoliteClient {
        PoliteClient::for_test(fast_options(), &[server.host()])
    }

    /// The repository root (`crates/wfd-datagen/../..`).
    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// On the cache `wfd-datagen fetch --from-lock` fills (work-breakdown.md T05 acceptance): every locked input is
    /// present and matches the lock, every module converts and every record parses; the counts are those of
    /// `DS:wiki` (measured on the same revisions, research/tools/wiki-pins.tsv) for the modules pipeline.md §11 reads.
    #[test]
    #[ignore = "needs the source cache: run `cargo run -p wfd-datagen -- fetch --from-lock` first"]
    fn full_cache_parses_every_input() {
        let cfg = PipelineConfig::developer(&repo_root());
        let inputs = read_inputs(&cfg).unwrap();
        let mut report = Report::default();
        let t = Instant::now();
        let parsed = inputs.parse(&LuaLimits::default(), &mut report).unwrap();
        eprintln!("parsed in {:?}", t.elapsed());
        assert_eq!(inputs.wiki.len(), WIKI_MODULES.len());
        assert_eq!(parsed.wiki.modules.len(), WIKI_MODULES.len());

        // DS:wiki counts. Weapons and attacks: DS:wiki's 911 and 1,984 include the 157 records (157 attacks) of
        // `Weapons/data/railjack`, which pipeline.md §11 excludes (CONTRACTS.md T05 request T05-R2): 911 - 157 = 754,
        // 1,984 - 157 = 1,827. Enemies: 1,020 records, 1,019 names (`Death Scuttler` twice). Stances: 134 entries
        // with a WeaponType (106 stances, 28 shared weapon-type tables), where DS:wiki says 132 (request T05-R3).
        let c = parsed.wiki.counts();
        eprintln!("{c:?}");
        assert_eq!((c.weapons, c.attacks), (911 - 157, 1984 - 157));
        assert_eq!((c.enemies, c.enemy_names), (1020, 1019));
        assert_eq!((c.mods, c.arcanes, c.warframes), (1550, 166, 126));
        assert_eq!(c.stances, 134);
        assert_eq!(c.kitgun_combos, 1200);
        assert_eq!(parsed.wiki.mod_sets.len(), 19);
        assert_eq!(parsed.wiki.default_upgrades.len(), 89);
        assert_eq!(parsed.wiki.damage_types.health.len(), 34);
        assert_eq!(
            parsed
                .wiki
                .stances
                .values()
                .filter(|s| s.stanceless_stance)
                .count(),
            28
        );
        // Spot checks against the excerpts of DS:wiki §3, §6, §7.
        let w = |k: &str| {
            &parsed
                .wiki
                .weapons
                .iter()
                .find(|e| &*e.key == k)
                .unwrap()
                .record
        };
        assert_eq!(w("Acceltra").attacks[1].attack_parent_index, Some(1));
        assert_eq!(
            w("Furis")
                .attacks
                .iter()
                .find(|a| &*a.attack_name == "Incarnon Form")
                .unwrap()
                .incarnon_charges,
            Some(280.0)
        );
        assert_eq!(w("Hek").attacks[0].multishot, Some(7.0));
        let gunner = &parsed
            .wiki
            .enemies
            .iter()
            .find(|e| &*e.key == "Heavy Gunner")
            .unwrap()
            .record;
        assert_eq!(
            (
                gunner.stats.health,
                gunner.stats.armor,
                gunner.stats.base_level
            ),
            (Some(300.0), Some(500.0), Some(8.0))
        );
        assert_eq!(
            parsed.wiki.damage_types.health["Kuva Grineer"].negatives[0]
                .0
                .as_ref(),
            "Heat"
        );
        // Every upstream field is typed or listed as known: a new field shows up here first.
        assert!(
            report.unknown_fields.is_empty(),
            "{:?}",
            report.unknown_fields
        );

        // DS:pe §1.1 and §1.2 counts.
        let pe = &parsed.pe;
        assert_eq!((pe.weapons.len(), pe.railjack_weapons.len()), (841, 143));
        assert_eq!((pe.upgrades.len(), pe.mod_sets.len()), (1603, 19));
        assert_eq!((pe.arcanes.len(), pe.relics_skipped), (172, 3201));
        assert_eq!(
            (pe.warframes.len(), pe.abilities.len(), pe.sentinels.len()),
            (127, 13, 34)
        );
        assert_eq!(pe.textures.len(), 20154);
        assert_eq!(
            pe.upgrades
                .iter()
                .filter(|u| !u.upgrade_entries.is_empty())
                .count(),
            17
        );
        // The stand-in label of the index time; DE's label (2026.10.28.09.54) is not known to the pipeline (T05-R1).
        assert_eq!(pe.build_label.as_deref(), Some("index-20261028T171419Z"));
        // The nested riven records keep their fields too (`reverseValueSymbol` on 2 values).
        let values = || {
            pe.upgrades
                .iter()
                .flat_map(|u| &u.upgrade_entries)
                .flat_map(|e| &e.upgrade_values)
        };
        assert_eq!(values().count(), 289);
        assert_eq!(
            values()
                .filter(|v| v.reverse_value_symbol == Some(true))
                .count(),
            2
        );
        let furis = pe
            .weapons
            .iter()
            .find(|x| &*x.unique_name == "/Lotus/Weapons/Tenno/Pistol/AutoPistol")
            .unwrap();
        assert_eq!(
            (furis.critical_chance, furis.fire_rate),
            (Some(0.05), Some(10.0))
        );

        // DS:wfcd §2.1 counts.
        let n = |f: &str| parsed.wfcd.files[f].len();
        assert_eq!(
            (
                n("Primary.json"),
                n("Secondary.json"),
                n("Melee.json"),
                n("Arch-Gun.json"),
                n("Arch-Melee.json"),
                n("SentinelWeapons.json")
            ),
            (197, 149, 270, 20, 8, 24)
        );
        assert_eq!(parsed.wfcd.tag.as_deref(), cfg_tag(&inputs));
        assert_eq!(
            inputs.stamps().len(),
            WIKI_MODULES.len() + 1 + PE_MANIFESTS.len() + WFCD_FILES.len()
        );
    }

    fn cfg_tag(inputs: &SourceInputs) -> Option<&str> {
        inputs.lock.wfcd.as_ref().map(|w| w.tag.as_str())
    }

    #[test]
    fn conditional_get_by_etag() {
        let server = MockServer::start(|req| {
            if req.headers.get("if-none-match").map(String::as_str) == Some("\"v1\"") {
                MockResponse::status(304).header("ETag", "\"v1\"")
            } else {
                MockResponse::ok("body")
                    .header("ETag", "\"v1\"")
                    .header("Last-Modified", "Wed, 28 Oct 2026 17:14:19 GMT")
            }
        });
        let c = client_for(&server);
        let cancel = AtomicBool::new(false);
        let first = c
            .get_if_none_match(&server.url("/i"), None, &cancel)
            .unwrap();
        assert_eq!(
            (first.status, first.body.as_slice(), first.etag.as_deref()),
            (200, &b"body"[..], Some("\"v1\""))
        );
        let second = c
            .get_if_none_match(&server.url("/i"), first.etag.as_deref(), &cancel)
            .unwrap();
        assert_eq!((second.status, second.body.len()), (304, 0));
        let reqs = server.requests();
        assert_eq!(reqs.len(), 2);
        assert_eq!(
            reqs[0].headers.get("user-agent").map(String::as_str),
            Some(USER_AGENT)
        );
        assert_eq!(c.stats().not_modified, 1);
    }

    #[test]
    fn retry_after_is_honoured_on_429() {
        let n = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let n2 = n.clone();
        let server = MockServer::start(move |_| {
            if n2.fetch_add(1, Ordering::SeqCst) == 0 {
                MockResponse::status(429).header("Retry-After", "1")
            } else {
                MockResponse::ok("done")
            }
        });
        let c = client_for(&server);
        let t = Instant::now();
        let r = c
            .get(&server.url("/busy"), &AtomicBool::new(false))
            .unwrap();
        assert_eq!(r.body, b"done");
        assert!(
            t.elapsed() >= Duration::from_secs(1),
            "waited {:?}",
            t.elapsed()
        );
        assert_eq!(server.requests().len(), 2);
    }

    #[test]
    fn retries_stop_after_three() {
        let server = MockServer::start(|_| MockResponse::status(503));
        let c = client_for(&server);
        let err = c
            .get(&server.url("/down"), &AtomicBool::new(false))
            .unwrap_err();
        assert!(
            matches!(&err, DatagenError::Fetch { status, .. } if &**status == "503"),
            "{err}"
        );
        assert_eq!(server.requests().len(), 4, "one attempt and three retries");
    }

    #[test]
    fn a_404_is_not_retried_and_not_asked_again() {
        let server = MockServer::start(|req| match req.path() {
            "/gone" => MockResponse::status(404),
            _ => MockResponse::status(403),
        });
        let c = client_for(&server);
        let cancel = AtomicBool::new(false);
        for _ in 0..2 {
            let err = c.get(&server.url("/gone"), &cancel).unwrap_err();
            assert!(
                matches!(&err, DatagenError::Fetch { status, .. } if &**status == "404"),
                "{err}"
            );
        }
        assert_eq!(
            server.requests().len(),
            1,
            "the 404 is remembered for the run"
        );
        let err = c.get(&server.url("/forbidden"), &cancel).unwrap_err();
        assert!(
            matches!(&err, DatagenError::Fetch { status, .. } if &**status == "403"),
            "{err}"
        );
        assert_eq!(server.requests().len(), 2, "other 4xx are not retried");
    }

    #[test]
    fn requests_to_one_host_are_spaced() {
        let server = MockServer::start(|_| MockResponse::ok("x"));
        let opts = ClientOptions {
            min_interval: Duration::from_millis(300),
            ..fast_options()
        };
        let c = PoliteClient::for_test(opts, &[server.host()]);
        let cancel = AtomicBool::new(false);
        let t = Instant::now();
        c.get(&server.url("/a"), &cancel).unwrap();
        c.get(&server.url("/b"), &cancel).unwrap();
        assert!(
            t.elapsed() >= Duration::from_millis(300),
            "{:?}",
            t.elapsed()
        );
    }

    #[test]
    fn cancellation_stops_before_and_between_requests() {
        let server = MockServer::start(|_| MockResponse::status(429).header("Retry-After", "30"));
        let c = client_for(&server);
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            c.get(&server.url("/x"), &cancelled),
            Err(DatagenError::Cancelled)
        ));
        assert!(server.requests().is_empty());
        let cancel = AtomicBool::new(false);
        let t = Instant::now();
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(200));
                cancel.store(true, Ordering::SeqCst);
            });
            assert!(matches!(
                c.get(&server.url("/x"), &cancel),
                Err(DatagenError::Cancelled)
            ));
        });
        assert!(
            t.elapsed() < Duration::from_secs(5),
            "the Retry-After wait is cancellable"
        );
        assert_eq!(server.requests().len(), 1);
    }

    #[test]
    fn redirects_only_to_allowed_hosts() {
        let server = MockServer::start(|req| match req.path() {
            "/moved" => MockResponse::status(302).header("Location", "/here"),
            "/here" => MockResponse::ok("here"),
            _ => MockResponse::status(301).header("Location", "https://example.com/x"),
        });
        let c = client_for(&server);
        let cancel = AtomicBool::new(false);
        assert_eq!(c.get(&server.url("/moved"), &cancel).unwrap().body, b"here");
        assert!(matches!(
            c.get(&server.url("/away"), &cancel),
            Err(DatagenError::HostNotAllowed { .. })
        ));
    }

    /// A counter-driven server: the `n`-th request (0-based) gets `answer(n)`.
    fn scripted(answer: impl Fn(u32) -> MockResponse + Send + Sync + 'static) -> MockServer {
        let n = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        MockServer::start(move |_| answer(n.fetch_add(1, Ordering::SeqCst)))
    }

    /// §3.1 "Retries: only on HTTP 429, 503, 509 and connection errors": a 509, then a connection closed without an
    /// answer, then the body.
    #[test]
    fn retries_on_509_and_on_a_dropped_connection() {
        let server = scripted(|n| match n {
            0 => MockResponse::status(509),
            1 => MockResponse::hang_up(),
            _ => MockResponse::ok("third time"),
        });
        let c = client_for(&server);
        let r = c.get(&server.url("/x"), &AtomicBool::new(false)).unwrap();
        assert_eq!(r.body, b"third time");
        assert_eq!(server.requests().len(), 3);
        assert_eq!(c.stats().requests, 3);
    }

    /// §3.1 "honour `Retry-After` up to 60 s": a longer one is waited for the cap only (the cap shortened here).
    #[test]
    fn retry_after_is_capped() {
        let server = scripted(|n| match n {
            0 => MockResponse::status(429).header("Retry-After", "3600"),
            _ => MockResponse::ok("ok"),
        });
        let opts = ClientOptions {
            max_retry_after: Duration::from_millis(300),
            ..fast_options()
        };
        let c = PoliteClient::for_test(opts, &[server.host()]);
        let t = Instant::now();
        assert_eq!(
            c.get(&server.url("/x"), &AtomicBool::new(false))
                .unwrap()
                .body,
            b"ok"
        );
        let waited = t.elapsed();
        assert!(
            waited >= Duration::from_millis(300) && waited < Duration::from_secs(5),
            "{waited:?}"
        );
    }

    /// `Retry-After` as an HTTP date through the client: waited until that time.
    #[test]
    fn retry_after_http_date_is_honoured() {
        let at = time::http_date(std::time::SystemTime::now() + Duration::from_secs(2));
        let server = scripted(move |n| match n {
            0 => MockResponse::status(503).header("Retry-After", &at),
            _ => MockResponse::ok("ok"),
        });
        let c = client_for(&server);
        let t = Instant::now();
        c.get(&server.url("/x"), &AtomicBool::new(false)).unwrap();
        // The date has second precision: the wait is between 1 and 2 s.
        let waited = t.elapsed();
        assert!(
            waited >= Duration::from_millis(900) && waited < Duration::from_secs(5),
            "{waited:?}"
        );
    }

    /// §3.1 "read 60 s" is per read: a body that keeps arriving may take longer than the read timeout in total; a
    /// body that stalls for longer than it fails (after the retries); `max_body_time` bounds the whole body.
    #[test]
    fn read_timeout_is_per_read_and_the_body_has_a_total_bound() {
        let slow = MockServer::start(|_| {
            MockResponse::ok("0123456789").trickled(2, Duration::from_millis(100))
        });
        let opts = ClientOptions {
            read_timeout: Duration::from_millis(400),
            ..fast_options()
        };
        let c = PoliteClient::for_test(opts.clone(), &[slow.host()]);
        let t = Instant::now();
        let r = c.get(&slow.url("/slow"), &AtomicBool::new(false)).unwrap();
        assert_eq!(r.body, b"0123456789");
        assert!(
            t.elapsed() >= Duration::from_millis(400),
            "{:?}",
            t.elapsed()
        );
        assert_eq!(slow.requests().len(), 1, "no timeout, no retry");

        let stalled =
            MockServer::start(|_| MockResponse::ok("ab").trickled(1, Duration::from_secs(2)));
        let opts = ClientOptions {
            read_timeout: Duration::from_millis(200),
            max_retries: 1,
            ..fast_options()
        };
        let c = PoliteClient::for_test(opts, &[stalled.host()]);
        let err = c
            .get(&stalled.url("/stall"), &AtomicBool::new(false))
            .unwrap_err();
        assert!(matches!(&err, DatagenError::Fetch { .. }), "{err}");
        assert_eq!(
            stalled.requests().len(),
            2,
            "a stalled body is a connection error: retried"
        );

        let opts = ClientOptions {
            read_timeout: Duration::from_millis(400),
            max_body_time: Duration::from_millis(250),
            max_retries: 0,
            ..fast_options()
        };
        let c = PoliteClient::for_test(opts, &[slow.host()]);
        assert!(matches!(
            c.get(&slow.url("/slow"), &AtomicBool::new(false)),
            Err(DatagenError::Fetch { .. })
        ));
    }

    /// §3.1 "one request at a time per host; at most one request per second per host" across threads and clients:
    /// two threads on one client, and two clients that share the gate (as every `PoliteClient::new` does), are
    /// spaced; a slow answer holds the host until its body is read.
    ///
    /// The spacing is read from the gate's own send times (`HostGate::sent`), not from the mock server's receive
    /// stamps: on a loaded machine the server thread can stamp one request late and the next on time, which made the
    /// measured gap shorter than the gate's (the flaky run of the T18 rulings; CONTRACTS.md "T19"). Load can only
    /// lengthen the gate's gaps, so the bounds stay those of §3.1. Every request still reaches the server.
    #[test]
    fn hosts_are_spaced_across_threads_and_clients() {
        let server = MockServer::start(|_| MockResponse::ok("x"));
        let opts = ClientOptions {
            min_interval: Duration::from_millis(300),
            ..fast_options()
        };
        let gate = std::sync::Arc::new(client::HostGate::default());
        let a = PoliteClient::for_test_with_gate(opts.clone(), &[server.host()], gate.clone());
        let b = PoliteClient::for_test_with_gate(opts.clone(), &[server.host()], gate.clone());
        let cancel = AtomicBool::new(false);
        let gaps = |g: &client::HostGate| -> Vec<Duration> {
            let mut at: Vec<Instant> = g.sent.lock().unwrap().iter().map(|(_, t)| *t).collect();
            at.sort();
            at.windows(2).map(|w| w[1] - w[0]).collect()
        };
        std::thread::scope(|s| {
            for c in [&a, &a, &b, &b] {
                let (url, cancel) = (server.url("/t"), &cancel);
                s.spawn(move || c.get(&url, cancel).unwrap());
            }
        });
        assert_eq!(server.requests().len(), 4);
        let g = gaps(&gate);
        assert_eq!(g.len(), 3);
        assert!(g.iter().all(|d| *d >= Duration::from_millis(300)), "{g:?}");

        let slow =
            MockServer::start(|_| MockResponse::ok("abcd").trickled(1, Duration::from_millis(100)));
        let slow_gate = std::sync::Arc::new(client::HostGate::default());
        let c = PoliteClient::for_test_with_gate(fast_options(), &[slow.host()], slow_gate.clone());
        std::thread::scope(|s| {
            for _ in 0..2 {
                let (c, url, cancel) = (&c, slow.url("/s"), &cancel);
                s.spawn(move || c.get(&url, cancel).unwrap());
            }
        });
        assert_eq!(slow.requests().len(), 2);
        let g = gaps(&slow_gate);
        assert!(g[0] >= Duration::from_millis(380), "one at a time: {g:?}");

        // Every client of `PoliteClient::new` shares the process's gate.
        let (p, q) = (PoliteClient::new().unwrap(), PoliteClient::new().unwrap());
        assert!(p.shares_gate_with(&q));
        assert!(!a.shares_gate_with(&c));
    }

    /// `fetch` (newest inputs) into an empty cache, `--update-lock`, then a second run that finds everything current:
    /// the wiki is asked for revids only, the index answers 304, manifests and WFCD files come from the cache.
    #[test]
    fn latest_fetch_writes_the_lock_and_skips_unchanged_inputs() {
        let fake = FakeUpstream::start();
        let (client, up) = (fake.client(), fake.upstream());
        let dir = temp_dir("latest");
        let mut cfg = config(&dir, LockMode::Latest);
        cfg.update_lock = true;
        let cancel = AtomicBool::new(false);
        let r = fetch_sources_with(&cfg, &client, &up, &NoProgress, &cancel).unwrap();
        assert!(r.lock_written);
        // Wiki: one revid query and one content batch; PE: the index and the manifests; WFCD: dist-tags and files.
        assert_eq!(
            r.downloaded as usize,
            2 + (1 + PE_MANIFESTS.len()) + (1 + WFCD_FILES.len())
        );
        // The stand-in label of the index time, not a DE build label (request T05-R1).
        assert_eq!(r.build_label.as_deref(), Some("index-20261028T171419Z"));
        assert_eq!(r.wfcd_tag.as_deref(), Some("v1.0.0"));
        let lock = SourcesLock::read(cfg.lock_file.as_ref().unwrap()).unwrap();
        assert_eq!(lock.wiki.len(), WIKI_MODULES.len());
        assert_eq!(lock.wiki["Module:Stances/data"].revid, 1020);
        assert_eq!(
            lock.pe.as_ref().unwrap().manifests["ExportManifest.json"],
            "00_hash5+x"
        );
        assert_eq!(
            lock.pe.as_ref().unwrap().index_etag.as_deref(),
            Some("\"etag-1\"")
        );
        assert_eq!(
            lock.pe.as_ref().unwrap().index_last_modified.as_deref(),
            Some("2026-10-28T17:14:19Z")
        );
        assert_eq!(lock.pe.as_ref().unwrap().build_label, None);
        assert_eq!(r.inputs, stamps(&lock));
        // Content addresses verbatim: `+` not re-encoded.
        assert!(
            fake.server
                .requests()
                .iter()
                .any(|q| q.target == "/pe/Manifest/ExportManifest.json!00_hash5+x")
        );

        fake.server.clear();
        let again = fetch_sources_with(&cfg, &client, &up, &NoProgress, &cancel).unwrap();
        assert_eq!(again.downloaded, 1 + 1, "the revid query and the dist-tags");
        assert_eq!(fake.count("/api.php"), 1);
        assert_eq!(fake.count("/pe/Manifest/"), 0);
        assert_eq!(fake.count("/wfcd/"), 0);
        let index_req = fake
            .server
            .requests()
            .into_iter()
            .find(|q| q.path() == "/pe/index_en.txt.lzma")
            .unwrap();
        assert_eq!(
            index_req.headers.get("if-none-match").map(String::as_str),
            Some("\"etag-1\"")
        );

        // A new revision of one module: only that module is downloaded.
        let revid = fake.bump("Module:Mods/data", "return { changed = true }");
        fake.server.clear();
        fetch_sources_with(&cfg, &client, &up, &NoProgress, &cancel).unwrap();
        let content_req: Vec<_> = fake
            .server
            .requests()
            .into_iter()
            .filter(|q| {
                q.query()
                    .get("rvprop")
                    .is_some_and(|p| p.contains("content"))
            })
            .collect();
        assert_eq!(content_req.len(), 1);
        assert_eq!(content_req[0].query()["titles"], "Module:Mods/data");
        let lock = SourcesLock::read(cfg.lock_file.as_ref().unwrap()).unwrap();
        assert_eq!(lock.wiki["Module:Mods/data"].revid, revid);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `--from-lock` into an empty cache: wiki by revid (not by title), manifests by hash, WFCD at the tag; every input
    /// is then readable for a build and matches the lock.
    #[test]
    fn from_lock_restores_by_revid_hash_and_tag() {
        let fake = FakeUpstream::start();
        let (client, up) = (fake.client(), fake.upstream());
        let dir = temp_dir("fromlock");
        let mut cfg = config(&dir, LockMode::Latest);
        cfg.update_lock = true;
        let cancel = AtomicBool::new(false);
        fetch_sources_with(&cfg, &client, &up, &NoProgress, &cancel).unwrap();
        let old = fake.state.lock().unwrap().wiki["Module:Enum/data"][0].clone();
        // Upstream moves on: the lock must still restore the old revision and the old WFCD tag.
        fake.bump("Module:Enum/data", "return { newer = true }");
        fake.state.lock().unwrap().npm_latest = "2.0.0".into();

        let mut restore = config(&dir, LockMode::FromLock);
        restore.cache_dir = dir.join("cache2");
        fake.server.clear();
        let r = fetch_from_lock_with(&restore, &client, &up, &NoProgress, &cancel).unwrap();
        assert_eq!(r.unchanged, 0);
        assert_eq!(r.build_label, None, "--from-lock never reads the index");
        assert_eq!(
            r.inputs,
            stamps(&SourcesLock::read(restore.lock_file.as_ref().unwrap()).unwrap())
        );
        let api: Vec<_> = fake
            .server
            .requests()
            .into_iter()
            .filter(|q| q.path() == "/api.php")
            .collect();
        assert_eq!(api.len(), 1);
        assert!(api[0].query().contains_key("revids") && !api[0].query().contains_key("titles"));
        assert_eq!(fake.count("/npm/"), 0, "no version discovery");
        assert_eq!(
            fake.count("/pe/index_en.txt.lzma"),
            0,
            "manifests by hash need no index"
        );
        let inputs = read_inputs(&restore).unwrap();
        let enum_data = inputs
            .wiki
            .iter()
            .find(|w| &*w.title == "Module:Enum/data")
            .unwrap();
        assert_eq!(
            (enum_data.revid, enum_data.text.as_str()),
            (old.revid, old.content.as_str())
        );
        assert_eq!(inputs.wfcd.len(), WFCD_FILES.len());
        assert_eq!(inputs.pe.len(), PE_MANIFESTS.len());
        // A rerun finds everything in place.
        fake.server.clear();
        let again = fetch_from_lock_with(&restore, &client, &up, &NoProgress, &cancel).unwrap();
        assert_eq!(
            (again.downloaded, again.unchanged as usize),
            (
                0,
                WIKI_MODULES.len() + PE_MANIFESTS.len() + WFCD_FILES.len()
            )
        );
        assert!(fake.server.requests().is_empty());

        // `--only wiki` into another empty cache lists the wiki inputs only: the cache holds nothing else.
        let mut wiki_only = config(&dir, LockMode::FromLock);
        wiki_only.cache_dir = dir.join("cache3");
        wiki_only.only = Some(SourceKind::Wiki);
        let r = fetch_from_lock_with(&wiki_only, &client, &up, &NoProgress, &cancel).unwrap();
        assert_eq!(r.inputs.len(), WIKI_MODULES.len());
        assert!(r.inputs.iter().all(|s| &*s.source == "wiki"));
        assert_eq!((r.build_label, r.wfcd_tag), (None, None));
        // `--only wiki` into the full cache still lists the other sources, which the cache holds.
        let mut full = config(&dir, LockMode::FromLock);
        full.cache_dir = dir.join("cache2");
        full.only = Some(SourceKind::Wiki);
        let r = fetch_from_lock_with(&full, &client, &up, &NoProgress, &cancel).unwrap();
        assert_eq!(
            r.inputs.len(),
            WIKI_MODULES.len() + 1 + PE_MANIFESTS.len() + WFCD_FILES.len()
        );
        assert_eq!(r.wfcd_tag.as_deref(), Some("v1.0.0"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// An input upstream no longer serves is `data.lock_input_gone`; changed bytes are a lock error.
    #[test]
    fn from_lock_reports_inputs_that_are_gone_or_changed() {
        let fake = FakeUpstream::start();
        let (client, up) = (fake.client(), fake.upstream());
        let dir = temp_dir("gone");
        let mut cfg = config(&dir, LockMode::Latest);
        cfg.update_lock = true;
        let cancel = AtomicBool::new(false);
        fetch_sources_with(&cfg, &client, &up, &NoProgress, &cancel).unwrap();
        let mut n = 0;
        let mut restore = |only: SourceKind| {
            let mut c = config(&dir, LockMode::FromLock);
            n += 1;
            c.cache_dir = dir.join(format!("empty{n}"));
            c.only = Some(only);
            fetch_from_lock_with(&c, &client, &up, &NoProgress, &cancel)
        };
        // Wiki: the revision was deleted.
        fake.state
            .lock()
            .unwrap()
            .wiki
            .get_mut("Module:Arcane/data")
            .unwrap()[0]
            .revid = 1;
        let err = restore(SourceKind::Wiki).unwrap_err();
        assert!(
            matches!(&err, DatagenError::LockInputGone { kind: SourceKind::Wiki, file, locked } if &**file == "Module:Arcane/data" && &**locked == "1025"),
            "{err}"
        );
        assert_eq!(
            err.to_message().key,
            wfd_model::message::DataKey::LockInputGone
        );
        // Public Export: DE removed the old hash.
        fake.state
            .lock()
            .unwrap()
            .manifests
            .remove("ExportWeapons_en.json!00_hash0+x");
        let err = restore(SourceKind::Pe).unwrap_err();
        assert!(
            matches!(&err, DatagenError::LockInputGone { kind: SourceKind::Pe, file, .. } if &**file == "ExportWeapons_en.json"),
            "{err}"
        );
        // WFCD: different bytes at the same tag.
        fake.state
            .lock()
            .unwrap()
            .wfcd
            .get_mut("v1.0.0")
            .unwrap()
            .insert("Mods.json".into(), b"[]".to_vec());
        let err = restore(SourceKind::Wfcd).unwrap_err();
        assert!(
            matches!(&err, DatagenError::Lock { detail, .. } if detail.contains("Mods.json")),
            "{err}"
        );
        fake.state.lock().unwrap().wfcd.clear();
        let err = restore(SourceKind::Wfcd).unwrap_err();
        assert!(
            matches!(&err, DatagenError::LockInputGone { kind: SourceKind::Wfcd, locked, .. } if &**locked == "v1.0.0"),
            "{err}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The result-size limit: a batch that comes back without some contents is asked again in halves; `maxlag` is
    /// waited out.
    #[test]
    fn content_batches_halve_and_maxlag_is_retried() {
        let fake = FakeUpstream::start();
        fake.state.lock().unwrap().content_limit = Some(8);
        fake.state.lock().unwrap().maxlag = 1;
        let (client, up) = (fake.client(), fake.upstream());
        let dir = temp_dir("halve");
        let mut cfg = config(&dir, LockMode::Latest);
        cfg.only = Some(SourceKind::Wiki);
        let cancel = AtomicBool::new(false);
        let r = fetch_sources_with(&cfg, &client, &up, &NoProgress, &cancel).unwrap();
        assert_eq!(r.inputs.len(), WIKI_MODULES.len());
        assert_eq!(r.build_label, None, "--only wiki reads no index");
        let content_calls = fake
            .server
            .requests()
            .iter()
            .filter(|q| {
                q.query()
                    .get("rvprop")
                    .is_some_and(|p| p.contains("content"))
            })
            .count();
        assert!(
            content_calls > 4,
            "29 titles at 8 per answer need several halved batches: {content_calls}"
        );
        let latest = SourcesLock::read(&cfg.cache_dir.join(LATEST_LOCK_FILE)).unwrap();
        assert_eq!(latest.wiki.len(), WIKI_MODULES.len());
        assert!(latest.pe.is_none(), "--only wiki");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn offline_uses_the_cache_or_names_what_is_missing() {
        let fake = FakeUpstream::start();
        let (client, up) = (fake.client(), fake.upstream());
        let dir = temp_dir("offline");
        let cancel = AtomicBool::new(false);
        let mut cfg = config(&dir, LockMode::Latest);
        cfg.offline = true;
        assert!(matches!(
            fetch_sources_with(&cfg, &client, &up, &NoProgress, &cancel),
            Err(DatagenError::Offline { .. })
        ));
        assert!(fake.server.requests().is_empty());
        cfg.offline = false;
        cfg.update_lock = true;
        fetch_sources_with(&cfg, &client, &up, &NoProgress, &cancel).unwrap();
        fake.server.clear();
        for lock in [LockMode::Latest, LockMode::Pinned] {
            let mut c = config(&dir, lock);
            c.offline = true;
            let r = fetch_sources_with(&c, &client, &up, &NoProgress, &cancel).unwrap();
            assert_eq!(r.downloaded, 0);
        }
        assert!(
            fake.server.requests().is_empty(),
            "offline makes no request"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// "Check for updates" against the fake: nothing changed for the inputs just fetched; then a wiki edit, a new
    /// Public Export manifest and a new WFCD release are all reported, with 3 requests per check.
    #[test]
    fn check_updates_compares_upstream_with_the_active_bundle() {
        let fake = FakeUpstream::start();
        let (client, up) = (fake.client(), fake.upstream());
        let dir = temp_dir("check");
        let cfg = config(&dir, LockMode::Latest);
        let cancel = AtomicBool::new(false);
        let r = fetch_sources_with(&cfg, &client, &up, &NoProgress, &cancel).unwrap();
        let active = Manifest {
            schema_version: 1,
            data_version: "test".into(),
            game_baseline: "Hotfix 44.1.4".into(),
            created_at: "2026-11-28T00:00:00Z".into(),
            sources: r.inputs.clone(),
            curated_rev: "".into(),
            spec_rev: "".into(),
            licences: Vec::new(),
            coverage: Default::default(),
        };
        fake.server.clear();
        let before = client.stats();
        let same = check_updates_with(&cfg, &active, &client, &up, &cancel).unwrap();
        assert!(!same.changed, "{same:?}");
        assert!(same.wiki_changed_modules.is_empty());
        assert_eq!(
            (&*same.pe_build_label, &*same.wfcd_latest_tag),
            ("index-20261028T171419Z", "v1.0.0")
        );
        assert_eq!(fake.server.requests().len(), 3);
        assert!(same.checked_at.ends_with('Z'));
        // The index is asked by ETag (pipeline.md §9.2) and answers 304: nothing downloaded for it.
        let index_req = fake
            .server
            .requests()
            .into_iter()
            .find(|q| q.path() == "/pe/index_en.txt.lzma")
            .unwrap();
        assert_eq!(
            index_req.headers.get("if-none-match").map(String::as_str),
            Some("\"etag-1\"")
        );
        assert_eq!(client.stats().not_modified - before.not_modified, 1);

        fake.bump("Module:Weapons/data/melee", "return {}");
        let changed = check_updates_with(&cfg, &active, &client, &up, &cancel).unwrap();
        assert!(changed.changed);
        assert_eq!(
            &*changed.wiki_changed_modules,
            [Box::from("Module:Weapons/data/melee")]
        );

        let fake2 = FakeUpstream::start();
        {
            let mut st = fake2.state.lock().unwrap();
            st.npm_latest = "1.0.1".into();
        }
        let (client2, up2) = (fake2.client(), fake2.upstream());
        let wfcd_only = check_updates_with(&cfg, &active, &client2, &up2, &cancel).unwrap();
        assert_eq!(&*wfcd_only.wfcd_latest_tag, "v1.0.1");
        assert!(wfcd_only.changed);
        {
            // A new index (new ETag) that lists the same manifests is no change.
            let mut st = fake2.state.lock().unwrap();
            st.npm_latest = "1.0.0".into();
            st.index_etag = "\"etag-2\"".into();
            st.index_last_modified = "Thu, 26 Nov 2026 10:00:00 GMT".into();
        }
        let new_index = check_updates_with(&cfg, &active, &client2, &up2, &cancel).unwrap();
        assert!(!new_index.changed, "{new_index:?}");
        assert_eq!(&*new_index.pe_build_label, "index-20261126T100000Z");
        {
            let mut st = fake2.state.lock().unwrap();
            st.index_etag = "\"etag-3\"".into();
            st.index_text = st.index_text.replace("00_hash0+x", "00_newhash");
        }
        let pe_only = check_updates_with(&cfg, &active, &client2, &up2, &cancel).unwrap();
        assert!(pe_only.changed && pe_only.wiki_changed_modules.is_empty());

        let mut off = cfg.clone();
        off.offline = true;
        assert!(matches!(
            check_updates_with(&off, &active, &client, &up, &cancel),
            Err(DatagenError::Offline { .. })
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The User-Agent is the one of the pipeline.md §3.1 row, with `<version>` the crate version.
    #[test]
    fn user_agent_is_that_of_pipeline_md() {
        let cell = table_cell(&pipeline_md(), "User-Agent");
        let spans = code_spans(&cell);
        assert_eq!(
            spans[0].replace("<version>", env!("CARGO_PKG_VERSION")),
            USER_AGENT
        );
        assert!(cell.contains("no contact address"), "{cell}");
        assert!(
            !USER_AGENT.contains('@'),
            "no contact address (pipeline.md §3.1)"
        );
    }

    /// The hosts are exactly those of the pipeline.md §3.1 "Hosts allowed" row before "nothing else"; the hosts the row
    /// names after it (WFCD's image CDN) are not allowed.
    #[test]
    fn hosts_are_those_of_pipeline_md() {
        let cell = table_cell(&pipeline_md(), "Hosts allowed");
        let (allowed, rest) = cell
            .split_once("nothing else")
            .expect("`nothing else` in the §3.1 hosts row");
        assert_eq!(code_spans(allowed), ALLOWED_HOSTS);
        let excluded = code_spans(rest);
        assert!(!excluded.is_empty(), "{rest}");
        for h in &excluded {
            assert!(!is_allowed_host(h), "{h}");
        }
    }

    #[test]
    fn host_allow_list_matches_exact_names() {
        for h in ALLOWED_HOSTS {
            assert!(is_allowed_host(h));
        }
        assert!(is_allowed_host("Wiki.Warframe.com"));
        for h in [
            "api.github.com",
            "origin.warframe.com",
            "warframe.com",
            "evil.wiki.warframe.com",
            "wiki.warframe.com.evil",
        ] {
            assert!(!is_allowed_host(h), "{h}");
        }
    }
}
