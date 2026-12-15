use contract_syntax::{Lexer, Span, TokenKind, grammar_table as gt, lex_raw};
use std::io::{BufWriter, Write};
use std::path::Path;

fn collect(dir: &Path, sources: &mut Vec<String>) {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|p| p.unwrap().path())
        .collect();
    paths.sort();
    for path in paths {
        if path.is_symlink() {
            continue;
        }
        if path.is_dir() {
            if !matches!(path.file_name().unwrap().to_str(), Some(".git" | "target"))
                && path != Path::new(&std::env::var("CARGO_TARGET_DIR").unwrap())
            {
                collect(&path, sources);
            }
        } else if path.extension().is_some_and(|s| s == "contract") {
            if let Ok(s) = std::fs::read_to_string(path) {
                sources.push(s);
            }
        }
    }
}

fn inputs() -> Vec<String> {
    let mut v=vec![
        "", "\r", "\r\n", "α\r\n🙂", "rows.1.0", "rows. 1.0", "1.1e-x 2E+0px 3s- 0.1.2",
        "-webkit-a= --foo == --x = -apple-b= -exact-c = a-b --y=1 #ffa",
        "\u{feff}component App\n  view\n    text \"x\"\n",
        "component App {\n  state n: number = 1\n  view {\n    column(gap=14px, width=100%, margin-top=-8px) {\n      /- text(\"off\")\n      text(\"ok\")\n    }\n  }\n}\n",
        "assert a?.b ?? 1 === 1\n", "test \"x\"\n  size 1200x800\n  tap midi \"k\" 90 3c 40\n",
        "a\x00x //🙂\r\n", "\"\\\r\n", "\"\\é\"", "button#save #fx\n", "\t\t// x\n",
    ].into_iter().map(String::from).collect::<Vec<_>>();
    v.push(gt::OPERATORS.join(" "));
    v.push("\x60a$\x7b {\"}\":\x60$\x7bx}\x60} } b\x60x".to_string());
    v.push(format!(
        "{}{}",
        "\x60$\x7b".repeat(200),
        "}\x60".repeat(200)
    ));
    let chunks = [
        "a",
        "1",
        "9",
        "0",
        "_",
        "px",
        " .",
        "ms",
        "\"",
        "\\",
        "\x60",
        "$\x7b",
        "}",
        "{",
        "[",
        "]",
        "(",
        ")",
        "//",
        "/-",
        "--",
        "-webkit-",
        "-",
        "=",
        "==",
        "===",
        "!",
        "??",
        "\r",
        "\t",
        "\n",
        "\r\n",
        "\0",
        "😀",
        "é",
        " ",
        "  ",
        "#",
        ";",
        "e",
        "/",
        "component",
        "\"text\"",
        "+",
        ".",
        "?",
        "\\u",
        "<",
        "!=",
        "\u{feff}",
    ];
    let mut seed = 0xa9d11223u32;
    for _ in 0..3000 {
        let mut s = String::new();
        for _ in 0..seed % 61 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(chunks[(seed >> 8) as usize % chunks.len()]);
        }
        seed = seed.rotate_left(11).wrapping_add(59);
        v.push(s);
    }
    let before = v.len();
    collect(Path::new(&std::env::var("RUST_TREE").unwrap()), &mut v);
    println!(
        "{} UTF-8 repository files plus {} constructed cases",
        v.len() - before,
        before
    );
    v
}

fn push(v: &mut Vec<u8>, word: u32) {
    v.extend(word.to_le_bytes());
}
fn append(v: &mut Vec<u8>, s: &str) {
    v.extend(s.as_bytes());
}
fn coords(v: &mut Vec<u8>, span: Span) {
    for x in [span.line, span.col, span.end_col, span.source_id] {
        push(v, x);
    }
}
fn record(src: &str, origin: Span, dst: &mut impl Write) -> (usize, usize, usize) {
    let raw = lex_raw::scan_raw(src);
    let mut blob = vec![];
    let mut text = vec![];
    let mut n = 0;
    let mut errors = 0;
    let mut end = 0;
    for t in &raw {
        assert_eq!(end, t.start);
        assert_eq!(t.text(src), &src[t.start as usize..t.end as usize]);
        assert_eq!(t.is_trivia(), matches!(t.kind as u32, 1..=3));
        for w in [t.kind as u32, t.start, t.end, t.line, t.col] {
            push(&mut blob, w);
        }
        end = t.end;
    }
    assert_eq!(end as usize, src.len());
    match Lexer::tokenize_all(src, origin) {
        Ok(tokens) => {
            n = tokens.len();
            for t in tokens {
                let mut bits = 0;
                let start = text.len();
                let mut unit = u32::MAX;
                let tag = match t.kind {
                    TokenKind::Ident(s) => {
                        append(&mut text, &s);
                        0
                    }
                    TokenKind::Number(x) => {
                        bits = x.to_bits();
                        1
                    }
                    TokenKind::Unit(x, u) => {
                        bits = x.to_bits();
                        unit = gt::KNOWN_UNITS.iter().position(|&s| s == u).unwrap() as u32;
                        2
                    }
                    TokenKind::Str(s) => {
                        append(&mut text, &s);
                        3
                    }
                    TokenKind::Template(s) => {
                        append(&mut text, &s);
                        4
                    }
                    TokenKind::Punct(s) => {
                        append(&mut text, s);
                        5
                    }
                    TokenKind::Newline => 6,
                    TokenKind::Indent => 7,
                    TokenKind::Dedent => 8,
                    TokenKind::Eof => 9,
                };
                push(&mut blob, tag);
                coords(&mut blob, t.span);
                // raw_idx is crate-private. Public result vectors omit it.
                for w in [
                    start as u32,
                    text.len() as u32,
                    bits as u32,
                    (bits >> 32) as u32,
                    unit,
                ] {
                    push(&mut blob, w);
                }
            }
        }
        Err(es) => {
            errors = es.len();
            let first = Lexer::tokenize_at(src, origin).unwrap_err();
            assert_eq!(first, es[0]);
            for err in es {
                let id = match err.id {
                    "syntax-tab-indent" => 1,
                    "syntax-bad-dedent" => 2,
                    "syntax-unexpected-char" => 3,
                    "syntax-unterminated-template" => 4,
                    "syntax-bad-number" => 5,
                    "syntax-bad-escape" => 6,
                    "syntax-unterminated-string" => 7,
                    other => panic!("unknown {other}"),
                };
                push(&mut blob, id);
                coords(&mut blob, err.span);
                push(&mut blob, text.len() as u32);
                append(&mut text, &err.message);
                push(&mut blob, text.len() as u32);
            }
        }
    }
    for w in [
        src.len() as u32,
        origin.line,
        origin.col,
        origin.source_id,
        raw.len() as u32,
        n as u32,
        errors as u32,
        text.len() as u32,
    ] {
        dst.write_all(&w.to_le_bytes()).unwrap();
    }
    dst.write_all(src.as_bytes()).unwrap();
    dst.write_all(&blob).unwrap();
    dst.write_all(&text).unwrap();
    (raw.len(), n, errors)
}

fn main() {
    let mut data = inputs()
        .into_iter()
        .map(|s| (s, 1, 1, 0))
        .collect::<Vec<_>>();
    for s in [
        "a +\n  b",
        "a(\ncomponent C\n",
        "{\nview\n}",
        "  a\n b",
        "a\n    x=1\n  y",
        "1e999",
        "01",
        "tap midi \"in\" 01",
        "\"\\uD800\"",
        "\"\\u{1f642}\"",
        "\"\\u{a}\"",
        "\"\\u{}\"",
        "\"\\u12\"",
        "\"\\x\"",
        "\"\\",
        "\"\\  ",
        "\"\\🙂\"",
        "a \"b\n",
        "\u{feff}x",
        "\x60$\x7b\x60",
        "button#save #abc #12345678",
        "1e-9999 1.7976931348623157e308 5e-324 9007199254740993",
        "\tx\n  y\nz",
        "a([)]\n",
        "#ab",
    ] {
        data.push((s.to_owned(), 5, 3, 7));
    }
    data.push(("~x\n".repeat(26), 1, 1, 0));
    data.push((format!("{}e-999", "1".repeat(1000)), 1, 1, 0));
    let binary = std::fs::read("inputs.bin").unwrap();
    let mut input = binary.as_slice();
    while !input.is_empty() {
        let mut read = || {
            let w = u32::from_le_bytes(input[..4].try_into().unwrap());
            input = &input[4..];
            w
        };
        let (n, l, c, sid) = (read() as usize, read(), read(), read());
        let s = std::str::from_utf8(&input[..n]).unwrap();
        input = &input[n..];
        data.push((s.to_string(), l, c, sid));
    }
    let mut dst = BufWriter::new(std::fs::File::create("cases.bin").unwrap());
    let mut totals = (0, 0, 0);
    for (s, l, c, id) in &data {
        let (a, b, c) = record(s, Span::at(*l, *c, *c, *id), &mut dst);
        totals.0 += a;
        totals.1 += b;
        totals.2 += c;
    }
    println!(
        "{} vectors, {} raw, {} tokens, {} errors",
        data.len(),
        totals.0,
        totals.1,
        totals.2
    );
}
