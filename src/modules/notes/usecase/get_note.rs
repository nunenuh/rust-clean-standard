//! Get one note by id.

use uuid::Uuid;

use super::NotesUseCase;
use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::domain::note::Note;

impl NotesUseCase {
    pub async fn get(&self, id: Uuid) -> Result<Note, NotesError> {
        self.store.get(id).await?.ok_or(NotesError::NotFound)
    }
}
