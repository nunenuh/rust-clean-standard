//! Value objects. Each validated one has a private field and one way in (`parse`), so an
//! invalid title or tag cannot exist anywhere in the program (ADR-0015).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::notes::domain::error::NotesRejection;

pub const MAX_TITLE: usize = 200;
pub const MAX_BODY: usize = 10_000;
pub const MAX_TAG: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NoteId(Uuid);

impl NoteId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

/// Trimmed, 1 to 200 characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title(String);

impl Title {
    pub fn parse(raw: &str) -> Result<Self, NotesRejection> {
        let title = raw.trim();
        if title.is_empty() {
            return Err(NotesRejection::TitleEmpty);
        }
        if title.chars().count() > MAX_TITLE {
            return Err(NotesRejection::TitleTooLong);
        }
        Ok(Self(title.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Up to 10 000 characters, may be empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body(String);

impl Body {
    pub fn parse(raw: &str) -> Result<Self, NotesRejection> {
        if raw.chars().count() > MAX_BODY {
            return Err(NotesRejection::BodyTooLong);
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A reference to a tag by name, owned by notes. Shape-checked here; whether the tag
/// exists is asked of the tags module through `sources::TagDirectory`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TagRef(String);

impl TagRef {
    pub fn parse(raw: &str) -> Result<Self, NotesRejection> {
        let name = raw.trim().to_lowercase();
        if name.is_empty() || name.len() > MAX_TAG {
            return Err(NotesRejection::TagInvalid);
        }
        Ok(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Who created the note: the authenticated subject (`shared::http::auth::Principal`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author(String);

impl Author {
    pub fn new(subject: &str) -> Self {
        Self(subject.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Closed list: an unknown value is rejected at parse time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    #[default]
    Private,
    Team,
}

impl Visibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Visibility::Private => "private",
            Visibility::Team => "team",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "private" => Some(Visibility::Private),
            "team" => Some(Visibility::Team),
            _ => None,
        }
    }
}

/// Keyset paging position: the last note of a page, newest-first order (ADR-0013).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    pub created_at: DateTime<Utc>,
    pub id: NoteId,
}
