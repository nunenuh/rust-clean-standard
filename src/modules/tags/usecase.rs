//! One struct, built once at startup. Small enough to stay one file; see `notes/usecase/`
//! for one file per use case.

use std::sync::Arc;

use crate::modules::tags::domain::{Color, Tag, TagsError};
use crate::modules::tags::repositories::TagsStore;
use crate::modules::tags::services;
use crate::shared::clock::Clock;

#[derive(Clone)]
pub struct TagsUseCase {
    store: TagsStore,
    clock: Arc<dyn Clock>,
}

impl TagsUseCase {
    pub fn new(store: TagsStore, clock: Arc<dyn Clock>) -> Self {
        Self { store, clock }
    }

    pub async fn create(&self, name: &str, color: Option<Color>) -> Result<Tag, TagsError> {
        let tag = services::new_tag(name, color, self.clock.now())?;
        self.store.create(&tag).await?;
        Ok(tag)
    }

    pub async fn list(&self) -> Result<Vec<Tag>, TagsError> {
        self.store.list().await
    }
}
