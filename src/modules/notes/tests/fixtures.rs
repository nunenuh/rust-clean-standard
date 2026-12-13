//! Test data shared by this module's unit tests.

use chrono::{DateTime, TimeZone, Utc};

use crate::modules::notes::domain::note::NewNote;

pub fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap()
}

pub fn new_note(title: &str) -> NewNote {
    NewNote {
        title: title.into(),
        body: "body".into(),
        visibility: None,
    }
}
