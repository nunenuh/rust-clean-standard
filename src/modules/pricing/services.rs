//! Pure rules: subtotal → discount → tax on the discounted amount → total, cents rounded.

use rust_decimal::Decimal;

use crate::modules::pricing::domain::{DiscountCode, Line, PricingRejection, Quote};
use crate::shared::money::Money;

pub const MAX_LINES: usize = 100;

pub fn quote(
    lines: &[Line],
    code: Option<DiscountCode>,
    tax_rate: Decimal,
) -> Result<Quote, PricingRejection> {
    if lines.is_empty() {
        return Err(PricingRejection::NoLines);
    }
    if lines.len() > MAX_LINES {
        return Err(PricingRejection::TooManyLines);
    }
    if lines.iter().any(|l| l.quantity == 0) {
        return Err(PricingRejection::QuantityZero);
    }
    let subtotal = lines
        .iter()
        .fold(Money::ZERO, |sum, l| sum + l.unit_price * l.quantity);
    let items: u32 = lines.iter().map(|l| l.quantity).sum();
    let rate = match code {
        Some(DiscountCode::Welcome10) => Decimal::new(10, 2),
        Some(DiscountCode::Bulk5) if items >= 10 => Decimal::new(5, 2),
        Some(DiscountCode::Bulk5) | None => Decimal::ZERO,
    };
    let discount = subtotal.times_rate(rate).round_cents();
    let taxable = subtotal.saturating_sub(discount);
    let tax = taxable.times_rate(tax_rate).round_cents();
    Ok(Quote {
        subtotal: subtotal.round_cents(),
        discount,
        tax,
        total: (taxable + tax).round_cents(),
    })
}
