//! The module's only database access: the store and its private repository functions.
//! Small enough to stay one file; see `notes/repositories/` for the folder form.

use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbErr, EntityTrait, QueryOrder, Set, sea_query::OnConflict,
};

use crate::dbase::entity::tags;
use crate::modules::tags::domain::{Color, Tag, TagsError};

#[derive(Clone)]
pub struct TagsStore {
    db: DatabaseConnection,
}

impl TagsStore {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Inserts the tag; `Exists` if the name is taken.
    pub async fn create(&self, tag: &Tag) -> Result<(), TagsError> {
        match insert_if_new(&self.db, tag).await.map_err(storage)? {
            true => Ok(()),
            false => Err(TagsError::Exists),
        }
    }

    pub async fn list(&self) -> Result<Vec<Tag>, TagsError> {
        list_by_name(&self.db).await.map_err(storage)
    }
}

async fn insert_if_new<C: ConnectionTrait>(conn: &C, tag: &Tag) -> Result<bool, DbErr> {
    let row = tags::ActiveModel {
        name: Set(tag.name.clone()),
        color: Set(tag.color.as_str().to_string()),
        created_at: Set(tag.created_at),
    };
    let inserted = tags::Entity::insert(row)
        .on_conflict(
            OnConflict::column(tags::Column::Name)
                .do_nothing()
                .to_owned(),
        )
        .exec_without_returning(conn)
        .await?;
    Ok(inserted == 1)
}

async fn list_by_name<C: ConnectionTrait>(conn: &C) -> Result<Vec<Tag>, DbErr> {
    tags::Entity::find()
        .order_by_asc(tags::Column::Name)
        .all(conn)
        .await?
        .into_iter()
        .map(|row| {
            let color = Color::parse(&row.color)
                .ok_or_else(|| DbErr::Custom(format!("unknown color {:?}", row.color)))?;
            Ok(Tag {
                name: row.name,
                color,
                created_at: row.created_at,
            })
        })
        .collect()
}

fn storage(err: DbErr) -> TagsError {
    TagsError::Storage(err.to_string())
}
