use rust_decimal::Decimal;

use crate::modules::pricing::domain::{DiscountCode, Line, PricingRejection};
use crate::modules::pricing::services::{self, MAX_LINES};
use crate::shared::money::Money;

fn money(s: &str) -> Money {
    Money::new(s.parse().unwrap()).unwrap()
}

fn line(price: &str, quantity: u32) -> Line {
    Line {
        unit_price: money(price),
        quantity,
    }
}

fn tax() -> Decimal {
    "0.10".parse().unwrap()
}

#[test]
fn discount_then_tax_rounded_to_cents() {
    let q = services::quote(
        &[line("19.99", 2), line("5.00", 1)],
        Some(DiscountCode::Welcome10),
        tax(),
    )
    .unwrap();
    assert_eq!(q.subtotal, money("44.98"));
    assert_eq!(q.discount, money("4.50"));
    assert_eq!(q.tax, money("4.05"));
    assert_eq!(q.total, money("44.53"));
}

#[test]
fn bulk_needs_ten_items() {
    let nine = services::quote(&[line("1.00", 9)], Some(DiscountCode::Bulk5), tax()).unwrap();
    let ten = services::quote(&[line("1.00", 10)], Some(DiscountCode::Bulk5), tax()).unwrap();
    assert_eq!(nine.discount, Money::ZERO);
    assert_eq!(ten.discount, money("0.50"));
}

#[test]
fn refusals() {
    assert_eq!(
        services::quote(&[], None, tax()).unwrap_err(),
        PricingRejection::NoLines
    );
    assert_eq!(
        services::quote(&[line("1", 0)], None, tax()).unwrap_err(),
        PricingRejection::QuantityZero
    );
    let many = vec![line("1", 1); MAX_LINES + 1];
    assert_eq!(
        services::quote(&many, None, tax()).unwrap_err(),
        PricingRejection::TooManyLines
    );
}
