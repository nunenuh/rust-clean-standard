//! The notes module end to end: real router, real Postgres.

mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{TimeZone, Utc};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use app::modules::notes::{NotesStore, NotesUseCase};
use app::router::{self, Modules};
use app::shared::clock::FixedClock;
use common::TestDb;

fn app(db: &TestDb) -> Router {
    let clock = Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    ));
    router::api(
        "test".into(),
        Modules {
            notes: NotesUseCase::new(NotesStore::new(db.db.clone()), clock),
        },
    )
}

async fn call(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

fn post(body: Value) -> Request<Body> {
    Request::post("/v1/notes")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

#[tokio::test]
async fn create_then_get_and_list() {
    let db = TestDb::new().await;
    let app = app(&db);

    let (status, created) = call(&app, post(json!({"title": " first ", "extra": 1}))).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(created["success"], true);
    assert_eq!(created["data"]["title"], "first");
    assert_eq!(created["data"]["visibility"], "private");
    assert_eq!(created["data"]["created_at"], "2026-12-13T09:00:00Z");
    let id = created["data"]["id"].as_str().unwrap().to_string();

    let (status, fetched) = call(&app, get(&format!("/v1/notes/{id}"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["data"], created["data"]);

    let (status, listed) = call(&app, get("/v1/notes?limit=10")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["data"].as_array().unwrap().len(), 1);

    // The audit row was written in the same transaction.
    assert_eq!(db.count("SELECT count(*) FROM note_audit").await, 1);
    db.drop().await;
}

#[tokio::test]
async fn refusals_use_the_envelope() {
    let db = TestDb::new().await;
    let app = app(&db);

    for (request, status) in [
        (post(json!({"title": ""})), StatusCode::BAD_REQUEST),
        (
            post(json!({"title": "x", "visibility": "public"})),
            StatusCode::BAD_REQUEST,
        ),
        (get("/v1/notes/not-a-uuid"), StatusCode::BAD_REQUEST),
        (get("/v1/notes?limit=0"), StatusCode::BAD_REQUEST),
        (get("/v1/notes?limit=abc"), StatusCode::BAD_REQUEST),
        (
            get(&format!("/v1/notes/{}", uuid::Uuid::new_v4())),
            StatusCode::NOT_FOUND,
        ),
    ] {
        let (got, body) = call(&app, request).await;
        assert_eq!(got, status, "{body}");
        assert_eq!(body["success"], false);
        assert_eq!(body["data"], Value::Null);
    }
    assert_eq!(db.count("SELECT count(*) FROM notes").await, 0);
    db.drop().await;
}
