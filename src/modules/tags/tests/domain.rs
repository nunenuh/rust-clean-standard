use crate::modules::tags::domain::{Color, MAX_NAME, TagName, TagsRejection};

#[test]
fn color_round_trips_and_rejects_unknown() {
    for c in [Color::Gray, Color::Red, Color::Green, Color::Blue] {
        assert_eq!(Color::parse(c.as_str()), Some(c));
    }
    assert_eq!(Color::parse("pink"), None);
    assert!(serde_json::from_str::<Color>(r#""pink""#).is_err());
}

#[test]
fn tag_name_is_valid_by_construction() {
    assert_eq!(
        TagName::parse("  Rust-2024 ").unwrap().as_str(),
        "rust-2024"
    );
    assert_eq!(TagName::parse(" ").unwrap_err(), TagsRejection::NameLength);
    assert_eq!(
        TagName::parse(&"a".repeat(MAX_NAME + 1)).unwrap_err(),
        TagsRejection::NameLength
    );
    for bad in ["has space", "émoji", "a_b"] {
        assert_eq!(
            TagName::parse(bad).unwrap_err(),
            TagsRejection::NameCharacters,
            "{bad}"
        );
    }
}
