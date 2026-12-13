//! The use cases, one file each (ADR-0009). `NotesUseCase` is built once at startup; each
//! file adds one action as an `impl` block. Orchestrates: runs the rules, asks ports, calls
//! the store, decides the answer. Knows nothing of HTTP or SeaORM.

mod create_note;
mod get_note;
mod list_notes;

use std::sync::Arc;

use crate::modules::notes::repositories::NotesStore;
use crate::modules::notes::sources::TagDirectory;
use crate::shared::clock::Clock;
use crate::shared::ids::Ids;

#[derive(Clone)]
pub struct NotesUseCase {
    store: NotesStore,
    tags: Arc<dyn TagDirectory>,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn Ids>,
}

impl NotesUseCase {
    pub fn new(
        store: NotesStore,
        tags: Arc<dyn TagDirectory>,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn Ids>,
    ) -> Self {
        Self {
            store,
            tags,
            clock,
            ids,
        }
    }
}
