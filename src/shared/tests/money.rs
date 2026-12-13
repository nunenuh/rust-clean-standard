use rust_decimal::Decimal;

use crate::shared::money::Money;

fn m(s: &str) -> Money {
    Money::new(s.parse::<Decimal>().unwrap()).unwrap()
}

#[test]
fn never_negative_and_rounds_half_up() {
    assert!(Money::new(Decimal::NEGATIVE_ONE).is_none());
    assert_eq!(m("1.005").round_cents(), m("1.01"));
    assert_eq!(m("1").saturating_sub(m("2")), Money::ZERO);
    assert_eq!(serde_json::to_string(&m("12.50")).unwrap(), r#""12.50""#);
}
