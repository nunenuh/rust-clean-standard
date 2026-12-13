use super::fixtures::{author, id, new_note, now};
use crate::modules::notes::domain::error::NotesRejection;
use crate::modules::notes::domain::note::NewNote;
use crate::modules::notes::domain::values::{Cursor, Visibility};
use crate::modules::notes::services::note_service::{self, MAX_PAGE, MAX_TAGS};

#[test]
fn builds_a_valid_note() {
    let input = NewNote {
        tags: vec!["b".into(), "A".into(), "a".into()],
        ..new_note("  hello ")
    };
    let note = note_service::new_note(input, id(1), author(), now()).unwrap();
    assert_eq!(note.title.as_str(), "hello");
    assert_eq!(note.visibility, Visibility::Private);
    let tags: Vec<&str> = note.tags.iter().map(|t| t.as_str()).collect();
    assert_eq!(tags, ["a", "b"]);
}

#[test]
fn refuses_too_many_tags() {
    let input = NewNote {
        tags: (0..=MAX_TAGS).map(|i| format!("t{i}")).collect(),
        ..new_note("x")
    };
    assert_eq!(
        note_service::new_note(input, id(1), author(), now()).unwrap_err(),
        NotesRejection::TooManyTags
    );
}

#[test]
fn page_size_defaults_caps_and_refuses_zero() {
    assert_eq!(note_service::page_size(None).unwrap(), 20);
    assert_eq!(note_service::page_size(Some(10_000)).unwrap(), MAX_PAGE);
    assert_eq!(
        note_service::page_size(Some(0)).unwrap_err(),
        NotesRejection::LimitZero
    );
}

#[test]
fn cursor_round_trips_and_rejects_garbage() {
    let c = Cursor {
        created_at: now(),
        id: id(7),
    };
    assert_eq!(
        note_service::decode_cursor(&note_service::encode_cursor(c)).unwrap(),
        c
    );
    for bad in [
        "",
        "abc",
        "1.notauuid",
        "x.00000000000000000000000000000007",
    ] {
        assert_eq!(
            note_service::decode_cursor(bad).unwrap_err(),
            NotesRejection::CursorInvalid,
            "{bad}"
        );
    }
}
