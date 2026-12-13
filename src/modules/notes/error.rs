//! Everything the module can fail with. The handler maps every variant to a status (a new
//! variant that is not mapped does not compile); the text goes to the log only.

#[derive(Debug, thiserror::Error)]
pub enum NotesError {
    /// 400: the request or a value in it is not acceptable.
    #[error("invalid request: {0}")]
    Invalid(String),
    /// 404
    #[error("note not found")]
    NotFound,
    /// 500: Postgres failed.
    #[error("storage: {0}")]
    Storage(String),
}
