//! Wire format. Unknown request fields are ignored; responses are built from domain types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::notes::domain::note::{NewNote, Note};
use crate::modules::notes::domain::values::Visibility;

#[derive(Debug, Deserialize)]
pub struct CreateNoteRequest {
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    visibility: Option<Visibility>,
}

impl From<CreateNoteRequest> for NewNote {
    fn from(r: CreateNoteRequest) -> Self {
        NewNote {
            title: r.title,
            body: r.body,
            visibility: r.visibility,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListParams {
    #[serde(default)]
    pub limit: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct NoteResponse {
    id: Uuid,
    title: String,
    body: String,
    visibility: Visibility,
    created_at: DateTime<Utc>,
}

impl From<Note> for NoteResponse {
    fn from(n: Note) -> Self {
        NoteResponse {
            id: n.id,
            title: n.title,
            body: n.body,
            visibility: n.visibility,
            created_at: n.created_at,
        }
    }
}
