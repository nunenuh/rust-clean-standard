use axum::http::StatusCode;
use serde_json::json;

use crate::shared::http::envelope::Envelope;

#[test]
fn ok_failed_and_page_shapes() {
    assert_eq!(
        serde_json::to_value(Envelope::ok(1)).unwrap(),
        json!({"success": true, "data": 1, "error": null})
    );
    assert_eq!(
        serde_json::to_value(Envelope::failed(StatusCode::NOT_FOUND, "not_found")).unwrap(),
        json!({"success": false, "data": null, "error": {"code": "not_found", "message": "Not Found"}})
    );
    assert_eq!(
        serde_json::to_value(Envelope::page(vec![1], Some("c".into()))).unwrap(),
        json!({"success": true, "data": [1], "error": null, "meta": {"next_cursor": "c"}})
    );
}
