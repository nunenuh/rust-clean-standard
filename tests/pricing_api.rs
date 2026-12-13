//! The pricing module (small shape, no database) end to end.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use axum::http::StatusCode;
use serde_json::json;

use common::{TestDb, app, call, post};

#[tokio::test]
async fn quotes_with_decimal_strings() {
    let db = TestDb::new().await;
    let app = app(&db);
    let (status, body) = call(
        &app,
        post(
            "/v1/pricing/quote",
            json!({"lines": [{"unit_price": "19.99", "quantity": 2}, {"unit_price": "5.00", "quantity": 1}], "discount_code": "WELCOME10"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["data"],
        json!({"subtotal": "44.98", "discount": "4.50", "tax": "4.05", "total": "44.53"})
    );

    let (status, body) = call(
        &app,
        post(
            "/v1/pricing/quote",
            json!({"lines": [{"unit_price": "-1", "quantity": 1}]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "negative_price");
}
