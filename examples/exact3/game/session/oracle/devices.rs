use exact_game_core::{Player, Pointer, PointerPhase};
use exact_game_session::{GamepadAxis, GamepadButton, Pad, PointerButton};
use std::io::Write;
type Refusal = u32;
fn pad_joined(_: u32) -> u32 {
    181
}
fn pad_absent(_: u32) -> u32 {
    182
}
fn axis_twice(_: u32, _: &str) -> u32 {
    185
}
fn axis_unheld(_: u32, _: &str) -> u32 {
    186
}
fn contacts_two() -> u32 {
    187
}
fn named_late() -> u32 {
    188
}
fn invalid_travel() -> u32 {
    194
}
include!("arithmetic.rs");

struct Host {
    held: Vec<Held>,
    events: Vec<Pad>,
}
enum DeviceEvent {
    Pad(u32, Pad),
}
impl Host {
    fn healthy(&self) -> Result<(), u32> {
        Ok(())
    }
    fn held(&self) -> &[Held] {
        &self.held
    }
    fn device(&mut self, e: DeviceEvent) -> Result<(), u32> {
        let DeviceEvent::Pad(_, event) = e;
        self.events.push(event);
        Ok(())
    }
}
pub fn record(w: &mut impl Write) {
    control_cases(w);
    wheel_cases(w);
    use GamepadAxis::*;
    for x in [0., -0., 0.5, 1., -1., f32::from_bits(0x7fc01234)] {
        for axis in [LeftX, LeftY, RightX, RightY] {
            let Pad::Axis(_, out) = Pad::standard_axis(axis, x) else {
                panic!()
            };
            writeln!(
                w,
                "axis {} {} {}",
                matches!(axis, LeftY | RightY),
                x.to_bits(),
                out.to_bits()
            )
            .unwrap();
        }
    }
    let a = Held::Pad(2, Player(1));
    let ax = |v| Held::PadAxis(2, LeftX, v);
    let contact = |view| {
        Held::Contact(Pointer {
            view,
            position: [64, 128],
            view_size: [544 * 64; 2],
            phase: PointerPhase::Down,
            ray: None,
        })
    };
    for held in [
        vec![],
        vec![a.clone(), a.clone()],
        vec![ax(0.)],
        vec![a.clone(), ax(0.5), ax(0.75)],
        vec![a.clone(), ax(f32::NAN)],
        vec![a.clone(), ax(f32::INFINITY)],
        vec![a.clone(), ax(-0.)],
        vec![a.clone(), ax(0.5), ax(0.)],
        vec![contact(2), contact(2)],
        vec![contact(2), contact(3)],
        vec![contact(2), a.clone(), ax(0.5)],
        vec![a.clone(), contact(2)],
        vec![a.clone(), Held::Bindings(7)],
        vec![
            Held::Bindings(0),
            a.clone(),
            ax(0.5),
            Held::PadAxis(2, LeftY, -0.5),
        ],
        vec![a.clone(), Held::PadAxis(3, LeftY, 1.)],
    ] {
        let code = check(&held).err().unwrap_or(0);
        let at = (1..=held.len())
            .find(|&i| check(&held[..i]).is_err())
            .unwrap_or(1)
            - 1;
        write!(w, "resume {}", (at as u64) << 32 | code as u64).unwrap();
        for h in held {
            let row = match h {
                Held::Bindings(_) => [1, 0, 0, 0],
                Held::Pad(i, _) => [2, i, 0, 0],
                Held::PadAxis(i, a, v) => [4, i, a as u32, v.to_bits()],
                Held::Contact(p) => [5, p.view, 0, 0],
                _ => unreachable!(),
            };
            for x in row {
                write!(w, " {x}").unwrap();
            }
        }
        writeln!(w).unwrap();
    }
    for joined in [false, true] {
        for (tag, event) in [
            (1, Pad::Joined(Player(0))),
            (2, Pad::Left),
            (3, Pad::Axis(LeftY, 1.)),
        ] {
            let mut host = Host {
                held: if joined { vec![a.clone()] } else { vec![] },
                events: vec![],
            };
            host.host_pad(2, event).unwrap();
            writeln!(w, "hostpad {joined} {tag} {}", host.events.len()).unwrap();
        }
    }
    let limit = 9007199254740992.;
    let half = 1. / 128.;
    let tiny = f64::from_bits(1);
    let below = f64::from_bits(0.5f64.to_bits() - 1) / 64.;
    for x in [
        0.,
        half,
        below,
        1.25 / 64.,
        1.5 / 64.,
        -half,
        -below,
        -0.6 / 64.,
        -1.5 / 64.,
        1.9,
        -1.9,
        limit,
        limit + 2.,
        -limit - 2.,
        f64::INFINITY,
        f64::NAN,
    ] {
        writeln!(
            w,
            "units {} {} {} {}",
            x.to_bits(),
            units(x, false),
            units(x, true),
            checked([x, 0.]).is_ok()
        )
        .unwrap();
    }
    for (x, y, u, v, d) in [
        (0., 0., 0., 0., 1.),
        (1., 0., 0., 0., 1.),
        (-1., 0., 0., 0., 1.),
        (half, -tiny, 0., 0., 1.),
        (-half, -tiny, 0., 0., 1.),
        (half, tiny, 0., 0., 1.),
        (1., -tiny, 0., 0., 1.),
        (-1., tiny, 0., 0., 1.),
        (1., tiny, 0., 0., 1.),
        (-1., -tiny, 0., 0., 1.),
        (12., -tiny, 0., 0., 4.),
        (-12., tiny, 0., 0., 4.),
        (limit, 0.1, 0.1, 0.2, 1.),
        (-limit, 0., -0.9, 0.3, 0.1),
        (1., 0.01, -0.3, 0.2, 0.3),
        (-3., -0.33, 1., 0.5, 0.5),
        (1., 0., -1., 1., 0.1),
        (tiny * 9., 0., 0., 0., tiny * 4.),
    ] {
        let mut sum = Sum::default();
        sum.add(x);
        sum.add(y);
        sum.product(u, v);
        let (hi, lo) = sum.leading();
        let grid = sum.grid();
        let step = sum.step(d);
        write!(w, "travel").unwrap();
        for a in [x, y, u, v, d, hi, lo] {
            write!(w, " {}", a.to_bits()).unwrap();
        }
        write!(w, " {grid} {step}").unwrap();
        for a in sum.parts() {
            write!(w, " {}", a.to_bits()).unwrap();
        }
        writeln!(w).unwrap();
    }
}

use exact_game_core::{data::Hasher, PointerPhase as Phase};
use exact_game_input::{AxisConfig, Bindings, ConnectionId, Control, RawEvent};
use std::cell::Cell;
const KEYS: ConnectionId = ConnectionId(1);
const MOUSE: ConnectionId = ConnectionId(2);
fn pad(i: u32) -> ConnectionId {
    ConnectionId(3 + i as u64)
}
struct Hub {
    query: Cell<(u32, u64)>,
    sample: f32,
}
impl Hub {
    fn down(&self, id: ConnectionId, c: &Control) -> bool {
        let tag = match c {
            Control::Key(_) => 1,
            Control::PointerButton(_) => 2,
            Control::GamepadButton(_) => 3,
            _ => unreachable!(),
        };
        self.query.set((tag, id.0));
        self.sample != 0.
    }
    fn has_contact(&self, id: ConnectionId, _: u32) -> bool {
        self.query.set((5, id.0));
        self.sample != 0.
    }
    fn axis(&self, id: ConnectionId, _: GamepadAxis) -> f32 {
        self.query.set((4, id.0));
        self.sample
    }
}
fn control_cases(w: &mut impl Write) {
    use GamepadAxis::{LeftX, RightY};
    let pointer = Pointer {
        view: 4,
        position: [3, 8],
        view_size: [256; 2],
        phase: Phase::Move,
        ray: None,
    };
    let controls = [
        Held::Bindings(3),
        Held::Pad(1, Player(1)),
        Held::PadButton(17, GamepadButton::South),
        Held::PadAxis(u32::MAX, LeftX, 0.25),
        Held::Contact(pointer.clone()),
        Held::Key("KeyA".into()),
        Held::Button(PointerButton::Left),
        Held::Action("jump".into()),
        Held::PadAxis(u32::MAX, LeftX, 0.5),
        Held::PadAxis(0, LeftX, 0.25),
        Held::PadAxis(u32::MAX, RightY, 0.25),
        Held::Action("go".into()),
    ];
    let identity = |h: &Held| match h {
        Held::Bindings(_) => (1, 0, 0),
        Held::Pad(i, _) => (2, *i, 0),
        Held::PadButton(i, _) => (3, *i, 0),
        Held::PadAxis(i, a, _) => (4, *i, *a as u32),
        Held::Contact(_) => (5, 0, 0),
        Held::Key(_) => (6, 0, 0),
        Held::Button(_) => (7, 0, 0),
        Held::Action(_) => (8, 0, 0),
    };
    for h in &controls {
        let (t, i, a) = identity(h);
        for j in &controls {
            let (u, k, b) = identity(j);
            writeln!(w, "same {t} {u} {i} {k} {a} {b} {} {}", h == j, h.same(j)).unwrap();
        }
        for read in [true, false] {
            let (id, event) = match h.told(read) {
                None => (0, 0),
                Some((id, r)) => (
                    id.0,
                    match r {
                        RawEvent::Key { down: true, .. } => 1,
                        RawEvent::PointerButton { down: true, .. } => 2,
                        RawEvent::GamepadButton { down: true, .. } => 3,
                        RawEvent::GamepadAxis { .. } => 4,
                        RawEvent::Pointer(p) => {
                            if p.phase == Phase::Down {
                                6
                            } else {
                                5
                            }
                        }
                        _ => unreachable!(),
                    },
                ),
            };
            for sample in [0.0, -0.0, 0.5, f32::NAN] {
                let hub = Hub {
                    query: Cell::new((0, 0)),
                    sample,
                };
                let kept = h.kept(&hub);
                let (query, connection) = hub.query.get();
                assert_eq!(connection, id);
                writeln!(
                    w,
                    "control {t} {i} {read} {id} {event} {query} {} {} {} {} {kept}",
                    h.pad().is_some() as u32,
                    h.action().is_some() as u32,
                    sample.to_bits(),
                    sample != 0.
                )
                .unwrap();
            }
        }
    }
    for n in [0, 2, 3, 4, 3 + u32::MAX as u64, u64::MAX] {
        for value in [
            0.0,
            -0.0,
            0.5,
            -1.,
            f32::INFINITY,
            f32::NAN,
            f32::from_bits(1),
            f32::MAX,
        ] {
            let down = value != 0.;
            let payloads = [
                RawEvent::Key {
                    code: "KeyA".into(),
                    down,
                },
                RawEvent::PointerButton {
                    button: PointerButton::Left,
                    down,
                },
                RawEvent::GamepadButton {
                    button: GamepadButton::South,
                    down,
                },
                RawEvent::GamepadAxis { axis: LeftX, value },
                RawEvent::Motion([1; 2]),
                RawEvent::Wheel([2; 2]),
                RawEvent::WheelTravel([3.; 2]),
                RawEvent::Pointer(pointer.clone()),
            ];
            for (k, raw) in payloads.iter().enumerate() {
                if k != 3 && (n != 4 || ![0., 0.5].contains(&value)) {
                    continue;
                }
                let (tag, index, pressed) = match Held::read(ConnectionId(n), raw) {
                    None => (0, 0, false),
                    Some((held, p)) => {
                        let (t, i, _) = identity(&held);
                        (t, i, p)
                    }
                };
                writeln!(
                    w,
                    "raw {} {n} {} {} {tag} {index} {}",
                    k + 1,
                    k < 3 && down,
                    if k == 3 { value.to_bits() } else { 0 },
                    pressed as u32
                )
                .unwrap();
            }
        }
    }
    for zone in [0., -0., 0.25] {
        let mut b = Bindings::new();
        for step in 0..4 {
            let cfg = AxisConfig {
                dead_zone: zone,
                scale: -1.25,
            };
            match step {
                1 => {
                    b.bind_action(Player(2), "jump", "KeyA").unwrap();
                }
                2 => {
                    b.bind_axis(Player(0), "look", "GamepadLeftX", cfg).unwrap();
                }
                3 => {
                    b.bind_composite(Player(0), "walk", ["KeyW", "KeyS", "KeyA", "KeyD"], cfg)
                        .unwrap();
                }
                _ => (),
            }
            write!(w, "binding {}", digest(&b)).unwrap();
            b.each(|p, name, controls, axis| {
                let cfg = axis.unwrap_or_default();
                write!(
                    w,
                    " {} {name} {} {} {} {}",
                    p.0,
                    axis.is_some(),
                    cfg.dead_zone.to_bits(),
                    cfg.scale.to_bits(),
                    controls.len()
                )
                .unwrap();
                for c in controls {
                    write!(w, " {c}").unwrap();
                }
            });
            writeln!(w).unwrap();
        }
    }
}
fn wheel_cases(w: &mut impl Write) {
    for (x, y, d, held) in [
        (1., 2., 1., 3.),
        (-3., 4., 2., 0.),
        (1., -8., 3., 3.),
        (1., 1., 5., 2.),
        (0., 1., f64::EPSILON, 0.),
        (0., 0., f64::from_bits(1), 0.),
        (0., 1., f64::from_bits(1), 0.),
        (1., 2., 9007199254740992., 1.),
        (1., 2., 9007199254740994., 1.),
        (1., 2., f64::MAX, 0.),
        (f64::NAN, 0., 1., 0.),
        (0., 9007199254740994., 1., 0.),
        (0., 1., 0., 0.),
        (0., 1., -1., 0.),
        (0., 1., f64::INFINITY, 0.),
        (0., 1., f64::NAN, 0.),
        (f64::EPSILON, 0., f64::EPSILON / 2., 1.),
    ] {
        let mut wheel = WheelTravel {
            distance: held,
            ..Default::default()
        };
        let ok = wheel.add([x, y], d, true).is_ok();
        write!(
            w,
            "wheel {} {} {} {}",
            x.to_bits(),
            y.to_bits(),
            d.to_bits(),
            held.to_bits()
        )
        .unwrap();
        if ok {
            let (unit, s) = &wheel.native_axis[0];
            let tag = if *unit == 1. {
                1
            } else if held != 0. && *unit != held {
                3
            } else {
                2
            };
            writeln!(
                w,
                " {tag} {} {} {}",
                s[0].high.to_bits(),
                s[1].high.to_bits(),
                unit.to_bits()
            )
            .unwrap();
        } else {
            writeln!(w, " 0").unwrap();
        }
    }
    let mut keys: Vec<([f64; 2], [Sum; 2])> = vec![];
    for (x, y) in [
        (0., 0.),
        (-0., 0.),
        (1., 2.),
        (2., 1.),
        (1., 2.),
        (1., 0.),
        (1., 2.),
    ] {
        accumulate(&mut keys, [x, y], [1., 1.]);
        let at = keys.iter().position(|(k, _)| *k == [x, y]).unwrap();
        writeln!(
            w,
            "source {} {} {} {}",
            x.to_bits(),
            y.to_bits(),
            at + 1,
            keys.len()
        )
        .unwrap();
    }
    for (v, d) in [
        (1., 3.),
        (5., 2.),
        (-7., 5.),
        (0., 4.),
        (99999.3, 0.4),
        (f64::EPSILON, 11.),
    ] {
        let mut src = Sum::default();
        src.add(v);
        src.add(1e-19);
        for op in 1..=3 {
            let mut wheel = WheelTravel {
                distance: d,
                ..Default::default()
            };
            let mut dst = Sum::default();
            match op {
                1 => {
                    wheel.sources.push(([d; 2], [src.clone(), Sum::default()]));
                    for part in wheel.sources[0].1[0].parts() {
                        dst.product(part, d);
                    }
                }
                2 => {
                    wheel.native_axis.push((d, [src.clone(), Sum::default()]));
                    for part in wheel.native_axis[0].1[0].parts() {
                        dst.add(part / d);
                    }
                }
                _ => {
                    wheel.pixels[0] = src.clone();
                    wheel.add([0.; 2], 2.5, false).unwrap();
                    dst = wheel.lines[0].clone();
                }
            }
            write!(
                w,
                "blend {op} {} {} {}",
                d.to_bits(),
                (dst.leading().0 as f32).to_bits(),
                src.parts().count()
            )
            .unwrap();
            for x in src.parts().chain(dst.parts()) {
                write!(w, " {}", x.to_bits()).unwrap();
            }
            writeln!(w).unwrap();
        }
    }
}
