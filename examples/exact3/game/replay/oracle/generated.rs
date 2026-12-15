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
            .map(|c| (c.encode(), format!("{c:?}")))
            .map_err(|e| (e.to_string(), e.into_fragment()));
        let result = Port::$method(&value)
            .map(|c| (c.encode(), format!("{c:?}")))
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
    let hex: String = include_str!("legacy-input.capsule.hex")
        .split_whitespace()
        .collect();
    let good: Vec<_> = (0..hex.len())
        .step_by(2)
        .map(|n| u8::from_str_radix(&hex[n..n + 2], 16).unwrap())
        .collect();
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
