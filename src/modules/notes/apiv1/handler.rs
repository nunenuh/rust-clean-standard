//! Thin: extract, call the use case, wrap the answer. Errors map themselves (`errors.rs`);
//! bad input is rejected by `shared::http::extract` in the envelope.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use uuid::Uuid;

use super::schemas::{CreateNoteRequest, ListParams, NoteResponse};
use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::usecase::NotesUseCase;
use crate::shared::http::auth::Principal;
use crate::shared::http::envelope::{Envelope, respond};
use crate::shared::http::extract::{Json, Path, Query};

pub async fn create(
    State(usecase): State<NotesUseCase>,
    caller: Principal,
    Json(request): Json<CreateNoteRequest>,
) -> Result<Response, NotesError> {
    let note = usecase.create(request.into(), &caller.subject).await?;
    Ok(respond(
        StatusCode::CREATED,
        Envelope::ok(NoteResponse::from(note)),
    ))
}

pub async fn get(
    State(usecase): State<NotesUseCase>,
    Path(id): Path<Uuid>,
) -> Result<Response, NotesError> {
    let note = usecase.get(id).await?;
    Ok(respond(
        StatusCode::OK,
        Envelope::ok(NoteResponse::from(note)),
    ))
}

pub async fn list(
    State(usecase): State<NotesUseCase>,
    Query(params): Query<ListParams>,
) -> Result<Response, NotesError> {
    let page = usecase.list(params.limit, params.after.as_deref()).await?;
    let notes: Vec<NoteResponse> = page.notes.into_iter().map(NoteResponse::from).collect();
    Ok(respond(
        StatusCode::OK,
        Envelope::page(notes, page.next_cursor),
    ))
}
