//! Cancellation of superseded requests (server-api.md §6.1, §11): the frontend aborts a superseded EV or MC request,
//! axum drops the handler future, and [`CancelOnDrop`] sets the engine's [`CancelToken`], so MC stops between runs
//! (engine.md §8.3). Owner: T11; `/api/calc`, `/api/timeline` and `/api/explain` (T34) run their work through
//! [`spawn_cancellable`] or [`crate::AppState::run_interactive`].

use wfd_engine::CancelToken;

/// Sets its token when dropped, unless [`CancelOnDrop::disarm`]ed.
#[derive(Debug)]
pub struct CancelOnDrop {
    token: CancelToken,
    armed: bool,
}

impl CancelOnDrop {
    /// A guard over `token`.
    pub fn new(token: CancelToken) -> Self {
        CancelOnDrop { token, armed: true }
    }

    /// The guarded token.
    pub fn token(&self) -> &CancelToken {
        &self.token
    }

    /// The work finished: dropping the guard no longer cancels.
    pub fn disarm(mut self) {
        self.armed = false;
    }
}

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        if self.armed {
            self.token.cancel();
        }
    }
}

/// Runs blocking work on tokio's blocking pool (`spawn_blocking`) with a fresh [`CancelToken`] that is set when the
/// returned future is dropped before the work finishes (the client went away). A panic inside `f` is resumed on the
/// caller, so `tower_http::catch_panic` turns it into 500 `api.internal` (server-api.md §11).
pub async fn spawn_cancellable<T, F>(f: F) -> T
where
    T: Send + 'static,
    F: FnOnce(CancelToken) -> T + Send + 'static,
{
    let token = CancelToken::new();
    let guard = CancelOnDrop::new(token.clone());
    let result = tokio::task::spawn_blocking(move || f(token)).await;
    guard.disarm();
    match result {
        Ok(v) => v,
        Err(e) if e.is_panic() => std::panic::resume_unwind(e.into_panic()),
        Err(e) => panic!("blocking task did not complete: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn guard_cancels_unless_disarmed() {
        let t = CancelToken::new();
        drop(CancelOnDrop::new(t.clone()));
        assert!(t.is_cancelled());
        let t = CancelToken::new();
        let g = CancelOnDrop::new(t.clone());
        assert!(!g.token().is_cancelled());
        g.disarm();
        assert!(!t.is_cancelled());
    }

    #[tokio::test]
    async fn finished_work_is_not_cancelled() {
        let (tx, rx) = std::sync::mpsc::channel();
        let v = spawn_cancellable(move |tok| {
            tx.send(tok.clone()).unwrap();
            41 + 1
        })
        .await;
        assert_eq!(v, 42);
        assert!(!rx.recv().unwrap().is_cancelled());
    }

    /// A dropped request future (the browser aborted a superseded request) cancels the work between its steps.
    #[tokio::test]
    async fn dropping_the_future_cancels_the_work() {
        let (tx, rx) = std::sync::mpsc::channel();
        let work = spawn_cancellable(move |tok| {
            let mut steps = 0u32;
            while !tok.is_cancelled() && steps < 2000 {
                std::thread::sleep(Duration::from_millis(5));
                steps += 1;
            }
            tx.send((tok.is_cancelled(), steps)).unwrap();
        });
        assert!(
            tokio::time::timeout(Duration::from_millis(50), work)
                .await
                .is_err()
        );
        let (cancelled, steps) = tokio::task::spawn_blocking(move || rx.recv().unwrap())
            .await
            .unwrap();
        assert!(cancelled && steps < 2000, "{steps}");
    }

    #[tokio::test]
    #[should_panic(expected = "boom")]
    async fn panics_reach_the_caller() {
        spawn_cancellable(|_| panic!("boom")).await
    }
}
