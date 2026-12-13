//! `GET /health`: the process is up (no dependencies). `GET /ready`: it can serve
//! (dependencies reachable). Both unauthenticated, both in the envelope.

use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::get;
use serde::Serialize;

use crate::modules::health::sources::Probe;
use crate::shared::http::envelope::{Envelope, failure, respond};

#[derive(Clone)]
struct Health {
    version: String,
    probe: Arc<dyn Probe>,
}

pub fn routes(version: String, probe: Arc<dyn Probe>) -> Router {
    Router::new()
        .route("/health", get(live))
        .route("/ready", get(ready))
        .with_state(Health { version, probe })
}

#[derive(Serialize)]
struct Status {
    status: &'static str,
    version: String,
}

async fn live(State(h): State<Health>) -> Response {
    respond(
        StatusCode::OK,
        Envelope::ok(Status {
            status: "ok",
            version: h.version,
        }),
    )
}

async fn ready(State(h): State<Health>) -> Response {
    match h.probe.ready().await {
        Ok(()) => respond(
            StatusCode::OK,
            Envelope::ok(Status {
                status: "ready",
                version: h.version,
            }),
        ),
        Err(err) => {
            tracing::warn!(error = %err, "not ready");
            failure(StatusCode::SERVICE_UNAVAILABLE, "not_ready")
        }
    }
}
