//! Postgres: the connection, the SeaORM entities (one file per table) and the migrations.
//! Only `dbase` and a module's `repositories/` use SeaORM (ADR-0004, ADR-0006).

pub mod entity;
pub mod migration;

use sea_orm::{Database, DatabaseConnection, DbErr};
use sea_orm_migration::MigratorTrait;

/// Opens a connection pool. The URL holds the password: never log it.
pub async fn connect(database_url: &str) -> Result<DatabaseConnection, DbErr> {
    Database::connect(database_url).await
}

/// Applies every pending migration. Run by `APP_MODE=migrate` (ADR-0007).
pub async fn migrate(db: &DatabaseConnection) -> Result<(), DbErr> {
    migration::Migrator::up(db, None).await
}
