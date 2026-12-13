//! The only code in this module that touches Postgres. Repositories are free functions over
//! `&C: ConnectionTrait` (they run on the pool or inside a transaction); the store owns the
//! transaction and is the module's single way in (ADR-0005).

mod audit_repository;
mod note_repository;
mod store;

pub use store::NotesStore;
