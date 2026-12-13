use uuid::Uuid;

use crate::shared::ids::{Ids, SequentialIds};

#[test]
fn sequential_ids_count_from_one() {
    let ids = SequentialIds::default();
    assert_eq!(ids.new_uuid(), Uuid::from_u128(1));
    assert_eq!(ids.new_uuid(), Uuid::from_u128(2));
}
