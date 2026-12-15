// The capture modules contain the original inline test bodies. Their
// calls reach these recording functions, then the pinned implementations.
use contract::{CompileError, CompileSession};
use std::fmt::Write;
use std::path::Path;

include!("fixtures.rs");

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    let mut result = String::new();
    for x in bytes {
        write!(result, "{x:02x}").unwrap();
    }
    result
}

fn quoted(s: &str, line: u32, col: u32, end: u32) -> String {
    let result = original::quoted(s, line, col, end);
    println!(
        "quote\t{line}\t{col}\t{end}\t{}\t{}",
        hex(s.as_bytes()),
        hex(result.as_bytes())
    );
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
    println!(
        "excerpt\t{phase}\t{line}\t{col}\t{end}\t{}\t{}",
        hex(text),
        hex(result.as_bytes())
    );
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
        let s: String = (0..n)
            .map(|_| alphabet[(next(&mut seed) % 8) as usize])
            .collect();
        quoted(
            &s,
            next(&mut seed),
            next(&mut seed) % 90,
            next(&mut seed) % 90,
        );
    }
    quoted("éβ🙂x", 9, 2, 3);
    quoted(
        "x\u{85}\u{a0}\u{1680}\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}",
        1,
        0,
        7,
    );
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
    caps(&mut seed);
    diffs(&mut seed);
    // The common prefix and suffix overlap. The prefix wins.
    unified("repeat", "x\nx\n", "x\n");
    unified("repeat", "x\n", "x\nx\n");
    overlay_refusals();
    // Two six-byte IDs collide in the smallest two-slot table.
    let mut other = error();
    other.id = "syntaz".into();
    cap(vec![error(), other]);
    // Put the only three-line anchor exactly on either search bound.
    for (a, b) in [
        ("d\nx\ny\nz\n", "x\ny\nz\nD\n"),
        ("a\nx\ny\nz\nc\n", "x\ny\nz\n"),
    ] {
        unified("edge", a, b);
        unified("edge", b, a);
    }
}

fn key_bytes(buf: &mut Vec<u8>, s: &[u8]) -> [u32; 2] {
    let lo = buf.len() as u32;
    buf.extend_from_slice(s);
    [lo, buf.len() as u32]
}

fn cap(mut all: Vec<CompileError>) {
    let mut buf = vec![];
    let mut rows = vec![];
    for (i, error) in all.iter_mut().enumerate() {
        // end_col and pass are observable on the winner but absent from the key.
        error.span.end_col = i as u32;
        rows.extend(key_bytes(&mut buf, error.id.as_bytes()));
        rows.extend(error.file.as_ref().map_or([u32::MAX; 2], |p| {
            key_bytes(&mut buf, p.as_os_str().as_encoded_bytes())
        }));
        rows.extend([error.span.source_id, error.span.line, error.span.col]);
        rows.extend(key_bytes(&mut buf, error.message.as_bytes()));
    }
    let got = contract::cap_diagnostics(all);
    let indices: Vec<_> = got
        .iter()
        .flat_map(|e| e.span.end_col.to_le_bytes())
        .collect();
    let rows: Vec<_> = rows.into_iter().flat_map(u32::to_le_bytes).collect();
    println!("cap\t{}\t{}\t{}", hex(&buf), hex(&rows), hex(&indices));
}

fn caps(seed: &mut u32) {
    cap(vec![]);
    let mut variations = vec![error(), error()];
    for p in [
        "", "a", "a/", "a/.", "/a", "//a/", "./a", "././a", "a//b", "a/./b", "a/../b", "/",
    ] {
        let mut e = error();
        e.file = Some(Path::new(p).into());
        variations.push(e);
    }
    for i in 0..6 {
        let mut e = error();
        match i {
            0 => e.span.source_id = 1,
            1 => e.span.line = 1,
            2 => e.span.col = 1,
            3 => e.message = "é".into(),
            4 => e.id = "α".into(),
            _ => e.pass = "lower",
        }
        variations.push(e);
    }
    cap(variations);
    for n in [19, 20, 21, 25] {
        let mut list = Vec::new();
        for i in 0..n {
            let mut e = error();
            e.span.line = i;
            list.push(e);
        }
        for id in [
            "type-hole",
            "ordinary",
            "analyze-read-after-assign",
            "type-hole",
            "type-holes",
            "analyze-read-after-assign!",
        ] {
            let mut e = error();
            e.id = id.into();
            list.push(e);
        }
        cap(list);
    }
    for _ in 0..8 {
        let mut list = Vec::new();
        for _ in 0..32 {
            let mut e = error();
            e.span.line = next(seed) % 12;
            e.span.source_id = next(seed) % 2;
            e.id = ["type-hole", "analyze-read-after-assign", "unknown"][(next(seed) % 3) as usize]
                .into();
            list.push(e);
        }
        cap(list);
    }
}

fn unified(path: &str, a: &str, b: &str) -> String {
    let result = diff::unified(path, a, b);
    println!(
        "diff\t{}\t{}\t{}\t{}",
        hex(path.as_bytes()),
        hex(a.as_bytes()),
        hex(b.as_bytes()),
        hex(result.as_bytes())
    );
    result
}

fn diffs(seed: &mut u32) {
    inline_diff::run();
    fmt_inputs();
    for n in 0..=9 {
        let middle = "shared\r\n".repeat(n);
        unified(
            "src/β",
            &format!("old\n{middle}x"),
            &format!("new\n{middle}y"),
        );
    }
    for (a, b) in [
        ("", ""),
        ("a\nb\n", "a\n"),
        ("\na\n", "a\n"),
        ("\n", "\r\n"),
        ("file\n", "file"),
        ("x\na\nb\nc\nd\n", "a\nb\nc\ny\nd\n"),
        ("x\na\nb\nc\nd\ne\n", "a\nb\nc\nx\na\nb\nc\ny\n"),
        ("a\nb\nc\nd\n", "x\na\nb\nc\ny\n"),
        ("same\nsame\nsame\nsame\n", "x\nsame\nsame\nsame\ny\n"),
    ] {
        unified("a b", a, b);
    }
    for _ in 0..48 {
        let mut lines = || {
            (0..next(seed) % 25)
                .map(|_| ["x\n", "y\n", "🦀\n", "\n", "a\r\n"][(next(seed) % 5) as usize])
                .collect::<String>()
        };
        let a = lines();
        let b = lines();
        unified("β.contract", &a, &b);
    }
}

// Both entry and imported-file overrides from tests/it/unsaved.rs.
// Preserve the compiler's coordinates. The file names are scratch-local.
fn overlay_refusals() {
    let dir = Path::new("editor");
    std::fs::create_dir_all(dir.join("lib")).unwrap();
    let app = dir.join("app.contract");
    let row = dir.join("lib/row.contract");
    let saved = include_str!("saved.txt");
    let clean = include_str!("clean.txt");
    let refused = include_str!("unsaved.txt");
    let member = include_str!("row.txt");
    let broken = member.replace("text label", "text nope");
    for (on_disk, input, text) in [(saved, &app, refused), (clean, &row, broken.as_str())] {
        std::fs::write(&app, on_disk).unwrap();
        std::fs::write(&row, member).unwrap();
        let mut session = CompileSession::new();
        session.set_contract_overlay(input, text);
        let mut errors = session.compile_path_all(&app, false).err().unwrap();
        assert!(!errors.is_empty());
        for e in &mut errors {
            let span = e.span;
            let result = session.excerpt(e);
            assert!(!result.is_empty());
            println!(
                "excerpt\t2\t{}\t{}\t{}\t{}\t{}",
                span.line,
                span.col,
                span.end_col,
                hex(text.as_bytes()),
                hex(result.as_bytes())
            );
            let p = e.file.as_ref().unwrap();
            assert!(p.ends_with(input));
            e.file = Some(input.clone().into());
        }
        cap(errors);
    }
}
