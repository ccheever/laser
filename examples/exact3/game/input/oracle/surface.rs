//! Compare the adapter API and stock API in an ordinary debug build.
use exact_game_core::{Player, Tick};
use exact_game_input::*;
#[test]
fn values() {
    assert_eq!(AXIS_STEP.to_bits(), (1.0f32 / 256.0).to_bits());
    assert_eq!(POINTER_MOTION, "PointerMotion");
    assert_eq!(Composite::wasd(), ["KeyW", "KeyS", "KeyA", "KeyD"]);
    let d = AxisConfig::default();
    assert_eq!(
        (d.dead_zone.to_bits(), d.scale.to_bits()),
        (0, 1.0f32.to_bits())
    );
    for (dev, kind) in [
        (Device::keyboard("π"), DeviceKind::Keyboard),
        (Device::gamepad("π"), DeviceKind::Gamepad),
        (Device::pointer("π"), DeviceKind::Pointer),
    ] {
        assert_eq!(dev.name, "π");
        assert_eq!(dev.kind, kind);
    }
    for (c, name, k) in [
        (Control::Key("Fo".into()), "Fo", DeviceKind::Keyboard),
        (Control::Wheel(Wheel::Up), "WheelUp", DeviceKind::Pointer),
        (
            Control::GamepadButton(GamepadButton::R2),
            "GamepadR2",
            DeviceKind::Gamepad,
        ),
        (
            Control::PointerButton(PointerButton::ALL[0]),
            PointerButton::ALL[0].as_str(),
            DeviceKind::Pointer,
        ),
    ] {
        assert_eq!((c.as_str(), c.kind()), (name, k));
    }
}
#[test]
fn overflow() {
    let mut h = Hub::new(Bindings::parse("p0 axis look PointerMotion").unwrap());
    let id = ConnectionId(1);
    h.join(id, Device::pointer("p"), Some(Player(0)), Tick(0))
        .unwrap();
    let mut ev = h.raw(id, RawEvent::Motion([1, 1]), Tick(1));
    let saved = ev.clone();
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.raw_into(id, RawEvent::Motion([64, 64]), Tick(u64::MAX), &mut ev);
    }))
    .unwrap_err();
    let msg = panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied());
    assert_eq!(msg, Some("attempt to add with overflow"));
    assert_eq!(ev, saved);
    let stale = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.raw_into(id, RawEvent::Motion([64, 64]), Tick(u64::MAX - 1), &mut ev);
    }))
    .unwrap_err();
    let why = stale.downcast_ref::<String>().unwrap();
    assert!(why.contains("18446744073709551614 precedes 18446744073709551615"));
    assert_eq!(ev, saved);
}
