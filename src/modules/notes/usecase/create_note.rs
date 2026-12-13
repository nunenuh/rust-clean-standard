//! Create a note: validate, check its tags exist (port), store it with its audit row.

use super::NotesUseCase;
use crate::modules::notes::domain::error::{NotesError, NotesRejection};
use crate::modules::notes::domain::note::{NewNote, Note};
use crate::modules::notes::domain::values::{Author, NoteId};
use crate::modules::notes::services::note_service;

impl NotesUseCase {
    pub async fn create(&self, input: NewNote, author: &str) -> Result<Note, NotesError> {
        let id = NoteId::new(self.ids.new_uuid());
        let note = note_service::new_note(input, id, Author::new(author), self.clock.now())?;
        let names: Vec<String> = note.tags.iter().map(|t| t.as_str().to_string()).collect();
        if !names.is_empty() && !self.tags.missing(&names).await?.is_empty() {
            return Err(NotesRejection::UnknownTags.into());
        }
        self.store.create(&note).await?;
        Ok(note)
    }
}
