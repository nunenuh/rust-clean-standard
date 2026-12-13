//! Pure rules. `increment` is what the store runs under the row lock (ADR-0010).

use chrono::{DateTime, Utc};

use crate::modules::counters::domain::{Counter, CountersRejection};

pub const MAX_VALUE: i64 = 1_000_000;
pub const MAX_STEP: i64 = 1_000;

pub fn increment(
    counter: Counter,
    by: i64,
    now: DateTime<Utc>,
) -> Result<Counter, CountersRejection> {
    if !(1..=MAX_STEP).contains(&by) {
        return Err(CountersRejection::StepInvalid);
    }
    let value = counter.value + by;
    if value > MAX_VALUE {
        return Err(CountersRejection::LimitReached);
    }
    Ok(Counter {
        value,
        updated_at: now,
        ..counter
    })
}
