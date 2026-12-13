//! Ids are injected like time, so tests can predict them (ADR-0016).

use std::sync::atomic::{AtomicU64, Ordering};

use uuid::Uuid;

pub trait Ids: Send + Sync + 'static {
    fn new_uuid(&self) -> Uuid;
}

/// Random v4 ids, used in `main.rs`.
#[derive(Debug, Clone, Copy, Default)]
pub struct RandomIds;

impl Ids for RandomIds {
    #[allow(clippy::disallowed_methods)] // the one place allowed to make random ids
    fn new_uuid(&self) -> Uuid {
        Uuid::new_v4()
    }
}

/// 00000000-0000-0000-0000-000000000001, …002, … for tests.
#[derive(Debug, Default)]
pub struct SequentialIds(AtomicU64);

impl Ids for SequentialIds {
    fn new_uuid(&self) -> Uuid {
        Uuid::from_u128(u128::from(self.0.fetch_add(1, Ordering::Relaxed) + 1))
    }
}
