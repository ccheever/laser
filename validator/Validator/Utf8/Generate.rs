// @ref LLP 0002.003#4-sequence-gates-and-cost — deterministic Rust oracle before proof.
use std::io::{BufWriter, Write};
fn emit(w: &mut impl Write, b: &[u8], counts: &mut [u64; 2]) {
    let ok = std::str::from_utf8(b).is_ok();
    w.write_all(&(b.len() as u32).to_le_bytes()).unwrap();
    w.write_all(&[ok as u8]).unwrap();
    w.write_all(b).unwrap();
    counts[0] += 1;
    counts[1] += ok as u64;
}
fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; *s
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("short");
    let path = args.get(2).map(String::as_str).unwrap_or("raw/utf8/cases.bin");
    let mut w = BufWriter::with_capacity(1 << 20, std::fs::File::create(path).unwrap());
    let mut counts = [0u64; 2];
    let mut seed = 0x51cafe123456789u64;
    match mode {
        "short" => {
            emit(&mut w, &[], &mut counts);
            for a in 0..=255 { emit(&mut w, &[a], &mut counts); }
            for a in 0..=255 { for b in 0..=255 { emit(&mut w, &[a,b], &mut counts); } }
            for a in 0..=255 { for b in 0..=255 { for c in 0..=255 {
                emit(&mut w, &[a,b,c], &mut counts);
            } } }
        }
        "four" => {
            // Every F0–F4 lead and every combination of three continuation bytes.
            for a in 0xf0..=0xf4 { for b in 0x80..=0xbf { for c in 0x80..=0xbf {
                for d in 0x80..=0xbf { emit(&mut w, &[a,b,c,d], &mut counts); }
            } } }
            // Also uniformly random *unrestricted* trailing bytes for each lead.
            for a in 0xf0..=0xf4 { for _ in 0..200_000 {
                let b = next(&mut seed) as u8;
                let c = next(&mut seed) as u8;
                let d = next(&mut seed) as u8;
                emit(&mut w, &[a,b,c,d], &mut counts);
            } }
        }
        "four-all" => {
            let a: u8 = args.get(3).expect("decimal lead byte").parse().unwrap();
            assert!((0xf0..=0xf4).contains(&a));
            for b in 0..=255 { for c in 0..=255 { for d in 0..=255 {
                emit(&mut w, &[a,b,c,d], &mut counts);
            } } }
        }
        "random" => {
            let pieces: &[&[u8]] = &[b"a", b"\0", b"\x7f", b"\xc2\x80", b"\xdf\xbf",
                b"\xe0\xa0\x80", b"\xed\x9f\xbf", b"\xee\x80\x80", b"\xef\xbb\xbf",
                b"\xf0\x90\x80\x80", b"\xf4\x8f\xbf\xbf", b"\xc0\x80", b"\xed\xa0\x80",
                b"\xf4\x90\x80\x80", b"\xff", b"\x80", b"\xe0\x80", b"\xf0\x90\x80"];
            for i in 0..1_000_000 {
                let mut b = Vec::new();
                let n = next(&mut seed) as usize % 32;
                for _ in 0..n {
                    let k = next(&mut seed) as usize % if i % 2 == 0 { 11 } else { pieces.len() };
                    b.extend_from_slice(pieces[k]);
                }
                if i % 3 == 0 && !b.is_empty() {
                    let k = next(&mut seed) as usize % b.len();
                    b[k] = next(&mut seed) as u8;
                }
                emit(&mut w, &b, &mut counts);
            }
        }
        "smoke" => {
            for n in 0..65 { for a in 0..=255 {
                let mut b = vec![b'a'; n]; b.push(a);
                emit(&mut w, &b, &mut counts);
            } }
        }
        _ => panic!("unknown mode"),
    }
    w.flush().unwrap();
    println!("{mode}: {} cases; {} valid; {} invalid; seed=0x51cafe123456789", counts[0], counts[1], counts[0]-counts[1]);
}
