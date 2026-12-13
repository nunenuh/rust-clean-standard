//! `GET /health`: says the process is up and which build it is. Needs no database.

use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;

pub fn routes(version: String) -> Router {
    Router::new().route("/health", get(health).with_state(version))
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    version: String,
}

async fn health(State(version): State<String>) -> Json<Health> {
    Json(Health {
        status: "ok",
        version,
    })
}
