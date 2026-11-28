//! SSE plumbing with a fake job (work-breakdown.md T11 acceptance "SSE replay test with a fake job"; server-api.md
//! §8.2, §9): framing, `Last-Event-ID` replay from the ring buffer, live events, keep-alive comments, and the end of
//! the stream after the terminal event. The job is a data-refresh job of the registry fed by the test, served through
//! a route that does what T34's `GET /api/data/refresh/{job}/events` does.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use http_body_util::BodyExt;
use tower::ServiceExt;
use wfd_model::api::{DataEvent, DataStep, JobState, OptEvent, OptResult};
use wfd_server::jobs::{JobRegistry, JobTable};
use wfd_server::sse;

struct Fake {
    jobs: JobRegistry,
    keep_alive: Duration,
}

async fn events(
    State(fake): State<Arc<Fake>>,
    Path(job): Path<String>,
    headers: HeaderMap,
) -> Response {
    match fake.jobs.refresh.get(&job) {
        Some(j) => sse::stream_with_keep_alive(
            j.events.clone(),
            sse::last_event_id(&headers),
            fake.keep_alive,
        ),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

fn app(fake: Arc<Fake>) -> Router {
    Router::new()
        .route("/api/data/refresh/{job}/events", get(events))
        .with_state(fake)
}

fn step(done: u32) -> DataEvent {
    DataEvent::Step {
        step: DataStep::Fetch,
        done,
        total: 5,
    }
}

/// A connected SSE response body, read frame by frame.
struct Client {
    body: Body,
    text: String,
}

impl Client {
    async fn open(app: &Router, job: &str, last_event_id: Option<u64>) -> Client {
        let mut req = Request::get(format!("/api/data/refresh/{job}/events"));
        if let Some(id) = last_event_id {
            req = req.header("Last-Event-ID", id.to_string());
        }
        let res = app
            .clone()
            .oneshot(req.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers()[header::CONTENT_TYPE], "text/event-stream");
        assert_eq!(res.headers()[header::CACHE_CONTROL], "no-cache");
        Client {
            body: res.into_body(),
            text: String::new(),
        }
    }

    /// Reads until `n` complete messages (events or comments) are buffered, or the stream ends.
    async fn read_messages(&mut self, n: usize) -> bool {
        while self.text.matches("\n\n").count() < n {
            match tokio::time::timeout(Duration::from_secs(5), self.body.frame()).await {
                Ok(Some(frame)) => {
                    let data = frame.unwrap().into_data().unwrap();
                    self.text.push_str(std::str::from_utf8(&data).unwrap());
                }
                Ok(None) => return false,
                Err(_) => panic!("no SSE data within 5 s; have {:?}", self.text),
            }
        }
        true
    }

    /// The stream ends (the server closed it).
    async fn assert_ends(&mut self) {
        match tokio::time::timeout(Duration::from_secs(5), self.body.frame()).await {
            Ok(None) => {}
            Ok(Some(f)) => panic!(
                "unexpected data after the end: {f:?} (have {:?})",
                self.text
            ),
            Err(_) => panic!("stream still open after 5 s"),
        }
    }

    /// The `(event, id, data)` of the buffered messages, keep-alive comments as `(":", 0, comment)`.
    fn messages(&self) -> Vec<(String, u64, String)> {
        self.text
            .split("\n\n")
            .filter(|m| !m.is_empty())
            .map(|m| {
                if let Some(c) = m.strip_prefix(':') {
                    return (":".to_owned(), 0, c.trim().to_owned());
                }
                let mut ev = (String::new(), 0, String::new());
                for line in m.lines() {
                    let (k, v) = line.split_once(": ").expect(line);
                    match k {
                        "event" => ev.0 = v.to_owned(),
                        "id" => ev.1 = v.parse().unwrap(),
                        "data" => ev.2 = v.to_owned(),
                        other => panic!("unexpected field {other}"),
                    }
                }
                ev
            })
            .collect()
    }

    fn events(&self) -> Vec<DataEvent> {
        self.messages()
            .into_iter()
            .filter(|(name, _, _)| name != ":")
            .map(|(name, _, data)| DataEvent::from_sse(&name, &data).unwrap())
            .collect()
    }
}

#[tokio::test]
async fn replay_then_live_events_then_end() {
    let fake = Arc::new(Fake {
        jobs: JobRegistry::new(),
        keep_alive: Duration::from_secs(15),
    });
    let app = app(fake.clone());
    let job = fake.jobs.refresh.start().unwrap();
    for i in 1..=3 {
        job.emit(step(i));
    }
    // A fresh subscriber gets the kept events, then live ones.
    let mut c = Client::open(&app, &job.id, None).await;
    assert!(c.read_messages(3).await);
    job.emit(step(4));
    assert!(c.read_messages(4).await);
    let ids: Vec<u64> = c.messages().iter().map(|m| m.1).collect();
    assert_eq!(ids, [1, 2, 3, 4]);
    assert_eq!(c.messages()[0].0, "step");
    let data: serde_json::Value = serde_json::from_str(&c.messages()[0].2).unwrap();
    assert_eq!(
        data,
        serde_json::json!({ "step": "fetch", "done": 1, "total": 5 })
    );

    // A client resuming with Last-Event-ID gets everything after it.
    let mut resumed = Client::open(&app, &job.id, Some(2)).await;
    assert!(resumed.read_messages(2).await);
    assert_eq!(resumed.events(), [step(3), step(4)]);

    // The terminal event ends every stream.
    job.emit(DataEvent::Done {
        bundle_id: "wfdata-x-1a2b3c4d".into(),
    });
    job.finish(JobState::Done, None, None);
    assert!(c.read_messages(5).await);
    c.assert_ends().await;
    assert_eq!(
        c.messages()[4],
        (
            "done".to_owned(),
            5,
            r#"{"bundle_id":"wfdata-x-1a2b3c4d"}"#.to_owned()
        )
    );
    assert!(resumed.read_messages(3).await);
    resumed.assert_ends().await;

    // A client resuming at or after the terminal id: the stream ends without an event.
    let mut late = Client::open(&app, &job.id, Some(5)).await;
    late.assert_ends().await;
    assert!(late.text.is_empty());
    // From an earlier id it gets the rest, terminal included, then the end.
    let mut replay = Client::open(&app, &job.id, Some(3)).await;
    assert!(replay.read_messages(2).await);
    replay.assert_ends().await;
    assert_eq!(replay.events().len(), 2);
}

#[tokio::test]
async fn quiet_jobs_send_keep_alive_comments() {
    let fake = Arc::new(Fake {
        jobs: JobRegistry::new(),
        keep_alive: Duration::from_millis(50),
    });
    let app = app(fake.clone());
    let job = fake.jobs.refresh.start().unwrap();
    job.emit(step(1));
    let mut c = Client::open(&app, &job.id, None).await;
    assert!(c.read_messages(3).await);
    let m = c.messages();
    assert_eq!(m[0].1, 1);
    assert_eq!(m[1], (":".to_owned(), 0, "keep-alive".to_owned()));
    assert_eq!(m[2].0, ":");
    job.emit(DataEvent::Cancelled);
    assert!(c.read_messages(4).await);
    c.assert_ends().await;
    assert_eq!(c.events().last(), Some(&DataEvent::Cancelled));
}

/// A job finished without its terminal event (a panicking job marked `failed`, server-api.md §11) still ends every
/// stream: `Job::finish` closes the log. Late subscribers get the kept events, then the end.
#[tokio::test]
async fn finishing_without_a_terminal_event_ends_the_streams() {
    let fake = Arc::new(Fake {
        jobs: JobRegistry::new(),
        keep_alive: Duration::from_secs(15),
    });
    let app = app(fake.clone());
    let job = fake.jobs.refresh.start().unwrap();
    job.emit(step(1));
    let mut c = Client::open(&app, &job.id, None).await;
    assert!(c.read_messages(1).await);
    job.finish(JobState::Failed, None, None);
    c.assert_ends().await;
    assert_eq!(c.events(), [step(1)]);
    assert_eq!(job.emit(step(2)), None);
    let mut late = Client::open(&app, &job.id, None).await;
    assert!(late.read_messages(1).await);
    late.assert_ends().await;
    assert_eq!(late.events(), [step(1)]);
}

/// The ring keeps the last 1,000 events: a client resuming from an evicted id gets the oldest kept ones.
#[tokio::test]
async fn ring_buffer_replays_the_last_thousand() {
    let fake = Arc::new(Fake {
        jobs: JobRegistry::new(),
        keep_alive: Duration::from_secs(15),
    });
    let app = app(fake.clone());
    let job = fake.jobs.refresh.start().unwrap();
    for i in 1..=1100 {
        job.emit(step(i));
    }
    job.emit(DataEvent::Cancelled);
    let mut c = Client::open(&app, &job.id, Some(10)).await;
    while c.read_messages(usize::MAX).await {}
    let m = c.messages();
    assert_eq!(m.len(), 1000);
    assert_eq!(m.first().unwrap().1, 102);
    assert_eq!(m.last().unwrap().1, 1101);
}

/// Optimizer events use the same framing; `started` carries the job id the sink stamps (T02d-5).
#[test]
fn optimizer_events_frame_like_data_events() {
    let table: JobTable<OptEvent, OptResult> = JobTable::new("opt");
    let job = table.start().unwrap();
    assert!(job.id.starts_with("opt-"));
    let e: OptEvent = serde_json::from_value(serde_json::json!({
        "event": "log", "message": { "key": "opt.log.mc_rerank", "args": {} }
    }))
    .unwrap();
    assert_eq!(job.emit(e.clone()), Some(1));
    let (events, closed) = job.events.after(0);
    assert!(!closed);
    let (name, data) = e.to_sse().unwrap();
    assert_eq!(
        sse::frame(name, events[0].0, &data),
        format!("event: log\nid: 1\ndata: {data}\n\n")
    );
}
