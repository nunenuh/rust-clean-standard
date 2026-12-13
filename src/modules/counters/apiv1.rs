//! Routes, handlers, wire types and error mapping in one file.

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::modules::counters::domain::{Counter, CountersError};
use crate::modules::counters::usecase::CountersUseCase;
use crate::shared::http::envelope::{Envelope, respond};
use crate::shared::http::error::{ApiError, into_response};
use crate::shared::http::extract::{Json, Path};

pub fn routes(usecase: CountersUseCase) -> Router {
    Router::new()
        .route("/v1/counters/{name}", get(read))
        .route("/v1/counters/{name}/increment", post(increment))
        .with_state(usecase)
}

#[derive(Debug, Deserialize)]
struct IncrementRequest {
    #[serde(default = "one")]
    by: i64,
}

fn one() -> i64 {
    1
}

#[derive(Debug, Serialize)]
struct CounterResponse {
    name: String,
    value: i64,
    updated_at: DateTime<Utc>,
}

impl From<Counter> for CounterResponse {
    fn from(c: Counter) -> Self {
        CounterResponse {
            name: c.name.as_str().to_string(),
            value: c.value,
            updated_at: c.updated_at,
        }
    }
}

async fn increment(
    State(usecase): State<CountersUseCase>,
    Path(name): Path<String>,
    Json(request): Json<IncrementRequest>,
) -> Result<Response, CountersError> {
    let counter = usecase.increment(&name, request.by).await?;
    Ok(respond(
        StatusCode::OK,
        Envelope::ok(CounterResponse::from(counter)),
    ))
}

async fn read(
    State(usecase): State<CountersUseCase>,
    Path(name): Path<String>,
) -> Result<Response, CountersError> {
    let counter = usecase.get(&name).await?;
    Ok(respond(
        StatusCode::OK,
        Envelope::ok(CounterResponse::from(counter)),
    ))
}

impl ApiError for CountersError {
    fn status(&self) -> StatusCode {
        match self {
            CountersError::Rejected(_) => StatusCode::UNPROCESSABLE_ENTITY,
            CountersError::NotFound => StatusCode::NOT_FOUND,
            CountersError::Infra(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            CountersError::Rejected(r) => r.code(),
            CountersError::NotFound => "not_found",
            CountersError::Infra(_) => "internal",
        }
    }
}

impl IntoResponse for CountersError {
    fn into_response(self) -> Response {
        into_response(&self)
    }
}
