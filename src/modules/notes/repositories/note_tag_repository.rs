//! `note_tags` rows.

use std::collections::HashMap;

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QueryOrder, Set};
use uuid::Uuid;

use crate::dbase::entity::notes::note_tags;
use crate::modules::notes::domain::values::{NoteId, TagRef};

pub async fn insert_all<C: ConnectionTrait>(
    conn: &C,
    note: NoteId,
    tags: &[TagRef],
) -> Result<(), DbErr> {
    if tags.is_empty() {
        return Ok(());
    }
    let rows = tags.iter().map(|t| note_tags::ActiveModel {
        note_id: Set(note.as_uuid()),
        tag: Set(t.as_str().to_string()),
    });
    note_tags::Entity::insert_many(rows)
        .exec_without_returning(conn)
        .await?;
    Ok(())
}

/// Tag names per note, sorted.
pub async fn for_notes<C: ConnectionTrait>(
    conn: &C,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<String>>, DbErr> {
    let mut out: HashMap<Uuid, Vec<String>> = HashMap::new();
    if ids.is_empty() {
        return Ok(out);
    }
    let rows = note_tags::Entity::find()
        .filter(note_tags::Column::NoteId.is_in(ids.iter().copied()))
        .order_by_asc(note_tags::Column::Tag)
        .all(conn)
        .await?;
    for row in rows {
        out.entry(row.note_id).or_default().push(row.tag);
    }
    Ok(out)
}
