//! What "ready" depends on. Wiring (`router.rs`) implements it with a database ping;
//! tests use a fake.

use async_trait::async_trait;

use crate::shared::error::InfraError;

#[async_trait]
pub trait Probe: Send + Sync + 'static {
    async fn ready(&self) -> Result<(), InfraError>;
}
