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
    let msg = panic.downcast_ref::<&str>().copied();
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

#[test]
fn tag_streams() {
    use exact_game_core::data::{encode, Data, DecodeError, Reader};
    macro_rules! stream {
        ($ty:ident) => {{
            for (ordinal, &v) in $ty::ALL.iter().enumerate() {
                let bytes = (ordinal as u32).to_le_bytes();
                assert_eq!(encode(&v), bytes);
                let mut r = Reader::new(&bytes);
                assert_eq!($ty::decode(&mut r), Ok(v));
                assert_eq!(r.position(), 4);
                for len in 0..4 {
                    let mut r = Reader::new(&bytes[..len]);
                    assert_eq!($ty::skip(&mut r), Err(DecodeError::End { at: len }));
                    assert_eq!(r.position(), 0);
                }
            }
            let tag = $ty::ALL.len() as u32;
            let bytes = tag.to_le_bytes();
            let mut r = Reader::new(&bytes);
            assert!(matches!($ty::decode(&mut r),Err(DecodeError::UnknownVariant{tag: t,..}) if t==tag));
            assert_eq!(r.position(), 4);
        }};
    }
    stream!(Wheel);
    stream!(GamepadButton);
    stream!(GamepadAxis);
    stream!(AxisSource);
    stream!(PointerButton);
}

#[test]
fn queries_and_holds() {
    use exact_game_core::{Pointer, PointerPhase};
    assert_eq!(Control::parse("WheelUp"), Ok(Control::Wheel(Wheel::Up)));
    let ambiguous = Bindings::parse_seeded(
        "p0 action a KeyA\np0 action b KeyA",
        BindingsFault::AcceptAmbiguous,
    )
    .unwrap();
    assert!(ambiguous.validate().is_err());
    let p = Player(2);
    let b = Bindings::parse("p2 axis mv GamepadLeftStick").unwrap();
    assert_eq!(
        Bindings::parse("p2 axis rel PointerMotion")
            .unwrap()
            .axis_config(p, "rel", &["PointerMotion"]),
        Some(AxisConfig::default())
    );
    let mut rows = 0;
    b.each(|player, name, keys, cfg| {
        assert_eq!(
            (player, name, keys, cfg),
            (
                p,
                "mv",
                &["GamepadLeftStick"][..],
                Some(AxisConfig::default())
            )
        );
        rows += 1;
    });
    assert_eq!(rows, 1);
    let mut h = Hub::new(b);
    let pad = ConnectionId(5);
    let mouse = ConnectionId(7);
    h.join(pad, Device::gamepad("g"), Some(p), Tick(0)).unwrap();
    assert_eq!(h.player_of(pad), Some(p));
    let axis = GamepadAxis::LeftX;
    h.raw(pad, RawEvent::GamepadAxis { axis, value: 0.5 }, Tick(1));
    assert_eq!(h.axis(pad, axis), 0.5);
    assert!(!h.holding(Tick(1)).is_empty());
    h.join(mouse, Device::pointer("m"), Some(p), Tick(2))
        .unwrap();
    h.raw(
        mouse,
        RawEvent::Pointer(Pointer {
            view: 7,
            phase: PointerPhase::Down,
            position: [1, 2],
            view_size: [11, 11],
            ray: None,
        }),
        Tick(3),
    );
    assert!(h.has_contact(mouse, 7));
    h.let_go_contact(p, 7);
    assert!(!h.has_contact(mouse, 7));
}
