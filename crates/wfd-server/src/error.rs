//! Error responses (server-api.md §2): every non-2xx response has the body `ErrorResponse { error: Message, issues? }`
//! with an i18n key, never English text (I-8). JSON is written as `application/json; charset=utf-8`.
//!
//! Owner: T11 (skeleton by T02d).

use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use wfd_model::MsgArg;
use wfd_model::api::ErrorResponse;
use wfd_model::message::{ApiKey, Message};

/// Content type of every JSON body (server-api.md §2 "Format").
pub const JSON_CONTENT_TYPE: &str = "application/json; charset=utf-8";

/// A non-2xx response: status and error body.
#[derive(Debug, Clone, PartialEq)]
pub struct ApiError {
    /// HTTP status.
    pub status: StatusCode,
    /// The body.
    pub body: ErrorResponse,
}

impl ApiError {
    /// An error without issues.
    pub fn new(status: StatusCode, error: Message) -> Self {
        ApiError {
            status,
            body: ErrorResponse::new(error),
        }
    }

    /// 501 `api.not_implemented` for a route of server-api.md §3 that is not wired yet (`route` = `"POST /api/calc"`).
    pub fn not_implemented(route: &str) -> Self {
        ApiError::new(
            StatusCode::NOT_IMPLEMENTED,
            ApiKey::NotImplemented.message().arg("route", route),
        )
    }

    /// 404 `api.not_found` (`what` = `"weapon"`, `"item"`, `"enemy"`, `"job"`, `"bundle"`, `"route"`).
    pub fn not_found(what: &str, id: impl Into<MsgArg>) -> Self {
        ApiError::new(
            StatusCode::NOT_FOUND,
            ApiKey::NotFound.message().arg("what", what).arg("id", id),
        )
    }

    /// 400 `api.bad_json` with the position of the error (line and column, 1-based; 0 when unknown).
    pub fn bad_json(line: usize, column: usize) -> Self {
        let n = |v: usize| u32::try_from(v).unwrap_or(u32::MAX);
        ApiError::new(
            StatusCode::BAD_REQUEST,
            ApiKey::BadJson
                .message()
                .arg("line", n(line))
                .arg("column", n(column)),
        )
    }

    /// 413 `api.payload_too_large` with the limit in bytes (server-api.md §12.3).
    pub fn payload_too_large(limit: usize) -> Self {
        ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            ApiKey::PayloadTooLarge
                .message()
                .arg("limit", u32::try_from(limit).unwrap_or(u32::MAX)),
        )
    }

    /// 421 `api.bad_host` (the `Host` header is not this server's loopback address, §12.3).
    pub fn bad_host(host: &str) -> Self {
        ApiError::new(
            StatusCode::MISDIRECTED_REQUEST,
            ApiKey::BadHost.message().arg("host", host),
        )
    }

    /// 403 `api.bad_origin` (a non-GET request with a foreign `Origin`, §12.3).
    pub fn bad_origin(origin: &str) -> Self {
        ApiError::new(
            StatusCode::FORBIDDEN,
            ApiKey::BadOrigin.message().arg("origin", origin),
        )
    }

    /// 500 `api.internal` naming the log entry (server-api.md §11).
    pub fn internal(error_id: &str) -> Self {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            ApiKey::Internal.message().arg("error_id", error_id),
        )
    }

    /// 422 `api.invalid` with the document issues (server-api.md §2).
    pub fn invalid(issues: Vec<Message>) -> Self {
        ApiError {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            body: ErrorResponse::invalid(issues),
        }
    }

    /// 409 with a conflict message (`opt.job_running`, `data.refresh_running`, both with `args.job`).
    pub fn conflict(error: Message) -> Self {
        ApiError::new(StatusCode::CONFLICT, error)
    }
}

/// A new error id for 500 responses and their log entry (`e-` and 12 hex digits).
pub fn new_error_id() -> String {
    format!("e-{:012x}", crate::jobs::random_u64() & 0xffff_ffff_ffff)
}

/// A 200 JSON response (server-api.md §2 "Format").
pub fn ok_json<T: Serialize>(value: &T) -> Response {
    json_response(StatusCode::OK, value)
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        json_response(self.status, &self.body)
    }
}

/// A JSON response with the content type of server-api.md §2. A value that cannot be serialized (a non-finite f64
/// outside an `ext_f64` field) becomes 500 `api.internal`.
pub fn json_response<T: Serialize>(status: StatusCode, value: &T) -> Response {
    match serde_json::to_vec(value) {
        Ok(bytes) => (status, [(header::CONTENT_TYPE, JSON_CONTENT_TYPE)], bytes).into_response(),
        Err(_) => {
            let body = ErrorResponse::new(ApiKey::Internal.message().arg("error_id", "serialize"));
            let bytes = serde_json::to_vec(&body).unwrap_or_default();
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                [(header::CONTENT_TYPE, JSON_CONTENT_TYPE)],
                bytes,
            )
                .into_response()
        }
    }
}
