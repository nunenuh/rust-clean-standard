//! Postgres: the pool, the SeaORM entities (one folder per owning module, one file per
//! table) and the migrations. Only a module's `repositories` may use `entity::<module>`
//! (ADR-0004, ADR-0011); nothing in `modules/` may use `connect` or `migration`.

pub mod entity;
pub mod migration;

use sea_orm::{ConnectOptions, Database, DatabaseConnection, DbErr};
use sea_orm_migration::MigratorTrait;

use crate::platform::config::DbSettings;

/// Opens the pool with the configured size and timeouts. The URL holds the password.
pub async fn connect(settings: &DbSettings) -> Result<DatabaseConnection, DbErr> {
    let mut options = ConnectOptions::new(settings.database_url.clone());
    options
        .max_connections(settings.max_connections)
        .connect_timeout(settings.connect_timeout)
        .acquire_timeout(settings.connect_timeout)
        .sqlx_logging(false);
    Database::connect(options).await
}

/// Pool with defaults, for tests and tools.
pub async fn connect_url(url: &str) -> Result<DatabaseConnection, DbErr> {
    Database::connect(url).await
}

/// Applies every pending migration. Run by `APP_MODE=migrate` (ADR-0007).
pub async fn migrate(db: &DatabaseConnection) -> Result<(), DbErr> {
    migration::Migrator::up(db, None).await
}

/// Readiness: can we reach Postgres right now?
pub async fn ping(db: &DatabaseConnection) -> Result<(), DbErr> {
    db.ping().await
}
