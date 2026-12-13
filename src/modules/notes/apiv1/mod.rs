//! HTTP surface, version 1. Grown into a folder: routes here, handlers, wire types and the
//! error mapping in their own files.

mod errors;
mod handler;
mod schemas;

use axum::Router;
use axum::routing::get;

use crate::modules::notes::usecase::NotesUseCase;

pub fn routes(usecase: NotesUseCase) -> Router {
    Router::new()
        .route("/v1/notes", get(handler::list).post(handler::create))
        .route("/v1/notes/{id}", get(handler::get))
        .with_state(usecase)
}
