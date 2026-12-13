use crate::modules::notes::domain::error::NotesRejection;
use crate::modules::notes::domain::values::{Body, MAX_BODY, MAX_TITLE, TagRef, Title, Visibility};

#[test]
fn title_is_trimmed_and_bounded() {
    assert_eq!(Title::parse("  hi ").unwrap().as_str(), "hi");
    assert_eq!(Title::parse("  ").unwrap_err(), NotesRejection::TitleEmpty);
    assert_eq!(
        Title::parse(&"x".repeat(MAX_TITLE + 1)).unwrap_err(),
        NotesRejection::TitleTooLong
    );
}

#[test]
fn body_and_tag_bounds() {
    assert!(Body::parse("").is_ok());
    assert_eq!(
        Body::parse(&"x".repeat(MAX_BODY + 1)).unwrap_err(),
        NotesRejection::BodyTooLong
    );
    assert_eq!(TagRef::parse(" Rust ").unwrap().as_str(), "rust");
    assert_eq!(TagRef::parse("").unwrap_err(), NotesRejection::TagInvalid);
}

#[test]
fn visibility_round_trips_and_rejects_unknown() {
    for v in [Visibility::Private, Visibility::Team] {
        assert_eq!(Visibility::parse(v.as_str()), Some(v));
    }
    assert_eq!(Visibility::parse("public"), None);
    assert!(serde_json::from_str::<Visibility>(r#""public""#).is_err());
}
