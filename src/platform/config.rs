//! Settings read from the environment, never baked into the image.

use std::fmt;

/// Which process this binary runs as (`APP_MODE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Serves HTTP. Never migrates.
    Api,
    /// Applies pending migrations, then exits (ADR-0007).
    Migrate,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("APP_MODE must be one of api, migrate (got {0:?})")]
pub struct UnknownMode(pub String);

impl Mode {
    /// Missing or empty means `api`.
    pub fn parse(value: Option<&str>) -> Result<Self, UnknownMode> {
        match value.map(str::trim) {
            None | Some("" | "api") => Ok(Mode::Api),
            Some("migrate") => Ok(Mode::Migrate),
            Some(other) => Err(UnknownMode(other.to_string())),
        }
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SettingError {
    #[error("{0} is required")]
    Missing(&'static str),
    #[error("{0} is not valid")]
    Invalid(&'static str),
}

/// `Debug` hides the database URL because it holds the password.
pub struct Settings {
    pub database_url: String,
    pub port: u16,
}

impl fmt::Debug for Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Settings")
            .field("database_url", &"<redacted>")
            .field("port", &self.port)
            .finish()
    }
}

impl Settings {
    pub fn from_env() -> Result<Self, SettingError> {
        Self::from_values(
            std::env::var("DATABASE_URL").ok().as_deref(),
            std::env::var("PORT").ok().as_deref(),
        )
    }

    /// Pure, so tests don't touch the process environment.
    pub fn from_values(
        database_url: Option<&str>,
        port: Option<&str>,
    ) -> Result<Self, SettingError> {
        let database_url = match database_url.map(str::trim) {
            Some(v) if !v.is_empty() => v.to_string(),
            _ => return Err(SettingError::Missing("DATABASE_URL")),
        };
        let port = match port.map(str::trim) {
            None | Some("") => 8080,
            Some(p) => p.parse().map_err(|_| SettingError::Invalid("PORT"))?,
        };
        Ok(Self { database_url, port })
    }
}

/// Build version baked in at image build time (`APP_VERSION`), `dev` locally.
pub fn app_version() -> String {
    std::env::var("APP_VERSION").unwrap_or_else(|_| "dev".to_string())
}
