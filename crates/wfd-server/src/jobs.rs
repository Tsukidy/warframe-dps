//! Job registry (server-api.md §8, §9, §11): optimizer and data-refresh jobs with their cancel token, event ring
//! buffer and result. Owner: T11; T34 starts the jobs (`routes/{optimize,data}.rs`).
//!
//! - [`EventLog`]: the last [`RING_CAPACITY`] events of a job with per-job sequence ids starting at 1 (the SSE `id:`),
//!   a `tokio::sync::watch` of the newest id for live subscribers, `progress` throttling to 4 per second, and closed
//!   after the terminal event (`done`, `cancelled`, `failed`). The SSE stream of a job is [`crate::sse::stream`].
//! - [`Job`]: id, [`CancelToken`] (the optimizer's `JobControl.cancel` and the engine's MC cancel are this token,
//!   CONTRACTS.md T02d-4), event log, state, result, error, start time.
//! - [`JobTable`]: one job kind; one running job at a time (a second start is refused with the running job's id, the
//!   409 `opt.job_running` / `data.refresh_running` of server-api.md §8.1, §9); finished jobs are kept for
//!   [`RETENTION`] (one hour, §8.1) and pruned on the next start or lookup.
//! - [`JobRegistry`]: the two tables of [`crate::AppState::jobs`].

use std::collections::VecDeque;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::watch;
use wfd_engine::CancelToken;
use wfd_model::api::{DataEvent, DataReport, JobState, JobStatus, OptEvent, OptResult};
use wfd_model::message::Message;

/// Events kept per job for `Last-Event-ID` replay (server-api.md §8.2).
pub const RING_CAPACITY: usize = 1000;

/// Minimum interval between two kept `progress` events: 4 per second (server-api.md §8.2).
pub const PROGRESS_INTERVAL: Duration = Duration::from_millis(250);

/// How long a finished job stays queryable (server-api.md §8.1).
pub const RETENTION: Duration = Duration::from_secs(3600);

/// An event type of a job stream: its SSE framing (`event:` name and `data:` JSON) and its role.
pub trait JobEvent: Clone + Send + Sync + 'static {
    /// The SSE `event:` name and `data:` JSON.
    fn sse(&self) -> Result<(&'static str, String), serde_json::Error>;
    /// The stream ends after this event.
    fn is_terminal(&self) -> bool;
    /// A progress event, throttled to [`PROGRESS_INTERVAL`] and remembered as `JobStatus.last_progress`.
    fn is_progress(&self) -> bool {
        false
    }
}

impl JobEvent for OptEvent {
    fn sse(&self) -> Result<(&'static str, String), serde_json::Error> {
        self.to_sse()
    }
    fn is_terminal(&self) -> bool {
        OptEvent::is_terminal(self)
    }
    fn is_progress(&self) -> bool {
        matches!(self, OptEvent::Progress { .. })
    }
}

impl JobEvent for DataEvent {
    fn sse(&self) -> Result<(&'static str, String), serde_json::Error> {
        self.to_sse()
    }
    fn is_terminal(&self) -> bool {
        DataEvent::is_terminal(self)
    }
}

/// Locks a mutex, ignoring poisoning: every critical section below leaves the data consistent.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The event ring buffer of one job (module doc).
#[derive(Debug)]
pub struct EventLog<E> {
    inner: Mutex<LogInner<E>>,
    newest: watch::Sender<u64>,
}

#[derive(Debug)]
struct LogInner<E> {
    events: VecDeque<(u64, E)>,
    last_id: u64,
    closed: bool,
    last_progress: Option<Instant>,
    capacity: usize,
}

impl<E: JobEvent> Default for EventLog<E> {
    fn default() -> Self {
        EventLog::with_capacity(RING_CAPACITY)
    }
}

impl<E: JobEvent> EventLog<E> {
    /// An empty log keeping [`RING_CAPACITY`] events.
    pub fn new() -> Self {
        EventLog::default()
    }

    /// An empty log keeping `capacity` (≥ 1) events.
    pub fn with_capacity(capacity: usize) -> Self {
        EventLog {
            inner: Mutex::new(LogInner {
                events: VecDeque::new(),
                last_id: 0,
                closed: false,
                last_progress: None,
                capacity: capacity.max(1),
            }),
            newest: watch::Sender::new(0),
        }
    }

    /// Appends an event and returns its id; `None` when the event was dropped: a `progress` event within
    /// [`PROGRESS_INTERVAL`] of the previous kept one, or any event after the terminal one.
    pub fn push(&self, e: E) -> Option<u64> {
        let id = {
            let mut g = lock(&self.inner);
            if g.closed {
                return None;
            }
            if e.is_progress() {
                let now = Instant::now();
                if g.last_progress
                    .is_some_and(|t| now.duration_since(t) < PROGRESS_INTERVAL)
                {
                    return None;
                }
                g.last_progress = Some(now);
            }
            g.last_id += 1;
            let id = g.last_id;
            g.closed = e.is_terminal();
            if g.events.len() == g.capacity {
                g.events.pop_front();
            }
            g.events.push_back((id, e));
            id
        };
        self.newest.send_replace(id);
        Some(id)
    }

    /// The kept events with an id greater than `after`, oldest first, and whether the log is closed. A client that
    /// resumes from an id older than the ring buffer gets the oldest kept events.
    pub fn after(&self, after: u64) -> (Vec<(u64, E)>, bool) {
        let g = lock(&self.inner);
        let events = g
            .events
            .iter()
            .filter(|(id, _)| *id > after)
            .cloned()
            .collect();
        (events, g.closed)
    }

    /// Closes the log without a terminal event ([`Job::finish`]): later events are dropped, and live subscribers are
    /// woken so their streams end. Idempotent.
    pub fn close(&self) {
        {
            let mut g = lock(&self.inner);
            if g.closed {
                return;
            }
            g.closed = true;
        }
        // Wake the subscribers (the id is unchanged; `watch` notifies on every send).
        self.newest.send_modify(|_| {});
    }

    /// A receiver of the newest id, for live subscribers ([`crate::sse::stream`]).
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.newest.subscribe()
    }

    /// The id of the newest event (0 before the first).
    pub fn last_id(&self) -> u64 {
        lock(&self.inner).last_id
    }

    /// The terminal event was pushed, or the log was closed ([`EventLog::close`]).
    pub fn is_closed(&self) -> bool {
        lock(&self.inner).closed
    }
}

/// One optimizer or data-refresh job (module doc).
#[derive(Debug)]
pub struct Job<E, R> {
    /// Job id (`opt-7f3a9c`, `refresh-04be11`).
    pub id: Box<str>,
    /// The job's cancel flag: `DELETE` sets it (server-api.md §8.3); the job checks it.
    pub cancel: CancelToken,
    /// The event ring buffer behind the SSE stream.
    pub events: Arc<EventLog<E>>,
    started_at: Box<str>,
    record: Mutex<JobRecord<R>>,
}

#[derive(Debug)]
struct JobRecord<R> {
    state: JobState,
    result: Option<R>,
    error: Option<Message>,
    last_progress: Option<serde_json::Value>,
    finished: Option<Instant>,
}

impl<E: JobEvent, R: Clone> Job<E, R> {
    /// A running job.
    pub fn new(id: impl Into<Box<str>>) -> Self {
        Job {
            id: id.into(),
            cancel: CancelToken::new(),
            events: Arc::new(EventLog::new()),
            started_at: crate::time::now_rfc3339().into(),
            record: Mutex::new(JobRecord {
                state: JobState::Running,
                result: None,
                error: None,
                last_progress: None,
                finished: None,
            }),
        }
    }

    /// Records an event: appended to the ring buffer ([`EventLog::push`]; `None` when dropped), and a progress
    /// event becomes `JobStatus.last_progress` even when throttled.
    pub fn emit(&self, e: E) -> Option<u64> {
        if e.is_progress()
            && let Ok((_, data)) = e.sse()
            && let Ok(v) = serde_json::from_str(&data)
        {
            lock(&self.record).last_progress = Some(v);
        }
        self.events.push(e)
    }

    /// Ends the job: state, result (the anytime result of a cancelled job) and error, and closes the event log
    /// ([`EventLog::close`]), so every SSE stream of the job ends (server-api.md §11: a job that panicked is marked
    /// `failed`, possibly without its terminal event). The caller emits the terminal event ([`Job::emit`]) first:
    /// events emitted after `finish` are dropped. A second call is ignored.
    pub fn finish(&self, state: JobState, result: Option<R>, error: Option<Message>) {
        {
            let mut g = lock(&self.record);
            if g.finished.is_some() {
                return;
            }
            g.state = state;
            g.result = result;
            g.error = error;
            g.finished = Some(Instant::now());
        }
        self.events.close();
    }

    /// Requests cancellation (server-api.md §8.3 `DELETE`).
    pub fn request_cancel(&self) {
        self.cancel.cancel();
    }

    /// The job is still running.
    pub fn is_running(&self) -> bool {
        lock(&self.record).finished.is_none()
    }

    /// Start time (RFC 3339).
    pub fn started_at(&self) -> &str {
        &self.started_at
    }

    /// `GET /api/optimize/{job}` (server-api.md §8.3).
    pub fn status(&self) -> JobStatus<R> {
        let g = lock(&self.record);
        JobStatus {
            job: self.id.clone(),
            state: g.state,
            started_at: self.started_at.clone(),
            last_progress: g.last_progress.clone(),
            result: g.result.clone(),
            error: g.error.clone(),
        }
    }

    fn expired(&self, now: Instant, retention: Duration) -> bool {
        lock(&self.record)
            .finished
            .is_some_and(|t| now.duration_since(t) >= retention)
    }
}

/// The jobs of one kind (module doc).
#[derive(Debug)]
pub struct JobTable<E, R> {
    prefix: &'static str,
    retention: Duration,
    jobs: Mutex<Vec<Arc<Job<E, R>>>>,
}

impl<E: JobEvent, R: Clone> JobTable<E, R> {
    /// A table whose ids are `<prefix>-<6 hex>`, keeping finished jobs for [`RETENTION`].
    pub fn new(prefix: &'static str) -> Self {
        JobTable::with_retention(prefix, RETENTION)
    }

    /// A table keeping finished jobs for `retention` (tests).
    pub fn with_retention(prefix: &'static str, retention: Duration) -> Self {
        JobTable {
            prefix,
            retention,
            jobs: Mutex::new(Vec::new()),
        }
    }

    /// Starts a job, unless one is running: `Err` carries the running job's id (409 with `args.job`).
    pub fn start(&self) -> Result<Arc<Job<E, R>>, Box<str>> {
        let mut jobs = lock(&self.jobs);
        prune(&mut jobs, self.retention);
        if let Some(running) = jobs.iter().find(|j| j.is_running()) {
            return Err(running.id.clone());
        }
        let id = loop {
            let id = format!("{}-{:06x}", self.prefix, random_u64() & 0xff_ffff);
            if !jobs.iter().any(|j| *j.id == *id) {
                break id;
            }
        };
        let job = Arc::new(Job::new(id));
        jobs.push(job.clone());
        Ok(job)
    }

    /// The job with this id (running, or finished within the retention time).
    pub fn get(&self, id: &str) -> Option<Arc<Job<E, R>>> {
        let mut jobs = lock(&self.jobs);
        prune(&mut jobs, self.retention);
        jobs.iter().find(|j| &*j.id == id).cloned()
    }

    /// The running job, if any.
    pub fn running(&self) -> Option<Arc<Job<E, R>>> {
        lock(&self.jobs).iter().find(|j| j.is_running()).cloned()
    }

    /// Requests cancellation of every running job (graceful shutdown, server-api.md §1.2 step 7).
    pub fn cancel_all(&self) {
        for j in lock(&self.jobs).iter().filter(|j| j.is_running()) {
            j.request_cancel();
        }
    }
}

fn prune<E: JobEvent, R: Clone>(jobs: &mut Vec<Arc<Job<E, R>>>, retention: Duration) {
    let now = Instant::now();
    jobs.retain(|j| !j.expired(now, retention));
}

/// The job tables of [`crate::AppState`] (server-api.md §11).
#[derive(Debug)]
pub struct JobRegistry {
    /// Optimizer jobs (`opt-…`, server-api.md §8).
    pub optimizer: JobTable<OptEvent, OptResult>,
    /// Data-refresh jobs (`refresh-…`, server-api.md §9); the result is the refresh report.
    pub refresh: JobTable<DataEvent, DataReport>,
}

impl Default for JobRegistry {
    fn default() -> Self {
        JobRegistry {
            optimizer: JobTable::new("opt"),
            refresh: JobTable::new("refresh"),
        }
    }
}

impl JobRegistry {
    /// Empty tables.
    pub fn new() -> Self {
        JobRegistry::default()
    }

    /// Cancels every running job (shutdown).
    pub fn cancel_all(&self) {
        self.optimizer.cancel_all();
        self.refresh.cancel_all();
    }
}

/// A random 64-bit value for ids (job ids, error ids); not cryptographic.
pub fn random_u64() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos()),
    );
    h.finish()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use wfd_model::api::DataStep;

    pub(crate) fn step(done: u32) -> DataEvent {
        DataEvent::Step {
            step: DataStep::Fetch,
            done,
            total: 10,
        }
    }

    #[test]
    fn ids_count_from_one_and_the_ring_keeps_the_newest() {
        let log = EventLog::with_capacity(3);
        for i in 0..5 {
            assert_eq!(log.push(step(i)), Some(u64::from(i) + 1));
        }
        let (events, closed) = log.after(0);
        assert!(!closed);
        assert_eq!(
            events.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            [3, 4, 5]
        );
        assert_eq!(log.after(4).0.len(), 1);
        assert!(log.after(5).0.is_empty());
        assert_eq!(log.last_id(), 5);
        assert_eq!(log.push(DataEvent::Cancelled), Some(6));
        assert!(log.is_closed());
        assert_eq!(log.push(step(9)), None, "nothing after the terminal event");
        assert_eq!(*log.subscribe().borrow(), 6);
    }

    #[test]
    fn progress_is_throttled_and_kept_as_last_progress() {
        let job: Job<OptEvent, OptResult> = Job::new("opt-000001");
        let progress = |evaluated: u64| -> OptEvent {
            serde_json::from_value(serde_json::json!({
                "event": "progress", "phase": "main_search", "fraction": 0.5, "evaluated": evaluated,
                "bounded": 0, "pruned": 0, "rate_per_s": 1.0, "elapsed_ms": 10, "eta_s": null, "gap": null
            }))
            .unwrap()
        };
        assert_eq!(job.emit(progress(1)), Some(1));
        assert_eq!(job.emit(progress(2)), None, "within 250 ms");
        let st = job.status();
        assert_eq!(st.state, JobState::Running);
        assert_eq!(st.last_progress.unwrap()["evaluated"], 2);
        std::thread::sleep(PROGRESS_INTERVAL);
        assert_eq!(job.emit(progress(3)), Some(2));
    }

    #[test]
    fn one_running_job_per_table_and_retention() {
        let table: JobTable<DataEvent, DataReport> =
            JobTable::with_retention("refresh", Duration::from_millis(50));
        let a = table.start().unwrap();
        assert!(a.id.starts_with("refresh-") && a.id.len() == "refresh-".len() + 6);
        assert_eq!(table.start().unwrap_err(), a.id);
        assert!(table.get(&a.id).is_some());
        assert_eq!(table.running().map(|j| j.id.clone()), Some(a.id.clone()));
        table.cancel_all();
        assert!(a.cancel.is_cancelled());
        a.finish(JobState::Cancelled, None, None);
        a.finish(JobState::Done, None, None);
        assert_eq!(
            a.status().state,
            JobState::Cancelled,
            "the first finish wins"
        );
        assert!(!a.is_running());
        assert!(a.events.is_closed(), "finish closes the event log");
        assert_eq!(a.emit(DataEvent::Cancelled), None, "nothing after finish");
        let b = table.start().unwrap();
        assert_ne!(a.id, b.id);
        std::thread::sleep(Duration::from_millis(60));
        assert!(
            table.get(&a.id).is_none(),
            "pruned after the retention time"
        );
        assert!(table.get(&b.id).is_some(), "running jobs are never pruned");
        assert_eq!(*b.started_at().as_bytes().last().unwrap(), b'Z');
    }
}
