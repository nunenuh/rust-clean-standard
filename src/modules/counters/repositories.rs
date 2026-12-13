//! The store owns the transaction. `update` is the read-modify-write pattern (ADR-0010):
//! make sure the row exists → lock it (`SELECT … FOR UPDATE`) → run the caller's pure
//! function → write the result → commit. A rejection from the function rolls back.

use chrono::{DateTime, Utc};
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ActiveModelTrait, ConnectionTrait, DatabaseConnection, DbErr, EntityTrait, QuerySelect, Set,
    TransactionTrait,
};

use crate::dbase::entity::counters::counters;
use crate::modules::counters::domain::{Counter, CounterName, CountersError};
use crate::shared::error::InfraError;

#[derive(Clone)]
pub struct CountersStore {
    db: DatabaseConnection,
}

impl CountersStore {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Runs `change` on the counter (created at 0 if new) with its row locked.
    pub async fn update(
        &self,
        name: &CounterName,
        now: DateTime<Utc>,
        change: impl FnOnce(Counter) -> Result<Counter, CountersError>,
    ) -> Result<Counter, CountersError> {
        let txn = self.db.begin().await.map_err(InfraError::new)?;
        create_if_missing(&txn, name, now)
            .await
            .map_err(InfraError::new)?;
        let current = find_locked(&txn, name)
            .await?
            .ok_or(CountersError::NotFound)?;
        let next = change(current)?; // pure; an Err drops txn → rollback
        save(&txn, &next).await.map_err(InfraError::new)?;
        txn.commit().await.map_err(InfraError::new)?;
        Ok(next)
    }

    pub async fn get(&self, name: &CounterName) -> Result<Option<Counter>, CountersError> {
        let row = counters::Entity::find_by_id(name.as_str())
            .one(&self.db)
            .await
            .map_err(InfraError::new)?;
        Ok(row.map(to_counter).transpose()?)
    }
}

async fn create_if_missing<C: ConnectionTrait>(
    conn: &C,
    name: &CounterName,
    now: DateTime<Utc>,
) -> Result<(), DbErr> {
    let row = counters::ActiveModel {
        name: Set(name.as_str().to_string()),
        value: Set(0),
        updated_at: Set(now),
    };
    counters::Entity::insert(row)
        .on_conflict(
            OnConflict::column(counters::Column::Name)
                .do_nothing()
                .to_owned(),
        )
        .exec_without_returning(conn)
        .await?;
    Ok(())
}

async fn find_locked<C: ConnectionTrait>(
    conn: &C,
    name: &CounterName,
) -> Result<Option<Counter>, InfraError> {
    let row = counters::Entity::find_by_id(name.as_str())
        .lock_exclusive()
        .one(conn)
        .await
        .map_err(InfraError::new)?;
    row.map(to_counter).transpose()
}

async fn save<C: ConnectionTrait>(conn: &C, counter: &Counter) -> Result<(), DbErr> {
    counters::ActiveModel {
        name: Set(counter.name.as_str().to_string()),
        value: Set(counter.value),
        updated_at: Set(counter.updated_at),
    }
    .update(conn)
    .await?;
    Ok(())
}

fn to_counter(row: counters::Model) -> Result<Counter, InfraError> {
    let name = CounterName::parse(&row.name)
        .map_err(|_| InfraError::msg(format!("stored counter name {:?} is invalid", row.name)))?;
    Ok(Counter {
        name,
        value: row.value,
        updated_at: row.updated_at,
    })
}
