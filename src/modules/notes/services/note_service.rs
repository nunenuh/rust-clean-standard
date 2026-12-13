//! Pure rules: building a note, page size, and the paging cursor.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::notes::domain::error::NotesRejection;
use crate::modules::notes::domain::note::{NewNote, Note};
use crate::modules::notes::domain::values::{Author, Body, Cursor, NoteId, TagRef, Title};

pub const MAX_TAGS: usize = 10;
pub const DEFAULT_PAGE: u64 = 20;
pub const MAX_PAGE: u64 = 100;

/// Validates every field; tags are de-duplicated and sorted.
pub fn new_note(
    input: NewNote,
    id: NoteId,
    author: Author,
    now: DateTime<Utc>,
) -> Result<Note, NotesRejection> {
    let mut tags = input
        .tags
        .iter()
        .map(|t| TagRef::parse(t))
        .collect::<Result<Vec<_>, _>>()?;
    tags.sort();
    tags.dedup();
    if tags.len() > MAX_TAGS {
        return Err(NotesRejection::TooManyTags);
    }
    Ok(Note {
        id,
        title: Title::parse(&input.title)?,
        body: Body::parse(&input.body)?,
        visibility: input.visibility.unwrap_or_default(),
        tags,
        created_by: author,
        created_at: now,
    })
}

/// Missing → default; 0 refused; above the cap → capped.
pub fn page_size(limit: Option<u64>) -> Result<u64, NotesRejection> {
    match limit {
        None => Ok(DEFAULT_PAGE),
        Some(0) => Err(NotesRejection::LimitZero),
        Some(n) => Ok(n.min(MAX_PAGE)),
    }
}

/// A full page has a next page (maybe empty); a short page is the last.
pub fn next_cursor(page: &[Note], limit: u64) -> Option<String> {
    let last = page.last()?;
    (page.len() as u64 == limit).then(|| {
        encode_cursor(Cursor {
            created_at: last.created_at,
            id: last.id,
        })
    })
}

/// Opaque to clients: `<micros>.<uuid>`.
pub fn encode_cursor(cursor: Cursor) -> String {
    format!(
        "{}.{}",
        cursor.created_at.timestamp_micros(),
        cursor.id.as_uuid().simple()
    )
}

pub fn decode_cursor(raw: &str) -> Result<Cursor, NotesRejection> {
    let (micros, id) = raw.split_once('.').ok_or(NotesRejection::CursorInvalid)?;
    let micros: i64 = micros.parse().map_err(|_| NotesRejection::CursorInvalid)?;
    let created_at =
        DateTime::from_timestamp_micros(micros).ok_or(NotesRejection::CursorInvalid)?;
    let id = Uuid::parse_str(id).map_err(|_| NotesRejection::CursorInvalid)?;
    Ok(Cursor {
        created_at,
        id: NoteId::new(id),
    })
}
