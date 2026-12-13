//! The module's domain: entities, value objects and errors. Pure: imports only itself and
//! `shared` (not `shared::http`), no axum, no SeaORM, no I/O (ADR-0009).

pub mod error;
pub mod note;
pub mod values;
