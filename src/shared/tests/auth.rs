use crate::shared::http::auth::{ApiTokens, BadTokens};

#[test]
fn parses_pairs_and_rejects_weak_or_empty() {
    assert!(ApiTokens::parse("alice:0123456789abcdef, bob:fedcba9876543210").is_ok());
    assert_eq!(ApiTokens::parse("").unwrap_err(), BadTokens);
    assert_eq!(ApiTokens::parse("alice:short").unwrap_err(), BadTokens);
    assert_eq!(
        ApiTokens::parse("no-colon-here-at-all").unwrap_err(),
        BadTokens
    );
    assert!(!format!("{:?}", ApiTokens::parse("a:0123456789abcdef").unwrap()).contains("0123"));
}
