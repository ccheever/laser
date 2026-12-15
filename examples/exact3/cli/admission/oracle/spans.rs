#![allow(dead_code)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
include!("parse.rs");
use contract_syntax::Span;
use exact_diag::Range;
fn main() {
    let mut seed = 0xc87308ed14441d15u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) as u32
    };
    let mut hit = 0;
    let mut d = [0; 512];
    for i in 0..1000000 {
        let mut s = String::new();
        for _ in 0..(next() % 33) {
            s.push(['\n', '\r', '🍏', 'o', '字', 'è', '\n', '\0'][next() as usize % 8]);
        }
        let line = next() % 11;
        let col = if i % 23 == 0 { u32::MAX } else { next() % 30 };
        let end = if i % 27 == 0 { u32::MAX } else { next() % 30 };
        let file = match i % 5 {
            0 => "",
            1 => "./file",
            2 => "a/./b",
            3 => "a//b",
            _ => "a/../a/b",
        };
        let path = "a/b";
        let span = Span::at(line, col, end, 0);
        let expected =
            if file.is_empty() || std::path::Path::new(file) == std::path::Path::new(path) {
                contract::edits::span_byte_range(&s, span)
                    .map(|(lo, hi)| Range::in_text("t", &s, lo, hi))
            } else {
                None
            };
        let info = [3, 1, 0, 0, 0, u32::from(!file.is_empty()), line, col, end];
        let n = k::xcli_fmt(
            b"t",
            s.as_bytes(),
            b"",
            b"id",
            b"error",
            b"print",
            path.as_bytes(),
            file.as_bytes(),
            &info,
            &mut d,
        )
        .unwrap();
        let mut r = Reader(&d[..usize::try_from(n).unwrap()]);
        assert_eq!(r.num(), 5);
        for _ in 0..4 {
            let len = r.num();
            r.take(len);
        }
        let actual = match r.num() {
            0 => None,
            1 => Some(Range {
                file: "t".into(),
                start: r.num(),
                end: r.num(),
                line: r.num(),
                column: r.num(),
            }),
            _ => unreachable!(),
        };
        assert_eq!(expected, actual, "case {i} {s:?} {line} {col} {end}");
        assert!(r.0.is_empty());
        hit += usize::from(actual.is_some());
    }
    println!("{hit}");
}
