//! `notes`, `note_tags` and `note_audit`. Forward-only: there is no `down`.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Notes::Table)
                    .col(ColumnDef::new(Notes::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Notes::Title).text().not_null())
                    .col(ColumnDef::new(Notes::Body).text().not_null())
                    .col(
                        ColumnDef::new(Notes::Visibility)
                            .text()
                            .not_null()
                            .check(Expr::col(Notes::Visibility).is_in(["private", "team"])),
                    )
                    .col(ColumnDef::new(Notes::CreatedBy).text().not_null())
                    .col(
                        ColumnDef::new(Notes::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;
        // Keyset paging reads (created_at, id) newest first.
        manager
            .create_index(
                Index::create()
                    .name("notes_created_at_id")
                    .table(Notes::Table)
                    .col(Notes::CreatedAt)
                    .col(Notes::Id)
                    .to_owned(),
            )
            .await?;
        manager
            .create_table(
                Table::create()
                    .table(NoteTags::Table)
                    .col(ColumnDef::new(NoteTags::NoteId).uuid().not_null())
                    .col(ColumnDef::new(NoteTags::Tag).text().not_null())
                    .primary_key(Index::create().col(NoteTags::NoteId).col(NoteTags::Tag))
                    .foreign_key(
                        ForeignKey::create()
                            .from(NoteTags::Table, NoteTags::NoteId)
                            .to(Notes::Table, Notes::Id),
                    )
                    .to_owned(),
            )
            .await?;
        manager
            .create_table(
                Table::create()
                    .table(NoteAudit::Table)
                    .col(
                        ColumnDef::new(NoteAudit::Id)
                            .uuid()
                            .not_null()
                            .primary_key()
                            .default(Expr::cust("gen_random_uuid()")),
                    )
                    .col(ColumnDef::new(NoteAudit::NoteId).uuid().not_null())
                    .col(
                        ColumnDef::new(NoteAudit::Action)
                            .text()
                            .not_null()
                            .check(Expr::col(NoteAudit::Action).is_in(["created"])),
                    )
                    .col(
                        ColumnDef::new(NoteAudit::At)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(NoteAudit::Table, NoteAudit::NoteId)
                            .to(Notes::Table, Notes::Id),
                    )
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum Notes {
    Table,
    Id,
    Title,
    Body,
    Visibility,
    CreatedBy,
    CreatedAt,
}

#[derive(DeriveIden)]
enum NoteTags {
    Table,
    NoteId,
    Tag,
}

#[derive(DeriveIden)]
enum NoteAudit {
    Table,
    Id,
    NoteId,
    Action,
    At,
}
