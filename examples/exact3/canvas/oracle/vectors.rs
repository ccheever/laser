use std::io::Write;
fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for c in bytes {
        s.push_str(&format!("\\x{c:02x}"))
    }
    s.push('"');
    s
}
fn emit(kind: &str, data: &[u8], answer: &[u8]) {
    let mut file = std::io::stdout().lock();
    writeln!(file, "{kind}\t{}\t{}", literal(data), literal(answer)).unwrap();
}
use exact_canvas::list::*;
include!(env!("CASES"));
fn scan(b: &[u8]) {
    emit("scan", b, &[draws_text(b) as u8]);
}
fn main() {
    exact_canvas::color::link_wide();
    for (_, lists) in rust_lists(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/cases.txt"
    ))) {
        for list in lists {
            scan(&list)
        }
    }
    let mut seed = 12345u32;
    scan(b"nope");
    for i in 0..64 {
        let mut w = Writer::new();
        w.op(Op::MoveTo, &[1., 2.]);
        if i % 3 == 0 {
            w.op(Op::Font, &[10., 400., 0., 100., 0., 0., 0., 0., 0., 115.]);
        } else {
            w.op(
                if i % 3 == 1 {
                    Op::StrokeText
                } else {
                    Op::FillText
                },
                &[0., 10., 1., 0., 65.],
            );
        }
        let mut bytes = w.finish();
        if i == 1 {
            scan(&bytes[..bytes.len() - 48])
        }
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let at = seed as usize % bytes.len();
        if i > 3 && i % 2 == 1 {
            bytes[at] ^= (seed >> 16) as u8;
        }
        if i > 3 && i % 5 == 0 {
            bytes.truncate(at);
        }
        scan(&bytes);
    }
}
