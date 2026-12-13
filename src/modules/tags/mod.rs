//! Tags: a SMALL module, one file per layer (ADR-0009). Plain CRUD with a uniqueness rule.
//! Also answers the notes module's "do these tags exist?" through wiring (ADR-0011).
//!
//! `POST /v1/tags`, `GET /v1/tags?limit=`.

mod apiv1;
mod domain;
mod repositories;
mod services;
mod usecase;

pub use apiv1::routes;
pub use repositories::TagsStore;
pub use usecase::TagsUseCase;

#[cfg(test)]
mod tests;
