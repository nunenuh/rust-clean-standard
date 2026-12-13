//! One struct, one file.

use std::sync::Arc;

use crate::modules::counters::domain::{Counter, CounterName, CountersError};
use crate::modules::counters::repositories::CountersStore;
use crate::modules::counters::services;
use crate::shared::clock::Clock;

#[derive(Clone)]
pub struct CountersUseCase {
    store: CountersStore,
    clock: Arc<dyn Clock>,
}

impl CountersUseCase {
    pub fn new(store: CountersStore, clock: Arc<dyn Clock>) -> Self {
        Self { store, clock }
    }

    pub async fn increment(&self, name: &str, by: i64) -> Result<Counter, CountersError> {
        let name = CounterName::parse(name)?;
        let now = self.clock.now();
        self.store
            .update(&name, now, |counter| {
                Ok(services::increment(counter, by, now)?)
            })
            .await
    }

    pub async fn get(&self, name: &str) -> Result<Counter, CountersError> {
        let name = CounterName::parse(name)?;
        self.store.get(&name).await?.ok_or(CountersError::NotFound)
    }
}
