//! Routes, handlers, wire types and the error mapping in one file. See `notes/apiv1/` for
//! the folder form.

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::modules::tags::domain::{Color, Tag, TagsError};
use crate::modules::tags::usecase::TagsUseCase;
use crate::shared::http::envelope::{Envelope, respond};
use crate::shared::http::error::{ApiError, into_response};
use crate::shared::http::extract::{Json, Query};

pub fn routes(usecase: TagsUseCase) -> Router {
    Router::new()
        .route("/v1/tags", get(list).post(create))
        .with_state(usecase)
}

#[derive(Debug, Deserialize)]
struct CreateTagRequest {
    name: String,
    #[serde(default)]
    color: Option<Color>,
}

#[derive(Debug, Deserialize)]
struct ListParams {
    #[serde(default)]
    limit: Option<u64>,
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
            name: t.name.as_str().to_string(),
            color: t.color,
            created_at: t.created_at,
        }
    }
}

async fn create(
    State(usecase): State<TagsUseCase>,
    Json(request): Json<CreateTagRequest>,
) -> Result<Response, TagsError> {
    let tag = usecase.create(&request.name, request.color).await?;
    Ok(respond(
        StatusCode::CREATED,
        Envelope::ok(TagResponse::from(tag)),
    ))
}

async fn list(
    State(usecase): State<TagsUseCase>,
    Query(params): Query<ListParams>,
) -> Result<Response, TagsError> {
    let tags = usecase.list(params.limit).await?;
    let tags: Vec<TagResponse> = tags.into_iter().map(TagResponse::from).collect();
    Ok(respond(StatusCode::OK, Envelope::ok(tags)))
}

impl ApiError for TagsError {
    fn status(&self) -> StatusCode {
        match self {
            TagsError::Rejected(_) => StatusCode::UNPROCESSABLE_ENTITY,
            TagsError::Exists => StatusCode::CONFLICT,
            TagsError::Infra(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            TagsError::Rejected(r) => r.code(),
            TagsError::Exists => "already_exists",
            TagsError::Infra(_) => "internal",
        }
    }
}

impl IntoResponse for TagsError {
    fn into_response(self) -> Response {
        into_response(&self)
    }
}
