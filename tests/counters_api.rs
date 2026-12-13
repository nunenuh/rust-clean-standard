//! The counters module (small shape, read-modify-write) end to end.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use axum::http::StatusCode;
use serde_json::json;

use common::{TestDb, app, call, get, post};

#[tokio::test]
async fn concurrent_increments_never_lose_an_update() {
    let db = TestDb::new().await;
    let app = app(&db);
    let calls = (0..20).map(|_| {
        let app = app.clone();
        tokio::spawn(
            async move { call(&app, post("/v1/counters/hits/increment", json!({}))).await },
        )
    });
    for task in calls {
        assert_eq!(task.await.unwrap().0, StatusCode::OK);
    }
    let (status, body) = call(&app, get("/v1/counters/hits")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["value"], 20);
}

#[tokio::test]
async fn a_rejected_change_rolls_back() {
    let db = TestDb::new().await;
    let app = app(&db);
    call(&app, post("/v1/counters/c/increment", json!({"by": 5}))).await;
    let (status, body) = call(&app, post("/v1/counters/c/increment", json!({"by": 0}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "step_invalid");
    assert_eq!(
        call(&app, get("/v1/counters/c")).await.1["data"]["value"],
        5
    );
    assert_eq!(
        call(&app, get("/v1/counters/missing")).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, get("/v1/counters/Bad%20Name")).await.1["error"]["code"],
        "name_invalid"
    );
}
