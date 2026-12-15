mod k {
    include!(env!("BINDINGS"));
}
use std::io::{BufReader, Read};
struct Records(BufReader<std::fs::File>);
impl Records {
    fn open(path: &str) -> Self {
        Self(BufReader::new(std::fs::File::open(path).unwrap()))
    }
    fn num<const N: usize>(&mut self) -> [u8; N] {
        let mut a = [0; N];
        self.0.read_exact(&mut a).unwrap();
        a
    }
    fn bytes(&mut self) -> Vec<u8> {
        let len = u32::from_le_bytes(self.num()) as usize;
        let mut data = vec![0; len];
        self.0.read_exact(&mut data).unwrap();
        data
    }
    fn end(&mut self) -> bool {
        use std::io::BufRead;
        self.0.fill_buf().unwrap().is_empty()
    }
}
fn put(buf: &mut Vec<u8>, s: &[u8]) {
    buf.extend((s.len() as u32).to_le_bytes());
    buf.extend(s)
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut r = Records::open(&format!("{mode}.bin"));
    let mut i = 0;
    let mut refused = 0;
    let mut defects = 0;
    let mut dst = vec![];
    let mut rows = vec![];
    let mut blocks = vec![];
    let mut name = vec![];
    let mut expr = vec![];
    let mut rules = vec![];
    let mut invalid = 0;
    for byte in 0..=255 {
        for tail in [vec![], vec![0x80], vec![0x80, 0x80], vec![0x80, 0x80, 0x80]] {
            let mut raw = vec![byte];
            raw.extend(tail);
            if std::str::from_utf8(&raw).is_ok() {
                continue;
            }
            if mode == "lengths" {
                assert_eq!(
                    k::web_styles_reads(
                        0,
                        &raw,
                        &mut [0; 4],
                        &mut [0; 12],
                        &mut [0; 16],
                        &mut [0; 2]
                    )
                    .unwrap(),
                    -2
                );
                invalid += 1;
            } else if mode == "frames" {
                let mut packet = vec![1];
                put(&mut packet, &raw);
                assert_eq!(
                    k::web_keyframes_emit(&packet, &[0; 8], &mut [0.; 512], &mut [0; 16]).unwrap(),
                    -2
                );
                for name in [true, false] {
                    let mut pair = vec![];
                    if !name {
                        put(&mut pair, b"")
                    }
                    put(&mut pair, &raw);
                    if name {
                        put(&mut pair, b"")
                    }
                    assert_eq!(
                        k::web_keyframes_emit(&[], &pair, &mut [], &mut [0; 16]).unwrap(),
                        -2
                    );
                }
                invalid += 3;
            }
        }
    }
    let mut error = [0; 160];
    if mode == "options" {
        let n = k::web_styles_option_error(&mut error).unwrap();
        assert_eq!(&error[..n as usize],b"root background option can be restored by a browser visit; use explicit literal color alternatives");
    }
    while !r.end() {
        let s = r.bytes();
        match mode.as_str() {
            "lengths" => {
                let expected = [u32::from_le_bytes(r.num()), u32::from(r.num::<1>()[0])];
                let text = r.bytes();
                blocks.resize(s.len(), 0);
                name.resize(s.len() * 3, 0);
                dst.resize(3 * s.len() + 128, 0);
                let mut facts = [0; 2];
                let n = k::web_styles_reads(0, &s, &mut blocks, &mut name, &mut dst, &mut facts)
                    .unwrap();
                if expected[1] & 4 != 0 {
                    refused += 1
                }
                if facts != expected || n != text.len() as i64 || dst[..text.len()] != text {
                    if defects < 12 {
                        eprintln!(
                            "case {i} {:?}: Rust {expected:?} {:?} K {facts:?} {n} {:?}",
                            String::from_utf8_lossy(&s),
                            String::from_utf8_lossy(&text),
                            String::from_utf8_lossy(&dst[..n.max(0) as usize])
                        )
                    }
                    defects += 1;
                }
            }
            "options" => {
                let [end, restored] = r.num::<2>();
                let expected = i32::from_le_bytes(r.num()) as i64;
                let id = k::web_styles_payload(
                    0,
                    &[1, 4, 2, 0, 0, 0],
                    &[],
                    if restored == 1 { &[0] } else { &[] },
                    &[end.into(), s.len() as u32],
                    &s,
                )
                .unwrap();
                if expected < 0 {
                    refused += 1
                }
                if id != expected {
                    if defects < 12 {
                        eprintln!(
                            "case {i} {s:?}, end {end}, restore {restored} Rust {expected} K {id}"
                        )
                    }
                    defects += 1;
                }
            }
            "frames" => {
                let a = r.bytes();
                let b = r.bytes();
                let expected = r.bytes();
                expr.clear();
                rules.clear();
                expr.push(1);
                put(&mut expr, &s);
                for part in [&a[..], b"a", &b, b"b"] {
                    put(&mut rules, part);
                }
                rows.resize(
                    k::web_styles_animation_room(expr.len() as u32).unwrap() as usize,
                    0.,
                );
                dst.resize(expected.len(), 0);
                let n = k::web_keyframes_emit(&expr, &rules, &mut rows, &mut dst).unwrap();
                if expected.is_empty() {
                    refused += 1
                }
                if n != expected.len() as i64 || dst != expected {
                    if defects < 12 {
                        eprintln!(
                            "case {i} {:?} names {:?} {:?} Rust {:?} K {n} {:?}",
                            String::from_utf8_lossy(&s),
                            String::from_utf8_lossy(&a),
                            String::from_utf8_lossy(&b),
                            String::from_utf8_lossy(&expected),
                            String::from_utf8_lossy(&dst)
                        )
                    }
                    defects += 1;
                }
            }
            _ => panic!(),
        }
        i += 1;
    }
    assert!(i >= 1_000_000);
    println!("{{\"inputs\":{i},\"invalid_utf8\":{invalid},\"absent_or_refused\":{refused},\"differences\":{defects}}}");
    assert_eq!(defects, 0, "{mode}");
}
