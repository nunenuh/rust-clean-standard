//! Pure rules: a tag name is lower-case letters, digits and `-`, 1 to 32 long.

use chrono::{DateTime, Utc};

use crate::modules::tags::domain::{Color, Tag, TagsError};

pub const MAX_NAME: usize = 32;

/// Normalises the name (trim, lower-case) and checks it.
pub fn new_tag(name: &str, color: Option<Color>, now: DateTime<Utc>) -> Result<Tag, TagsError> {
    let name = name.trim().to_lowercase();
    if name.is_empty() || name.len() > MAX_NAME {
        return Err(TagsError::Invalid(format!(
            "name must be 1 to {MAX_NAME} characters"
        )));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(TagsError::Invalid(
            "name may only hold a-z, 0-9 and -".into(),
        ));
    }
    Ok(Tag {
        name,
        color: color.unwrap_or_default(),
        created_at: now,
    })
}
