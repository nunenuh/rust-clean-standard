//! Liveness and readiness. The smallest module: `apiv1.rs` plus a port in `sources.rs`
//! that wiring fills with a database ping (ADR-0012).

mod apiv1;
mod sources;

pub use apiv1::routes;
pub use sources::Probe;

#[cfg(test)]
mod tests;
