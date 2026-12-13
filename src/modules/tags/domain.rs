//! Entities, value objects and the module error. Pure: imports only `shared`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A stored tag. The name is its identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    pub color: Color,
    pub created_at: DateTime<Utc>,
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

#[derive(Debug, thiserror::Error)]
pub enum TagsError {
    /// 400
    #[error("invalid request: {0}")]
    Invalid(String),
    /// 409: a tag with this name exists.
    #[error("tag already exists")]
    Exists,
    /// 500
    #[error("storage: {0}")]
    Storage(String),
}
