//! `notes` rows ↔ `Note`. SQL through the query builder, values always bound.

use sea_orm::{
    ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};

use crate::dbase::entity::notes::notes;
use crate::modules::notes::domain::note::Note;
use crate::modules::notes::domain::values::{
    Author, Body, Cursor, NoteId, TagRef, Title, Visibility,
};
use crate::shared::error::InfraError;

pub async fn insert<C: ConnectionTrait>(conn: &C, note: &Note) -> Result<(), DbErr> {
    let row = notes::ActiveModel {
        id: Set(note.id.as_uuid()),
        title: Set(note.title.as_str().to_string()),
        body: Set(note.body.as_str().to_string()),
        visibility: Set(note.visibility.as_str().to_string()),
        created_by: Set(note.created_by.as_str().to_string()),
        created_at: Set(note.created_at),
    };
    notes::Entity::insert(row)
        .exec_without_returning(conn)
        .await?;
    Ok(())
}

pub async fn find<C: ConnectionTrait>(conn: &C, id: NoteId) -> Result<Option<notes::Model>, DbErr> {
    notes::Entity::find_by_id(id.as_uuid()).one(conn).await
}

/// Newest first, strictly after `after` in that order. `id` breaks ties on equal times.
pub async fn page<C: ConnectionTrait>(
    conn: &C,
    limit: u64,
    after: Option<Cursor>,
) -> Result<Vec<notes::Model>, DbErr> {
    let mut query = notes::Entity::find()
        .order_by_desc(notes::Column::CreatedAt)
        .order_by_desc(notes::Column::Id)
        .limit(limit);
    if let Some(c) = after {
        query = query.filter(
            Condition::any()
                .add(notes::Column::CreatedAt.lt(c.created_at))
                .add(
                    Condition::all()
                        .add(notes::Column::CreatedAt.eq(c.created_at))
                        .add(notes::Column::Id.lt(c.id.as_uuid())),
                ),
        );
    }
    query.all(conn).await
}

/// A stored row that no longer passes the rules is an infrastructure fault, not a panic.
pub fn to_note(row: notes::Model, tags: Vec<String>) -> Result<Note, InfraError> {
    let bad = |what: &str| InfraError::msg(format!("note {} has an invalid {what}", row.id));
    Ok(Note {
        id: NoteId::new(row.id),
        title: Title::parse(&row.title).map_err(|_| bad("title"))?,
        body: Body::parse(&row.body).map_err(|_| bad("body"))?,
        visibility: Visibility::parse(&row.visibility).ok_or_else(|| bad("visibility"))?,
        tags: tags
            .iter()
            .map(|t| TagRef::parse(t))
            .collect::<Result<_, _>>()
            .map_err(|_| bad("tag"))?,
        created_by: Author::new(&row.created_by),
        created_at: row.created_at,
    })
}
