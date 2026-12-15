//! Compare the unmodified Rust library and the real adapter in one process.
//! Run with debug assertions so that both seeded grammars are active.
use exact_game_core::{
    data::{self, Data, Reader},
    Player,
};
use std::{fmt::Debug, panic::AssertUnwindSafe};

mod native {
    include!(concat!(env!("W"), "/abi/input.rs"));
}

struct Stream(u64);
impl Stream {
    fn word(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    fn pick<'a>(&mut self, choices: &[&'a str]) -> &'a str {
        choices[self.word() as usize % choices.len()]
    }
    fn document(&mut self, i: usize, name: &str) -> String {
        let sep = self.pick(&[
            " ", " ", "\t", "\r", "\u{85}", "\u{a0}", "\u{2009}", "\u{3000}", "  ",
        ]);
        let ending = self.pick(&["", "\n", "\r\n", "#note", "  #\0\n", "\r"]);
        let player = if i % 7 == 0 {
            self.pick(&["p", "p-0", "p+1", "p256", "p000255", "p０", "p255"])
        } else {
            "p0"
        };
        let target = format!("a{:x}", self.word());
        let target = if i % 11 == 0 {
            self.pick(&["", "π", "x#y", "!", "~", "\0", "\u{7f}", "a\u{200b}"])
        } else {
            &target
        };
        let opt = self.pick(&[
            "",
            "scale=2",
            "dead_zone=0.25",
            "dead_zone=-0 scale=-1",
            "dead_zone=1",
            "scale=0",
            "scale=-1024",
            "scale=1024.0001",
            "scale=+1e-45",
            "scale=1e-999",
            "scale=1e999",
            "scale=1.000000059604644775390625",
            "scale=NaN",
            "dead_zone=inf",
            "scale=0 scale=1",
            "what=3",
            "what=",
            "x",
            "=3",
            "scale=1=2",
        ]);
        let body = match self.word() % 12 {
            0 => format!("action{sep}{target}{sep}{name}"),
            1 => format!("action {target} KeyA extra"),
            2 => format!(
                "axis {target} WheelTravel scale={:e}",
                f32::from_bits(self.word())
            ),
            3 => format!("composite {target} KeyW KeyS KeyA KeyD {opt}"),
            4 => format!("axis {target} GamepadLeftStick {opt}"),
            5 => format!("action {target} KeyG\np0 axis {target} GamepadLeftX"),
            6 => format!("action {target} KeyG\r\np0 action other KeyG"),
            7 => format!("axis {target} PointerMotion {opt}\np1 action fire Space"),
            8 => format!("action {target} KeyA\np0 composite walk KeyW KeyS KeyA KeyD"),
            9 => format!(
                "{} {target} KeyA",
                self.pick(&["", "axis", "composite", "Action", "action"])
            ),
            10 => format!(
                "action {target} {}",
                self.pick(&["WheelUp", "Space", "GamepadSouth", "MouseLeft"])
            ),
            _ => format!(
                "axis {target} GamepadLeftX dead_zone=.{:09}",
                self.word() % 1_000_000_000
            ),
        };
        let mut doc = format!("{player}{sep}{body}{ending}");
        if i % 8 == 0 {
            let pos = (self.word() as usize) % doc.len();
            if doc.is_char_boundary(pos) {
                doc.insert(pos, char::from((i / 8) as u8));
            }
        }
        doc
    }
}

fn decoded<T: Data + Copy + Debug>(
    bytes: &[u8],
) -> (
    Result<u32, data::DecodeError>,
    usize,
    Result<(), data::DecodeError>,
    usize,
    Vec<u8>,
)
where
    T: Ordinal,
{
    let mut r = Reader::new(bytes);
    let v = T::decode(&mut r);
    let output = v.as_ref().map(data::encode).unwrap_or_default();
    let mut skip = Reader::new(bytes);
    (
        v.map(|x| x.ordinal()),
        r.position(),
        T::skip(&mut skip),
        skip.position(),
        output,
    )
}
trait Ordinal {
    fn ordinal(self) -> u32;
}
macro_rules! enums {
    ($($ty:ident),+) => {
        $(
            impl Ordinal for stock::$ty { fn ordinal(self)->u32 { self as u32 } }
            impl Ordinal for bridge::$ty { fn ordinal(self)->u32 { self as u32 } }
        )+
        fn classes(name: &str, bytes: &[u8]) {
            $(
                assert_eq!(stock::$ty::parse(name).map(|x|x as u32),bridge::$ty::parse(name).map(|x|x as u32),stringify!($ty));
                assert_eq!(decoded::<stock::$ty>(bytes),decoded::<bridge::$ty>(bytes),stringify!($ty));
            )+
        }
        fn metadata() {
            $(
                assert_eq!(stock::$ty::shape(),bridge::$ty::shape());
                assert_eq!(stock::$ty::ALL.len(),bridge::$ty::ALL.len());
                for (a,b) in stock::$ty::ALL.iter().zip(bridge::$ty::ALL) {
                    assert_eq!(a.as_str(),b.as_str());
                    assert_eq!(data::encode(a),data::encode(b));
                }
            )+
        }
    }
}
enums!(GamepadButton, PointerButton, GamepadAxis, AxisSource, Wheel);

fn failure(e: impl Debug + std::fmt::Display) -> (String, String) {
    (format!("{e:?}"), e.to_string())
}

fn compare(s: &str) {
    for mode in 0..3 {
        let a = match mode {
            0 => stock::Bindings::parse(s),
            1 => stock::Bindings::parse_seeded(s, stock::BindingsFault::AcceptUnknown),
            _ => stock::Bindings::parse_seeded(s, stock::BindingsFault::AcceptAmbiguous),
        };
        let b = match mode {
            0 => bridge::Bindings::parse(s),
            1 => bridge::Bindings::parse_seeded(s, bridge::BindingsFault::AcceptUnknown),
            _ => bridge::Bindings::parse_seeded(s, bridge::BindingsFault::AcceptAmbiguous),
        };
        assert_eq!(
            a.map(|t| t.to_text()).map_err(failure),
            b.map(|t| t.to_text()).map_err(failure),
            "mode {mode}, {s:?}"
        );
    }
}

fn main() {
    metadata();
    let mut stream = Stream(0x9b37_6024_d14a_76ef);
    let names: Vec<_> = stock::Control::ALL.split_whitespace().collect();
    let mut owner = vec![0; 1024];
    let mut count = 0;
    let mut invalid = 0;
    let mut scalars = 0;
    for c in char::MIN..=char::MAX {
        let s = format!("p0{c}action a Space");
        let status = native::gi_parse(&mut owner, s.as_bytes(), 0).unwrap();
        assert_eq!(
            status == 0,
            stock::Bindings::parse(&s).is_ok(),
            "whitespace {c:?}"
        );
        scalars += 1;
    }
    for i in 0..1_000_000 {
        let base = stream.pick(&names);
        let mut name = base.to_owned();
        match i % 32 {
            0 => name.insert(
                stream.word() as usize % (base.len() + 1),
                char::from((i / 32) as u8),
            ),
            1 => name.make_ascii_lowercase(),
            2 => {
                name.truncate(stream.word() as usize % base.len());
            }
            3 => name = format!("{}{:x}", "x".repeat(129), stream.word()),
            4 if i % 2048 == 4 => name = "y".repeat([0, 1, 127, 128, 129, 256][(i / 2048) % 6]),
            _ => {}
        }
        let doc = stream.document(i, &name);
        let raw = stream.word().to_le_bytes();
        let mut tag = raw;
        match i % 4 {
            0 => tag = (i as u32 / 4 % 18).to_le_bytes(),
            1 => tag = ((i / 4) as u8 as u32).to_le_bytes(),
            _ => {}
        }
        let bytes = &tag[..if i % 4 == 2 { (i / 4) % 4 } else { 4 }];
        let bits = stream.word();
        let x = f32::from_bits(bits);
        let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
            classes(&name, bytes);
            assert_eq!(
                stock::Control::parse(&name)
                    .map(|x| format!("{x:?}"))
                    .map_err(failure),
                bridge::Control::parse(&name)
                    .map(|x| format!("{x:?}"))
                    .map_err(failure)
            );
            compare(&doc);
            // Rust's &str inputs can never contain ill-formed UTF-8. Check
            // the raw K boundary against Rust's conversion first.
            if std::str::from_utf8(&raw).is_err() {
                assert_eq!(native::gi_parse(&mut owner, &raw, 0).unwrap(), 2);
                assert_eq!(native::gi_parse_control(&raw).unwrap(), u32::MAX);
                invalid += 1;
            }
            let p = Player(raw[0]);
            let target = if i % 17 == 0 { &name } else { "mv" };
            let key = if i % 13 == 0 { &name } else { "KeyG" };
            let axis = if i % 31 == 0 {
                &name
            } else {
                "GamepadLeftStick"
            };
            let keys = [
                "KeyW",
                "KeyS",
                "KeyA",
                if i % 29 == 0 { key } else { "KeyD" },
            ];
            macro_rules! bind {
                ($lib:ident) => {{
                    let mut b = $lib::Bindings::new();
                    let cfg = $lib::AxisConfig {
                        dead_zone: if i % 3 == 0 { x } else { 0.0 },
                        scale: if i % 5 == 0 { x } else { 1.0 },
                    };
                    let a = b.bind_action(p, target, key).map(drop).map_err(failure);
                    let g = b.bind_axis(p, "view", axis, cfg).map(drop).map_err(failure);
                    let c = b
                        .bind_composite(p, "walk", keys, cfg)
                        .map(drop)
                        .map_err(failure);
                    (a, g, c, b.to_text())
                }};
            }
            assert_eq!(bind!(stock), bind!(bridge));
        }));
        if let Err(err) = result {
            eprintln!("generated input {i}, name {name:?}, doc {doc:?}, tag {bytes:?}, bytes {raw:?}, bits {bits:#x}");
            std::panic::resume_unwind(err);
        }
        count += 1;
    }
    for doc in [
        String::new(),
        "\n".repeat(70000) + "unknown",
        format!("p255 action {} Space", "a".repeat(100_000)),
        format!("p0 axis t WheelTravel scale=1.{}1", "0".repeat(4000)),
    ] {
        compare(&doc);
    }
    println!("generated {count} per entry, {invalid} malformed UTF-8, {scalars} Unicode scalars");
}
