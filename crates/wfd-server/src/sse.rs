//! Server-sent events (server-api.md §8.2, §9): the framing of a job's events, `Last-Event-ID` replay from the job's
//! ring buffer ([`EventLog`]), live events, keep-alive comments every [`KEEP_ALIVE`], and the end of the stream after
//! the terminal event. Owner: T11; the routes `GET /api/optimize/{job}/events` and `GET /api/data/refresh/{job}/events`
//! (T34) answer with [`stream`].
//!
//! ```text
//! event: started
//! id: 1
//! data: {"job":"opt-7f3a9c","plan":{…}}
//!
//! ```
//!
//! The body is a channel ([`http_body_util::channel::Channel`]) fed by a task per subscriber: it sends the kept events
//! after the client's `Last-Event-ID`, then every new one as the log's `watch` reports it, and a `: keep-alive` comment
//! when the job is quiet. The task ends after the terminal event (also when the client resumes after it: the stream then
//! ends without an event, which T12's client reads as "finished at or before the resume id"), or when the client is
//! gone (a send fails; at the latest at the next keep-alive).

use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use http_body_util::channel::{Channel, Sender};

use crate::jobs::{EventLog, JobEvent};

/// Interval of the keep-alive comments (server-api.md §8.2).
pub const KEEP_ALIVE: Duration = Duration::from_secs(15);

/// The keep-alive comment.
pub const KEEP_ALIVE_COMMENT: &str = ": keep-alive\n\n";

/// One SSE message: `event:`, `id:`, then one `data:` line per line of `data` (the JSON is compact, so one).
pub fn frame(name: &str, id: u64, data: &str) -> String {
    let mut s = format!("event: {name}\nid: {id}\n");
    for line in data.split('\n') {
        s.push_str("data: ");
        s.push_str(line);
        s.push('\n');
    }
    s.push('\n');
    s
}

/// The `Last-Event-ID` request header as a sequence id; absent or not a number = 0 (replay from the start).
pub fn last_event_id(headers: &HeaderMap) -> u64 {
    headers
        .get("last-event-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0)
}

/// The `text/event-stream` response of a job's events after `after` (module doc), with the keep-alive of §8.2.
pub fn stream<E: JobEvent>(log: Arc<EventLog<E>>, after: u64) -> Response {
    stream_with_keep_alive(log, after, KEEP_ALIVE)
}

/// [`stream`] with another keep-alive interval (tests).
pub fn stream_with_keep_alive<E: JobEvent>(
    log: Arc<EventLog<E>>,
    after: u64,
    keep_alive: Duration,
) -> Response {
    let (tx, body) = Channel::<Bytes, Infallible>::new(32);
    tokio::spawn(feed(log, after, keep_alive, tx));
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/event-stream"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
            (
                header::HeaderName::from_static("x-accel-buffering"),
                HeaderValue::from_static("no"),
            ),
        ],
        Body::new(body),
    )
        .into_response()
}

async fn feed<E: JobEvent>(
    log: Arc<EventLog<E>>,
    mut last: u64,
    keep_alive: Duration,
    mut tx: Sender<Bytes, Infallible>,
) {
    let mut newest = log.subscribe();
    let mut tick = tokio::time::interval_at(tokio::time::Instant::now() + keep_alive, keep_alive);
    loop {
        // Mark the current id seen before reading, so an event pushed after the read wakes `changed` below.
        newest.borrow_and_update();
        let (events, closed) = log.after(last);
        for (id, e) in events {
            last = id;
            match e.sse() {
                Ok((name, data)) => {
                    if tx.send_data(frame(name, id, &data).into()).await.is_err() {
                        return;
                    }
                }
                Err(err) => tracing::error!(id, %err, "event could not be serialized; skipped"),
            }
            if e.is_terminal() {
                return;
            }
        }
        if closed {
            return;
        }
        tokio::select! {
            changed = newest.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            _ = tick.tick() => {
                if tx.send_data(Bytes::from_static(KEEP_ALIVE_COMMENT.as_bytes())).await.is_err() {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_follow_section_8_2() {
        assert_eq!(
            frame("done", 95, r#"{"bundle_id":"b"}"#),
            "event: done\nid: 95\ndata: {\"bundle_id\":\"b\"}\n\n"
        );
        assert_eq!(
            frame("log", 2, "a\nb"),
            "event: log\nid: 2\ndata: a\ndata: b\n\n"
        );
    }

    #[test]
    fn last_event_id_parses_or_defaults_to_zero() {
        let mut h = HeaderMap::new();
        assert_eq!(last_event_id(&h), 0);
        h.insert("Last-Event-ID", HeaderValue::from_static(" 17 "));
        assert_eq!(last_event_id(&h), 17);
        h.insert("Last-Event-ID", HeaderValue::from_static("x"));
        assert_eq!(last_event_id(&h), 0);
    }
}
