// Compare the release bindings directly with stock Rust.
mod reference;
use contract_syntax::{Lexer, TokenKind::*};

struct Stream(u64);
impl Stream {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize) % n
    }
    fn byte(&mut self) -> u8 {
        self.next(256).try_into().unwrap()
    }
    fn damage(&mut self, v: &mut Vec<u8>) {
        let at = self.next(v.len() + 1);
        match self.next(8) {
            0 => v.truncate(at),
            1 => v.insert(at, self.byte()),
            2 if at < v.len() => v[at] = self.byte(),
            _ => {}
        }
    }
    fn batch(&mut self, v: &mut Vec<u8>) {
        v.clear();
        let mut prev = 0;
        for i in 0..self.next(9) {
            let start = v.len();
            if i > 0 && self.next(4) == 0 {
                v.extend_from_within(prev..);
            } else {
                for _ in 0..5 {
                    let len = self.next(9);
                    v.extend(u32::try_from(len).unwrap().to_le_bytes());
                    for _ in 0..len {
                        v.push(self.byte());
                    }
                }
            }
            prev = start;
        }
        self.damage(v);
    }
    fn json(&mut self, v: &mut Vec<u8>, depth: usize) {
        let atoms = [
            "true",
            "null",
            "false",
            "-0",
            "-3.25e+2",
            "1e400",
            "18446744073709551615",
            r#""""#,
            r#""a\u0000""#,
            r#""\ud800""#,
            r#""\ud83d\ude01""#,
            "[]",
            "{}",
        ];
        match self.next(if depth > 0 { 7 } else { 4 }) {
            0 => v.extend(self.next(10000000).to_string().bytes()),
            1 => v.extend(format!(r#""{:x}é""#, self.byte()).bytes()),
            4 => {
                v.push(b'[');
                self.json(v, depth - 1);
                v.extend(b",\r\n");
                self.json(v, depth - 1);
                v.push(b']');
            }
            5 | 6 => {
                v.extend(br#"{"z":0, "a":"#);
                self.json(v, depth - 1);
                v.extend(br#", "z":1}"#);
            }
            _ => v.extend(atoms[self.next(atoms.len())].bytes()),
        }
    }
}

fn batch(data: &[u8], a: usize, b: usize) -> bool {
    let mut dst = [u32::MAX; 9];
    let mut want = dst;
    let mut offsets = [0; 9];
    let n = reference::rust(data, &mut offsets[..a], &mut want[..b]);
    offsets.fill(u32::MAX);
    let got = cli_k::cli_preflight_cases_order(data, &mut offsets[..a], &mut dst[..b]).unwrap();
    assert_eq!(got, n, "batch {data:?} limits {a} {b}");
    let size = if n < 0 {
        dst.len()
    } else {
        usize::try_from(n).unwrap()
    };
    assert_eq!(dst[..size], want[..size], "batch {data:?} limits {a} {b}");
    n < 0
}

fn json(data: &[u8], tape: &mut [u32], out: &mut [u8]) -> bool {
    let got = cli_k::base_json(data, tape, out).unwrap();
    match serde_json::from_slice::<serde_json::Value>(data) {
        Ok(value) => {
            let bytes = serde_json::to_vec(&value).unwrap();
            assert_eq!(
                got,
                i64::try_from(bytes.len()).unwrap(),
                "json {data:?} {value}"
            );
            assert_eq!(out[..bytes.len()], bytes, "json {data:?}");
            false
        }
        Err(_) => {
            assert_eq!(got, -2, "json {data:?}");
            true
        }
    }
}

fn lex(
    data: &[u8],
    raw: &mut [u32],
    tokens: &mut [u32],
    text: &mut [u8],
    stack: &mut [u32],
) -> bool {
    let mut err = [0; 140];
    let got = syntax_ffi::cs_lex(data, 1, 1, 0, 1, raw, tokens, &mut err, text, stack).unwrap();
    let src = match std::str::from_utf8(data) {
        Ok(s) => s,
        Err(e) => {
            assert_eq!(
                (got.status, got.progress as usize),
                (1, e.valid_up_to()),
                "lex {data:?}"
            );
            return true;
        }
    };
    assert_eq!(got.status, 0, "lex {src:?}");
    match Lexer::tokenize(src, 1) {
        Ok(rows) => {
            assert_eq!(
                (got.errors, got.count as usize),
                (0, rows.len()),
                "lex {src:?}"
            );
            for (t, w) in rows.iter().zip(tokens.chunks_exact(11)) {
                let value = &text[w[6] as usize..w[7] as usize];
                let number = u64::from(w[8]) | (u64::from(w[9]) << 32);
                let tag = match &t.kind {
                    Ident(s) | Str(s) | Template(s) => {
                        assert_eq!(value, s.as_bytes(), "lex {src:?}");
                        match t.kind {
                            Ident(_) => 0,
                            Str(_) => 3,
                            _ => 4,
                        }
                    }
                    Number(n) => {
                        assert_eq!(number, n.to_bits(), "lex {src:?}");
                        1
                    }
                    Unit(n, u) => {
                        assert_eq!(number, n.to_bits(), "lex {src:?}");
                        assert_eq!(
                            contract_syntax::grammar_table::KNOWN_UNITS[w[10] as usize],
                            *u,
                            "lex {src:?}"
                        );
                        2
                    }
                    Punct(s) => {
                        assert_eq!(value, s.as_bytes(), "lex {src:?}");
                        5
                    }
                    Newline => 6,
                    Indent => 7,
                    Dedent => 8,
                    Eof => 9,
                };
                assert_eq!(
                    w[..4],
                    [tag, t.span.line, t.span.col, t.span.end_col],
                    "lex {src:?}"
                );
            }
            false
        }
        Err(e) => {
            let ids = [
                "syntax-tab-indent",
                "syntax-bad-dedent",
                "syntax-unexpected-char",
                "syntax-unterminated-template",
                "syntax-bad-number",
                "syntax-bad-escape",
                "syntax-unterminated-string",
            ];
            assert_eq!(got.errors, 1, "lex {src:?}");
            assert_eq!(ids[err[0] as usize - 1], e.id, "lex {src:?}");
            assert_eq!(
                err[1..4],
                [e.span.line, e.span.col, e.span.end_col],
                "lex {src:?}"
            );
            assert_eq!(
                &text[err[5] as usize..err[6] as usize],
                e.message.as_bytes(),
                "lex {src:?}"
            );
            true
        }
    }
}

fn main() {
    let seed = 0xd4b138ae;
    let mut rng = Stream(seed);
    let words = [
        "",
        "\r\n",
        "\n  ",
        "\t",
        "\n ",
        " ",
        "x-y",
        "a",
        "4px",
        "-3.25",
        "(",
        ")",
        "[",
        "{",
        "}",
        "]",
        "\"x\"",
        "\x60a\nb\x60",
        "\"\\q",
        "// x\n",
        "é",
        "==",
        "$",
        "0.50",
        "▶",
    ];
    let mut v = Vec::new();
    let mut tape = vec![0; 8192];
    let mut text = vec![0; 16384];
    let mut tokens = vec![0; 48000];
    let mut stack = vec![0; 2048];
    let mut refused = [0usize; 3];
    let mut total = 0;
    for i in 0..1_000_000 {
        rng.batch(&mut v);
        refused[0] += usize::from(batch(&v, rng.next(10), rng.next(10)));
        v.clear();
        rng.json(&mut v, 5);
        rng.damage(&mut v);
        if i < 256 {
            v = vec![b'"', u8::try_from(i).unwrap(), b'"'];
        }
        if i == 256 {
            v = format!("\"{}\"", "x".repeat(tape.len() - 2)).into_bytes();
        }
        refused[1] += usize::from(json(&v, &mut tape, &mut text));
        v.clear();
        for _ in 0..rng.next(13) {
            v.extend(words[rng.next(words.len())].bytes());
        }
        rng.damage(&mut v);
        if i < 256 {
            v = vec![u8::try_from(i).unwrap()];
        }
        if i == 256 {
            v = vec![b'a'; 1024];
        }
        refused[2] += usize::from(lex(&v, &mut tape, &mut tokens, &mut text, &mut stack));
        total += 1;
    }
    println!(
        "{}",
        serde_json::json!({"seed":seed,"per_entry":total,
        "refused":{"order":refused[0],"base_json":refused[1],"cs_lex":refused[2]}})
    );
}
