//! A service built to the rust-clean-standard (see `specs/`).
//!
//! Imports only point down: `modules` → `shared` → `platform`, with `dbase` beside them.
//! Inside a module: `apiv1` → `usecase` → `services` → `repositories` / `sources`.
//! `tests/boundaries.rs` enforces both.

pub mod dbase;
pub mod modules;
pub mod platform;
pub mod router;
pub mod shared;

#[cfg(test)]
mod tests;
