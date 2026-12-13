//! How a module error becomes a response. Each module implements `ApiError` for its error
//! enum in `apiv1` with one exhaustive `match`, then `impl IntoResponse` via `into_response`.

use axum::http::StatusCode;
use axum::response::Response;

use super::envelope::failure;

pub trait ApiError: std::error::Error {
    fn status(&self) -> StatusCode;
    /// Stable, snake_case, documented per module (`title_empty`, `not_found`).
    fn code(&self) -> &'static str;
}

/// Logs (4xx at warn, 5xx at error with the source chain) and builds the envelope.
pub fn into_response(err: &impl ApiError) -> Response {
    let status = err.status();
    let code = err.code();
    if status.is_server_error() {
        tracing::error!(error = %chain(err), code, "request failed");
    } else {
        tracing::warn!(error = %err, code, "request refused");
    }
    failure(status, code)
}

fn chain(err: &dyn std::error::Error) -> String {
    let mut out = err.to_string();
    let mut source = err.source();
    while let Some(cause) = source {
        out.push_str(": ");
        out.push_str(&cause.to_string());
        source = cause.source();
    }
    out
}
