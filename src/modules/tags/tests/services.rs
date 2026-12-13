use super::fixtures::now;
use crate::modules::tags::domain::{Color, TagsError};
use crate::modules::tags::services::{self, MAX_NAME};

#[test]
fn normalises_name_and_defaults_color() {
    let tag = services::new_tag("  Rust-2024 ", None, now()).unwrap();
    assert_eq!(tag.name, "rust-2024");
    assert_eq!(tag.color, Color::Gray);
    assert_eq!(tag.created_at, now());
}

#[test]
fn refuses_bad_names() {
    for name in ["", "  ", "has space", "émoji", &"a".repeat(MAX_NAME + 1)] {
        let err = services::new_tag(name, None, now()).unwrap_err();
        assert!(matches!(err, TagsError::Invalid(_)), "{name:?}");
    }
}
