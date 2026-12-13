//! `note_audit` rows: append-only. The id defaults in Postgres.

use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, NotSet, Set};

use crate::dbase::entity::notes::note_audit;
use crate::modules::notes::domain::note::AuditAction;
use crate::modules::notes::domain::values::NoteId;

pub async fn insert<C: ConnectionTrait>(
    conn: &C,
    note_id: NoteId,
    action: AuditAction,
    at: DateTime<Utc>,
) -> Result<(), DbErr> {
    let row = note_audit::ActiveModel {
        id: NotSet,
        note_id: Set(note_id.as_uuid()),
        action: Set(action.as_str().to_string()),
        at: Set(at),
    };
    note_audit::Entity::insert(row)
        .exec_without_returning(conn)
        .await?;
    Ok(())
}
