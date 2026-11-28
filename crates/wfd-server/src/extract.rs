//! Request extractors with the error bodies of server-api.md §2. Owner: T11; every JSON route (T11's candidates, T34's
//! routes) takes its body as [`ApiJson`].

use axum::body::Bytes;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use serde::de::DeserializeOwned;

use crate::error::ApiError;
use crate::security::BODY_LIMIT;

/// A JSON request body: 400 `api.bad_json` with line and column when it is not valid JSON or does not match `T`
/// (the request types reject unknown fields), 413 `api.payload_too_large` above [`BODY_LIMIT`]. No `Content-Type` is
/// required (the frontend sends `application/json`; scripts may not).
#[derive(Debug, Clone, PartialEq)]
pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let bytes = Bytes::from_request(req, state).await.map_err(|e| {
            if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
                ApiError::payload_too_large(BODY_LIMIT)
            } else {
                ApiError::bad_json(0, 0)
            }
        })?;
        serde_json::from_slice(&bytes)
            .map(ApiJson)
            .map_err(|e| ApiError::bad_json(e.line(), e.column()))
    }
}
