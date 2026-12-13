//! Port to the tags module (ADR-0011). Notes never imports `modules::tags`: it states what
//! it needs here, in plain data, and `router.rs` adapts the tags use case to it.

use async_trait::async_trait;

use crate::shared::error::InfraError;

#[async_trait]
pub trait TagDirectory: Send + Sync + 'static {
    /// The names among `names` that are not known tags.
    async fn missing(&self, names: &[String]) -> Result<Vec<String>, InfraError>;
}
