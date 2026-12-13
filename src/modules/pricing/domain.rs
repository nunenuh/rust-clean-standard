//! Value objects and errors. Pure. Money comes from `shared::money`.

use serde::{Deserialize, Serialize};

use crate::shared::money::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub unit_price: Money,
    pub quantity: u32,
}

/// Closed list of discount codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiscountCode {
    /// 10 % off the subtotal.
    Welcome10,
    /// 5 % off when 10 or more items.
    Bulk5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    pub subtotal: Money,
    pub discount: Money,
    pub tax: Money,
    pub total: Money,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PricingRejection {
    #[error("at least one line is required")]
    NoLines,
    #[error("at most 100 lines")]
    TooManyLines,
    #[error("quantity must be at least 1")]
    QuantityZero,
    #[error("price must not be negative")]
    NegativePrice,
}

impl PricingRejection {
    pub fn code(self) -> &'static str {
        match self {
            PricingRejection::NoLines => "no_lines",
            PricingRejection::TooManyLines => "too_many_lines",
            PricingRejection::QuantityZero => "quantity_zero",
            PricingRejection::NegativePrice => "negative_price",
        }
    }
}

/// No `Infra` variant: this module has no infrastructure.
#[derive(Debug, thiserror::Error)]
pub enum PricingError {
    #[error(transparent)]
    Rejected(#[from] PricingRejection),
}
