#[test]
fn ah_seed_registration_defaults() {
    let mut s = HybridGestureSession::new(1.0);
    assert_ne!(s.register_height_handle(42), 0);
    for (prop, x) in [
        (Property::Translate, 0.0),
        (Property::Scale, 1.0),
        (Property::Rotate, 0.0),
        (Property::Opacity, 1.0),
    ] {
        assert_eq!(s.engine.value(42, prop), Some(Value::new(x, 0.0)));
    }
}
