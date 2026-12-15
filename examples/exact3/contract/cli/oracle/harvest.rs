// The capture modules contain the original inline test bodies. Their
// calls reach these recording functions, then the pinned implementations.
use contract::{CompileError, CompileSession};
use std::fmt::Write;
use std::path::Path;

include!("fixtures.rs");

fn hex(bytes: &[u8]) -> String {
    let mut result = String::new();
    for x in bytes {
        write!(result, "{x:02x}").unwrap();
    }
    result
}

fn quoted(s: &str, line: u32, col: u32, end: u32) -> String {
    let result = original::quoted(s, line, col, end);
    println!("quote\t{line}\t{col}\t{end}\t{}\t{}", hex(s.as_bytes()), hex(result.as_bytes()));
    result
}

fn error() -> CompileError {
    CompileError {
        pass: "syntax",
        id: "syntax".into(),
        message: "x".into(),
        span: Default::default(),
        file: None,
        related: Box::new([]),
    }
}

fn excerpt(phase: u32, text: &[u8], line: u32, col: u32, end: u32) {
    let mut e = error();
    let path = Path::new("source.contract");
    if phase != 0 {
        e.file = Some(path.into());
    }
    e.span.line = line;
    e.span.col = col;
    e.span.end_col = end;
    let _ = std::fs::remove_file(path);
    let result = match phase {
        2 => {
            std::fs::write(path, "unexpected disk text").unwrap();
            let mut session = CompileSession::new();
            session.set_contract_overlay(path, std::str::from_utf8(text).unwrap());
            session.excerpt(&e)
        }
        3 => {
            std::fs::write(path, text).unwrap();
            contract::excerpt(&e)
        }
        _ => contract::excerpt(&e),
    };
    println!("excerpt\t{phase}\t{line}\t{col}\t{end}\t{}\t{}", hex(text), hex(result.as_bytes()));
}

fn next(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

fn main() {
    inline_quote::run();
    let mut seed = 0x5ca1ab1e;
    let alphabet = ['\t', 'a', 'β', '\u{feff}', '🦀', ' ', '\u{3000}', '\r'];
    for count in [0, 1, 2, 46, 47, 139, 140, 141, 200, 300] {
        let s = "x".repeat(count);
        quoted(&s, 123, 48, 400);
        quoted(&s, u32::MAX, u32::MAX, 0);
    }
    for _ in 0..24 {
        let n = next(&mut seed) % 80;
        let s: String = (0..n).map(|_| alphabet[(next(&mut seed) % 8) as usize]).collect();
        quoted(&s, next(&mut seed), next(&mut seed) % 90, next(&mut seed) % 90);
    }
    quoted("éβ🙂x", 9, 2, 3);
    quoted("x\u{85}\u{a0}\u{1680}\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}", 1, 0, 7);
    for phase in [0, 2, 3, 4] {
        for line in 0..=4 {
            excerpt(phase, b"alpha\r\n\n\tlast", line, 2, 7);
        }
    }
    excerpt(3, b"first\n", 2, 1, 2);
    excerpt(3, b"\n", 1, 0, 0);
    excerpt(3, b"", 1, 1, 2);
    excerpt(3, b"valid\n\xff", 1, 1, 2);
    excerpt(2, include_str!("unsaved.txt").as_bytes(), 4, 15, 19);
}
