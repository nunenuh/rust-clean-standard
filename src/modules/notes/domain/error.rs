//! Everything the module can fail with. `NotesRejection` is the caller's fault and has a
//! stable code; `Infra` keeps the cause for the log (ADR-0014).

use crate::shared::error::InfraError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NotesRejection {
    #[error("title is empty")]
    TitleEmpty,
    #[error("title is too long")]
    TitleTooLong,
    #[error("body is too long")]
    BodyTooLong,
    #[error("a tag name is not valid")]
    TagInvalid,
    #[error("too many tags")]
    TooManyTags,
    #[error("a tag does not exist")]
    UnknownTags,
    #[error("limit must be at least 1")]
    LimitZero,
    #[error("cursor is not valid")]
    CursorInvalid,
}

impl NotesRejection {
    pub fn code(self) -> &'static str {
        match self {
            NotesRejection::TitleEmpty => "title_empty",
            NotesRejection::TitleTooLong => "title_too_long",
            NotesRejection::BodyTooLong => "body_too_long",
            NotesRejection::TagInvalid => "tag_invalid",
            NotesRejection::TooManyTags => "too_many_tags",
            NotesRejection::UnknownTags => "unknown_tags",
            NotesRejection::LimitZero => "limit_zero",
            NotesRejection::CursorInvalid => "cursor_invalid",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum NotesError {
    #[error(transparent)]
    Rejected(#[from] NotesRejection),
    #[error("note not found")]
    NotFound,
    #[error(transparent)]
    Infra(#[from] InfraError),
}
