//! Notes: a GROWN module, every layer a folder (ADR-0009). Shows newtypes valid by
//! construction (ADR-0015), keyset paging (ADR-0013), the caller from `Principal`, and a
//! port to another module (`sources/tag_directory.rs`, ADR-0011, ADR-0012).
//!
//! `POST /v1/notes`, `GET /v1/notes?limit=&after=`, `GET /v1/notes/{id}`.

mod apiv1;
mod domain;
mod repositories;
mod services;
mod sources;
mod usecase;

pub use apiv1::routes;
pub use repositories::NotesStore;
pub use sources::TagDirectory;
pub use usecase::NotesUseCase;

#[cfg(test)]
mod tests;
