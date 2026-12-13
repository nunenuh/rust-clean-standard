//! One response shape for every route, including 404/405/408/413/500 from the stack:
//! `{"success", "data", "error": {"code", "message"}, "meta"?}`. `code` is stable and
//! machine-readable; `message` is the generic status text. Detail goes to the log only.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Envelope<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<ErrorBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ErrorBody {
    pub code: &'static str,
    pub message: &'static str,
}

/// Paging (ADR-0013): pass `next_cursor` back as `?after=` for the next page.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Meta {
    pub next_cursor: Option<String>,
}

impl<T: Serialize> Envelope<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            meta: None,
        }
    }

    pub fn page(data: T, next_cursor: Option<String>) -> Self {
        Self {
            meta: Some(Meta { next_cursor }),
            ..Self::ok(data)
        }
    }
}

impl Envelope<()> {
    pub fn failed(status: StatusCode, code: &'static str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(ErrorBody {
                code,
                message: status.canonical_reason().unwrap_or("error"),
            }),
            meta: None,
        }
    }
}

/// `status` + the envelope as JSON.
pub fn respond<T: Serialize>(status: StatusCode, envelope: Envelope<T>) -> Response {
    (status, Json(envelope)).into_response()
}

/// A failure response with a stable `code`.
pub fn failure(status: StatusCode, code: &'static str) -> Response {
    respond(status, Envelope::failed(status, code))
}
