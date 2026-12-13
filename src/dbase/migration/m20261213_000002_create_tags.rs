//! `tags`: the small-module example's table. Forward-only: there is no `down`.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Tags::Table)
                    .col(ColumnDef::new(Tags::Name).text().not_null().primary_key())
                    .col(
                        ColumnDef::new(Tags::Color)
                            .text()
                            .not_null()
                            .check(Expr::col(Tags::Color).is_in(["gray", "red", "green", "blue"])),
                    )
                    .col(
                        ColumnDef::new(Tags::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum Tags {
    Table,
    Name,
    Color,
    CreatedAt,
}
