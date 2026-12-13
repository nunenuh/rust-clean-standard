//! Entities, value objects and errors. Pure.

use chrono::{DateTime, Utc};

use crate::shared::error::InfraError;

/// Lower-case letters, digits, `-` and `_`, 1 to 64 long.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterName(String);

impl CounterName {
    pub fn parse(raw: &str) -> Result<Self, CounterRejection> {
        let ok = (1..=64).contains(&raw.len())
            && raw
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
        if ok {
            Ok(Self(raw.to_string()))
        } else {
            Err(CounterRejection::NameInvalid)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counter {
    pub name: CounterName,
    pub value: i64,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CounterRejection {
    #[error("name must be 1 to 64 of a-z, 0-9, - and _")]
    NameInvalid,
    #[error("step must be 1 to 1000")]
    StepInvalid,
    #[error("the counter would pass its maximum")]
    LimitReached,
}

impl CounterRejection {
    pub fn code(self) -> &'static str {
        match self {
            CounterRejection::NameInvalid => "name_invalid",
            CounterRejection::StepInvalid => "step_invalid",
            CounterRejection::LimitReached => "limit_reached",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CountersError {
    #[error(transparent)]
    Rejected(#[from] CounterRejection),
    #[error("counter not found")]
    NotFound,
    #[error(transparent)]
    Infra(#[from] InfraError),
}
