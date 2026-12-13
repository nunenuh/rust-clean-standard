//! Holds configuration (the tax rate), not storage.

use rust_decimal::Decimal;

use crate::modules::pricing::domain::{DiscountCode, Line, PricingError, Quote};
use crate::modules::pricing::services;

#[derive(Debug, Clone)]
pub struct PricingUseCase {
    tax_rate: Decimal,
}

impl PricingUseCase {
    /// `tax_rate` such as `0.10` for 10 %.
    pub fn new(tax_rate: Decimal) -> Self {
        Self { tax_rate }
    }

    pub fn quote(&self, lines: &[Line], code: Option<DiscountCode>) -> Result<Quote, PricingError> {
        Ok(services::quote(lines, code, self.tax_rate)?)
    }
}
