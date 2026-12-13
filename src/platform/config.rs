//! Settings read from the environment, never baked into the image. Each mode reads only
//! what it needs (ADR-0001): `DbSettings` for both, `ApiSettings` for `api` only.
//! Parsing is pure (`from_lookup`), so tests never touch the process environment.

use std::fmt;
use std::time::Duration;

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

/// Database settings, both modes. `Debug` hides the URL (it holds the password).
pub struct DbSettings {
    pub database_url: String,
    pub max_connections: u32,
    pub connect_timeout: Duration,
}

impl fmt::Debug for DbSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DbSettings")
            .field("database_url", &"<redacted>")
            .field("max_connections", &self.max_connections)
            .field("connect_timeout", &self.connect_timeout)
            .finish()
    }
}

impl DbSettings {
    pub fn from_env() -> Result<Self, SettingError> {
        Self::from_lookup(env)
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, SettingError> {
        Ok(Self {
            database_url: required(&get, "DATABASE_URL")?,
            max_connections: number(&get, "DB_MAX_CONNECTIONS", 10)?,
            connect_timeout: Duration::from_secs(number(&get, "DB_CONNECT_TIMEOUT_SECS", 5)?),
        })
    }
}

/// HTTP settings, `api` mode only. `Debug` hides the tokens.
pub struct ApiSettings {
    pub port: u16,
    pub request_timeout: Duration,
    pub body_limit_bytes: usize,
    /// Raw `API_TOKENS`; parsed by `shared::http::auth::ApiTokens`.
    pub api_tokens: String,
}

impl fmt::Debug for ApiSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiSettings")
            .field("port", &self.port)
            .field("request_timeout", &self.request_timeout)
            .field("body_limit_bytes", &self.body_limit_bytes)
            .field("api_tokens", &"<redacted>")
            .finish()
    }
}

impl ApiSettings {
    pub fn from_env() -> Result<Self, SettingError> {
        Self::from_lookup(env)
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, SettingError> {
        Ok(Self {
            port: number(&get, "PORT", 8080)?,
            request_timeout: Duration::from_secs(number(&get, "HTTP_REQUEST_TIMEOUT_SECS", 15)?),
            body_limit_bytes: number(&get, "HTTP_BODY_LIMIT_BYTES", 1_048_576)?,
            api_tokens: required(&get, "API_TOKENS")?,
        })
    }
}

/// Build version baked in at image build time (`APP_VERSION`), `dev` locally.
pub fn app_version() -> String {
    env("APP_VERSION").unwrap_or_else(|| "dev".to_string())
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn required(
    get: &impl Fn(&str) -> Option<String>,
    name: &'static str,
) -> Result<String, SettingError> {
    match get(name).map(|v| v.trim().to_string()) {
        Some(v) if !v.is_empty() => Ok(v),
        _ => Err(SettingError::Missing(name)),
    }
}

fn number<T: std::str::FromStr>(
    get: &impl Fn(&str) -> Option<String>,
    name: &'static str,
    default: T,
) -> Result<T, SettingError> {
    match get(name).map(|v| v.trim().to_string()) {
        None => Ok(default),
        Some(v) if v.is_empty() => Ok(default),
        Some(v) => v.parse().map_err(|_| SettingError::Invalid(name)),
    }
}
