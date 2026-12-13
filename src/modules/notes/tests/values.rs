use crate::modules::notes::domain::values::Visibility;

#[test]
fn round_trips_and_rejects_unknown() {
    for v in [Visibility::Private, Visibility::Team] {
        assert_eq!(Visibility::parse(v.as_str()), Some(v));
    }
    assert_eq!(Visibility::parse("public"), None);
    assert!(serde_json::from_str::<Visibility>(r#""public""#).is_err());
}
