use crate::k;
use exact_game_core::data::refusal::{Argument, Refusal};
pub const RECEIPT: usize = GA_RECEIPT;
#[derive(Clone, Copy, Eq)]
pub struct Refused {
    words: [u64; 10],
    text: &'static str,
}
impl PartialEq for Refused {
    fn eq(&self, b: &Self) -> bool {
        k::ga_refused_same(
            &self.words,
            &b.words,
            self.text.as_bytes(),
            b.text.as_bytes(),
        )
        .unwrap()
    }
}
pub(crate) fn made(code: u32, args: &[u64], text: &'static str) -> Refused {
    let mut words = [0; 10];
    let reason = k::ga_refused(code, args, &mut words).unwrap();
    assert_ne!(reason, u32::MAX, "refusal {code}");
    Refused {
        words,
        text: crate::sound::reason(reason).unwrap_or(text),
    }
}
fn label(id: u64) -> &'static str {
    let text = match id {
        STATIC_CODES => unreachable!(),
        _ => unreachable!(),
    };
    let mut bytes = [0; 5];
    assert_eq!(k::ga_label(id.try_into().unwrap(), &mut bytes).unwrap(), 5);
    assert_eq!(text.as_bytes(), bytes);
    text
}
impl Refused {
    pub fn code(&self) -> &'static str {
        label(self.words[0])
    }
    fn parts(&self) -> (u32, &[u64], u32, &[u64], &str) {
        let w = &self.words;
        (w[0] as _, &w[1..5], w[5] as _, &w[6..], self.text)
    }
    pub fn data(&self) -> Refusal {
        self.view(0)
    }
    fn view(&self, at: usize) -> Refusal {
        let id = self.words[at];
        let arguments = (0..k::ga_arity(id as _).unwrap())
            .map(|i| {
                let x = self.words[at + 1 + i as usize];
                match k::ga_argument(id as _, i).unwrap() {
                    1 => Argument::Unsigned(x),
                    2 => Argument::Float(x as _),
                    3 => Argument::Text(self.text),
                    5 => Argument::Nested(Box::new(self.view(5))),
                    _ => unreachable!(),
                }
            })
            .collect();
        Refusal {
            code: label(id),
            arguments,
        }
    }
}
impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (id, args, why, nested, text) = self.parts();
        let mut bytes = [0; 512];
        let n = k::ga_display(id, args, why, nested, text.as_bytes(), &mut bytes).unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
    }
}
impl std::error::Error for Refused {}
pub struct Receipt {
    pub bytes: Vec<u8>,
}
impl Default for Receipt {
    fn default() -> Self {
        Self {
            bytes: Vec::with_capacity(RECEIPT),
        }
    }
}
impl Receipt {
    pub fn write(&mut self, r: &Refused) {
        let (id, args, why, nested, text) = r.parts();
        self.bytes.resize(RECEIPT, 0);
        let n = k::ga_receipt(id, args, why, nested, text.as_bytes(), &mut self.bytes).unwrap();
        self.bytes.truncate(n as usize)
    }
}
#[cfg_attr(debug_assertions, track_caller)]
pub(crate) fn raise(r: Refused) -> ! {
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    panic!("{r}");
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    exact_game_core::data::refusal::raise_refusal(r.data())
}
pub fn at(e: &exact_game_core::data::DecodeError) -> u64 {
    use exact_game_core::data::DecodeError::*;
    match e {
        End { at } | Invalid { at, .. } => k::ga_offset(true, *at as _),
        _ => k::ga_offset(false, 0),
    }
    .unwrap()
}

pub(crate) fn batch_bytes(at: u64) -> Refused {
    made(450, &[at], "")
}
pub(crate) fn ratio(what: &'static str, x: f32) -> Refused {
    made(478, &[0, x.to_bits() as _], what)
}
pub(crate) fn cue_not_play(name: &'static str, at: u64) -> Refused {
    made(479, &[0, at], name)
}
pub(crate) fn listener_on_instance() -> Refused {
    made(480, &[], "")
}
pub(crate) fn two_listeners(a: u32, b: u32, c: u32, d: u32) -> Refused {
    made(481, &[a as _, b as _, c as _, d as _], "")
}

impl std::fmt::Debug for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (code, args, why, nested, text) = self.parts();
        let address = <Self as std::fmt::Display>::fmt as *const () as usize;
        let mut bytes = [0; 2048];
        let n = k::ga_debug(
            code,
            args,
            why,
            nested,
            text.as_bytes(),
            address as u64,
            f.alternate(),
            &mut bytes,
        )
        .unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
    }
}
