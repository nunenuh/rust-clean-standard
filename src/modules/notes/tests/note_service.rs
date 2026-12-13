use uuid::Uuid;

use super::fixtures::{new_note, now};
use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::domain::values::Visibility;
use crate::modules::notes::services::note_service::{self, MAX_PAGE, MAX_TITLE};

#[test]
fn trims_title_and_defaults_visibility() {
    let id = Uuid::new_v4();
    let note = note_service::new_note(new_note("  hello  "), id, now()).unwrap();
    assert_eq!(note.title, "hello");
    assert_eq!(note.id, id);
    assert_eq!(note.created_at, now());
    assert_eq!(note.visibility, Visibility::Private);
}

#[test]
fn refuses_empty_or_long_title() {
    for title in ["", "   ", &"x".repeat(MAX_TITLE + 1)] {
        let err = note_service::new_note(new_note(title), Uuid::new_v4(), now()).unwrap_err();
        assert!(matches!(err, NotesError::Invalid(_)), "{title:?}");
    }
}

#[test]
fn page_size_defaults_caps_and_refuses_zero() {
    assert_eq!(note_service::page_size(None).unwrap(), 20);
    assert_eq!(note_service::page_size(Some(5)).unwrap(), 5);
    assert_eq!(note_service::page_size(Some(10_000)).unwrap(), MAX_PAGE);
    assert!(note_service::page_size(Some(0)).is_err());
}
