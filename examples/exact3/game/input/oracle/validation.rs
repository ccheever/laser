//! Differential inputs from the independent audit. Run after the original suites.
use exact_game_core::{Player, Pointer, PointerPhase, Tick};
use exact_game_input::*;
const ID: ConnectionId = ConnectionId(1);
const P: Player = Player(0);
fn joined(b: Bindings, device: Device, fault: Option<HubFault>) -> Hub {
    let mut h = Hub::new(b);
    if let Some(seed) = fault {
        h.inject_fault(seed);
    }
    h.join(ID, device, Some(P), Tick(1)).unwrap();
    h
}
fn press(key: &str) -> RawEvent {
    RawEvent::Key {
        code: key.into(),
        down: true,
    }
}
fn axis(axis: GamepadAxis) -> RawEvent {
    RawEvent::GamepadAxis { axis, value: 1.0 }
}
fn ambiguous(s: &str) -> Bindings {
    Bindings::parse_seeded(s, BindingsFault::AcceptAmbiguous).unwrap()
}
#[test]
fn duplicate_keys() {
    let b = ambiguous("p0 action a KeyA\np0 action b KeyA\np0 action c KeyA");
    let mut h = joined(b, Device::keyboard("k"), None);
    h.raw(ID, press("KeyA"), Tick(2));
    h.holding(Tick(3));
    h.let_go(P, "a");
    h.down(ID, &Control::Key("KeyA".into()));
}
#[test]
fn duplicate_trigger() {
    for s in [
        "p0 action a GamepadR2\np0 axis t GamepadTriggers",
        "p0 action z GamepadR2\np0 axis t GamepadTriggers",
    ] {
        let mut h = joined(ambiguous(s), Device::gamepad("g"), None);
        h.raw(
            ID,
            RawEvent::GamepadButton {
                button: GamepadButton::R2,
                down: true,
            },
            Tick(2),
        );
        h.raw(ID, axis(GamepadAxis::RightTrigger), Tick(3));
        h.holding(Tick(4));
    }
}
#[test]
fn unlisted() {
    let mut h = joined(
        Bindings::parse("p0 action jump Space").unwrap(),
        Device::keyboard("k"),
        Some(HubFault::RebindAll),
    );
    h.raw(ID, press("Fo"), Tick(2));
    h.rebind(Bindings::parse("p0 action jump Enter").unwrap(), Tick(3))
        .unwrap();
    h.down(ID, &Control::Key("Fo".into()));
}
#[test]
fn held_kind() {
    let key = "p0 action fire KeyF";
    let pad = "p0 axis fire GamepadLeftX";
    for (first, second, device, event) in [
        (pad, key, Device::gamepad("g"), axis(GamepadAxis::LeftX)),
        (key, pad, Device::keyboard("k"), press("KeyF")),
    ] {
        let mut h = joined(
            Bindings::parse(first).unwrap(),
            device,
            Some(HubFault::RebindKeepsKind),
        );
        h.raw(ID, event, Tick(2));
        h.rebind(Bindings::parse(second).unwrap(), Tick(3)).unwrap();
        h.holding(Tick(4));
        h.join(ConnectionId(2), Device::keyboard("k2"), Some(P), Tick(5))
            .unwrap();
        h.raw(ConnectionId(2), press("KeyF"), Tick(6));
        h.holding(Tick(7));
        h.rebind(Bindings::new(), Tick(8)).unwrap();
        h.holding(Tick(9));
    }
}
#[test]
fn overflow() {
    for (s, event) in [
        ("p0 axis look PointerMotion", RawEvent::Motion([64, 64])),
        ("p0 axis look WheelTravel", RawEvent::WheelTravel([1., 1.])),
    ] {
        let mut h = joined(Bindings::parse(s).unwrap(), Device::pointer("m"), None);
        h.raw(ID, event.clone(), Tick(u64::MAX - 1));
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            h.raw(ID, event, Tick(u64::MAX))
        }));
        assert!(panic.is_err());
    }
    let mut h = joined(
        Bindings::parse("p0 axis look PointerMotion dead_zone=0.5").unwrap(),
        Device::pointer("m"),
        None,
    );
    h.raw(ID, RawEvent::Motion([1, 0]), Tick(u64::MAX));
    h.raw(ID, RawEvent::WheelTravel([1., 0.]), Tick(u64::MAX));
}
#[test]
fn edges() {
    for n in [127, 128, 129] {
        let _ = Bindings::new().bind_action(P, "bad", &"x".repeat(n));
    }
    for c in [
        '\r', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{200a}', '\u{2028}', '\u{2029}',
        '\u{202f}', '\u{205f}', '\u{3000}',
    ] {
        Bindings::parse(&format!("p0{c}action jump Space\r\n")).unwrap();
    }
    ambiguous("p0 axis fire GamepadLeftX scale=2\np0 axis fire GamepadLeftX scale=3");
    let mut b = Bindings::new();
    b.bind_axis(
        P,
        "x",
        "GamepadLeftX",
        AxisConfig {
            dead_zone: -0.,
            scale: 1.,
        },
    )
    .unwrap();
    b.to_text();
}
#[test]
fn prompt_tie() {
    let h = joined(
        Bindings::parse("p0 action a Space\np0 action a KeyA").unwrap(),
        Device::keyboard("k"),
        None,
    );
    h.prompt(P, "a");
}
#[test]
fn right_trigger() {
    let mut h = joined(
        Bindings::parse("p0 axis t GamepadTriggers").unwrap(),
        Device::gamepad("g"),
        None,
    );
    h.raw(ID, axis(GamepadAxis::RightTrigger), Tick(2));
    h.rebind(Bindings::new(), Tick(3)).unwrap();
    h.observe(ID, 0);
}
#[test]
fn orphan_move() {
    let mut h = joined(Bindings::new(), Device::pointer("m"), None);
    h.raw(
        ID,
        RawEvent::Pointer(Pointer {
            view: 4,
            phase: PointerPhase::Move,
            position: [2, 3],
            view_size: [10, 10],
            ray: None,
        }),
        Tick(2),
    );
    h.observe(ID, 4);
}
