use super::fixtures::now;
use crate::modules::tags::domain::{Color, TagsRejection};
use crate::modules::tags::services::{self, MAX_PAGE};

#[test]
fn new_tag_defaults_color_and_stamps_time() {
    let tag = services::new_tag("Rust", None, now()).unwrap();
    assert_eq!(tag.name.as_str(), "rust");
    assert_eq!(tag.color, Color::Gray);
    assert_eq!(tag.created_at, now());
}

#[test]
fn page_size_defaults_caps_and_refuses_zero() {
    assert_eq!(services::page_size(None).unwrap(), 50);
    assert_eq!(services::page_size(Some(10_000)).unwrap(), MAX_PAGE);
    assert_eq!(
        services::page_size(Some(0)).unwrap_err(),
        TagsRejection::LimitZero
    );
}
