//! The module's domain: entities, value objects and errors. Pure data: imports nothing
//! from other layers, no axum, no SeaORM (ADR-0009). Every layer of this module may use it.

pub mod error;
pub mod note;
pub mod values;
