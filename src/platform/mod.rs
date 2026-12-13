//! What every module stands on: settings, logging, shutdown. No product rules, no modules.
//! (Called `platform`, not `core`: `core` is Rust's built-in library.)

pub mod config;
pub mod logging;
pub mod shutdown;

#[cfg(test)]
mod tests;
