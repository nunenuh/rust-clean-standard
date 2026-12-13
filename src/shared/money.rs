//! Money: a non-negative decimal, never a float. JSON is a decimal string ("12.50").

use std::fmt;
use std::ops::{Add, Mul, Sub};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Money(Decimal);

impl Money {
    pub const ZERO: Money = Money(Decimal::ZERO);

    /// `None` if negative.
    pub fn new(amount: Decimal) -> Option<Self> {
        (amount >= Decimal::ZERO).then_some(Self(amount))
    }

    pub fn amount(self) -> Decimal {
        self.0
    }

    /// Rounded half-up to cents.
    pub fn round_cents(self) -> Self {
        Self(
            self.0
                .round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointAwayFromZero),
        )
    }

    /// `self × rate` (rate such as 0.10 for 10 %).
    pub fn times_rate(self, rate: Decimal) -> Self {
        Self(self.0 * rate)
    }

    /// Never below zero.
    pub fn saturating_sub(self, other: Money) -> Self {
        Self((self.0 - other.0).max(Decimal::ZERO))
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, rhs: Money) -> Money {
        Money(self.0 + rhs.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;
    fn mul(self, rhs: u32) -> Money {
        Money(self.0 * Decimal::from(rhs))
    }
}

impl Sub for Money {
    type Output = Money;
    /// Prefer `saturating_sub`; this one may go negative only through misuse in tests.
    fn sub(self, rhs: Money) -> Money {
        self.saturating_sub(rhs)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
