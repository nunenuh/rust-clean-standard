use crate::modules::counters::domain::{CounterName, CountersRejection};

#[test]
fn name_is_valid_by_construction() {
    assert!(CounterName::parse("page_views-2").is_ok());
    for bad in ["", "Upper", "has space", &"a".repeat(65)] {
        assert_eq!(
            CounterName::parse(bad).unwrap_err(),
            CountersRejection::NameInvalid,
            "{bad:?}"
        );
    }
}
