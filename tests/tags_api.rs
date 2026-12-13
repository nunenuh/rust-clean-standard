//! The tags module (small shape) end to end: real router, real Postgres.

mod common;

use axum::http::StatusCode;
use serde_json::{Value, json};

use common::{TestDb, app, call, get, post};

#[tokio::test]
async fn create_list_and_conflict() {
    let db = TestDb::new().await;
    let app = app(&db);

    let (status, body) = call(
        &app,
        post("/v1/tags", json!({"name": " Rust ", "color": "red"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["name"], "rust");
    assert_eq!(body["data"]["color"], "red");
    call(&app, post("/v1/tags", json!({"name": "axum"}))).await;

    let (status, body) = call(&app, post("/v1/tags", json!({"name": "RUST"}))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["success"], false);

    let (status, body) = call(&app, get("/v1/tags")).await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["axum", "rust"]);
    assert_eq!(body["data"][0]["color"], "gray");
    db.drop().await;
}

#[tokio::test]
async fn refusals_use_the_envelope() {
    let db = TestDb::new().await;
    let app = app(&db);
    for body in [
        json!({"name": "has space"}),
        json!({"name": "x", "color": "pink"}),
        json!({}),
    ] {
        let (status, got) = call(&app, post("/v1/tags", body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{got}");
        assert_eq!(got["data"], Value::Null);
    }
    assert_eq!(db.count("SELECT count(*) FROM tags").await, 0);
    db.drop().await;
}
