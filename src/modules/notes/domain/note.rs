//! The note entity and what a caller asks to create.

use chrono::{DateTime, Utc};

use crate::modules::notes::domain::values::{Author, Body, NoteId, TagRef, Title, Visibility};

/// Every field is a valid value object, so a `Note` is valid however it was assembled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub id: NoteId,
    pub title: Title,
    pub body: Body,
    pub visibility: Visibility,
    pub tags: Vec<TagRef>,
    pub created_by: Author,
    pub created_at: DateTime<Utc>,
}

/// Raw input, before any rule has run.
#[derive(Debug, Clone, Default)]
pub struct NewNote {
    pub title: String,
    pub body: String,
    pub visibility: Option<Visibility>,
    pub tags: Vec<String>,
}

/// What happened to a note, for `note_audit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditAction {
    Created,
}

impl AuditAction {
    pub fn as_str(self) -> &'static str {
        match self {
            AuditAction::Created => "created",
        }
    }
}
