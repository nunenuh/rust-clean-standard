//! The rules for a note: what a valid one is, and how big a page may be.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::domain::note::{NewNote, Note};

pub const MAX_TITLE: usize = 200;
pub const MAX_BODY: usize = 10_000;
pub const DEFAULT_PAGE: u64 = 20;
pub const MAX_PAGE: u64 = 100;

/// Turns a request into a note, or says why it is not acceptable.
pub fn new_note(input: NewNote, id: Uuid, now: DateTime<Utc>) -> Result<Note, NotesError> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(NotesError::Invalid("title is empty".into()));
    }
    if title.chars().count() > MAX_TITLE {
        return Err(NotesError::Invalid(format!(
            "title is over {MAX_TITLE} characters"
        )));
    }
    if input.body.chars().count() > MAX_BODY {
        return Err(NotesError::Invalid(format!(
            "body is over {MAX_BODY} characters"
        )));
    }
    Ok(Note {
        id,
        title,
        body: input.body,
        visibility: input.visibility.unwrap_or_default(),
        created_at: now,
    })
}

/// Missing means the default; 0 is refused; anything above the cap is capped.
pub fn page_size(limit: Option<u64>) -> Result<u64, NotesError> {
    match limit {
        None => Ok(DEFAULT_PAGE),
        Some(0) => Err(NotesError::Invalid("limit must be at least 1".into())),
        Some(n) => Ok(n.min(MAX_PAGE)),
    }
}
