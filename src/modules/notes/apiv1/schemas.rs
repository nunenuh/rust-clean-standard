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
    #[serde(default)]
    tags: Vec<String>,
}

impl From<CreateNoteRequest> for NewNote {
    fn from(r: CreateNoteRequest) -> Self {
        NewNote {
            title: r.title,
            body: r.body,
            visibility: r.visibility,
            tags: r.tags,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListParams {
    #[serde(default)]
    pub limit: Option<u64>,
    #[serde(default)]
    pub after: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct NoteResponse {
    id: Uuid,
    title: String,
    body: String,
    visibility: Visibility,
    tags: Vec<String>,
    created_by: String,
    created_at: DateTime<Utc>,
}

impl From<Note> for NoteResponse {
    fn from(n: Note) -> Self {
        NoteResponse {
            id: n.id.as_uuid(),
            title: n.title.as_str().to_string(),
            body: n.body.as_str().to_string(),
            visibility: n.visibility,
            tags: n.tags.iter().map(|t| t.as_str().to_string()).collect(),
            created_by: n.created_by.as_str().to_string(),
            created_at: n.created_at,
        }
    }
}
