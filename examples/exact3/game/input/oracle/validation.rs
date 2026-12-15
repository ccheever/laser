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
            h.raw(ID, event.clone(), Tick(u64::MAX))
        }));
        assert!(panic.is_err());
        h.binding_visits();
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            h.raw(ID, event, Tick(u64::MAX - 1))
        }))
        .is_err());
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

const MIXED: &str = "p0 action fire KeyG\np0 axis fire GamepadLeftStick scale=2";
const PAD: ConnectionId = ConnectionId(2);
fn mixed() -> Hub {
    let mut h = joined(ambiguous(MIXED), Device::keyboard("k"), None);
    h.join(PAD, Device::gamepad("g"), Some(P), Tick(1)).unwrap();
    h.raw(ID, press("KeyG"), Tick(2));
    h.raw(PAD, axis(GamepadAxis::LeftX), Tick(3));
    h
}
#[test]
fn z_mixed_holding() {
    let mut h = mixed();
    h.holding(Tick(3));
    h.rebind(Bindings::new(), Tick(4)).unwrap();
    h.holding(Tick(5));
}
#[test]
fn z_mixed_vertical() {
    let mut h = mixed();
    h.raw(
        PAD,
        RawEvent::GamepadAxis {
            axis: GamepadAxis::LeftX,
            value: 0.0,
        },
        Tick(4),
    );
    h.raw(
        ID,
        RawEvent::Key {
            code: "KeyG".into(),
            down: false,
        },
        Tick(5),
    );
    h.raw(
        PAD,
        RawEvent::GamepadAxis {
            axis: GamepadAxis::LeftY,
            value: 0.5,
        },
        Tick(6),
    );
    h.holding(Tick(7));
    h.rebind(Bindings::parse("p0 action fire KeyG").unwrap(), Tick(8))
        .unwrap();
}
#[test]
fn z_prompt_device() {
    let mut h = joined(
        Bindings::parse("p0 axis look PointerMotion\np0 axis look GamepadLeftX").unwrap(),
        Device::pointer("p"),
        None,
    );
    h.join(PAD, Device::gamepad("g"), Some(P), Tick(2)).unwrap();
    h.prompt(P, "look");
    h.raw(ID, RawEvent::Motion([64, 0]), Tick(3));
    h.prompt(P, "look");
}
#[test]
fn z_one_target() {
    let mut h = joined(
        Bindings::parse("p0 action a KeyA\np0 action b KeyB").unwrap(),
        Device::keyboard("k"),
        None,
    );
    h.raw(ID, press("KeyA"), Tick(2));
    h.raw(ID, press("KeyB"), Tick(3));
    h.let_go(P, "a");
    h.holding(Tick(4));
    h.down(ID, &Control::Key("KeyB".into()));
}
#[test]
fn z_unassigned() {
    let mut h = joined(
        Bindings::parse("p0 axis look PointerMotion").unwrap(),
        Device::pointer("p"),
        None,
    );
    h.join(PAD, Device::pointer("spare"), None, Tick(2))
        .unwrap();
    h.raw(PAD, RawEvent::Motion([64, 0]), Tick(3));
    h.prompt(P, "look");
    h.raw(ID, RawEvent::Motion([64, 0]), Tick(4));
}
#[test]
fn z_rebind_held() {
    for b in [
        Bindings::new(),
        ambiguous("p0 action a KeyB\np0 action b KeyB"),
    ] {
        let mut h = joined(b, Device::keyboard("k"), None);
        h.raw(ID, press("KeyB"), Tick(2));
        h.rebind(Bindings::parse("p0 action b KeyB").unwrap(), Tick(3))
            .unwrap();
        h.down(ID, &Control::Key("KeyB".into()));
        h.holding(Tick(4));
    }
}
#[test]
fn z_stale() {
    let mut h = joined(
        Bindings::parse("p0 axis look PointerMotion\np0 axis view WheelTravel").unwrap(),
        Device::pointer("p"),
        None,
    );
    for e in [RawEvent::Motion([64, 64]), RawEvent::WheelTravel([1., 1.])] {
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.raw(ID, e, Tick(0))))
                .is_err()
        );
    }
}

// Round 3. Preserve the audit's tick, view and connection boundaries.
#[test]
fn zz_wheel_signed_zero() {
    for (wheel, direction) in [("WheelUp", -1), ("WheelDown", 1)] {
        let button = format!("p0 action fire {wheel}");
        let stick = "p0 axis fire GamepadLeftStick";
        for text in [format!("{button}\n{stick}"), format!("{stick}\n{button}")] {
            for fault in [
                None,
                Some(HubFault::WrongStep),
                Some(HubFault::SkipQuantize),
            ] {
                let mut h = Hub::new(ambiguous(&text));
                if let Some(f) = fault {
                    h.inject_fault(f);
                }
                h.join(ID, Device::gamepad("g"), Some(P), Tick(0)).unwrap();
                h.join(PAD, Device::pointer("p"), Some(P), Tick(0)).unwrap();
                let left = |value| RawEvent::GamepadAxis {
                    axis: GamepadAxis::LeftX,
                    value,
                };
                h.raw(ID, left(-0.001), Tick(1));
                h.raw(ID, axis(GamepadAxis::LeftY), Tick(2));
                h.raw(PAD, RawEvent::Wheel([0, direction]), Tick(3));
                h.raw(ID, left(-0.0), Tick(4));
                h.raw(PAD, RawEvent::Wheel([0, direction]), Tick(5));
                h.raw(ID, left(0.0), Tick(6));
                h.raw(PAD, RawEvent::Wheel([0, direction]), Tick(7));
                h.raw(ID, left(-1.0), Tick(8));
                h.raw(PAD, RawEvent::Wheel([0, direction]), Tick(9));
                h.holding(Tick(10));
            }
        }
    }
}

#[test]
fn zz_same_dead_zone() {
    let table = |dead_zone| {
        let mut b = Bindings::new();
        b.bind_axis(
            P,
            "mv",
            "GamepadLeftStick",
            AxisConfig {
                dead_zone,
                scale: 1.0,
            },
        )
        .unwrap();
        b
    };
    for next in [0.0, 0.25] {
        let mut h = Hub::new(table(-0.0));
        h.join(ID, Device::gamepad("g"), Some(P), Tick(0)).unwrap();
        h.raw(ID, axis(GamepadAxis::LeftX), Tick(1));
        h.rebind(table(next), Tick(2)).unwrap();
        h.holding(Tick(2));
        h.binding_visits();
    }
}

#[test]
fn zz_identical_rebind() {
    let b = Bindings::parse("p0 action fire KeyG").unwrap();
    let mut h = Hub::new(b.clone());
    h.join(ID, Device::keyboard("k"), Some(P), Tick(0)).unwrap();
    h.rebind(b, Tick(1)).unwrap();
    h.binding_visits();
    h.rebind(Bindings::parse("p0 action fire KeyF").unwrap(), Tick(2))
        .unwrap();
    h.binding_visits();
}

#[test]
fn zz_contact_handoff() {
    let mut h = Hub::new(Bindings::new());
    for id in 1..=3 {
        h.join(ConnectionId(id), Device::pointer("p"), Some(P), Tick(0))
            .unwrap();
    }
    use PointerPhase::{Down, Move, Up};
    for (i, (id, phase)) in [(1, Down), (2, Down), (1, Up), (2, Move), (3, Down)]
        .into_iter()
        .enumerate()
    {
        let event = RawEvent::Pointer(Pointer {
            view: u32::MAX,
            phase,
            position: [1, 2],
            view_size: [10, 10],
            ray: None,
        });
        h.raw(ConnectionId(id), event, Tick(10 + i as u64));
    }
    h.holding(Tick(14));
}

#[test]
fn zzz_line_boundaries() {
    for s in [
        "x0 action a KeyB",
        "x0 action a KeyB\np0 action b KeyC",
        "#hi\n\np255 action a KeyB",
        "\n#hi\nbad",
    ] {
        let _ = Bindings::parse(s);
    }
}
