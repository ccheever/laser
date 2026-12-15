use crate::k;
use exact_game_core::data::refusal::{Argument, Refusal};
pub const RECEIPT: usize = 256;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Leaf {
    code: &'static str,
    id: u32,
    args: [u64; 4],
    text: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    leaf: Leaf,
    why: Option<Leaf>,
}
impl Refused {
    pub fn code(&self) -> &'static str {
        self.leaf.code
    }
    fn parts(&self) -> (u32, &[u64], u32, &[u64], &str) {
        let inner = self.why.as_ref().unwrap_or(&self.leaf);
        (
            self.leaf.id,
            &self.leaf.args,
            inner.id,
            &inner.args,
            inner.text,
        )
    }
    pub fn data(&self) -> Refusal {
        let l = self.leaf;
        let arguments = (0..k::ga_arity(l.id).unwrap())
            .map(|i| {
                let x = l.args[i as usize];
                match k::ga_argument(l.id, i).unwrap() {
                    1 => Argument::Unsigned(x),
                    2 => Argument::Float(x as _),
                    3 => Argument::Text(l.text),
                    5 => Argument::Nested(Box::new(
                        Refused {
                            leaf: self.why.unwrap(),
                            why: None,
                        }
                        .data(),
                    )),
                    _ => unreachable!(),
                }
            })
            .collect();
        Refusal {
            code: l.code,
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
#[allow(dead_code)]
pub(crate) fn batch_bytes(at: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 450,
            code: "E0450",
            args: [at as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn batch_rate(rate: u32, mine: u32) -> Refused {
    Refused {
        leaf: Leaf {
            id: 451,
            code: "E0451",
            args: [rate as u64, mine as u64, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn batch_tick_rate(hz: u32) -> Refused {
    Refused {
        leaf: Leaf {
            id: 452,
            code: "E0452",
            args: [hz as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn batch_not_begun(history: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 453,
            code: "E0453",
            args: [history as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn batch_older(history: u64, now: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 454,
            code: "E0454",
            args: [history as u64, now as u64, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn batch_rate_changed(history: u64, ticks: u32, hz: u32) -> Refused {
    Refused {
        leaf: Leaf {
            id: 455,
            code: "E0455",
            args: [history as u64, ticks as u64, hz as u64, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn batch_missing(first: u64, taken: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 456,
            code: "E0456",
            args: [first as u64, taken as u64, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn command(sequence: u64, tick: u64, why: Refused) -> Refused {
    Refused {
        leaf: Leaf {
            id: 457,
            code: "E0457",
            args: [sequence as u64, tick as u64, 0, 0],
            text: "",
        },
        why: Some(why.leaf),
    }
}
#[allow(dead_code)]
pub(crate) fn offset_past(length: u64, offset: u32) -> Refused {
    Refused {
        leaf: Leaf {
            id: 458,
            code: "E0458",
            args: [length as u64, offset as u64, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn history_not_first() -> Refused {
    Refused {
        leaf: Leaf {
            id: 459,
            code: "E0459",
            args: [0, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn listener_not_finite() -> Refused {
    Refused {
        leaf: Leaf {
            id: 483,
            code: "E0483",
            args: [0, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn shot_stuck(sound: u64, pitch: u32) -> Refused {
    Refused {
        leaf: Leaf {
            id: 484,
            code: "E0484",
            args: [sound as u64, pitch as u64, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn voice_unbounded(sound: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 462,
            code: "E0462",
            args: [sound as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn unknown_bus(bus: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 463,
            code: "E0463",
            args: [bus as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn unknown_sound(sound: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 464,
            code: "E0464",
            args: [sound as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn place_not_finite() -> Refused {
    Refused {
        leaf: Leaf {
            id: 465,
            code: "E0465",
            args: [0, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn no_history() -> Refused {
    Refused {
        leaf: Leaf {
            id: 466,
            code: "E0466",
            args: [0, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn render_rate(now: u32, hz: u32) -> Refused {
    Refused {
        leaf: Leaf {
            id: 467,
            code: "E0467",
            args: [now as u64, hz as u64, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn render_from(next: u64, from: u64, to: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 468,
            code: "E0468",
            args: [next as u64, from as u64, to as u64, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn render_size(frames: u64, bytes: u64, most: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 469,
            code: "E0469",
            args: [frames as u64, bytes as u64, most as u64, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn render_alloc(frames: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 470,
            code: "E0470",
            args: [frames as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn shift_short() -> Refused {
    Refused {
        leaf: Leaf {
            id: 471,
            code: "E0471",
            args: [0, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn sounds_bytes(at: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 472,
            code: "E0472",
            args: [at as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn bus_twice(bus: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 473,
            code: "E0473",
            args: [bus as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn sound_twice(sound: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 474,
            code: "E0474",
            args: [sound as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn sound_refused(sound: u64, why: &'static str) -> Refused {
    Refused {
        leaf: Leaf {
            id: 475,
            code: "E0475",
            args: [sound as u64, 0, 0, 0],
            text: why,
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn bus_same_id(bus: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 476,
            code: "E0476",
            args: [bus as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn sound_same_id(sound: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 477,
            code: "E0477",
            args: [sound as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn ratio(what: &'static str, x: f32) -> Refused {
    Refused {
        leaf: Leaf {
            id: 478,
            code: "E0478",
            args: [0, x.to_bits() as u64, 0, 0],
            text: what,
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn cue_not_play(name: &'static str, at: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 479,
            code: "E0479",
            args: [0, at as u64, 0, 0],
            text: name,
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn listener_on_instance() -> Refused {
    Refused {
        leaf: Leaf {
            id: 480,
            code: "E0480",
            args: [0, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn two_listeners(a: u32, b: u32, c: u32, d: u32) -> Refused {
    Refused {
        leaf: Leaf {
            id: 481,
            code: "E0481",
            args: [a as u64, b as u64, c as u64, d as u64],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn no_rate() -> Refused {
    Refused {
        leaf: Leaf {
            id: 482,
            code: "E0482",
            args: [0, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
#[allow(dead_code)]
pub(crate) fn sound_heard_plain(sound: u64) -> Refused {
    Refused {
        leaf: Leaf {
            id: 486,
            code: "E0486",
            args: [sound as u64, 0, 0, 0],
            text: "",
        },
        why: None,
    }
}
