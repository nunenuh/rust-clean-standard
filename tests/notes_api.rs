//! The notes module (grown shape) end to end: real router, real Postgres, real tags module
//! behind the `TagDirectory` port.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::{Value, json};

use app::modules::notes::{NotesStore, NotesUseCase};
use app::router;
use app::shared::ids::SequentialIds;
use common::{BODY_LIMIT, TestDb, app, call, get, post, post_raw};

#[tokio::test]
async fn create_then_get_with_author_and_tags() {
    let db = TestDb::new().await;
    let app = app(&db);
    call(&app, post("/v1/tags", json!({"name": "rust"}))).await;

    let (status, created) = call(
        &app,
        post(
            "/v1/notes",
            json!({"title": " first ", "tags": ["Rust"], "extra": 1}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let note = &created["data"];
    assert_eq!(note["id"], "00000000-0000-0000-0000-000000000001");
    assert_eq!(note["title"], "first");
    assert_eq!(note["tags"], json!(["rust"]));
    assert_eq!(note["created_by"], "tester");
    assert_eq!(note["created_at"], "2026-12-13T09:00:00Z");

    let (status, fetched) = call(&app, get("/v1/notes/00000000-0000-0000-0000-000000000001")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["data"], created["data"]);
    assert_eq!(db.count("SELECT count(*) FROM note_audit").await, 1);
}

#[tokio::test]
async fn unknown_tags_are_refused_and_nothing_is_written() {
    let db = TestDb::new().await;
    let (status, body) = call(
        &app(&db),
        post("/v1/notes", json!({"title": "x", "tags": ["nope"]})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "unknown_tags");
    assert_eq!(db.count("SELECT count(*) FROM notes").await, 0);
}

#[tokio::test]
async fn keyset_pages_cover_every_note_once() {
    let db = TestDb::new().await;
    let app = app(&db);
    for i in 0..5 {
        call(&app, post("/v1/notes", json!({"title": format!("n{i}")}))).await;
    }
    // Same created_at for all (fixed clock): the id tiebreaker keeps pages stable.
    let mut seen = Vec::new();
    let mut uri = "/v1/notes?limit=2".to_string();
    loop {
        let (status, body) = call(&app, get(&uri)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        for n in body["data"].as_array().unwrap() {
            seen.push(n["title"].as_str().unwrap().to_string());
        }
        match body["meta"]["next_cursor"].as_str() {
            Some(c) => uri = format!("/v1/notes?limit=2&after={c}"),
            None => break,
        }
    }
    assert_eq!(seen, ["n4", "n3", "n2", "n1", "n0"]);
}

#[tokio::test]
async fn refusals_use_the_envelope_with_codes() {
    let db = TestDb::new().await;
    let app = app(&db);
    let cases = [
        (
            post("/v1/notes", json!({"title": ""})),
            StatusCode::UNPROCESSABLE_ENTITY,
            "title_empty",
        ),
        (
            post("/v1/notes", json!({"title": "x", "visibility": "public"})),
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_json",
        ),
        (
            post_raw("/v1/notes", "{".into()),
            StatusCode::BAD_REQUEST,
            "invalid_json",
        ),
        (
            post_raw(
                "/v1/notes",
                format!(r#"{{"title":"{}"}}"#, "x".repeat(BODY_LIMIT)),
            ),
            StatusCode::PAYLOAD_TOO_LARGE,
            "body_too_large",
        ),
        (
            get("/v1/notes/not-a-uuid"),
            StatusCode::BAD_REQUEST,
            "invalid_path",
        ),
        (
            get("/v1/notes?limit=0"),
            StatusCode::UNPROCESSABLE_ENTITY,
            "limit_zero",
        ),
        (
            get("/v1/notes?limit=abc"),
            StatusCode::BAD_REQUEST,
            "invalid_query",
        ),
        (
            get("/v1/notes?after=garbage"),
            StatusCode::UNPROCESSABLE_ENTITY,
            "cursor_invalid",
        ),
        (
            get("/v1/notes/00000000-0000-0000-0000-000000000009"),
            StatusCode::NOT_FOUND,
            "not_found",
        ),
    ];
    for (request, status, code) in cases {
        let (got, body) = call(&app, request).await;
        assert_eq!(got, status, "{body}");
        assert_eq!(body["success"], false);
        assert_eq!(body["data"], Value::Null);
        assert_eq!(body["error"]["code"], code, "{body}");
    }
    assert_eq!(db.count("SELECT count(*) FROM notes").await, 0);
}

#[tokio::test]
async fn a_failing_port_is_a_500_with_no_detail() {
    let db = TestDb::new().await;
    let mut modules = common::modules(&db);
    modules.notes = NotesUseCase::new(
        NotesStore::new(db.db.clone()),
        Arc::new(common::BrokenTagDirectory),
        common::fixed_clock(),
        Arc::new(SequentialIds::default()),
    );
    let app = router::api(common::edge(&db), modules);
    let (status, body) = call(
        &app,
        post("/v1/notes", json!({"title": "x", "tags": ["a"]})),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body["error"],
        json!({"code": "internal", "message": "Internal Server Error"})
    );
}

#[tokio::test]
async fn a_corrupt_row_is_a_500_not_a_panic() {
    let db = TestDb::new().await;
    let app = app(&db);
    call(&app, post("/v1/notes", json!({"title": "x"}))).await;
    db.execute("UPDATE notes SET title = ''").await;
    let (status, body) = call(&app, get("/v1/notes")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
}
