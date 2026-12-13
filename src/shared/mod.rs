//! Mechanism shared by modules, never product rules (ADR-0002).
//!
//! - `clock`, `ids`: injected time and ids (ADR-0016).
//! - `error`: `InfraError`, an infrastructure failure with its cause kept (ADR-0014).
//! - `money`: the money value type.
//! - `http`: the HTTP edge (envelope, extractors, auth, middleware). Not usable from a
//!   module's `domain` or `services` (ADR-0009).

pub mod clock;
pub mod error;
pub mod http;
pub mod ids;
pub mod money;

#[cfg(test)]
mod tests;
