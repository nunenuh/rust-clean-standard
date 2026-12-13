//! The use cases, one file each. `NotesUseCase` is built once at startup and borrowed by the
//! handlers; each file adds one action as an `impl` block. Orchestrates: runs the rules,
//! calls the store, decides the answer. Knows nothing of HTTP or SeaORM.

mod create_note;
mod get_note;
mod list_notes;

use std::sync::Arc;

use crate::modules::notes::repositories::NotesStore;
use crate::shared::clock::Clock;

#[derive(Clone)]
pub struct NotesUseCase {
    store: NotesStore,
    clock: Arc<dyn Clock>,
}

impl NotesUseCase {
    pub fn new(store: NotesStore, clock: Arc<dyn Clock>) -> Self {
        Self { store, clock }
    }
}
