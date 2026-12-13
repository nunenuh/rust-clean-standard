//! The tags module (small shape) end to end: real router, real Postgres.
#![allow(clippy::unwrap_used, clippy::expect_used)]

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
    call(&app, post("/v1/tags", json!({"name": "axum"}))).await;

    let (status, body) = call(&app, post("/v1/tags", json!({"name": "RUST"}))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "already_exists");

    let (_, body) = call(&app, get("/v1/tags?limit=1")).await;
    assert_eq!(body["data"].as_array().unwrap().len(), 1);
    let (_, body) = call(&app, get("/v1/tags")).await;
    let names: Vec<&str> = body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["axum", "rust"]);
}

#[tokio::test]
async fn refusals_use_the_envelope() {
    let db = TestDb::new().await;
    let app = app(&db);
    for (body, status, code) in [
        (
            json!({"name": "has space"}),
            StatusCode::UNPROCESSABLE_ENTITY,
            "name_characters",
        ),
        (
            json!({"name": "x", "color": "pink"}),
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_json",
        ),
        (json!({}), StatusCode::UNPROCESSABLE_ENTITY, "invalid_json"),
    ] {
        let (got, out) = call(&app, post("/v1/tags", body)).await;
        assert_eq!(got, status, "{out}");
        assert_eq!(out["error"]["code"], code);
        assert_eq!(out["data"], Value::Null);
    }
    assert_eq!(db.count("SELECT count(*) FROM tags").await, 0);
}

#[tokio::test]
async fn the_database_refuses_a_bad_color_even_past_the_code() {
    let db = TestDb::new().await;
    let err = sea_orm::ConnectionTrait::execute_unprepared(
        &db.db,
        "INSERT INTO tags (name, color, created_at) VALUES ('x', 'pink', now())",
    )
    .await;
    assert!(err.is_err(), "CHECK constraint must reject unknown colors");
}
