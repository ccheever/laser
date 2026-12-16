// Exercise the production ABI on an independent seeded stream. The
// generator maps each well-typed input to the original Rust value.
use exact_game_core::{data, Identity, Refused, ForkRefused, Player, Tick};
#[allow(dead_code, unused_imports)]
mod k { include!("abi/history.rs"); }

struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn display(tag: u32, a: u64, b: u64, raw: &[u8]) -> Option<String> {
    use data::DecodeError::*;
    let text = std::str::from_utf8(raw).ok()?;
    let value = match tag {
        0 => Refused::Content(data::refusal::Fragment::new(text.to_owned(), "E0494", vec![])),
        1 => Refused::PressLimit { player: Player(a as u8), action: text.to_owned() },
        2 => Refused::InputBeforeNow { at: Tick(a), now: Tick(b) },
        3 => Refused::RestoreConfirmed { checkpoint: Tick(a), confirmed: Tick(b) },
        4 => Refused::RestoreOtherHistory,
        5 => Refused::RestoreOtherRecording,
        6 => Refused::ConfirmAhead { through: Tick(a), now: Tick(b) },
        7 => Refused::DeliveryOtherHistory,
        9 => return Some(ForkRefused { capability: "tally", bytes: a, budget: b }.to_string()),
        10 => return Some("Lifetime".into()),
        11 => Refused::Arguments(End { at: a as usize }),
        12 => Refused::Arguments(Invalid { at: a as usize, what: "a bool" }),
        13 => Refused::Arguments(UnknownField { ty: a, tag: b as u32 }),
        14 => Refused::Arguments(MissingField { ty: a, tag: b as u32 }),
        15 => Refused::Arguments(UnknownVariant { ty: a, tag: b as u32 }),
        16 => Refused::Arguments(TooLong { capacity: a as usize, len: b as usize }),
        17 => Refused::Arguments(Reshaped { ty: a }),
        _ => return None,
    };
    Some(value.to_string())
}

fn main() {
    let mut random = Stream(0x24ad_b821_aac1_1077);
    let mut dst = [0u8; 768];
    let mut cases = 0;
    for i in 0..1_000_000 {
        let (a, b) = (random.next(), random.next());
        let mut bytes = [0; 24];
        let encoded = data::encode(&Identity { logic: a, content: b });
        bytes[..16].copy_from_slice(&encoded);
        bytes[16..].copy_from_slice(&random.next().to_le_bytes());
        let n = if i % 2 == 0 { 16 } else { random.next() as usize % 25 };
        let n_float = if i % 2 == 0 { 4 } else { (b % 9) as usize };
        let single = &bytes[..n_float];
        let expected = data::decode::<f32>(single).map(|v| u64::from(v.to_bits())).unwrap_or(u64::MAX);
        let got = k::gc_history_signed_arg(single).unwrap();
        assert_eq!(got, expected, "Signed {i} {single:?}");
        let raw = &bytes[..n];
        let expected = match data::decode::<Identity>(raw) {
            Ok(id) => (0, 16, id.logic, id.content),
            Err(data::DecodeError::End { at }) => (1, at as u32, 0, 0),
            Err(data::DecodeError::Invalid { at, what: "the end of the value" }) => (2, at as u32, 0, 0),
            other => panic!("identity {raw:?}: {other:?}"),
        };
        let got = k::gc_history_identity_read(raw).unwrap();
        assert_eq!((got.code, got.at, got.logic, got.content), expected, "identity {i} {raw:?}");
        let used = k::gc_history_identity_write(&mut dst, a, b).unwrap();
        assert_eq!(&dst[..used as usize], encoded, "encode {i} {a} {b}");

        let tag = if i % 3 == 0 { (i % 256) as u32 } else { (random.next() % 18) as u32 };
        let a = if tag == 1 { a & 255 } else { a };
        let b = if (13..=15).contains(&tag) { b & 0xffff_ffff } else { b };
        let mut text = vec![];
        for _ in 0..(random.next() % 12) {
            let atom: &[u8] = match random.next() % 10 {
                0 => b"\xff", 1 => b"\n\r", 2 => b"\x00", 3 => b"\xe2\x80",
                4 => "🚀".as_bytes(), 5 => "é".as_bytes(), 6 => b"`", 7 => b"{[",
                8 => b"]}", _ => b"foo",
            };
            text.extend_from_slice(atom);
        }
        let text: &[u8] = match tag { 9 => b"tally", 12 => b"a bool", _ => &text };
        let expected = display(tag, a, b, text);
        let len = expected.as_ref().map_or(0, String::len);
        let cap = match random.next() % 4 { 0 => len.saturating_sub(1), 1 => len, _ => dst.len() };
        let used = k::gc_history_display(&mut dst[..cap], tag, a, b, text).unwrap();
        let got = if used == u32::MAX { None } else { Some(&dst[..used as usize]) };
        let want = expected.as_deref().filter(|s| s.len() <= cap).map(str::as_bytes);
        assert_eq!(got, want, "display {i} {tag} {a} {b} {text:?} {cap}");
        cases += 1;
    }
    println!("{cases}");
}
