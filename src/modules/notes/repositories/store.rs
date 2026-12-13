//! The module's only way into Postgres. One method per business read or write; a write
//! over several tables runs in one transaction opened and committed here (ADR-0005).

use sea_orm::{DatabaseConnection, TransactionTrait};

use super::{audit_repository, note_repository, note_tag_repository};
use crate::modules::notes::domain::error::NotesError;
use crate::modules::notes::domain::note::{AuditAction, Note};
use crate::modules::notes::domain::values::{Cursor, NoteId};
use crate::shared::error::InfraError;

#[derive(Clone)]
pub struct NotesStore {
    db: DatabaseConnection,
}

impl NotesStore {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// The note, its tags and its `created` audit row together, or nothing.
    pub async fn create(&self, note: &Note) -> Result<(), NotesError> {
        let txn = self.db.begin().await.map_err(InfraError::new)?;
        note_repository::insert(&txn, note)
            .await
            .map_err(InfraError::new)?;
        note_tag_repository::insert_all(&txn, note.id, &note.tags)
            .await
            .map_err(InfraError::new)?;
        audit_repository::insert(&txn, note.id, AuditAction::Created, note.created_at)
            .await
            .map_err(InfraError::new)?;
        txn.commit().await.map_err(InfraError::new)?;
        Ok(())
    }

    /// Reads need no transaction.
    pub async fn get(&self, id: NoteId) -> Result<Option<Note>, NotesError> {
        let Some(row) = note_repository::find(&self.db, id)
            .await
            .map_err(InfraError::new)?
        else {
            return Ok(None);
        };
        let mut tags = note_tag_repository::for_notes(&self.db, &[row.id])
            .await
            .map_err(InfraError::new)?;
        let tags = tags.remove(&row.id).unwrap_or_default();
        Ok(Some(note_repository::to_note(row, tags)?))
    }

    pub async fn list(&self, limit: u64, after: Option<Cursor>) -> Result<Vec<Note>, NotesError> {
        let rows = note_repository::page(&self.db, limit, after)
            .await
            .map_err(InfraError::new)?;
        let ids: Vec<_> = rows.iter().map(|r| r.id).collect();
        let mut tags = note_tag_repository::for_notes(&self.db, &ids)
            .await
            .map_err(InfraError::new)?;
        rows.into_iter()
            .map(|row| {
                let t = tags.remove(&row.id).unwrap_or_default();
                Ok(note_repository::to_note(row, t)?)
            })
            .collect()
    }
}
