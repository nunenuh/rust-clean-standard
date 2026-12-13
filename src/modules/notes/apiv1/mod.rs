//! HTTP surface, version 1.

mod handler;
mod schemas;

use std::sync::Arc;

use axum::Router;
use axum::routing::get;

use crate::modules::notes::usecase::NotesUseCase;

pub fn routes(usecase: NotesUseCase) -> Router {
    Router::new()
        .route("/v1/notes", get(handler::list).post(handler::create))
        .route("/v1/notes/{id}", get(handler::get))
        .with_state(Arc::new(usecase))
}
