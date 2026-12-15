// Seed valid grammars with the stock fixtures. Preserve nested structs
// while perturbing tags, counts, contents, instruction and part boundaries.
use super::*;
mod native {
    include!(concat!(env!("S"), "/abi/gm.rs"));
}
fn exercise(op: u32, input: &[u8]) {
    let mut seed = 0x7e17_fc01u32 ^ op;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut out = vec![0; input.len() * 3 + 1024];
    let mut buf = Vec::new();
    let mut accepted = 0;
    let mut refused = 0;
    for i in 0..1_000_000 {
        buf.clear();
        buf.extend_from_slice(input);
        let p = random() % input.len();
        let v = random() as u32;
        match i % 10 {
            0 => buf.truncate(p),
            1 => buf.extend(v.to_le_bytes()),
            2 | 3 => {
                let field = &mut buf[p..(p + 8).min(input.len())];
                let n = [0, 1, 2, 255, 1 << 32, u64::MAX][random() % 6];
                field.copy_from_slice(&n.to_le_bytes()[..field.len()]);
            }
            4 if op == 21 => {
                let name = format!("{}\n\0{}\u{558}", v, i);
                buf = extra::fixture_library::listing(&[("", 0), (&name, i as u8)]);
            }
            4 if op == 11 || op == 12 => {
                let start = (p / 4).max(5) * 4;
                buf.truncate(start);
                buf.extend(common::words(&[
                    ((v % 10) << 16) | [15, 16, 17, 11, 0xffff][random() % 5],
                    5,
                    17,
                    v,
                    1,
                    2,
                ]));
            }
            _ => {
                buf[p] = i as u8;
                let q = random() % input.len();
                buf[q] ^= v as u8;
                if i % 3 == 0 {
                    buf[random() % input.len()] = [0, 10, 0x80, 0xc0, 0xff][random() % 5];
                }
            }
        }
        let cfg = if op == 8 { (v >> 16) % 4 } else { 0 };
        if op == 8 && i % 3 == 0 && buf.len() >= 20 {
            let sum = container_checksum(&buf);
            buf[4..20].copy_from_slice(&sum);
        }
        if op == 11 || op == 12 {
            buf.truncate(buf.len() / 4 * 4);
        }
        let (status, bytes) = match reference(op, cfg, &buf) {
            Ok(b) => {
                accepted += 1;
                (0u64, b)
            }
            Err(e) => {
                refused += 1;
                (1u64, e.into_bytes())
            }
        };
        let want = (status << 32) | bytes.len() as u64;
        let got = native::gm_call(op, cfg, &buf, &mut out);
        if got != Ok(want) || out[..bytes.len()] != bytes {
            panic!(
                "op {op} cfg {cfg} case {i} input {buf:02x?} expected {want} {bytes:?} got {got:?} {:?}",
                &out[..bytes.len()]
            );
        }
    }
    println!("generated op {op} accepted {accepted} refused {refused}");
}
pub fn run() {
    for op in [8, 11, 12, 21, 25, 27, 29] {
        let seed = match op {
            25 | 27 | 29 => reference(op - 1, 0, &extra::fixture(op - 1)).unwrap(),
            21 => extra::fixture_library::listing(&[("vertex", 0), ("frag", 1)]),
            11 | 12 => common::words(&[
                0x07230203,
                0x10000,
                0,
                8,
                0,
                2 << 16 | 17,
                9,
                5 << 16 | 15,
                5,
                1,
                0x6e69616d,
                0,
                6 << 16 | 16,
                1,
                17,
                1,
                2,
                3,
            ]),
            _ => extra::fixture(op),
        };
        exercise(op, &seed);
    }
}
