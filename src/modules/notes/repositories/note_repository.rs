//! `notes` rows ↔ `Note`. SQL only, values always bound.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QueryOrder, QuerySelect, Set};
use uuid::Uuid;

use crate::dbase::entity::notes;
use crate::modules::notes::domain::note::Note;
use crate::modules::notes::domain::values::Visibility;

pub async fn insert<C: ConnectionTrait>(conn: &C, note: &Note) -> Result<(), DbErr> {
    let row = notes::ActiveModel {
        id: Set(note.id),
        title: Set(note.title.clone()),
        body: Set(note.body.clone()),
        visibility: Set(note.visibility.as_str().to_string()),
        created_at: Set(note.created_at),
    };
    notes::Entity::insert(row)
        .exec_without_returning(conn)
        .await?;
    Ok(())
}

pub async fn find<C: ConnectionTrait>(conn: &C, id: Uuid) -> Result<Option<Note>, DbErr> {
    notes::Entity::find_by_id(id)
        .one(conn)
        .await?
        .map(to_note)
        .transpose()
}

/// Newest first.
pub async fn list<C: ConnectionTrait>(conn: &C, limit: u64) -> Result<Vec<Note>, DbErr> {
    notes::Entity::find()
        .order_by_desc(notes::Column::CreatedAt)
        .limit(limit)
        .all(conn)
        .await?
        .into_iter()
        .map(to_note)
        .collect()
}

fn to_note(row: notes::Model) -> Result<Note, DbErr> {
    let visibility = Visibility::parse(&row.visibility)
        .ok_or_else(|| DbErr::Custom(format!("unknown visibility {:?}", row.visibility)))?;
    Ok(Note {
        id: row.id,
        title: row.title,
        body: row.body,
        visibility,
        created_at: row.created_at,
    })
}
