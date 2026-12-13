//! List notes, newest first, one page.

use super::NotesUseCase;
use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::domain::note::Note;
use crate::modules::notes::services::note_service;

impl NotesUseCase {
    pub async fn list(&self, limit: Option<u64>) -> Result<Vec<Note>, NotesError> {
        let limit = note_service::page_size(limit)?;
        self.store.list(limit).await
    }
}
