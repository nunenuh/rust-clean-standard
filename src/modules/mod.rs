//! One folder per bounded context. A module never imports another module.
//!
//! Small modules stay flat (`health`). A module that grows takes the full shape (`notes`):
//! `apiv1/` → `usecase.rs` → `services/` → `repositories/` · `sources/`,
//! plus its vocabulary (`catalogue.rs`, `error.rs`, domain types) usable from every layer.

pub mod health;
pub mod notes;
