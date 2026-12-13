//! One struct, built once at startup. Small enough to stay one file; see `notes/usecase/`
//! for one file per use case.

use std::sync::Arc;

use crate::modules::tags::domain::{Color, Tag, TagName, TagsError};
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

    pub async fn list(&self, limit: Option<u64>) -> Result<Vec<Tag>, TagsError> {
        let limit = services::page_size(limit)?;
        self.store.list(limit).await
    }

    /// For other modules, through wiring: which of these names are not tags. Plain strings
    /// in and out, so no tags type leaves this module. A name that is not even valid is
    /// reported missing.
    pub async fn missing(&self, names: &[String]) -> Result<Vec<String>, TagsError> {
        let valid: Vec<TagName> = names
            .iter()
            .filter_map(|n| TagName::parse(n).ok())
            .collect();
        let existing = self.store.existing(&valid).await?;
        Ok(names
            .iter()
            .filter(|n| TagName::parse(n).map_or(true, |name| !existing.contains(&name)))
            .cloned()
            .collect())
    }
}
