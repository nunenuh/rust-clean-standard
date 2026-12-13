use crate::platform::config::{Mode, SettingError, Settings, UnknownMode};

#[test]
fn mode_defaults_to_api() {
    assert_eq!(Mode::parse(None), Ok(Mode::Api));
    assert_eq!(Mode::parse(Some(" ")), Ok(Mode::Api));
    assert_eq!(Mode::parse(Some("migrate")), Ok(Mode::Migrate));
    assert_eq!(Mode::parse(Some("x")), Err(UnknownMode("x".into())));
}

#[test]
fn settings_need_a_database_url() {
    assert_eq!(
        Settings::from_values(None, None).unwrap_err(),
        SettingError::Missing("DATABASE_URL")
    );
}

#[test]
fn port_defaults_and_validates() {
    assert_eq!(
        Settings::from_values(Some("pg://x"), None).unwrap().port,
        8080
    );
    assert_eq!(
        Settings::from_values(Some("pg://x"), Some("9000"))
            .unwrap()
            .port,
        9000
    );
    assert_eq!(
        Settings::from_values(Some("pg://x"), Some("abc")).unwrap_err(),
        SettingError::Invalid("PORT")
    );
}

#[test]
fn debug_hides_the_database_url() {
    let s = Settings::from_values(Some("postgres://u:secret@h/db"), None).unwrap();
    assert!(!format!("{s:?}").contains("secret"));
}
