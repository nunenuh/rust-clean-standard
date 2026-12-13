//! Infrastructure failures (database, outside service). The cause is kept as the error
//! source so logs show the whole chain; callers only ever see `internal error` (ADR-0014).

use std::error::Error;

#[derive(Debug, thiserror::Error)]
#[error("infrastructure failure")]
pub struct InfraError(#[source] Box<dyn Error + Send + Sync>);

impl InfraError {
    pub fn new(cause: impl Error + Send + Sync + 'static) -> Self {
        Self(Box::new(cause))
    }

    /// For a failure that has no error type of its own (e.g. a corrupt stored value).
    pub fn msg(message: impl Into<String>) -> Self {
        Self(message.into().into())
    }
}
