//! Migrations (sea-orm-migration). Dated, forward-only, add-only: never edit a released one.
//! Add each as a module here and list it in `Migrator::migrations`.

use sea_orm_migration::prelude::*;

mod m20261213_000001_create_notes;
mod m20261213_000002_create_tags;
mod m20261213_000003_create_counters;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261213_000001_create_notes::Migration),
            Box::new(m20261213_000002_create_tags::Migration),
            Box::new(m20261213_000003_create_counters::Migration),
        ]
    }
}
