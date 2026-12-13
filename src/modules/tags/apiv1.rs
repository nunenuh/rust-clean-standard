//! Routes, handlers and wire types in one file. See `notes/apiv1/` for the folder form.

use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::get;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::modules::tags::domain::{Color, Tag, TagsError};
use crate::modules::tags::usecase::TagsUseCase;
use crate::shared::envelope::{Envelope, respond};

pub fn routes(usecase: TagsUseCase) -> Router {
    Router::new()
        .route("/v1/tags", get(list).post(create))
        .with_state(Arc::new(usecase))
}

#[derive(Debug, Deserialize)]
struct CreateTagRequest {
    name: String,
    #[serde(default)]
    color: Option<Color>,
}

#[derive(Debug, Serialize)]
struct TagResponse {
    name: String,
    color: Color,
    created_at: DateTime<Utc>,
}

impl From<Tag> for TagResponse {
    fn from(t: Tag) -> Self {
        TagResponse {
            name: t.name,
            color: t.color,
            created_at: t.created_at,
        }
    }
}

async fn create(State(usecase): State<Arc<TagsUseCase>>, body: Bytes) -> Response {
    let request: CreateTagRequest = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(err) => return failed(TagsError::Invalid(err.to_string())),
    };
    match usecase.create(&request.name, request.color).await {
        Ok(tag) => respond(StatusCode::CREATED, Envelope::ok(TagResponse::from(tag))),
        Err(err) => failed(err),
    }
}

async fn list(State(usecase): State<Arc<TagsUseCase>>) -> Response {
    match usecase.list().await {
        Ok(tags) => {
            let tags: Vec<TagResponse> = tags.into_iter().map(TagResponse::from).collect();
            respond(StatusCode::OK, Envelope::ok(tags))
        }
        Err(err) => failed(err),
    }
}

fn failed(err: TagsError) -> Response {
    let (status, message) = match &err {
        TagsError::Invalid(_) => (StatusCode::BAD_REQUEST, "invalid request"),
        TagsError::Exists => (StatusCode::CONFLICT, "already exists"),
        TagsError::Storage(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal error"),
    };
    if status.is_server_error() {
        tracing::error!(error = %err, "tags request failed");
    } else {
        tracing::warn!(error = %err, "tags request refused");
    }
    respond(status, Envelope::failed(message))
}
