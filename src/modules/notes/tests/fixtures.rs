//! Test data shared by this module's unit tests.

use chrono::{DateTime, TimeZone, Utc};
use uuid::Uuid;

use crate::modules::notes::domain::note::NewNote;
use crate::modules::notes::domain::values::{Author, NoteId};

pub fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap()
}

pub fn id(n: u128) -> NoteId {
    NoteId::new(Uuid::from_u128(n))
}

pub fn author() -> Author {
    Author::new("tester")
}

pub fn new_note(title: &str) -> NewNote {
    NewNote {
        title: title.into(),
        body: "body".into(),
        ..NewNote::default()
    }
}
