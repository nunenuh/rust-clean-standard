//! `NotesError` → status + stable code. One exhaustive `match`: a new variant that is not
//! mapped does not compile (ADR-0014).

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::modules::notes::domain::error::NotesError;
use crate::shared::http::error::{ApiError, into_response};

impl ApiError for NotesError {
    fn status(&self) -> StatusCode {
        match self {
            NotesError::Rejected(_) => StatusCode::UNPROCESSABLE_ENTITY,
            NotesError::NotFound => StatusCode::NOT_FOUND,
            NotesError::Infra(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            NotesError::Rejected(r) => r.code(),
            NotesError::NotFound => "not_found",
            NotesError::Infra(_) => "internal",
        }
    }
}

impl IntoResponse for NotesError {
    fn into_response(self) -> Response {
        into_response(&self)
    }
}
