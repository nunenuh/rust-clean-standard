use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use sea_orm::{DatabaseBackend, MockDatabase};
use tower::ServiceExt;

use crate::modules::health::Probe;
use crate::router::{self, Edge};
use crate::shared::clock::SystemClock;
use crate::shared::error::InfraError;
use crate::shared::http::auth::ApiTokens;
use crate::shared::http::stack::HttpLimits;
use crate::shared::ids::SequentialIds;

struct Ready;

#[async_trait]
impl Probe for Ready {
    async fn ready(&self) -> Result<(), InfraError> {
        Ok(())
    }
}

fn app() -> axum::Router {
    // No query reaches the database in these tests; the mock only satisfies the types.
    let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
    router::api(
        Edge {
            version: "t".into(),
            limits: HttpLimits {
                request_timeout: Duration::from_secs(5),
                body_limit_bytes: 1024,
            },
            tokens: ApiTokens::parse("t:0123456789abcdef").unwrap(),
            probe: Arc::new(Ready),
        },
        router::modules(
            &db,
            Arc::new(SystemClock),
            Arc::new(SequentialIds::default()),
        ),
    )
}

async fn status(request: Request<Body>) -> StatusCode {
    app().oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn health_is_open_modules_need_a_token() {
    assert_eq!(
        status(Request::get("/health").body(Body::empty()).unwrap()).await,
        StatusCode::OK
    );
    assert_eq!(
        status(Request::get("/v1/tags").body(Body::empty()).unwrap()).await,
        StatusCode::UNAUTHORIZED
    );
    let wrong = Request::get("/v1/tags")
        .header("authorization", "Bearer nope")
        .body(Body::empty())
        .unwrap();
    assert_eq!(status(wrong).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn unknown_routes_and_methods_use_the_envelope() {
    let response = app()
        .oneshot(Request::get("/nope").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(response.headers().contains_key("x-request-id"));
    assert_eq!(
        status(Request::delete("/health").body(Body::empty()).unwrap()).await,
        StatusCode::METHOD_NOT_ALLOWED
    );
}
