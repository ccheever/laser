use cs_capture::{Span, parser};
use std::io::Write;

fn word(out: &mut Vec<u8>, v: usize) {
    out.extend(u32::try_from(v).unwrap().to_le_bytes());
}
fn bytes(out: &mut Vec<u8>, value: &str) {
    word(out, value.len());
    out.extend(value.as_bytes());
}
fn span(out: &mut Vec<u8>, at: Span) {
    for v in [at.line, at.col, at.end_col, at.source_id] {
        out.extend(v.to_le_bytes());
    }
}
fn main() {
    let mut out = vec![];
    let mut seed = 0x4eed_1234u32;
    let mut cases = 0;
    for name in ["length", "get", "contains", "join"] {
        for (args, count) in [
            ("", 0),
            ("a", 1),
            ("a,", 1),
            ("a, b", 2),
            ("a, b, c", 3),
            ("[1, 2],", 1),
            ("f(x,y),[a,b]", 2),
            ("{a:1,b:2}", 1),
            ("(g(a, b))", 1),
        ] {
            let src = format!("{name}({args})");
            bytes(&mut out, &src);
            bytes(&mut out, name);
            word(&mut out, count);
            let edits = parser::method_capture(&src, name, count);
            word(&mut out, edits.len());
            for (a, b, txt) in edits {
                span(&mut out, a);
                span(&mut out, b);
                bytes(&mut out, &txt);
            }
            cases += 1;
        }
    }
    std::fs::write("methods.bin", &out).unwrap();
    println!("{cases} method vectors");
    out.clear();
    let mut cases = 0;
    for s in [
        "1",
        "3.141500 2\n",
        "a[001]\r\n23.0\r\n",
        "a[1]\r\n23.0\r\n",
        "x\n\n  8\n",
        "0 \n [1, 2.3]",
    ] {
        add_numbers(s, &mut out);
        cases += 1;
    }
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        add_numbers(
            &format!("\n[{},\r\n   {}.0]\n", seed % 1000, seed >> 16),
            &mut out,
        );
        cases += 1;
    }
    std::fs::write("digits.bin", &out).unwrap();
    println!("{cases} number vectors");
    out.clear();
    let mut cases = 0;
    for w in [
        "prop",
        "states",
        "derives",
        "resources",
        "mutations",
        "actions",
        "tasks",
        "sequences",
        "views",
        "slots",
        "provides",
        "injects",
        "else",
        "case",
        "none",
        "false",
        "true",
        "some",
        "if",
        "🍵",
        "",
    ] {
        bytes(&mut out, w);
        for hint in parser::hint_capture(w) {
            bytes(&mut out, &hint);
        }
        cases += 1;
    }
    std::fs::File::create("hints.bin")
        .unwrap()
        .write_all(&out)
        .unwrap();
    println!("{cases} hint vectors");
}

fn add_numbers(s: &str, out: &mut Vec<u8>) {
    bytes(out, s);
    let values = parser::number_capture(s);
    word(out, values.len());
    for (at, digits, lines) in values {
        span(out, at);
        bytes(out, &digits);
        word(out, lines);
    }
}
