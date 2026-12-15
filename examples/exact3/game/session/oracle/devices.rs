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
