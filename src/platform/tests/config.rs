use std::collections::HashMap;
use std::time::Duration;

use crate::platform::config::{ApiSettings, DbSettings, Mode, SettingError, UnknownMode};

fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |k| map.get(k).cloned()
}

#[test]
fn mode_defaults_to_api() {
    assert_eq!(Mode::parse(None), Ok(Mode::Api));
    assert_eq!(Mode::parse(Some(" ")), Ok(Mode::Api));
    assert_eq!(Mode::parse(Some("migrate")), Ok(Mode::Migrate));
    assert_eq!(Mode::parse(Some("x")), Err(UnknownMode("x".into())));
}

#[test]
fn db_settings_need_a_url_and_default_the_pool() {
    assert_eq!(
        DbSettings::from_lookup(lookup(&[])).unwrap_err(),
        SettingError::Missing("DATABASE_URL")
    );
    let s = DbSettings::from_lookup(lookup(&[("DATABASE_URL", "pg://x")])).unwrap();
    assert_eq!(s.max_connections, 10);
    assert_eq!(s.connect_timeout, Duration::from_secs(5));
}

#[test]
fn migrate_mode_does_not_need_api_settings() {
    // DbSettings ignores PORT entirely, so a bad PORT cannot stop a migration.
    assert!(
        DbSettings::from_lookup(lookup(&[("DATABASE_URL", "pg://x"), ("PORT", "abc")])).is_ok()
    );
}

#[test]
fn api_settings_default_and_validate() {
    let s = ApiSettings::from_lookup(lookup(&[("API_TOKENS", "a:b")])).unwrap();
    assert_eq!(s.port, 8080);
    assert_eq!(s.body_limit_bytes, 1_048_576);
    assert_eq!(
        ApiSettings::from_lookup(lookup(&[("API_TOKENS", "a:b"), ("PORT", "abc")])).unwrap_err(),
        SettingError::Invalid("PORT")
    );
    assert_eq!(
        ApiSettings::from_lookup(lookup(&[])).unwrap_err(),
        SettingError::Missing("API_TOKENS")
    );
}

#[test]
fn debug_hides_secrets() {
    let db =
        DbSettings::from_lookup(lookup(&[("DATABASE_URL", "postgres://u:secret@h/db")])).unwrap();
    let api = ApiSettings::from_lookup(lookup(&[("API_TOKENS", "me:secret")])).unwrap();
    assert!(!format!("{db:?}{api:?}").contains("secret"));
}
