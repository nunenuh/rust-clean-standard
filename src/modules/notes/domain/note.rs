//! The module's domain types. Plain data, no I/O, usable from every layer of this module.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::notes::domain::values::Visibility;

/// A stored note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub visibility: Visibility,
    pub created_at: DateTime<Utc>,
}

/// What a caller asks to create, before the rules have run.
#[derive(Debug, Clone)]
pub struct NewNote {
    pub title: String,
    pub body: String,
    pub visibility: Option<Visibility>,
}
