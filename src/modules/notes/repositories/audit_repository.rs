//! `note_audit` rows: append-only.

use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, Set};
use uuid::Uuid;

use crate::dbase::entity::note_audit;

pub async fn insert<C: ConnectionTrait>(
    conn: &C,
    note_id: Uuid,
    action: &str,
    at: DateTime<Utc>,
) -> Result<(), DbErr> {
    let row = note_audit::ActiveModel {
        id: Set(Uuid::new_v4()),
        note_id: Set(note_id),
        action: Set(action.to_string()),
        at: Set(at),
    };
    note_audit::Entity::insert(row)
        .exec_without_returning(conn)
        .await?;
    Ok(())
}
