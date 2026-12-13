//! The module's only database access: the store and its private repository functions.
//! Small enough to stay one file; see `notes/repositories/` for the folder form.

use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};

use crate::dbase::entity::tags::tags;
use crate::modules::tags::domain::{Color, Tag, TagName, TagsError};
use crate::shared::error::InfraError;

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
        if insert_if_new(&self.db, tag)
            .await
            .map_err(InfraError::new)?
        {
            Ok(())
        } else {
            Err(TagsError::Exists)
        }
    }

    pub async fn list(&self, limit: u64) -> Result<Vec<Tag>, TagsError> {
        Ok(list_by_name(&self.db, limit).await?)
    }

    /// Which of `names` exist.
    pub async fn existing(&self, names: &[TagName]) -> Result<Vec<TagName>, TagsError> {
        let names: Vec<&str> = names.iter().map(TagName::as_str).collect();
        let rows = tags::Entity::find()
            .filter(tags::Column::Name.is_in(names))
            .all(&self.db)
            .await
            .map_err(InfraError::new)?;
        Ok(rows
            .into_iter()
            .map(to_tag)
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|t| t.name)
            .collect())
    }
}

async fn insert_if_new<C: ConnectionTrait>(conn: &C, tag: &Tag) -> Result<bool, DbErr> {
    let row = tags::ActiveModel {
        name: Set(tag.name.as_str().to_string()),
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

async fn list_by_name<C: ConnectionTrait>(conn: &C, limit: u64) -> Result<Vec<Tag>, InfraError> {
    tags::Entity::find()
        .order_by_asc(tags::Column::Name)
        .limit(limit)
        .all(conn)
        .await
        .map_err(InfraError::new)?
        .into_iter()
        .map(to_tag)
        .collect()
}

/// A stored row that no longer passes the rules is an infrastructure fault, not a panic.
fn to_tag(row: tags::Model) -> Result<Tag, InfraError> {
    let name = TagName::parse(&row.name)
        .map_err(|_| InfraError::msg(format!("stored tag name {:?} is invalid", row.name)))?;
    let color = Color::parse(&row.color)
        .ok_or_else(|| InfraError::msg(format!("stored color {:?} is invalid", row.color)))?;
    Ok(Tag {
        name,
        color,
        created_at: row.created_at,
    })
}
