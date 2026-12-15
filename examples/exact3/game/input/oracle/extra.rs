use exact_game_core::{Player, Pointer, PointerPhase, Ray, Tick};
use exact_game_input::*;

#[test]
fn private_inputs_and_fragments() {
    validation();
    for e in [
        AxisConfig::new(1., 1.).unwrap_err(),
        AxisConfig::new(f32::NAN, 1.).unwrap_err(),
        AxisConfig::new(0., 0.).unwrap_err(),
        Bindings::parse("p0 action jump Space\np0 action fire Space").unwrap_err(),
        Bindings::parse("p0 composite move KeyW KeyW KeyA KeyD").unwrap_err(),
        Bindings::new()
            .bind_action(Player(0), "bad name", "Space")
            .unwrap_err(),
        Bindings::parse("p0 action").unwrap_err(),
    ] {
        capture_error(HubError::Bindings(e))
    }
    for e in [
        HubError::DuplicateConnection(ConnectionId(7)),
        HubError::UnknownConnection(ConnectionId(8)),
        HubError::OutOfOrder(Tick(9), Tick(10)),
    ] {
        capture_error(e)
    }
}

#[test]
fn syntax_boundaries() {
    for s in [
        "p255\u{2003}action hit Space # tail\r\np+1 axis x WheelTravel scale=1e-40",
        "p0 action k GamepadL2\np0 axis zoom GamepadTriggers",
        "p0 action x KeyA\np0 axis x PointerMotion",
        "p256 action x KeyA",
        "p1 axis t WheelTravel gain=x",
        "p1 composite a KeyW KeyS",
        "p1 action a Space extra",
        "p1 axis a PointerMotion scale=nan",
        "p1 axis a PointerMotion dead_zone=-0",
        "p1 axis a WheelTravel gain=2",
        "p0 axis x GamepadLeftX scale",
        "p0 axis x GamepadLeftY scale=-1024",
        "p0 action ø KeyE",
        "p0 axis a GamepadLeftX scale=0.000000000000000000000000000000000000000000001",
    ] {
        let _ = Bindings::parse(s);
    }
    let mut b = Bindings::new();
    b.bind_action(Player(0), "z", "KeyW").unwrap();
    assert!(b.bind_action(Player(0), "a", "KeyW").is_err());
    b.bind_action(Player(0), "a", "KeyX").unwrap();
    b.to_text();
}
#[test]
fn random_traces() {
    let mut x = 0xa5d934b1u32;
    for _ in 0..8 {
        let mut h=Hub::new(Bindings::parse("p0 axis move GamepadLeftStick dead_zone=0.07\np0 axis move GamepadRightStick scale=-0.5\np0 axis t GamepadTriggers\np0 axis move WheelTravel\np0 action go WheelUp\np0 action go GamepadSouth\np0 action go WheelRight\np0 axis look PointerMotion").unwrap());
        let pad = ConnectionId(u64::MAX);
        let mouse = ConnectionId(2);
        h.join(pad, Device::gamepad("p"), Some(Player(0)), Tick(0))
            .unwrap();
        h.join(mouse, Device::pointer("π"), Some(Player(0)), Tick(0))
            .unwrap();
        h.witness(mouse);
        for i in 1..65 {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            let value = if i % 5 == 0 {
                f32::from_bits(x)
            } else {
                (x as i32) as f32 / 2147483648.
            };
            let (id, e) = match x % 12 {
                6 => (
                    pad,
                    RawEvent::GamepadButton {
                        button: GamepadButton::South,
                        down: x & 16 != 0,
                    },
                ),
                7 => (mouse, RawEvent::WheelTravel([value, -value])),
                8 => (mouse, RawEvent::Wheel([x as i32, -1])),
                9 => (mouse, RawEvent::Motion([i32::MIN, x as i32])),
                10 => (ConnectionId(3), RawEvent::Wheel([0, 1])),
                _ => (
                    pad,
                    RawEvent::GamepadAxis {
                        axis: GamepadAxis::ALL[(x % 6) as usize],
                        value,
                    },
                ),
            };
            h.raw(id, e, Tick(i));
            if i % 8 == 0 {
                h.holding(Tick(i));
                h.observe(pad, 0);
            }
        }
        h.lost(pad, Tick(66));
        h.holding(Tick(66));
    }
}
trait Observe {
    fn witness(&mut self, id: ConnectionId);
}
impl Observe for Hub {
    fn witness(&mut self, id: ConnectionId) {
        for v in [9, 3] {
            self.raw(
                id,
                RawEvent::Pointer(Pointer {
                    view: v,
                    phase: PointerPhase::Down,
                    position: [-1, 5],
                    view_size: [640, 480],
                    ray: Some(Ray {
                        origin: [1, 2, 3],
                        direction: [-4, 5, 6],
                    }),
                }),
                Tick(0),
            );
        }
        self.holding(Tick(0));
        self.observe(id, 3);
        self.let_go_contact(Player(0), 3);
        self.observe(id, 3);
    }
}
