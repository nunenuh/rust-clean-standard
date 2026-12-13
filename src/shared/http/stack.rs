//! The middleware every api gets (ADR-0013), outermost first:
//! request id (set + echoed) → trace span with the id → panic → 500 envelope →
//! timeout → 408 envelope → body limit (413 envelope via `extract::Json`),
//! plus enveloped 404 and 405 fallbacks.

use std::any::Any;
use std::time::Duration;

use axum::Router;
use axum::error_handling::HandleErrorLayer;
use axum::extract::{DefaultBodyLimit, Request};
use axum::http::StatusCode;
use axum::response::Response;
use tower::ServiceBuilder;
use tower::timeout::TimeoutLayer;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::TraceLayer;

use super::envelope::failure;

#[derive(Debug, Clone)]
pub struct HttpLimits {
    pub request_timeout: Duration,
    pub body_limit_bytes: usize,
}

pub fn harden(router: Router, limits: &HttpLimits) -> Router {
    router
        .fallback(|| async { failure(StatusCode::NOT_FOUND, "not_found") })
        .method_not_allowed_fallback(|| async {
            failure(StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed")
        })
        .layer(DefaultBodyLimit::max(limits.body_limit_bytes))
        .layer(
            ServiceBuilder::new()
                .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
                .layer(TraceLayer::new_for_http().make_span_with(span))
                .layer(PropagateRequestIdLayer::x_request_id())
                .layer(CatchPanicLayer::custom(on_panic))
                .layer(HandleErrorLayer::new(on_timeout))
                .layer(TimeoutLayer::new(limits.request_timeout)),
        )
}

fn span(req: &Request) -> tracing::Span {
    let request_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    tracing::info_span!("request", method = %req.method(), path = %req.uri().path(), request_id)
}

fn on_panic(_: Box<dyn Any + Send + 'static>) -> Response {
    tracing::error!("handler panicked");
    failure(StatusCode::INTERNAL_SERVER_ERROR, "internal")
}

async fn on_timeout(err: tower::BoxError) -> Response {
    if err.is::<tower::timeout::error::Elapsed>() {
        failure(StatusCode::REQUEST_TIMEOUT, "timeout")
    } else {
        tracing::error!(error = %err, "middleware failed");
        failure(StatusCode::INTERNAL_SERVER_ERROR, "internal")
    }
}
