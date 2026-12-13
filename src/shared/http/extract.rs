//! `Json`, `Path` and `Query` that reject with the envelope instead of axum's plain text.
//! Handlers use these, never the axum ones (ADR-0013).

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{FromRequest, FromRequestParts};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use super::envelope::failure;

#[derive(Debug, FromRequest)]
#[from_request(via(axum::Json), rejection(Rejection))]
pub struct Json<T>(pub T);

#[derive(Debug, FromRequestParts)]
#[from_request(via(axum::extract::Path), rejection(Rejection))]
pub struct Path<T>(pub T);

#[derive(Debug, FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(Rejection))]
pub struct Query<T>(pub T);

#[derive(Debug)]
pub struct Rejection {
    status: StatusCode,
    code: &'static str,
    detail: String,
}

impl From<JsonRejection> for Rejection {
    fn from(r: JsonRejection) -> Self {
        let status = r.status();
        let code = match status {
            StatusCode::PAYLOAD_TOO_LARGE => "body_too_large",
            StatusCode::UNSUPPORTED_MEDIA_TYPE => "unsupported_media_type",
            _ => "invalid_json",
        };
        Self {
            status,
            code,
            detail: r.body_text(),
        }
    }
}

impl From<PathRejection> for Rejection {
    fn from(r: PathRejection) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "invalid_path",
            detail: r.body_text(),
        }
    }
}

impl From<QueryRejection> for Rejection {
    fn from(r: QueryRejection) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "invalid_query",
            detail: r.body_text(),
        }
    }
}

impl IntoResponse for Rejection {
    fn into_response(self) -> Response {
        tracing::warn!(detail = %self.detail, code = self.code, "request refused");
        failure(self.status, self.code)
    }
}
