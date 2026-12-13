//! The only code in this module that touches Postgres (ADR-0005). The store is the way in;
//! repositories are free functions over `&C: ConnectionTrait` on `entity::notes` only.

mod audit_repository;
mod note_repository;
mod note_tag_repository;
mod store;

pub use store::NotesStore;
