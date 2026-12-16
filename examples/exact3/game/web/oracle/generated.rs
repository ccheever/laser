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
#[path = "web_wide.in"]
mod wide;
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
    let mut split = [0; 3];
    assert_eq!(wide::header(bytes, usize::BITS == 32, &mut split), code);
    if code == 0 {
        assert_eq!(split, parts)
    }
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
    let streamed = wide::actions(bytes, 5 + bytes.len() % 17);
    assert_eq!(streamed, std::str::from_utf8(bytes).ok().map(actions));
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
    let mut dst = Vec::new();
    wide::adopted(&mut dst, "ok", tick, tick, Some(name));
    assert_eq!(dst, expected.as_bytes());
    dst.clear();
    wide::holding(&mut dst, slot as u8, name);
    assert_eq!(dst, format!("{slot}\t{name}\n").as_bytes());
    assert_eq!(
        linked::part(0, true, name, "").unwrap(),
        format!("{name:?}")
    );
    let mut state = [0; 2];
    let code = k::gw_segment(
        slot,
        name.len() as u64,
        true,
        true,
        false,
        name.as_bytes(),
        &mut state,
    )
    .unwrap();
    let got = if code == 0 {
        Ok(())
    } else {
        Err(linked::reason(code, slot, name))
    };
    assert_eq!(got, check(table, [name].into_iter()));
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

#[path = "web_event.in"]
mod event;
#[path = "web_holding.in"]
mod holding;
fn damage(bytes: &mut Vec<u8>, x: u64, i: usize) {
    let n = bytes.len();
    let at = (x as usize) % n.max(1);
    match i % 13 {
        0 => bytes.truncate(at),
        1 => bytes.push(255),
        2 if n > 0 => bytes[at] ^= 255,
        3 if n >= 4 => {
            let p = at.min(n - 4);
            bytes[p..p + 4].fill(255);
        }
        4 if n > 0 => bytes[at] = x.to_be_bytes()[0],
        5 => bytes.clear(),
        _ => {}
    }
}

fn event_case(i: usize, name: &str, x: u64) {
    use exact_game_core::{
        Inbound, InputEvent, InputKind::*, LookPart, Pointer as Point, PointerPhase, Ray, Tick,
    };
    let axis = |v: usize| {
        f32::from_bits(match v % 11 {
            0 => 0,
            1 => 1 << 31,
            2 => 0x7f800000,
            3 => 0xff800000,
            4 => 0x7fc00010,
            5 => 1,
            _ => x.rotate_left(v as u32) as u32,
        })
    };
    let point = Point {
        position: [x as i32, -7],
        view_size: [x as u32, 0],
        view: (x >> 32) as u32,
        phase: [
            PointerPhase::Down,
            PointerPhase::Move,
            PointerPhase::Up,
            PointerPhase::Cancel,
        ][x as usize % 4],
        ray: (x & 8 != 0).then_some(Ray {
            origin: [0, 1, -1],
            direction: [i32::MIN, x as i32, 0],
        }),
    };
    let kind = match i % 7 {
        0 => Pressed(name.into()),
        1 => Released(name.into()),
        2 => Axis(name.into(), [axis(i), axis(i + 3)]),
        3 => Pointer(point),
        4 => Arguments(name.as_bytes().to_vec()),
        5 => Message(Inbound {
            topic: name.into(),
            payload: x.to_le_bytes().to_vec(),
        }),
        _ => Content {
            resource: x,
            digest: !x,
        },
    };
    let input = InputEvent {
        at: Tick(x),
        player: Player(x as u8),
        kind,
    };
    let values = vec![input.clone(); i % 4];
    assert_eq!(
        holding::snapshot(&values).unwrap(),
        data::encode(&values),
        "{input:?}"
    );
    let mut bytes = data::encode(&input);
    if i % 17 == 0 {
        bytes[9..13].copy_from_slice(&((i % 256) as u32).to_le_bytes());
    }
    damage(&mut bytes, x, i);
    let expected = data::decode::<InputEvent>(&bytes);
    let actual = event::decode(&bytes).map(|e| event::project(e, &bytes));
    let bits = |v: &InputEvent| {
        if let Axis(_, a) = &v.kind {
            Some(a.map(f32::to_bits))
        } else {
            None
        }
    };
    assert_eq!(
        expected.as_ref().ok().and_then(bits),
        actual.as_ref().ok().and_then(bits),
        "{bytes:?}"
    );
    assert_eq!(
        expected.map(|v| data::encode(&v)),
        actual.map(|v| data::encode(&v)),
        "{bytes:?}"
    );

    let mut look = x.to_le_bytes().repeat(2);
    let count = (x % 4) as u32;
    look.extend(count.to_le_bytes());
    for j in 0..count {
        look.extend(x.rotate_left(j).to_le_bytes().repeat(2));
        look.extend(data::encode(&x.to_le_bytes().to_vec()));
        look.extend(data::encode(&name.to_owned()));
    }
    damage(&mut look, x.rotate_left(11), i + 2);
    let code = k::gw_look(&look).unwrap();
    let actual = (code != 0).then(|| event::error(code as u32, (code >> 32) as usize, 0));
    assert_eq!(actual, LookPart::decode(&look).err(), "{look:?}");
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
            3 => f64::INFINITY.to_bits(),
            4 => f64::NEG_INFINITY.to_bits(),
            5 => f64::NAN.to_bits(),
            6 => 1,
            _ => tick,
        };
        let result = std::panic::catch_unwind(|| {
            event_case(i as usize, &name, tick);
            frame_case(i as usize, tick);
            physical_case(i as usize, &name, tick);
            placement_case(i as usize, bits, tick);
            axis_case(i as usize, tick as u32);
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
        "{count} cases each: adopt seed omit actions binding validate adopted receipt mode time event look frame physical holding placement axis header lines segment labels json_chunks holding_chunks"
    );
}

#[path = "web_frame.in"]
mod frame;
fn frame_case(i: usize, x: u64) {
    use exact_gpu_device::{BufferDesc, BufferUsage, Command::*, Frame, Handle, Span};
    let mut commands = vec![];
    if i % 3 == 0 {
        commands.push(EndRenderPass);
    }
    if i % 5 == 0 {
        commands.push(DispatchWorkgroups(x as u32, 0, u32::MAX));
    }
    if i % 7 == 0 {
        commands.push(Draw(
            Span {
                start: 0,
                end: x as u32,
            },
            Span { start: 1, end: 3 },
        ));
    }
    if i % 4 == 0 {
        commands.push(CreateBuffer(
            Handle::new(1, 2),
            BufferDesc {
                size: x,
                usage: BufferUsage(x as u32),
            },
        ));
    }
    let frame = Frame {
        commands,
        bytes: x.to_le_bytes().repeat(i % 11),
    };
    let mut words = frame::project(&frame);
    let mut bytes = vec![0; words.len() * 8 + 32];
    let live = x & 1 != 0;
    let result = k::gw_encode(&mut words, &mut bytes, live, false).unwrap();
    let mut expected = vec![];
    if live {
        frame.encode_live(&mut expected);
    } else {
        expected = exact_gpu_device::encode(&frame);
    }
    assert_eq!(result.length as usize, expected.len(), "{frame:?}");
    assert_eq!(&bytes[..expected.len()], expected, "{frame:?}");
    assert_eq!(result.staged, u32::from(i % 4 == 0));
    assert_eq!(result.arena as usize, frame.bytes.len());
}

fn physical_case(i: usize, name: &str, x: u64) {
    use exact_game_web::devices::Physical;
    let sample = Physical {
        keys: vec![name.into(); i % 3],
        actions: vec![name.into(); i % 2],
        buttons: vec![(i % 6) as u32; i % 5],
        pads: vec![[x as u32, (x >> 32) as u32]; i % 4],
    };
    let mut bytes = data::encode(&sample);
    damage(&mut bytes, x, i);
    let status = k::gw_sample(&bytes, 0, &mut []).unwrap();
    let count = (status >> 8) as usize;
    let code = (status & 255) as u32;
    let expected = match data::decode::<Physical>(&bytes) {
        Ok(v) => v,
        Err(e) => {
            assert_ne!(code, 0, "{bytes:?}");
            assert_eq!(event::error(code, count, 0), e, "{bytes:?}");
            return;
        }
    };
    if expected.buttons.iter().any(|b| *b >= 5) {
        assert_eq!(code, 10, "{bytes:?}");
        return;
    }
    assert_eq!(code, 0, "{bytes:?}");
    let mut rows = vec![k::WebControl::default(); count];
    assert_eq!(status, k::gw_sample(&bytes, 0, &mut rows).unwrap());
    let mut rows = rows.into_iter();
    for (op, values) in [(1, expected.keys), (2, expected.actions)] {
        for value in values {
            let r = rows.next().unwrap();
            assert_eq!(op, r.op);
            assert_eq!(
                &bytes[r.first as usize..][..r.second as usize],
                value.as_bytes()
            );
        }
    }
    for button in expected.buttons {
        let r = rows.next().unwrap();
        assert_eq!((r.op, r.first), (3, button));
    }
    for [index, bits] in expected.pads {
        let r = rows.next().unwrap();
        assert_eq!((r.op, r.first, r.second), (4, index, bits));
        for j in 0..exact_game_session::GamepadButton::ALL.len() {
            if bits & (1 << j) != 0 {
                let b = rows.next().unwrap();
                assert_eq!((b.op, b.first, b.second), (5, index, j as u32));
            }
        }
    }
    assert!(rows.next().is_none());
}

// Exercise rebasing and stable ordering, including unordered enqueue_deferred
// timestamps. The next open tick and the clamp derive from the real host.
fn placement_case(i: usize, began: u64, random: u64) {
    use exact_game_host::{place, HostTime};
    use std::num::NonZeroU32;
    let stamp = |j: usize| match j % 19 {
        0 => 0,
        1 => 1 << 63,
        2 => f64::INFINITY.to_bits(),
        3 => f64::NEG_INFINITY.to_bits(),
        4 => f64::NAN.to_bits(),
        5 => 1,
        6 => began,
        _ => random.rotate_left(j as u32),
    };
    let stamps = [stamp(i), stamp(i + 7)];
    let mut rows = [k::WebItem::default(); 2];
    let mut order = [0; 2];
    let mut times = [0; 2];
    for (n, &bits) in stamps.iter().enumerate() {
        assert_eq!(
            k::gw_enqueue(
                &mut rows[..=n],
                bits,
                &Default::default(),
                &Default::default(),
                true
            )
            .unwrap(),
            n as u32
        );
    }
    assert_eq!(k::gw_prepare(&rows, &mut times, &mut order).unwrap(), 2);
    assert_eq!(times, stamps);
    let first = usize::from(f64::from_bits(times[0]) > f64::from_bits(times[1]));
    assert_eq!(order, [first as u32, 1 - first as u32]);
    let age = ((f64::from_bits(began) - f64::from_bits(times[first])).max(0.0) * 1e6 + 0.5) as u64;
    let hz = (random as u32) % 241;
    let ticks = ((random >> 32) as u8).max(1);
    let placed = place(
        HostTime(age),
        NonZeroU32::new(hz.max(1)).unwrap(),
        ticks,
        HostTime(0),
    )
    .unwrap();
    let mut state = k::WebDrive::default();
    let effect = k::gw_drive(
        &mut rows,
        &order,
        &mut state,
        ticks.into(),
        hz,
        began,
        false,
        false,
        0,
        0,
    )
    .unwrap();
    assert_eq!(effect, if placed.offset == 1 { 4 } else { 2 }, "{times:?}");
    assert_eq!(state.clamps, u64::from(placed.clamped));
    assert_eq!(state.consumed, u64::from(placed.offset == 1));
}
fn axis_case(i: usize, random: u32) {
    let x = match i % 29 {
        0 => 0,
        1 => 1 << 31,
        2 => f32::INFINITY.to_bits(),
        3 => f32::NEG_INFINITY.to_bits(),
        4 => f32::NAN.to_bits(),
        5 => 1,
        _ => random,
    };
    let code = i as u32 % 8;
    let d = k::WebDevice {
        op: 14,
        code,
        x: x.into(),
        ..Default::default()
    };
    let valid = exact_game_session::GamepadAxis::ALL
        .get(code as usize)
        .is_some()
        && f32::from_bits(x).is_finite();
    assert_eq!(
        k::gw_signal(&d, &[]).unwrap(),
        if valid { 0 } else { 4 },
        "{d:?}"
    );
}
