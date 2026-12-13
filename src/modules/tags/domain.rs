//! Entities, value objects and errors. Pure: valid by construction, no I/O.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::shared::error::InfraError;

pub const MAX_NAME: usize = 32;

/// Lower-case letters, digits and `-`, 1 to 32 long. Only `TagName::parse` makes one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TagName(String);

impl TagName {
    /// Trims and lower-cases, then checks.
    pub fn parse(raw: &str) -> Result<Self, TagRejection> {
        let name = raw.trim().to_lowercase();
        if name.is_empty() || name.len() > MAX_NAME {
            return Err(TagRejection::NameLength);
        }
        if !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(TagRejection::NameCharacters);
        }
        Ok(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Closed list of colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    #[default]
    Gray,
    Red,
    Green,
    Blue,
}

impl Color {
    pub fn as_str(self) -> &'static str {
        match self {
            Color::Gray => "gray",
            Color::Red => "red",
            Color::Green => "green",
            Color::Blue => "blue",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "gray" => Some(Color::Gray),
            "red" => Some(Color::Red),
            "green" => Some(Color::Green),
            "blue" => Some(Color::Blue),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub name: TagName,
    pub color: Color,
    pub created_at: DateTime<Utc>,
}

/// Why a request was refused. Each has a stable code for clients.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TagRejection {
    #[error("name must be 1 to {MAX_NAME} characters")]
    NameLength,
    #[error("name may only hold a-z, 0-9 and -")]
    NameCharacters,
    #[error("limit must be at least 1")]
    LimitZero,
}

impl TagRejection {
    pub fn code(self) -> &'static str {
        match self {
            TagRejection::NameLength => "name_length",
            TagRejection::NameCharacters => "name_characters",
            TagRejection::LimitZero => "limit_zero",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TagsError {
    #[error(transparent)]
    Rejected(#[from] TagRejection),
    #[error("tag already exists")]
    Exists,
    #[error(transparent)]
    Infra(#[from] InfraError),
}
