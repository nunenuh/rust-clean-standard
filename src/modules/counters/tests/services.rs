use chrono::{TimeZone, Utc};

use crate::modules::counters::domain::{Counter, CounterName, CountersRejection};
use crate::modules::counters::services::{self, MAX_VALUE};

fn counter(value: i64) -> Counter {
    Counter {
        name: CounterName::parse("c").unwrap(),
        value,
        updated_at: Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap(),
    }
}

#[test]
fn increments_and_stamps_time() {
    let now = Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap();
    let next = services::increment(counter(5), 3, now).unwrap();
    assert_eq!((next.value, next.updated_at), (8, now));
}

#[test]
fn refuses_bad_steps_and_overflow() {
    let now = Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap();
    assert_eq!(
        services::increment(counter(0), 0, now).unwrap_err(),
        CountersRejection::StepInvalid
    );
    assert_eq!(
        services::increment(counter(0), 1001, now).unwrap_err(),
        CountersRejection::StepInvalid
    );
    assert_eq!(
        services::increment(counter(MAX_VALUE), 1, now).unwrap_err(),
        CountersRejection::LimitReached
    );
}
