use crate::{k, keymap, Direction};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keys {
    Keyboard,
    Keypad(&'static [(u32, Key)]),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub meta: bool,
}
impl Held {
    pub fn bit(code: u32) -> Option<u8> {
        let v = k::lx_bit(code).unwrap();
        (v != 0).then_some(v as u8)
    }
    pub fn of(bits: u8) -> Self {
        let m = k::lx_held(bits.into()).unwrap();
        Self {
            shift: m & 1 != 0,
            control: m & 2 != 0,
            alt: m & 4 != 0,
            meta: m & 8 != 0,
        }
    }
    pub(crate) fn mask(self) -> u32 {
        self.shift as u32
            | (self.control as u32) << 1
            | (self.alt as u32) << 2
            | (self.meta as u32) << 3
    }
    pub fn types(self) -> bool {
        k::lx_types(self.mask()).unwrap()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Arrow(Direction),
    Ok,
    Back,
    Named(&'static str),
}
impl Key {
    pub fn name(self) -> Option<&'static str> {
        let tag = match self {
            Self::Arrow(d) => d as u32,
            Self::Ok => 4,
            Self::Back => 5,
            Self::Named(_) => 6,
        };
        match k::lx_name(tag).unwrap() {
            0 => None,
            u32::MAX => {
                if let Self::Named(s) = self {
                    Some(s)
                } else {
                    unreachable!()
                }
            }
            code => Some(keymap::key(code, false).unwrap().1),
        }
    }
}
pub fn chord_matches(chord: &str, name: &str, held: Held) -> bool {
    k::lx_chord(chord.as_bytes(), name.as_bytes(), held.mask()).unwrap()
}
