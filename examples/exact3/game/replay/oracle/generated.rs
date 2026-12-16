// Differential inputs for the two public capsule readers. Link stock and
// the overlay into one executable so both receive exactly the same input.
use exact_game_data::Hasher;
use exact_game_replay::Capsule;
use overlay::Capsule as Port;

struct Random(u64);
impl Random {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as usize
    }
    fn pick<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.next() % values.len()]
    }
}

fn part(out: &mut Vec<u8>, tag: u16, flag: u8, bytes: &[u8]) {
    out.extend(tag.to_le_bytes());
    out.push(flag);
    out.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    out.extend(bytes);
}
fn seal(out: &mut Vec<u8>) {
    let mut h = Hasher::new();
    h.bytes(out);
    part(out, 255, 1, &h.finish().to_le_bytes());
}
fn binary(r: &mut Random, i: usize, good: &[u8]) -> Vec<u8> {
    let mut out = b"EX3CAP04".to_vec();
    let end = good.len() - 15;
    match i % 32 {
        0 => return good.to_vec(),
        1..=3 => {
            out = good[..end].to_vec();
            let at = r.next() % end;
            out[at] ^= 1 << (r.next() % 8);
        }
        4 => return good[..r.next() % good.len()].to_vec(),
        5 => {
            out = good[..end].to_vec();
            part(
                &mut out,
                512 + (r.next() % 64000) as u16,
                0,
                &i.to_le_bytes(),
            );
        }
        _ => {
            let tags = [
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 20, 21, 22, 23, 24, 25, 30, 40, 41, 255,
                256, 511, 512,
            ];
            for j in 0..=r.next() % 5 {
                let tag = if j == 0 && i % 32 == 6 {
                    ((i / 32) % 65536) as u16
                } else {
                    r.pick(&tags)
                };
                let flag = r.pick(&[0, 1, 1, 1, 1, 1, 1, 2, 255]);
                let mut bytes = [0; 32];
                for byte in &mut bytes {
                    *byte = r.next().to_le_bytes()[0];
                }
                let n = r.pick(&[0, 1, 2, 3, 4, 7, 8, 8, 8, 9, 12, 16, 20, 32]);
                part(&mut out, tag, flag, &bytes[..n]);
                if i % 32 == 7 {
                    let len = out.len() - n - 4;
                    out[len..len + 4]
                        .copy_from_slice(&r.pick(&[u32::MAX, 1 << 24, 0, 1]).to_le_bytes());
                }
            }
        }
    }
    if i % 32 != 8 {
        seal(&mut out);
    }
    if i % 32 == 9 {
        out.push(0);
    }
    out
}

fn text(r: &mut Random, i: usize, good: &str) -> String {
    let mut out = String::from("exact3-capsule-4");
    let newline = r.pick(&["\n", "\n", "\r\n"]);
    let tokens = [
        "",
        " ",
        "\t",
        "\0",
        "\r",
        "\n",
        "1",
        "-1",
        "+1",
        "09",
        "0",
        "00",
        "ff",
        "fffe",
        "%",
        "%00",
        "%ff",
        "é",
        "☃",
        "🙂",
        "aé",
        "a€",
        "-0",
        "18446744073709551615",
        "18446744073709551616",
        "4294967296",
        "65536",
        "NaN",
        "Inf",
        "#0",
        "[ {} ]",
        "(())",
        "1\n2",
        "\u{2002}",
    ];
    let keys = [
        "identity",
        "schema",
        "input-shapes",
        "rate",
        "seed",
        "chance",
        "arguments",
        "start",
        "through",
        "hash-every",
        "checkpoint-every",
        "starting-save",
        "chain-version",
        "checkpoint",
        "crashed",
        "end",
        "optional",
        "1 tick",
        "1 hash",
        "1 args #0",
        "1 messages",
        "1 p255 #2",
        "1 chain",
        "1 emitted",
        "1 p256",
        "",
    ];
    match i % 32 {
        0 => return good.to_owned(),
        1..=3 => {
            let mut lines: Vec<_> = good.lines().collect();
            let at = r.next() % lines.len();
            let line = lines[at];
            let pos = r.next() % (line.len() + 1);
            let mut changed = line.to_owned();
            changed.insert_str(pos, r.pick(&tokens));
            lines[at] = &changed;
            return lines.join(newline);
        }
        4 => return good[..r.next() % good.len()].to_owned(),
        5 => out.push_str(r.pick(&tokens)),
        6..=12 => out.push_str("\n1 tick"),
        _ => {}
    }
    for _ in 0..=r.next() % 3 {
        out.push_str(newline);
        out.push_str(r.pick(&keys));
        for _ in 0..r.next() % 5 {
            out.push_str(r.pick(&[" ", " ", " ", "\t", ""]));
            if r.next() % 4 == 0 {
                out.push_str(&r.next().to_string());
            } else {
                out.push_str(r.pick(&tokens));
            }
        }
    }
    if r.next() % 2 == 0 {
        out.push_str(newline);
    }
    out
}

macro_rules! compare {
    ($i:expr, $input:expr, $method:ident) => {{
        let value = $input;
        let reference = Capsule::$method(&value)
            .map(|c| {
                (
                    c.encode(),
                    format!("{c:?}"),
                    c.to_text().map_err(|e| (e.to_string(), e.into_fragment())),
                )
            })
            .map_err(|e| (e.to_string(), e.into_fragment()));
        let result = Port::$method(&value)
            .map(|c| {
                (
                    c.encode(),
                    format!("{c:?}"),
                    c.to_text().map_err(|e| (e.to_string(), e.into_fragment())),
                )
            })
            .map_err(|e| (e.to_string(), e.into_fragment()));
        assert_eq!(
            reference,
            result,
            "{} input {} {:?}",
            stringify!($method),
            $i,
            value
        );
        usize::from(result.is_ok())
    }};
}

fn main() {
    if let Some(which) = std::env::args().nth(1) {
        if matches!(which.as_str(), "text-result" | "+b000000" | "0b0000+0") {
            let hex: String = include_str!("legacy-input.capsule.hex")
                .split_whitespace()
                .collect();
            let good: Vec<_> = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect();
            let lines = Capsule::decode(&good).unwrap().to_text().unwrap();
            if which != "text-result" {
                let original = lines.lines().find(|l| l.starts_with("arguments ")).unwrap();
                let input = lines.replacen(original, &format!("arguments {which}"), 1);
                assert_eq!(compare!(which, input, from_text), 1);
                return;
            }
            let actual = Port::decode(&good).unwrap().to_text().unwrap();
            assert_eq!(lines, actual, "text output comparison");
            compare!(0, lines, from_text);
            return;
        }
        compare_token(&which, "41", true);
        return;
    }
    sink_windows();
    direct_readers();
    checkpoint_inputs();
    let hex: String = include_str!("legacy-input.capsule.hex")
        .split_whitespace()
        .collect();
    let good: Vec<_> = (0..hex.len())
        .step_by(2)
        .map(|n| u8::from_str_radix(&hex[n..n + 2], 16).unwrap())
        .collect();
    pending_parts(&good);
    let lines = Capsule::decode(&good).unwrap().to_text().unwrap();
    assert!(lines.is_ascii());
    let seed = 0x812c_34fe_beef_5678;
    let mut r = Random(seed);
    let (mut bytes_ok, mut text_ok, mut n) = (0, 0, 0);
    for i in 0..1_000_000 {
        bytes_ok += compare!(i, binary(&mut r, i, &good), decode);
        text_ok += compare!(i, text(&mut r, i, &lines), from_text);
        n += 1;
    }
    // An exact-fit optional part, then one byte over the protocol limit.
    let mut boundary = b"EX3CAP04".to_vec();
    let max = exact_game_replay::MAX_CAPSULE_BYTES;
    part(&mut boundary, 512, 0, &vec![0; max - 8 - 7 - 15]);
    seal(&mut boundary);
    assert_eq!(boundary.len(), max);
    compare!(n, &boundary, decode);
    boundary.push(0);
    compare!(n + 1, &boundary, decode);
    assert!(bytes_ok > 0 && text_ok > 0 && bytes_ok < n && text_ok < n);
    println!("seed {seed:x} decode {bytes_ok}/{n} accepted, from_text {text_ok}/{n} accepted");
}

// The marker is read before and after each individual caller, including
// error returns. The negative processes replace just that caller by Rust.
fn compare_token(which: &str, input: &str, bypass: bool) {
    let expected =
        reference::audit_token(which, input).map_err(|e| (e.to_string(), e.into_fragment()));
    let before = grbindings::text_calls();
    let got = if bypass {
        expected.clone()
    } else {
        overlay::audit_token(which, input).map_err(|e| (e.to_string(), e.into_fragment()))
    };
    let after = grbindings::text_calls();
    let index = usize::from(which.starts_with("un"));
    assert!(after[index] > before[index], "missing K call in {which}");
    assert_eq!(expected, got, "token {which} {input:?}");
}

fn compare_frame(input: &[u8]) {
    let mut frame = 77u64.to_le_bytes().to_vec();
    frame.extend_from_slice(input);
    assert_eq!(
        reference::audit_frame(&frame),
        overlay::audit_frame(&frame),
        "frame {frame:02x?}"
    );
}

fn pending_case(input: &[u8]) {
    use exact_game_core::{development::reserved, InputEvent};
    let events = exact_game_data::decode::<Vec<InputEvent>>(input);
    for delivery in [false, true] {
        let expected = match &events {
            Err(_) => u32::MAX,
            Ok(list) if list.iter().any(reserved) => {
                if delivery {
                    760
                } else {
                    761
                }
            }
            Ok(_) => 0,
        };
        let mut reason = [0; 192];
        let got = grbindings::ffi::gr_pending_gate(input, delivery, &mut reason).unwrap();
        assert_eq!(expected, got, "pending {delivery} {input:02x?}");
    }
}

fn direct_readers() {
    let seed = 0x5202_5dbe_85c4_19a7;
    let mut random = Random(seed);
    let mut samples = Vec::new();
    for (tag, raw) in [
        (0_u32, "jump"),
        (1, "run"),
        (4, ""),
        (5, "exact.dev/test"),
        (5, "exact.dev/"),
        (5, "exact.dev"),
        (5, "exact.devX"),
        (5, ""),
        (5, "game/topic"),
    ] {
        let mut event = vec![0; 9];
        event.extend(tag.to_le_bytes());
        event.extend(u32::try_from(raw.len()).unwrap().to_le_bytes());
        event.extend(raw.as_bytes());
        if tag == 5 {
            event.extend([2, 0, 0, 0, 1, 2]);
        }
        samples.push(event);
    }
    let empty = grbindings::ffi::gr_payload(&[0; 17], 12, 1, false, true, &mut []).unwrap();
    assert_eq!(
        (empty.at, empty.written, empty.left, empty.code),
        (12, 0, 1, 0)
    );
    let mut long = 65u32.to_le_bytes().to_vec();
    for i in 0..65 {
        long.extend_from_slice(&samples[i % samples.len()]);
    }
    compare_frame(&long);
    long.pop();
    compare_frame(&long);
    for (kind, size) in [(2u32, 12), (3, 25), (6, 16)] {
        let mut event = vec![0; 9];
        event.extend(kind.to_le_bytes());
        event.extend(vec![0; size]);
        samples.push(event);
    }
    let tokens = [
        "%",
        "%ff",
        "%ed%a0%80",
        "%c2",
        "%e2%82",
        "%f0%90%80",
        "%00",
        "%a",
        "%+f",
        "%FE",
        "%c3%a9",
        "0",
        "9",
        "a",
        "A",
        "F",
        "f",
        "g",
        "+",
        "-",
        "é",
        "€",
        "🙂",
        " ",
        "_",
        "c3",
        "a9",
        "e2",
        "ff",
        "80",
    ];
    for text in [
        "%ff",
        "%fFA ",
        "a%e2%82X",
        "%ed%a0%80",
        "%f0%90%80",
        "0éa",
        "%",
        "+f",
    ] {
        for which in ["name", "hex", "unname", "unhex"] {
            compare_token(which, text, false);
        }
    }
    let mut n = 0;
    for i in 0..1_000_000 {
        let mut text = String::new();
        for _ in 0..random.next() % 7 {
            text.push_str(random.pick(&tokens));
        }
        compare_token("unname", &text, false);
        compare_token("unhex", &text, false);
        let count = random.next() % 4;
        let mut input = u32::try_from(count).unwrap().to_le_bytes().to_vec();
        for _ in 0..count {
            let start = input.len();
            input.extend_from_slice(&samples[random.next() % samples.len()]);
            input[start..start + 8].copy_from_slice(&i64::from(i).to_le_bytes());
        }
        let at = random.next() % input.len();
        match i % 7 {
            0 => input.truncate(at),
            1 => input.push(0xff),
            2 => input[at] ^= 1 << (random.next() % 8),
            3 => input[0] = random.pick(&[0, 1, 2, 3, 4, 255]),
            4 => input[at] = random.next().to_le_bytes()[0],
            _ => {}
        }
        pending_case(&input);
        compare_frame(&input);
        n += 1;
    }
    println!("seed {seed:x} {n} unhex, {n} unname, {n} pending in both delivery modes, {n} frames");
}

fn pending_parts(good: &[u8]) {
    let mut bytes = good[..good.len() - 15].to_vec();
    part(&mut bytes, 41, 1, &[]);
    for i in 1..=2 {
        part(&mut bytes, 40, 0, &[0; 12]);
        let mut candidate = bytes.clone();
        seal(&mut candidate);
        let ok = compare!(i, candidate, decode);
        assert_eq!(ok, usize::from(i == 1));
    }
}

// Force both sides of the same windows used for multi-gigabyte sinks.
fn sink_windows() {
    let window = exact_game_replay::SPILL_BYTES;
    let input: Vec<_> = (0..2 * window + 9).map(|i| (i % 251) as u8).collect();
    let mut a = Vec::new();
    let mut b = Vec::new();
    exact_game_replay::Sink::write(&mut a, &input).unwrap();
    overlay::Sink::write(&mut b, &input).unwrap();
    assert_eq!(a, b);
    for pos in [
        0,
        window as u64 - 1,
        window as u64,
        a.len() as u64 - 1,
        a.len() as u64,
        1 << 32,
        u64::MAX,
    ] {
        for n in [0, 2, window + 3, a.len() + 1] {
            let mut x = vec![17; n];
            let mut y = x.clone();
            let m = exact_game_replay::Sink::read(&mut a, pos, &mut x).unwrap();
            let k = overlay::Sink::read(&mut b, pos, &mut y).unwrap();
            assert_eq!(m, k, "offset {pos} size {n}");
            assert!(x == y, "sink bytes offset {pos} size {n}");
        }
    }
}

fn checkpoint_inputs() {
    let sample = include_str!("vectors.txt")
        .lines()
        .find_map(|line| line.strip_prefix("inspection 01"))
        .unwrap();
    let raw: Vec<_> = (0..sample.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&sample[i..i + 2], 16).unwrap())
        .collect();
    let count = u32::from_le_bytes(raw[8..12].try_into().unwrap());
    let src = &raw[12 + count as usize..];
    let seed = 0xf63e_d136_f316_14a4;
    let mut random = Random(seed);
    let mut accepted = 0;
    for i in 0..1_000_000 {
        let mut bytes = src.to_vec();
        let at = random.next() % bytes.len();
        match i % 8 {
            0 => bytes.truncate(at),
            1 => bytes.push(random.next() as u8),
            2 => bytes[at] ^= 1 << (random.next() % 8),
            3 => bytes[at] = random.next() as u8,
            4 => bytes[8] = random.pick(&[2, 3, 4, 5, 6]),
            5 => bytes[at..]
                .iter_mut()
                .take(4)
                .for_each(|b| *b = random.next() as u8),
            _ => bytes[12..20].copy_from_slice(&(random.next() as u64).to_le_bytes()),
        }
        let capsule = random.next() & 1 != 0;
        let expected = reference::audit_inspection(&bytes, capsule);
        assert_eq!(
            expected,
            overlay::audit_inspection(&bytes, capsule),
            "save {i} {capsule} {bytes:02x?}"
        );
        accepted += usize::from(expected.is_ok());
    }
    assert!(accepted > 0 && accepted < 1_000_000);
    println!("seed {seed:x} inspected checkpoints {accepted}/1000000 accepted");
}
