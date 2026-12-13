use std::sync::Arc;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use crate::modules::health::{Probe, routes};
use crate::shared::error::InfraError;

struct Fake(bool);

#[async_trait]
impl Probe for Fake {
    async fn ready(&self) -> Result<(), InfraError> {
        if self.0 {
            Ok(())
        } else {
            Err(InfraError::msg("db down"))
        }
    }
}

async fn get(ready: bool, uri: &str) -> (StatusCode, serde_json::Value) {
    let response = routes("v1.2.3".into(), Arc::new(Fake(ready)))
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap())
}

#[tokio::test]
async fn live_ignores_dependencies() {
    let (status, body) = get(false, "/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["data"],
        serde_json::json!({"status": "ok", "version": "v1.2.3"})
    );
}

#[tokio::test]
async fn ready_follows_the_probe() {
    assert_eq!(get(true, "/ready").await.0, StatusCode::OK);
    let (status, body) = get(false, "/ready").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"]["code"], "not_ready");
}
