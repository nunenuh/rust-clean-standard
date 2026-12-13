//! List notes newest first, one page at a time (keyset paging, ADR-0013).

use super::NotesUseCase;
use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::domain::note::Note;
use crate::modules::notes::services::note_service;

pub struct Page {
    pub notes: Vec<Note>,
    pub next_cursor: Option<String>,
}

impl NotesUseCase {
    pub async fn list(&self, limit: Option<u64>, after: Option<&str>) -> Result<Page, NotesError> {
        let limit = note_service::page_size(limit)?;
        let after = after.map(note_service::decode_cursor).transpose()?;
        let notes = self.store.list(limit, after).await?;
        let next_cursor = note_service::next_cursor(&notes, limit);
        Ok(Page { notes, next_cursor })
    }
}
