//! Tags: the example of a SMALL module, one file per layer (ADR-0009). Compare with `notes`,
//! where each layer has grown into a folder. Same layers, same rules.
//!
//! `POST /v1/tags`, `GET /v1/tags`.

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
