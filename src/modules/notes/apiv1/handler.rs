//! Thin: parse, call the use case, map the result to a status. Bad input gets our envelope,
//! not axum's plain-text rejection.

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use uuid::Uuid;

use super::schemas::{CreateNoteRequest, ListParams, NoteResponse};
use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::usecase::NotesUseCase;
use crate::shared::envelope::{Envelope, respond};

type Usecase = State<Arc<NotesUseCase>>;

pub async fn create(State(usecase): Usecase, body: Bytes) -> Response {
    let request: CreateNoteRequest = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(err) => return failed(NotesError::Invalid(err.to_string())),
    };
    match usecase.create(request.into()).await {
        Ok(note) => respond(StatusCode::CREATED, Envelope::ok(NoteResponse::from(note))),
        Err(err) => failed(err),
    }
}

pub async fn get(State(usecase): Usecase, Path(id): Path<String>) -> Response {
    let Ok(id) = Uuid::parse_str(&id) else {
        return failed(NotesError::Invalid("id is not a uuid".into()));
    };
    match usecase.get(id).await {
        Ok(note) => respond(StatusCode::OK, Envelope::ok(NoteResponse::from(note))),
        Err(err) => failed(err),
    }
}

pub async fn list(
    State(usecase): Usecase,
    params: Result<Query<ListParams>, QueryRejection>,
) -> Response {
    let params = match params {
        Ok(Query(params)) => params,
        Err(err) => return failed(NotesError::Invalid(err.to_string())),
    };
    match usecase.list(params.limit).await {
        Ok(notes) => {
            let notes: Vec<NoteResponse> = notes.into_iter().map(NoteResponse::from).collect();
            respond(StatusCode::OK, Envelope::ok(notes))
        }
        Err(err) => failed(err),
    }
}

fn failed(err: NotesError) -> Response {
    let (status, message) = match &err {
        NotesError::Invalid(_) => (StatusCode::BAD_REQUEST, "invalid request"),
        NotesError::NotFound => (StatusCode::NOT_FOUND, "not found"),
        NotesError::Storage(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal error"),
    };
    if status.is_server_error() {
        tracing::error!(error = %err, "notes request failed");
    } else {
        tracing::warn!(error = %err, "notes request refused");
    }
    respond(status, Envelope::failed(message))
}
