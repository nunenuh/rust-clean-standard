use serde_json::json;

use crate::shared::envelope::Envelope;

#[test]
fn ok_and_failed_shapes() {
    assert_eq!(
        serde_json::to_value(Envelope::ok(1)).unwrap(),
        json!({"success": true, "data": 1, "error": null})
    );
    assert_eq!(
        serde_json::to_value(Envelope::failed("not found")).unwrap(),
        json!({"success": false, "data": null, "error": "not found"})
    );
}
