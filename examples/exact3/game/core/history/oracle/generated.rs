// Exercise the production ABI on an independent seeded stream. The
// generator maps each well-typed input to the original Rust value.
use exact_game_core::{data, Identity, Refused, ForkRefused, Player, Tick};
#[allow(dead_code, unused_imports)]
mod k { include!("abi/history.rs"); }

use exact_game_core::{Capability, Cost};
include!("double.rs");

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
        verify_leaves(i as usize, &bytes, b);
        verify_mail(i as usize, a, b);
        let section = &bytes[..if i%2==0 {8} else {n}];
        let mut detached = Double { count: b };
        let mut r = data::Reader::new(section);
        let (status, at) = match detached.load(&mut r).and_then(|_| r.finish()) {
            Ok(()) => (0, 0),
            Err(data::DecodeError::End { at }) => (1, at),
            Err(data::DecodeError::Invalid { at, .. }) => (2, at),
            other => panic!("{other:?}"),
        };
        let got = k::gc_history_cap_read(5, b, section).unwrap();
        assert_eq!((got.status, got.at as usize, got.word), (status, at, detached.count),
                   "Double {i} {section:?} {b}");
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
        let fragment = display(0, 0, 0, text);
        let cap = if i % 4 == 0 { text.len() + 4 } else { text.len() + 5 };
        let used = k::gc_history_fragment(&mut dst[..cap], b"E0494", text, false).unwrap();
        let actual = if used == u32::MAX { None } else { Some(&dst[..used as usize]) };
        let want = fragment.as_deref().filter(|s| s.len() + 5 <= cap).map(str::as_bytes);
        assert_eq!(actual, want, "fragment {i} {text:?} {cap}");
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

// Independent raw bytes exercise all scalar leaves, including invalid
// bools and truncation. Encoding must also match canonical NaN handling.
fn scalar(tag: u32, raw: &[u8]) -> Result<(u64, Vec<u8>), data::DecodeError> {
    macro_rules! read {
        ($ty:ty, $bits:expr) => {{
            let v = data::decode::<$ty>(raw)?;
            (($bits)(v), data::encode(&v))
        }};
    }
    Ok(match tag {
        0 => read!((), |_| 0),
        1 => read!(bool, u64::from),
        2 => read!(u32, u64::from),
        3 => read!(u64, |x| x),
        4 => read!(f32, |v:f32| u64::from(v.to_bits())),
        5 => read!(f64, |v:f64| v.to_bits()),
        _ => unreachable!(),
    })
}

fn verify_leaves(i: usize, bytes: &[u8], pick: u64) {
    for (tag, width) in [(0, 0), (1, 1), (2, 4), (3, 8), (4, 4), (5, 8)] {
        let n = if i % 2 == 0 { width } else { (pick % 12) as usize };
        let boolean = [(pick & 1) as u8];
        let raw = if tag == 1 && i % 4 == 0 { &boolean[..] } else { &bytes[..n] };
        let result = k::gc_history_decode(tag, raw).unwrap();
        let mut out = [0; 64];
        let used = k::gc_history_reason(tag, raw, &mut out).unwrap() as usize;
        match scalar(tag, raw) {
            Ok((bits, encoded)) => {
                assert_eq!((result.code, result.ty, used), (0, bits, 0), "decode {i} {tag} {raw:?}");
                let count = k::gc_history_encode(tag, bits, &mut out).unwrap() as usize;
                assert_eq!(&out[..count], encoded, "encode {i} {tag} {raw:?}");
            }
            Err(error) => {
                let (code, at) = match error {
                    data::DecodeError::End { at } => (1, at),
                    data::DecodeError::Invalid { at, .. } => (2, at),
                    _ => panic!("{tag} {raw:?} {error}"),
                };
                assert_eq!((result.code, result.at as usize), (code, at), "refusal {i} {tag} {raw:?}");
                assert_eq!(&out[..used], error.to_string().as_bytes(), "reason {i} {tag} {raw:?}");
            }
        }
        let bits = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let value = match tag { 0 => 0, 1 => bits & 1, 2 | 4 => bits & 0xffff_ffff, _ => bits };
        let cap = if i % 3 == 0 { (pick % 9) as usize } else { 8 };
        let count = k::gc_history_encode(tag, value, &mut out[..cap]).unwrap();
        if width > cap {
            assert_eq!(count, u32::MAX, "short output {i} {tag} {value} {cap}");
        } else {
            let encoded = scalar(tag, &value.to_le_bytes()[..width]).unwrap().1;
            assert_eq!(&out[..count as usize], encoded, "write {i} {tag} {value}");
        }
    }
}

// Compare K's packed (kind,row) order with the two Rust take_while
// prefixes, policy filters and stable tick sort used by Sim::deliver.
fn verify_mail(i: usize, a: u64, b: u64) {
    use exact_game_core::{Cue, CueKey, Message};
    let (mut m, mut c, mut mr, mut cr) = (Vec::new(),Vec::new(),Vec::new(),Vec::new());
    let mut rows = vec![];
    let through = a % 9;
    let confirmed = b % 10;
    let mode = (i % 3) as u32;
    let mut counts = [0u32; 2];
    for (stream, bits) in [a,b].into_iter().enumerate() {
        let mut taking = mode != 1;
        for j in 0..((bits >> 32) & 3) {
            let at = (bits >> (j*4)) & 7;
            let tick = Tick(at);
            if stream == 0 {
                mr.push(m.len() as u32);
                m.extend(data::encode(&Message { tick, topic: "aé".into(), payload: vec![i as u8] }));
            } else {
                cr.push(c.len() as u32);
                let key = CueKey { tick, kind: a, source: None, n: j as u32 };
                c.extend(data::encode(&Cue { key, payload: vec![] }));
            }
            taking &= at < confirmed;
            if taking {
                counts[stream] += 1;
                if at >= through && (stream != 0 || mode == 0) {
                    let tag: u64 = if stream == 0 { 0 } else if mode == 0 { 1 } else { 2 };
                    rows.push((at, (tag << 32) | j));
                }
            }
        }
    }
    rows.sort_by_key(|r| r.0);
    let mut order = [0; 6];
    let plan = k::gc_history_mail_plan(1, a, confirmed, through, mode, false,
                                        &mut m, &mut c, &mut mr, &mut cr, &mut order).unwrap();
    assert_eq!(plan.full, 0, "plan {i}");
    assert_eq!([plan.messages, plan.cues], counts, "prefix {i}");
    assert_eq!(plan.through, if mode == 1 { through } else { through.max(confirmed) });
    assert_eq!(plan.written as usize, rows.len());
    for (word, row) in order.iter().zip(rows) { assert_eq!(*word, row.1, "delivery {i}"); }
}
