//! A page played by the game's own bindings (LLP 1183 D12, the whole-game tier):
//! the page sends each device event, and the session applies the game's
//! [`Bindings`] through its device rules, as a window's does: what is held, a
//! loss of focus that releases it, a rebinding, the reconciliation after a load.
//! Only [`crate::export_devices`] reaches this module, so a page that keeps its
//! table of keys links none of it.

use crate::{k, Session};
use exact_game_core::data::DecodeError;
use exact_game_core::{Player, PointerPhase, ViewId};
use exact_game_session::{
    refusal, At, Bindings, DeviceEvent, GamepadAxis, GamepadButton, Held, Pad, PointerButton,
    Refusal,
};

pub fn install(s: &mut Session, bindings: Bindings) -> u32 {
    install_with_wheel::<true>(s, bindings)
}

pub fn install_with_wheel<const WHEEL: bool>(s: &mut Session, bindings: Bindings) -> u32 {
    binding_effects::<WHEEL>(s, Some(bindings), &[])
}

fn binding_effects<const WHEEL: bool>(
    s: &mut Session,
    mut bindings: Option<Bindings>,
    text: &[u8],
) -> u32 {
    let rebind = bindings.is_none();
    let mut step = 0;
    let mut done = Ok(());
    loop {
        step = k::gw_bindings(rebind, step, done.is_err()).unwrap();
        done = match step {
            0 | 6 => return s.done(done),
            1 => s.flush_queued(),
            2 => rows_with(text, s.shared().device_bindings()).map(|b| bindings = Some(b)),
            3 => available::<WHEEL>(bindings.take().unwrap()).map(|b| bindings = Some(b)),
            4 => s
                .shared()
                .devices_with_wheel::<WHEEL>(bindings.take().unwrap()),
            5 => s.shared().rebind(bindings.take().unwrap()),
            _ => unreachable!(),
        };
    }
}

fn admit(s: &mut Session, d: k::WebDevice, bytes: Vec<u8>) -> u32 {
    let bad = k::gw_signal(&d, &bytes).unwrap();
    let mut stamp = None;
    let mut done = Ok(());
    let mut payload = Some(bytes);
    let mut step = 0;
    loop {
        step = k::gw_device(
            step,
            bad == 0,
            done.is_err(),
            stamp.is_some(),
            s.world().is_some(),
            stamp.unwrap_or(0.0f64).to_bits(),
        )
        .unwrap();
        match step {
            0 | 6 => return s.done(done),
            1 => done = s.shared().healthy(),
            2 => stamp = s.take_stamp(),
            3 => s.queue(
                stamp.unwrap(),
                Default::default(),
                d,
                payload.take().unwrap(),
                None,
            ),
            4 => done = deliver(s.shared(), d, payload.take().unwrap()),
            5 => {
                s.take_stamp();
                let what = match bad {
                    1 if d.op == 1 => "a key's code",
                    1 => "an action's name",
                    2 => "a pointer button",
                    3 => "a pointer's phase",
                    4 => "a standard gamepad sample",
                    _ => unreachable!(),
                };
                done = Err(refusal::decode_error(invalid(0, what)));
            }
            _ => unreachable!(),
        }
    }
}

fn button_at(code: u32) -> PointerButton {
    use PointerButton::*;
    [Left, Middle, Right, Back, Forward][code as usize]
}

pub(super) fn deliver(
    sh: &mut exact_game_session::Session<()>,
    d: k::WebDevice,
    bytes: Vec<u8>,
) -> Result<(), Refusal> {
    use PointerPhase::{Cancel, Down, Move, Up};
    let flag = d.flag != 0;
    let xy = [f64::from_bits(d.x), f64::from_bits(d.y)];
    let zw = [f64::from_bits(d.z), f64::from_bits(d.w)];
    match d.op {
        1 => sh.device(DeviceEvent::Key(String::from_utf8(bytes).unwrap(), flag)),
        2 => sh.device(DeviceEvent::Button(button_at(d.code), flag)),
        3 => sh.device(DeviceEvent::Pointer(At {
            view: ViewId(0),
            at: xy,
            origin: zw,
            ratio: 1.0,
            phase: [Down, Move, Up, Cancel][d.code as usize],
        })),
        4 => sh.device(DeviceEvent::Action(String::from_utf8(bytes).unwrap(), flag)),
        5 => sh.device(DeviceEvent::Focus(flag)),
        6 => sh.device(DeviceEvent::PointerLock(flag)),
        7 => sh.device(DeviceEvent::Motion(xy)),
        8 => sh.device(DeviceEvent::Wheel(xy)),
        9 => sh.wheel_scaled(xy, zw),
        10 => sh.canvas_wheel(xy, zw),
        11 => sh.host_pad(d.index, Pad::Joined(Player(0))),
        12 => sh.host_pad(d.index, Pad::Left),
        13 => sh.host_pad(
            d.index,
            Pad::Button(GamepadButton::ALL[d.code as usize], flag),
        ),
        14 => sh.host_pad(
            d.index,
            Pad::standard_axis(
                GamepadAxis::ALL[d.code as usize],
                f32::from_bits(d.x as u32),
            ),
        ),
        15 => sh.virtual_motion(xy),
        _ => unreachable!(),
    }
}
fn sample(op: u32, index: u32, code: u32, on: bool) -> k::WebDevice {
    k::WebDevice {
        op,
        index,
        code,
        flag: on.into(),
        ..Default::default()
    }
}
fn pair(op: u32, code: u32, xy: [f64; 2], zw: [f64; 2]) -> k::WebDevice {
    k::WebDevice {
        op,
        code,
        x: xy[0].to_bits(),
        y: xy[1].to_bits(),
        z: zw[0].to_bits(),
        w: zw[1].to_bits(),
        ..Default::default()
    }
}
pub fn key(s: &mut Session, down: bool) -> u32 {
    let bytes = std::mem::take(&mut s.bytes);
    admit(s, sample(1, 0, 0, down), bytes)
}
pub fn button(s: &mut Session, button: u32, down: bool) -> u32 {
    admit(s, sample(2, 0, button, down), vec![])
}
pub fn pointer(s: &mut Session, at: [f64; 2], origin: [f64; 2], phase: u32) -> u32 {
    admit(s, pair(3, phase, at, origin), vec![])
}
pub fn action(s: &mut Session, down: bool) -> u32 {
    let bytes = std::mem::take(&mut s.bytes);
    admit(s, sample(4, 0, 0, down), bytes)
}
pub fn focus(s: &mut Session, focused: bool) -> u32 {
    admit(s, sample(5, 0, 0, focused), vec![])
}
pub fn lock(s: &mut Session, on: bool) -> u32 {
    admit(s, sample(6, 0, 0, on), vec![])
}
pub fn motion(s: &mut Session, delta: [f64; 2]) -> u32 {
    admit(s, pair(7, 0, delta, [0.; 2]), vec![])
}
pub fn wheel(s: &mut Session, delta: [f64; 2]) -> u32 {
    admit(s, pair(8, 0, delta, [0.; 2]), vec![])
}
pub fn wheel_scaled(s: &mut Session, delta: [f64; 2], factors: [f64; 2]) -> u32 {
    admit(s, pair(9, 0, delta, factors), vec![])
}
pub fn canvas_wheel(s: &mut Session, delta: [f64; 2], factors: [f64; 2]) -> u32 {
    admit(s, pair(10, 0, delta, factors), vec![])
}
pub fn pad_join(s: &mut Session, index: u32) -> u32 {
    admit(s, sample(11, index, 0, false), vec![])
}
pub fn pad_leave(s: &mut Session, index: u32) -> u32 {
    admit(s, sample(12, index, 0, false), vec![])
}
pub fn pad_button(s: &mut Session, index: u32, button: u32, down: bool) -> u32 {
    admit(s, sample(13, index, button, down), vec![])
}
pub fn pad_axis(s: &mut Session, index: u32, axis: u32, value: f32) -> u32 {
    let mut d = sample(14, index, axis, false);
    d.x = value.to_bits().into();
    admit(s, d, vec![])
}
pub fn virtual_motion(s: &mut Session, delta: [f64; 2]) -> u32 {
    admit(s, pair(15, 0, delta, [0.; 2]), vec![])
}

pub fn rebind(s: &mut Session) -> u32 {
    rebind_with_wheel::<true>(s)
}

fn available<const WHEEL: bool>(bindings: Bindings) -> Result<Bindings, Refusal> {
    if !k::gw_wheel(WHEEL, bindings.wants_wheel(Player(0))).unwrap() {
        return Err(refusal::wheel_unavailable());
    }
    Ok(bindings)
}

pub fn rebind_with_wheel<const WHEEL: bool>(s: &mut Session) -> u32 {
    let text = std::mem::take(&mut s.bytes);
    binding_effects::<WHEEL>(s, None, &text)
}

pub fn rows(text: &[u8]) -> Result<Bindings, Refusal> {
    rows_with(text, None)
}

fn rows_with(text: &[u8], previous: Option<&Bindings>) -> Result<Bindings, Refusal> {
    let mut bindings = Bindings::new();
    let mut at = 0;
    let mut spans = [0; 11];
    let mut row = 1;
    while (at as usize) < text.len() {
        let kind = k::gw_binding(text, at, &mut spans).map_err(|_| refusal::alloc_failed())?;
        let word = |i: usize| {
            std::str::from_utf8(&text[spans[2 * i] as usize..spans[2 * i + 1] as usize]).unwrap()
        };
        let cfg = |controls: &[&str]| {
            previous
                .and_then(|b| b.axis_config(Player(0), word(0), controls))
                .unwrap_or_default()
        };
        let bound = match kind {
            0 => Ok(&mut bindings),
            6 => bindings.bind_axis(Player(0), word(0), word(1), cfg(&[word(1)])),
            2 => bindings.bind_action(Player(0), word(0), word(1)),
            5 => {
                let keys = [word(1), word(2), word(3), word(4)];
                bindings.bind_composite(Player(0), word(0), keys, cfg(&keys))
            }
            7 => {
                return Err(refusal::decode_error(invalid(
                    at as usize,
                    "a binding row's text",
                )))
            }
            _ => return Err(refusal::binding_row(row)),
        };
        bound.map_err(refusal::bindings_refusal)?;
        at = spans[10];
        row += 1;
    }
    Ok(bindings)
}

fn invalid(at: usize, what: &'static str) -> DecodeError {
    DecodeError::Invalid { at, what }
}

#[macro_export]
macro_rules! export_devices {
    ($bindings:expr, pointer) => {
        $crate::export_devices!(@lock $bindings, true);
        $crate::calls! { devices_wheel(s, x: f64, y: f64, fx:f64, fy:f64) -> u32 = $crate::devices::wheel_scaled(s, [x,y], [fx,fy]); }
    };
    ($bindings:expr, wheel) => {
        $crate::export_devices!(@controls $bindings, true);
        $crate::calls! {
            devices_wants(s) -> u32 = u32::from(s.shared().wants_canvas_wheel());
            devices_wheel(s, x: f64, y: f64, fx:f64, fy:f64) -> u32 = $crate::devices::canvas_wheel(s, [x,y], [fx,fy]);
        }
    };
    ($bindings:expr, motion) => {
        $crate::export_devices!(@lock $bindings, false);
    };
    (@lock $bindings:expr, $wheel:literal) => {
        $crate::export_devices!(@controls $bindings, $wheel);
        $crate::calls! {
            devices_wants(s) -> u32 = u32::from(s.shared().wants_pointer());
            devices_lock(s, held: u32) -> u32 = $crate::devices::lock(s, $crate::k::gw_flag(held).unwrap());
            devices_motion(s, x: f64,y: f64) -> u32 = $crate::devices::motion(s,[x,y]);
        }
    };
    ($bindings:expr) => { $crate::export_devices!(@controls $bindings, false); };
    (@controls $bindings:expr, $wheel:literal) => {
        $crate::calls! {
            devices_epoch(s) -> u32 = s.shared().device_epoch();
            devices_install(s) -> u32 = $crate::devices::install_with_wheel::<$wheel>(s, $bindings);
            devices_key(s, down: u32) -> u32 = $crate::devices::key(s, $crate::k::gw_flag(down).unwrap());
            devices_button(s, button: u32, down: u32) -> u32 = $crate::devices::button(s, button, $crate::k::gw_flag(down).unwrap());
            devices_pointer(s, x: f64, y: f64, left: f64, top: f64, phase: u32) -> u32 = $crate::devices::pointer(s, [x, y], [left, top], phase);
            devices_focus(s, focused: u32) -> u32 = $crate::devices::focus(s, $crate::k::gw_flag(focused).unwrap());
            devices_action(s, down: u32) -> u32 = $crate::devices::action(s, $crate::k::gw_flag(down).unwrap());
            devices_rebind(s) -> u32 = $crate::devices::rebind_with_wheel::<$wheel>(s);
        }
    };
}

#[derive(Clone, Default, exact_game_core::Data)]
pub struct Physical {
    #[data(owned)]
    pub keys: Vec<String>,
    #[data(owned)]
    pub actions: Vec<String>,
    #[data(owned)]
    pub buttons: Vec<u32>,
    #[data(owned)]
    pub pads: Vec<[u32; 2]>,
}

pub fn pad_resume(s: &mut Session) -> u32 {
    let done = (|| {
        let status = k::gw_sample(&s.bytes, 0, &mut []).map_err(|_| refusal::alloc_failed())?;
        let n = status >> 8;
        match status & 255 {
            0 => {}
            10 => {
                s.take_stamp();
                return Err(refusal::decode_error(invalid(0, "a pointer button")));
            }
            code => {
                return Err(refusal::decode_error(crate::event::error(
                    code as u32,
                    n as usize,
                    0,
                )))
            }
        }
        let mut held = Vec::new();
        let mut rows = vec![k::WebControl::default(); n.min(1 << 24) as usize];
        for start in (0..n).step_by(1 << 24) {
            let count = (n - start).min(rows.len() as u64) as usize;
            let batch = &mut rows[..count];
            assert_eq!(k::gw_sample(&s.bytes, start, batch).unwrap(), status);
            for r in batch {
                let name = || {
                    String::from_utf8(s.bytes[r.first as usize..][..r.second as usize].to_vec())
                        .unwrap()
                };
                held.push(match r.op {
                    1 => Held::Key(name()),
                    2 => Held::Action(name()),
                    3 => Held::Button(button_at(r.first)),
                    4 => Held::Pad(r.first, Player(0)),
                    5 => Held::PadButton(r.first, GamepadButton::ALL[r.second as usize]),
                    _ => unreachable!(),
                });
            }
        }
        s.shared().resume_physical(held)
    })();
    s.done(done)
}

#[macro_export]
macro_rules! export_gamepad {
    () => {
        $crate::calls! {
            devices_pad_resume(s) -> u32 = $crate::devices::pad_resume(s);
            devices_pad_join(s, index: u32) -> u32 = $crate::devices::pad_join(s, index);
            devices_pad_leave(s, index: u32) -> u32 = $crate::devices::pad_leave(s, index);
            devices_pad_button(s, index: u32, button: u32, down: u32) -> u32 = $crate::devices::pad_button(s, index, button, $crate::k::gw_flag(down).unwrap());
            devices_pad_axis(s, index: u32, axis: u32, value: f32) -> u32 = $crate::devices::pad_axis(s, index, axis, value);
        }
    };
}

#[macro_export]
macro_rules! export_virtual_controls {
    () => {
        $crate::calls! {
            devices_virtual_motion(s, x: f64, y: f64) -> u32 = $crate::devices::virtual_motion(s, [x, y]);
        }
    };
}
