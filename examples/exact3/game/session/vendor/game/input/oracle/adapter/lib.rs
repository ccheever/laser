//! Test-only ABI translation. No Rust binding, index or event algorithms.
#![allow(unexpected_cfgs, dead_code)]
use exact_game_core::data::refusal::{Argument, Fragment};
use exact_game_core::{InputEvent, InputKind, Player, Pointer, PointerPhase, Ray, Tick};
use std::fmt;
mod k;
include!("tags.rs");
include!("surface.rs");
mod errors;
mod hub;
#[cfg(test)]
mod validation_tests;
#[link(name = "input", kind = "static")]
unsafe extern "C" {}

impl Device {
    pub fn new(kind: DeviceKind, name: impl Into<String>) -> Self {
        let s = name.into();
        let mut dst = vec![0; s.len()];
        let tag = k::gi_device(kind as u32, s.as_bytes(), &mut dst).unwrap();
        Self {
            kind: device(tag),
            name: String::from_utf8(dst).unwrap(),
        }
    }
    pub fn keyboard(name: impl Into<String>) -> Self {
        Self::new(DeviceKind::Keyboard, name)
    }
    pub fn gamepad(name: impl Into<String>) -> Self {
        Self::new(DeviceKind::Gamepad, name)
    }
    pub fn pointer(name: impl Into<String>) -> Self {
        Self::new(DeviceKind::Pointer, name)
    }
}
pub fn quantize(v: f32) -> f32 {
    f32::from_bits(k::gi_quantize(v.to_bits()).unwrap())
}
impl Composite {
    pub fn wasd() -> [&'static str; 4] {
        std::array::from_fn(|i| NAMES[k::gi_wasd(i as u32).unwrap() as usize])
    }
}
fn device(i: u32) -> DeviceKind {
    [
        DeviceKind::Keyboard,
        DeviceKind::Gamepad,
        DeviceKind::Pointer,
    ][i as usize]
}
impl Control {
    fn info(&self) -> u64 {
        let (group, ordinal) = match self {
            Self::Key(_) => (6, 0),
            Self::GamepadButton(b) => (0, *b as u32),
            Self::PointerButton(b) => (1, *b as u32),
            Self::Wheel(b) => (4, *b as u32),
        };
        k::gi_control_info(group, ordinal).unwrap()
    }
    pub fn as_str(&self) -> &str {
        match (self.info() as u32, self) {
            (u32::MAX, Self::Key(s)) => s,
            (i, _) => NAMES[i as usize],
        }
    }
    pub fn kind(&self) -> DeviceKind {
        device((self.info() >> 32) as u32)
    }
    pub fn parse(name: &str) -> Result<Self, BindingError> {
        let n = k::gi_control(name.as_bytes()).unwrap();
        Ok(match n {
            0..113 => Self::Key(name.into()),
            113..130 => Self::GamepadButton(GamepadButton::parse(name).unwrap()),
            130..135 => Self::PointerButton(PointerButton::parse(name).unwrap()),
            141..145 => Self::Wheel(Wheel::parse(name).unwrap()),
            _ => return Err(BindingError::UnknownControl(name.into())),
        })
    }
}
mod control {
    pub(crate) fn key_number(s: &str) -> Option<u16> {
        super::k::gi_key_code(s.as_bytes()).unwrap().try_into().ok()
    }
    pub(crate) fn is_known_control(s: &str) -> bool {
        super::k::gi_parse_control(s.as_bytes()).unwrap() != u32::MAX
    }
}
impl Default for AxisConfig {
    fn default() -> Self {
        let bits = k::gi_default_bits().unwrap();
        Self {
            dead_zone: f32::from_bits(bits as u32),
            scale: f32::from_bits((bits >> 32) as u32),
        }
    }
}
impl AxisConfig {
    pub fn new(dead_zone: f32, scale: f32) -> Result<Self, BindingError> {
        Self { dead_zone, scale }.checked(1024., true)
    }
    fn validate_limit(&self, limit: f32) -> Result<(), BindingError> {
        self.checked(limit, false).map(drop)
    }
    fn checked(&self, limit: f32, normalize: bool) -> Result<Self, BindingError> {
        let mut w = [0; 320];
        let code = k::gi_configure(
            &mut w,
            self.dead_zone.to_bits(),
            self.scale.to_bits(),
            limit.to_bits(),
            normalize,
        )
        .unwrap();
        checked(&w, code)?;
        Ok(Self {
            dead_zone: f32::from_bits(w[20]),
            scale: f32::from_bits(w[21]),
        })
    }
}
fn string(w: &[u32]) -> String {
    String::from_utf8(w.iter().map(|&v| v as u8).collect()).unwrap()
}
fn read64(w: &[u32]) -> u64 {
    w[0] as u64 | ((w[1] as u64) << 32)
}
fn checked(w: &[u32], code: u32) -> Result<(), BindingError> {
    let mut args = errors::args(w, k::gi_fragment(w, 0).unwrap()).into_iter();
    let mut next = || match args.next().unwrap() {
        Argument::Owned(s) => s,
        _ => unreachable!(),
    };
    let n = w[10] as usize + 2;
    Err(match code {
        0 => return Ok(()),
        402 => BindingError::UnknownControl(next()),
        403 | 404 => BindingError::InvalidAxis(code == 403, w[n]),
        405 => {
            let mut a = errors::args(w, k::gi_fragment(w, 0).unwrap())
                .into_iter()
                .skip(1)
                .map(|v| match v {
                    Argument::Owned(s) => s,
                    _ => unreachable!(),
                });
            BindingError::Ambiguous(
                Player(w[n] as u8),
                a.next().unwrap(),
                a.next().unwrap(),
                a.next().unwrap(),
                a.next().unwrap(),
            )
        }
        406 => BindingError::InvalidTarget(next()),
        407 => BindingError::Parse(w[n] as usize, string(&w[n + 4..w[11] as usize])),
        _ => panic!("K status {code}"),
    })
}
fn grow(w: &mut Vec<u32>, mut f: impl FnMut(&mut [u32]) -> u32) -> u32 {
    loop {
        let result = f(w);
        if result != 1 {
            return result;
        }
        w.resize(w.len() * 2, 0)
    }
}
fn rendered(mut f: impl FnMut(&mut [u8]) -> u32) -> String {
    let mut d = vec![0; 256];
    loop {
        let n = f(&mut d);
        if n != u32::MAX {
            d.truncate(n as usize);
            return String::from_utf8(d).unwrap();
        }
        d.resize(d.len() * 2, 0)
    }
}
#[derive(Clone, Debug)]
pub struct Bindings(Vec<u32>);
impl PartialEq for Bindings {
    fn eq(&self, b: &Self) -> bool {
        k::gi_equal_bindings(&self.0, &b.0).unwrap()
    }
}
impl fmt::Display for Bindings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_text())
    }
}
impl Default for Bindings {
    fn default() -> Self {
        Self::new()
    }
}
impl Bindings {
    pub fn new() -> Self {
        let mut w = vec![0; 512];
        k::gi_init(&mut w).unwrap();
        Self(w)
    }
    pub fn parse(s: &str) -> Result<Self, BindingError> {
        Self::parse_inner(s, 0)
    }
    pub fn parse_seeded(s: &str, f: BindingsFault) -> Result<Self, BindingError> {
        Self::parse_inner(
            s,
            if cfg!(debug_assertions) {
                f as u32 + 1
            } else {
                0
            },
        )
    }
    fn parse_inner(s: &str, f: u32) -> Result<Self, BindingError> {
        let mut b = Self::new();
        let code = grow(&mut b.0, |w| k::gi_parse(w, s.as_bytes(), f).unwrap());
        checked(&b.0, code)?;
        Ok(b)
    }
    pub fn validate(&self) -> Result<(), BindingError> {
        let mut w = self.0.clone();
        let code = grow(&mut w, |w| k::gi_validate(w).unwrap());
        checked(&w, code)
    }
    pub fn to_text(&self) -> String {
        rendered(|d| k::gi_text(&self.0, d).unwrap())
    }
    fn bind(
        &mut self,
        p: Player,
        n: &str,
        tag: u32,
        s: [&str; 4],
        cfg: AxisConfig,
    ) -> Result<&mut Self, BindingError> {
        let [a, b, c, d] = s.map(str::as_bytes);
        let code = grow(&mut self.0, |w| {
            k::gi_bind(
                w,
                p.0.into(),
                tag,
                n.as_bytes(),
                a,
                b,
                c,
                d,
                cfg.dead_zone.to_bits(),
                cfg.scale.to_bits(),
            )
            .unwrap()
        });
        checked(&self.0, code)?;
        Ok(self)
    }
    pub fn bind_action(&mut self, p: Player, n: &str, s: &str) -> Result<&mut Self, BindingError> {
        self.bind(p, n, 0, [s, "", "", ""], Default::default())
    }
    pub fn bind_axis(
        &mut self,
        p: Player,
        n: &str,
        s: &str,
        c: AxisConfig,
    ) -> Result<&mut Self, BindingError> {
        self.bind(p, n, 1, [s, "", "", ""], c)
    }
    pub fn bind_composite(
        &mut self,
        p: Player,
        n: &str,
        s: [&str; 4],
        c: AxisConfig,
    ) -> Result<&mut Self, BindingError> {
        self.bind(p, n, 2, s, c)
    }
    pub fn unbind_player(&mut self, p: Player) {
        k::gi_unbind(&mut self.0, p.0.into()).unwrap();
    }
    fn wants(&self, p: Player, mask: u32) -> bool {
        k::gi_wants(&self.0, p.0.into()).unwrap() & mask != 0
    }
    pub fn wants_gamepad(&self, p: Player) -> bool {
        self.wants(p, 1)
    }
    pub fn wants_wheel_travel(&self, p: Player) -> bool {
        self.wants(p, 2)
    }
    pub fn wants_wheel(&self, p: Player) -> bool {
        self.wants(p, 4)
    }
    pub fn wants_pointer(&self, p: Player) -> bool {
        self.wants(p, 8)
    }
    fn cfg(&self, x: usize) -> AxisConfig {
        AxisConfig {
            dead_zone: f32::from_bits(self.0[x]),
            scale: f32::from_bits(self.0[x + 1]),
        }
    }
    pub fn each(&self, mut f: impl FnMut(Player, &str, &[&str], Option<AxisConfig>)) {
        let w = &self.0;
        for i in 0.. {
            let row = k::gi_each(w, i).unwrap();
            if row == u32::MAX {
                break;
            }
            let r = row as usize;
            let x = (w[1] + w[r + 8]) as usize;
            let s = string(&w[x..x + w[r + 9] as usize]);
            let names = w[r + 2..r + 6]
                .iter()
                .map(|&n| NAMES[n as usize])
                .collect::<Vec<_>>();
            f(
                Player(w[r] as u8),
                &s,
                &names[..if w[r + 1] == 2 { 4 } else { 1 }],
                (w[r + 1] != 0).then(|| self.cfg(r + 6)),
            );
        }
    }
    pub fn axis_config(&self, p: Player, n: &str, s: &[&str]) -> Option<AxisConfig> {
        let ids = s
            .iter()
            .map(|x| k::gi_parse_control(x.as_bytes()).unwrap())
            .collect::<Vec<_>>();
        let x = k::gi_axis_config(&self.0, p.0.into(), n.as_bytes(), &ids).unwrap();
        (x != u32::MAX).then(|| self.cfg(x as usize))
    }
}
#[cfg(test)]
mod bindings {
    use super::*;
    pub(crate) struct Entry(pub Player, pub String, pub EntryKind);
    pub(crate) enum EntryKind {
        Action(u16),
    }
    impl Bindings {
        pub(crate) fn insert_checked(
            &mut self,
            e: Entry,
            check: bool,
        ) -> Result<&mut Self, BindingError> {
            let EntryKind::Action(c) = e.2;
            let code = grow(&mut self.0, |w| {
                k::gi_test_insert(w, e.0 .0.into(), c.into(), e.1.as_bytes(), check).unwrap()
            });
            checked(&self.0, code)?;
            Ok(self)
        }
    }
}

pub use hub::Hub;
