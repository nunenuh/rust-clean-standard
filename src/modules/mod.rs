//! One folder per bounded context. A module never imports another module.
//!
//! Layers: `apiv1` → `usecase` → `services` → `repositories` / `sources`, all using `domain`.
//! A small module has one file per layer (`usecase.rs`, `services.rs`, `repositories.rs`,
//! `domain.rs`); a layer that grows becomes a folder of the same name (`notes`). ADR-0009.

pub mod health;
pub mod notes;
pub mod tags;
