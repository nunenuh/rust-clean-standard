use crate::modules::tags::domain::Color;

#[test]
fn color_round_trips_and_rejects_unknown() {
    for c in [Color::Gray, Color::Red, Color::Green, Color::Blue] {
        assert_eq!(Color::parse(c.as_str()), Some(c));
    }
    assert_eq!(Color::parse("pink"), None);
    assert!(serde_json::from_str::<Color>(r#""pink""#).is_err());
}
