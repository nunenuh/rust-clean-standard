//! Counters: a SMALL module showing read-modify-write (ADR-0010). The rule (`services`) is
//! a pure function; the store runs it inside a transaction with the row locked, so two
//! concurrent increments never lose an update.
//!
//! `POST /v1/counters/{name}/increment`, `GET /v1/counters/{name}`.

mod apiv1;
mod domain;
mod repositories;
mod services;
mod usecase;

pub use apiv1::routes;
pub use repositories::CountersStore;
pub use usecase::CountersUseCase;

#[cfg(test)]
mod tests;
