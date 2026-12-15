//! A page played by the game's own bindings (LLP 1183 D12, the whole-game tier):
//! the page sends each device event, and the session applies the game's
//! [`Bindings`] through its device rules, as a window's does: what is held, a
//! loss of focus that releases it, a rebinding, the reconciliation after a load.
//! Only [`crate::export_devices`] reaches this module, so a page that keeps its
//! table of keys links none of it.

use crate::{k, Session};
use exact_game_core::data::{self, DecodeError};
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

#[inline(always)]
fn admit<F>(s: &mut Session, apply: F) -> Result<(), Refusal>
where
    F: FnOnce(&mut exact_game_session::Session<()>) -> Result<(), Refusal> + 'static,
{
    let mut step = 0;
    let mut stamp: Option<f64> = None;
    let mut done = Ok(());
    let mut action = Some(apply);
    loop {
        step = k::gw_device(
            step,
            true,
            done.is_err(),
            stamp.is_some(),
            s.world().is_some(),
            stamp.unwrap_or_default().to_bits(),
        )
        .unwrap();
        match step {
            0 | 6 => return done,
            1 => done = s.shared().healthy(),
            2 => stamp = s.take_stamp(),
            3 => s.defer(stamp.unwrap(), Box::new(action.take().unwrap())),
            4 => done = action.take().unwrap()(s.shared()),
            _ => unreachable!(),
        }
    }
}

fn invalid_control(s: &mut Session, what: &'static str) -> Refusal {
    if k::gw_device(0, false, false, false, false, 0).unwrap() == 5 {
        s.take_stamp();
    }
    refusal::decode_error(invalid(0, what))
}

fn text(s: &mut Session, what: &'static str) -> Result<String, Refusal> {
    let bytes = std::mem::take(&mut s.bytes);
    if !k::gd_utf8(&bytes).map_err(|_| refusal::alloc_failed())? {
        return Err(invalid_control(s, what));
    }
    Ok(String::from_utf8(bytes).unwrap())
}

pub fn key(s: &mut Session, down: bool) -> u32 {
    let done = text(s, "a key's code")
        .and_then(|code| admit(s, move |sh| sh.device(DeviceEvent::Key(code, down))));
    s.done(done)
}

fn pointer_button(s: &mut Session, code: u32) -> Result<PointerButton, Refusal> {
    use PointerButton::{Back, Forward, Left, Middle, Right};
    if !k::gw_control(0, code, 0).unwrap() {
        return Err(invalid_control(s, "a pointer button"));
    }
    Ok([Left, Middle, Right, Back, Forward][code as usize])
}

pub fn button(s: &mut Session, button: u32, down: bool) -> u32 {
    let done = pointer_button(s, button)
        .and_then(|button| admit(s, move |sh| sh.device(DeviceEvent::Button(button, down))));
    s.done(done)
}

pub fn pointer(s: &mut Session, at: [f64; 2], origin: [f64; 2], phase: u32) -> u32 {
    use PointerPhase::{Cancel, Down, Move, Up};
    let done = match k::gw_control(1, phase, 0)
        .unwrap()
        .then(|| &[Down, Move, Up, Cancel][phase as usize])
    {
        Some(&phase) => {
            let at = At {
                view: ViewId(0),
                at,
                origin,
                ratio: 1.0,
                phase,
            };
            admit(s, move |sh| sh.device(DeviceEvent::Pointer(at)))
        }
        None => Err(invalid_control(s, "a pointer's phase")),
    };
    s.done(done)
}

pub fn action(s: &mut Session, down: bool) -> u32 {
    let done = text(s, "an action's name")
        .and_then(|name| admit(s, move |sh| sh.device(DeviceEvent::Action(name, down))));
    s.done(done)
}

pub fn focus(s: &mut Session, focused: bool) -> u32 {
    let done = admit(s, move |sh| sh.device(DeviceEvent::Focus(focused)));
    s.done(done)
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

pub fn lock(s: &mut Session, on: bool) -> u32 {
    let done = admit(s, move |sh| sh.device(DeviceEvent::PointerLock(on)));
    s.done(done)
}
pub fn motion(s: &mut Session, delta: [f64; 2]) -> u32 {
    let done = admit(s, move |sh| sh.device(DeviceEvent::Motion(delta)));
    s.done(done)
}
pub fn wheel(s: &mut Session, delta: [f64; 2]) -> u32 {
    let done = admit(s, move |sh| sh.device(DeviceEvent::Wheel(delta)));
    s.done(done)
}

pub fn wheel_scaled(s: &mut Session, delta: [f64; 2], factors: [f64; 2]) -> u32 {
    let done = admit(s, move |sh| sh.wheel_scaled(delta, factors));
    s.done(done)
}

pub fn canvas_wheel(s: &mut Session, delta: [f64; 2], factors: [f64; 2]) -> u32 {
    let done = admit(s, move |sh| sh.canvas_wheel(delta, factors));
    s.done(done)
}

pub fn pad_join(s: &mut Session, index: u32) -> u32 {
    pad_sample(s, index, Some(Pad::Joined(Player(0))))
}

pub fn pad_leave(s: &mut Session, index: u32) -> u32 {
    pad_sample(s, index, Some(Pad::Left))
}

pub fn pad_button(s: &mut Session, index: u32, button: u32, down: bool) -> u32 {
    let sample = k::gw_control(2, button, 0)
        .unwrap()
        .then(|| Pad::Button(GamepadButton::ALL[button as usize], down));
    pad_sample(s, index, sample)
}

pub fn pad_axis(s: &mut Session, index: u32, axis: u32, value: f32) -> u32 {
    let sample = k::gw_control(3, axis, value.to_bits())
        .unwrap()
        .then(|| Pad::standard_axis(GamepadAxis::ALL[axis as usize], value));
    pad_sample(s, index, sample)
}

fn pad_sample(s: &mut Session, index: u32, sample: Option<Pad>) -> u32 {
    let sample = sample.ok_or_else(|| invalid_control(s, "a standard gamepad sample"));
    let done = sample.and_then(|pad| admit(s, move |sh| sh.host_pad(index, pad)));
    s.done(done)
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
    let sample = data::decode::<Physical>(&s.bytes).map_err(refusal::decode_error);
    let done = sample.and_then(|sample| {
        let mut held = Vec::new();
        let mut keys: Vec<_> = sample.keys.into_iter().map(Some).collect();
        let mut actions: Vec<_> = sample.actions.into_iter().map(Some).collect();
        let count = |n: usize| {
            u32::try_from(k::gw_extent(n as u64, 0).unwrap()).map_err(|_| refusal::alloc_failed())
        };
        let sizes = [
            count(keys.len())?,
            count(actions.len())?,
            count(sample.buttons.len())?,
            count(sample.pads.len())?,
        ];
        for cursor in 0.. {
            let req = k::gw_physical(cursor, sizes[0], sizes[1], sizes[2], sizes[3]).unwrap();
            let i = (req >> 32) as usize;
            match req as u32 {
                1 => held.push(Held::Key(keys[i].take().unwrap())),
                2 => held.push(Held::Action(actions[i].take().unwrap())),
                3 => held.push(Held::Button(pointer_button(s, sample.buttons[i])?)),
                4 => {
                    let [index, bits] = sample.pads[i];
                    held.push(Held::Pad(index, Player(0)));
                    let mut buttons = [0; 17];
                    let n = k::gw_buttons(bits, &mut buttons).unwrap();
                    for &which in &buttons[..n as usize] {
                        held.push(Held::PadButton(index, GamepadButton::ALL[which as usize]));
                    }
                }
                5 => break,
                _ => unreachable!(),
            }
        }
        s.shared().resume_physical(held)
    });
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

pub fn virtual_motion(s: &mut Session, delta: [f64; 2]) -> u32 {
    let done = admit(s, move |sh| sh.virtual_motion(delta));
    s.done(done)
}
