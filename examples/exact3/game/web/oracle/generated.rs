// Seeded differential of the byte and text entry points. The generator
// appends private Rust functions from the pinned source in scratch.
#![allow(dead_code)]
include!(env!("WEB_ABI"));
use exact_game_core::{
    data::{self, DecodeError},
    Player,
};
use exact_game_session::{refusal, Bindings, Refusal};
use ffi as k;
use std::{collections::BTreeSet, fmt::Write};

const SEED: u64 = 0x7432_ded0_b92a_e375;
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
    fn pick<'a>(&mut self, choices: &[&'a str]) -> &'a str {
        choices[self.below(choices.len())]
    }
}

fn wire(bytes: &[u8]) {
    let mut parts = [0; 3];
    let code = k::gw_adopt(bytes, usize::BITS == 32, &mut parts).unwrap();
    match parse_adopt_payload(bytes) {
        Ok((args, word, tail)) => {
            assert_eq!(code, 0);
            assert_eq!(
                parts,
                [
                    (4 + args.len()) as u64,
                    word,
                    (bytes.len() - tail.len()) as u64
                ]
            );
            assert_eq!(args, &bytes[4..parts[0] as usize]);
        }
        Err(reason) => {
            let mut text = [0; 96];
            let end = k::gw_diagnostic(code, &mut text).unwrap();
            assert_ne!(code, 0);
            assert_eq!(&text[..end as usize], reason.as_bytes());
        }
    }
    let mut word = [0];
    let end = k::gw_seed(bytes, &mut word).unwrap();
    match seed(bytes) {
        Ok((args, expected)) => {
            assert_eq!(end as usize, args.len());
            assert_eq!(word[0], expected);
        }
        Err(_) => assert_eq!(end, u32::MAX),
    }
    let status = k::gw_omit(bytes).unwrap();
    let at = (status >> 32) as usize;
    use DecodeError::{End, Invalid};
    let got = match status & 0xffff_ffff {
        0 => Ok(std::str::from_utf8(&bytes[4..]).unwrap().to_owned()),
        1 => Err(End { at }),
        2 => Err(Invalid {
            at,
            what: "a length within the bytes",
        }),
        3 => Err(Invalid { at, what: "UTF-8" }),
        4 => Err(Invalid {
            at,
            what: "the end of the value",
        }),
        _ => panic!("omission status {status}"),
    };
    assert_eq!(got, data::decode::<String>(bytes));
}

fn parse_actions(bytes: &[u8]) {
    let mut triples = vec![0; bytes.len() + 3];
    let n = k::gw_actions(bytes, &mut triples).unwrap();
    match std::str::from_utf8(bytes) {
        Err(_) => assert_eq!(n, u32::MAX),
        Ok(text) => {
            let expected = actions(text);
            assert_eq!(n as usize, 3 * expected.len());
            for (row, (player, name)) in triples[..n as usize].chunks_exact(3).zip(expected) {
                assert_eq!(row[0], u32::from(player.0));
                assert_eq!(&bytes[row[1] as usize..row[2] as usize], name.as_bytes());
            }
        }
    }
}

fn binding(bytes: &[u8]) {
    let error = |r: Result<Bindings, Refusal>| r.err().map(|e| (e.code, e.sentence));
    assert_eq!(
        error(exact_game_web::devices::rows(bytes)),
        error(linked::rows(bytes))
    );
    let mut at = 0;
    for line in bytes.split(|&v| v == b'\n') {
        let mut spans = [0; 11];
        let op = k::gw_binding(bytes, at, &mut spans).unwrap();
        let Ok(line) = std::str::from_utf8(line) else {
            assert_eq!(op, 7);
            break;
        };
        let words: Vec<_> = line.split_whitespace().collect();
        let expected = match words.as_slice() {
            [] => 0,
            [_, exact_game_session::POINTER_MOTION] => 6,
            [_, _] => 2,
            [_, _, _, _, _] => 5,
            _ => 8,
        };
        assert_eq!(op, expected);
        for (i, w) in words.iter().take(5).enumerate() {
            assert_eq!(
                &bytes[spans[2 * i] as usize..spans[2 * i + 1] as usize],
                w.as_bytes()
            );
        }
        assert_eq!(
            spans[10] as usize,
            bytes.len().min(at as usize + line.len() + 1)
        );
        at = spans[10];
    }
}

fn text_case(name: &str, slot: u32, other: &str, tick: u64) {
    let table = ["actions", "publications", "messagesIn", "messagesOut"][slot as usize];
    let names = [name, other];
    assert_eq!(
        check(table, names.into_iter()),
        linked::check(slot, names.into_iter())
    );
    let mut b = vec![0; 160 + 6 * name.len()];
    let n = k::gw_adopted(&mut b, b"ok", tick, tick, true, name.as_bytes()).unwrap();
    let expected = format!(
        r#"{{"outcome":"ok","tick":{tick},"hash":"{:016x}","refusal":{}}}"#,
        tick,
        escape_json(name)
    );
    assert_eq!(&b[..n as usize], expected.as_bytes());
    let mut receipt = Receipt::new();
    let mut dst = [0; 1024];
    let mut state = 0;
    for chunk in [name, other] {
        receipt.write_str(chunk).unwrap();
        state = k::gw_receipt(&mut dst, state, 0, chunk.as_bytes()).unwrap();
        assert_eq!(state, receipt.len as u32 + (u32::from(receipt.cut) << 16));
        assert_eq!(dst[..receipt.len], receipt.bytes[..receipt.len]);
    }
    assert_eq!(
        k::gw_mode(name.as_bytes()).unwrap(),
        if name == "--replay" { 1 } else { 2 }
    );
}

fn clock(bits: u64, truncated: bool) {
    let x = f64::from_bits(bits);
    let mut pair = [0; 2];
    let valid = k::gw_time(bits, truncated, &mut pair).unwrap();
    assert_eq!(valid, x.is_finite() && x >= 0.0);
    if valid {
        let now = if truncated { x.trunc() } else { x };
        assert_eq!(pair, [now.to_bits(), (now * 1e6 + 0.5) as u64]);
    }
}

fn main() {
    let mut rng = Random(SEED);
    let mut count = 0;
    for i in 0..1_000_000 {
        let start = rng.0;
        let mut name = String::new();
        for _ in 0..rng.below(6) {
            name.push_str(rng.pick(&[
                "",
                "a",
                "__proto__",
                "exact.dev/",
                "exact.dev",
                "--replay",
                "\u{feff}",
                "\t",
                "\0",
                "\u{2003}",
                "文",
                "🦊",
                "\r\n",
                "\"",
                "\\",
                "left",
                "name",
            ]));
        }
        if i % 7 == 0 {
            name.push(char::from_u32(rng.below(0x110000) as u32).unwrap_or('a'));
        }
        if i % 4096 == 0 {
            name = "a".repeat([954, 955, 956, 1023, 1024, 1025, 65505, 65506, 65507][rng.below(9)]);
        }
        let other = if i % 3 == 0 {
            name.as_str()
        } else {
            rng.pick(&["b", "left", "\n", "\u{feff}", "🦊"])
        };
        let mut raw = Vec::new();
        for _ in 0..rng.below(5) {
            raw.extend(
                rng.pick(&[
                    "", "+", "0", "00", "1", "+255", "-0", "256", "9999999", "2\t", "\r",
                ])
                .as_bytes(),
            );
            raw.extend(rng.pick(&["\t", " ", "\r\n", "\t\t", ""]).as_bytes());
            raw.extend(
                rng.pick(&["right", "", "\tleft", "\0", "🌷", "0\t1", "\r"])
                    .as_bytes(),
            );
            raw.extend(rng.pick(&["\n", "\r", "\r\n", ""]).as_bytes());
        }
        let mut controls = Vec::new();
        for _ in 0..rng.below(4) {
            controls.extend(
                rng.pick(&[
                    "",
                    "a KeyX",
                    "a KeyY",
                    "a PointerMotion",
                    "a b c d e",
                    "k a b c d e",
                    "bad",
                    " \u{2002}",
                    "\0",
                    "a\t🦊",
                ])
                .as_bytes(),
            );
            controls.extend(rng.pick(&["\n", "\r", "\r\n", "  ", "\t", ""]).as_bytes());
        }
        let mut bytes = match i % 5 {
            0 => data::encode(&name),
            1 => raw.clone(),
            2 => controls.clone(),
            _ => rng.next().to_le_bytes().repeat(rng.below(7)),
        };
        if bytes.len() >= 4 && i % 5 != 0 {
            let len = match i % 6 {
                0 => u32::MAX,
                1 => 0,
                2 => bytes.len() as u32 - 4,
                _ => rng.below(50) as u32,
            };
            bytes[..4].copy_from_slice(&len.to_le_bytes());
        }
        if i % 4 == 0 {
            for b in [&mut raw, &mut controls, &mut bytes] {
                let pos = rng.below(b.len() + 1);
                b.insert(pos, (i / 4) as u8);
            }
        }
        let tick = rng.next();
        let bits = match i % 257 {
            0 => 0,
            1 => 1 << 63,
            2 => f64::MAX.to_bits(),
            _ => tick,
        };
        let result = std::panic::catch_unwind(|| {
            wire(&bytes);
            parse_actions(&raw);
            binding(&controls);
            text_case(&name, i % 4, other, tick);
            clock(bits, i % 2 == 0);
        });
        if let Err(e) = result {
            eprintln!("first differing case {i} seed {start:#x} bytes {bytes:?} actions {raw:?} controls {controls:?} name {name:?} other {other:?} tick {tick} bits {bits:#x}");
            std::panic::resume_unwind(e);
        }
        count += 1;
    }
    println!(
        "{count} cases each: adopt seed omit actions binding validate adopted receipt mode time"
    );
}
