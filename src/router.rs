//! Wiring: builds every module's use case into routes and mounts them. May use anything.
//! This is where the app state lives, not `platform/`: it holds module use cases, and
//! `platform` may not import `modules`.

use std::future::Future;

use axum::Router;
use axum::http::StatusCode;
use tokio::net::TcpListener;

use crate::modules::{health, notes, tags};

/// One use case per module, built once in `main.rs`.
pub struct Modules {
    pub notes: notes::NotesUseCase,
    pub tags: tags::TagsUseCase,
}

/// `/health` only (no database needed).
pub fn router(version: String) -> Router {
    Router::new().merge(health::routes(version))
}

/// The full api.
pub fn api(version: String, modules: Modules) -> Router {
    router(version)
        .merge(notes::routes(modules.notes))
        .merge(tags::routes(modules.tags))
        .fallback(|| async { StatusCode::NOT_FOUND })
}

/// Serves `app` on `listener` until `shutdown` completes.
pub async fn serve(
    listener: TcpListener,
    app: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await
}
