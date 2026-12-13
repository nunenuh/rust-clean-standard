//! Notes: the example of a module in the full shape. Replace it with your first real module.
//!
//! `POST /v1/notes`, `GET /v1/notes`, `GET /v1/notes/{id}`.

mod apiv1;
mod catalogue;
mod error;
mod note;
mod repositories;
mod services;
mod usecase;

pub use apiv1::routes;
pub use repositories::NotesStore;
pub use usecase::NotesUseCase;

#[cfg(test)]
mod tests;
