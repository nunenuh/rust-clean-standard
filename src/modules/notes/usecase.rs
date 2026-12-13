//! Built once at startup, borrowed by the handlers. Orchestrates: runs the rules, calls the
//! store, decides the answer. Knows nothing of HTTP or SeaORM.

use std::sync::Arc;

use uuid::Uuid;

use crate::modules::notes::error::NotesError;
use crate::modules::notes::note::{NewNote, Note};
use crate::modules::notes::repositories::NotesStore;
use crate::modules::notes::services::note_service;
use crate::shared::clock::Clock;

#[derive(Clone)]
pub struct NotesUseCase {
    store: NotesStore,
    clock: Arc<dyn Clock>,
}

impl NotesUseCase {
    pub fn new(store: NotesStore, clock: Arc<dyn Clock>) -> Self {
        Self { store, clock }
    }

    pub async fn create(&self, input: NewNote) -> Result<Note, NotesError> {
        let note = note_service::new_note(input, Uuid::new_v4(), self.clock.now())?;
        self.store.create(&note).await?;
        Ok(note)
    }

    pub async fn get(&self, id: Uuid) -> Result<Note, NotesError> {
        self.store.get(id).await?.ok_or(NotesError::NotFound)
    }

    pub async fn list(&self, limit: Option<u64>) -> Result<Vec<Note>, NotesError> {
        let limit = note_service::page_size(limit)?;
        self.store.list(limit).await
    }
}
