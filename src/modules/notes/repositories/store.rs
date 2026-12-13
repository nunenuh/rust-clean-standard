//! The module's only way into Postgres. One method per business read or write; each write
//! that touches several tables runs in one transaction opened and committed here, so the
//! use case never sees SeaORM.

use sea_orm::{DatabaseConnection, DbErr, TransactionTrait};
use uuid::Uuid;

use super::{audit_repository, note_repository};
use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::domain::note::Note;

#[derive(Clone)]
pub struct NotesStore {
    db: DatabaseConnection,
}

impl NotesStore {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Stores the note and its `created` audit row together, or neither.
    pub async fn create(&self, note: &Note) -> Result<(), NotesError> {
        let txn = self.db.begin().await.map_err(storage)?;
        note_repository::insert(&txn, note).await.map_err(storage)?;
        audit_repository::insert(&txn, note.id, "created", note.created_at)
            .await
            .map_err(storage)?;
        txn.commit().await.map_err(storage)
    }

    /// Reads need no transaction.
    pub async fn get(&self, id: Uuid) -> Result<Option<Note>, NotesError> {
        note_repository::find(&self.db, id).await.map_err(storage)
    }

    pub async fn list(&self, limit: u64) -> Result<Vec<Note>, NotesError> {
        note_repository::list(&self.db, limit)
            .await
            .map_err(storage)
    }
}

fn storage(err: DbErr) -> NotesError {
    NotesError::Storage(err.to_string())
}
