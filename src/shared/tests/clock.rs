use chrono::{TimeZone, Utc};

use crate::shared::clock::{Clock, FixedClock};

#[test]
fn fixed_clock_never_moves() {
    let t = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
    let clock = FixedClock(t);
    assert_eq!(clock.now(), t);
    assert_eq!(clock.now(), t);
}
