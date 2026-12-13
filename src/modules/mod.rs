//! One folder per bounded context. A module never imports another module; when one needs
//! another, it declares a port in its `sources` and `router.rs` adapts (ADR-0011).
//!
//! Layers: `apiv1` → `usecase` → `services` / `repositories` / `sources`, all using
//! `domain`. A layer is a file while small (`usecase.rs`) and a folder of the same name
//! once it grows (`usecase/`), ADR-0009. Examples, smallest to largest:
//! `health` · `pricing` (no DB) · `tags` · `counters` (read-modify-write) · `notes` (grown).

pub mod counters;
pub mod health;
pub mod notes;
pub mod pricing;
pub mod tags;
