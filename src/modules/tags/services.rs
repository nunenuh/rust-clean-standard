//! Pure rules.

use chrono::{DateTime, Utc};

use crate::modules::tags::domain::{Color, Tag, TagName, TagsRejection};

pub const DEFAULT_PAGE: u64 = 50;
pub const MAX_PAGE: u64 = 200;

pub fn new_tag(name: &str, color: Option<Color>, now: DateTime<Utc>) -> Result<Tag, TagsRejection> {
    Ok(Tag {
        name: TagName::parse(name)?,
        color: color.unwrap_or_default(),
        created_at: now,
    })
}

/// Missing → default; 0 refused; above the cap → capped.
pub fn page_size(limit: Option<u64>) -> Result<u64, TagsRejection> {
    match limit {
        None => Ok(DEFAULT_PAGE),
        Some(0) => Err(TagsRejection::LimitZero),
        Some(n) => Ok(n.min(MAX_PAGE)),
    }
}
