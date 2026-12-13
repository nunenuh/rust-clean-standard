//! Everything the module can fail with. `NoteRejection` is the caller's fault and has a
//! stable code; `Infra` keeps the cause for the log (ADR-0014).

use crate::shared::error::InfraError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NoteRejection {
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

impl NoteRejection {
    pub fn code(self) -> &'static str {
        match self {
            NoteRejection::TitleEmpty => "title_empty",
            NoteRejection::TitleTooLong => "title_too_long",
            NoteRejection::BodyTooLong => "body_too_long",
            NoteRejection::TagInvalid => "tag_invalid",
            NoteRejection::TooManyTags => "too_many_tags",
            NoteRejection::UnknownTags => "unknown_tags",
            NoteRejection::LimitZero => "limit_zero",
            NoteRejection::CursorInvalid => "cursor_invalid",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum NotesError {
    #[error(transparent)]
    Rejected(#[from] NoteRejection),
    #[error("note not found")]
    NotFound,
    #[error(transparent)]
    Infra(#[from] InfraError),
}
