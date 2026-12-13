//! Create a note: validate, stamp id and time, store it with its audit row.

use uuid::Uuid;

use super::NotesUseCase;
use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::domain::note::{NewNote, Note};
use crate::modules::notes::services::note_service;

impl NotesUseCase {
    pub async fn create(&self, input: NewNote) -> Result<Note, NotesError> {
        let note = note_service::new_note(input, Uuid::new_v4(), self.clock.now())?;
        self.store.create(&note).await?;
        Ok(note)
    }
}
