use super::lex;
use lexer_common::{
    check_goldens, number_overflows, token_bound, LexFn, LexOut, Padded, Refusal, Token,
};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap()
}
fn run(src: &[u8], lex: LexFn) -> (LexOut, Vec<Token>, Vec<Refusal>) {
    let input = Padded::new(src);
    // [inferred] Exact borrowed capacities with sentinels immediately on either side.
    let cap = token_bound(src.len());
    let token_guard = Token {
        start: u32::MAX,
        end: 17,
        line: 29,
        col_kind: 43,
    };
    let refusal_guard = Refusal {
        id: u32::MAX,
        line: 47,
        col: 53,
    };
    let mut toks = vec![Token::default(); cap + 2];
    let mut refs = vec![Refusal::default(); 22];
    toks[0] = token_guard;
    toks[cap + 1] = token_guard;
    refs[0] = refusal_guard;
    refs[21] = refusal_guard;
    let out = unsafe {
        lex(
            input.as_ptr(),
            src.len(),
            toks.as_mut_ptr().add(1),
            cap,
            refs.as_mut_ptr().add(1),
        )
    };
    assert!(out.ntok <= cap && out.nref <= 20 && out.consumed <= src.len());
    assert_eq!((toks[0], toks[cap + 1]), (token_guard, token_guard));
    assert_eq!((refs[0], refs[21]), (refusal_guard, refusal_guard));
    let toks = toks[1..1 + if out.nref == 0 { out.ntok } else { 0 }].to_vec();
    let refs = refs[1..1 + out.nref].to_vec();
    (out, toks, refs)
}

// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — all mismatches from fragment in one run
#[test]
fn fragment_matches_all_goldens() {
    let mut failures = Vec::new();
    for (name, lex) in [("fragment-c", lex as LexFn)] {
        match check_goldens(lex, root().join("ladder/02-lexer/fixtures")) {
            Ok(count) if count == 32 => println!("{name}: goldens {count}/32"),
            result => failures.push(format!("{name}: {result:?}")),
        }
    }
    let mut raw_count = 0;
    for split in ["public", "withheld"] {
        for entry in std::fs::read_dir(root().join("ladder/02-lexer/fixtures").join(split)).unwrap()
        {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "exact") {
                continue;
            }
            let src = std::fs::read_to_string(&path).unwrap();
            let (out, toks, refs) = run(src.as_bytes(), lex);
            let consumed = if refs.len() == 20 {
                src.split_inclusive('\n')
                    .take(refs[19].line as usize)
                    .map(str::len)
                    .sum()
            } else {
                src.len()
            };
            if out.consumed != consumed
                || (if out.nref == 0 { Ok(toks) } else { Err(refs) }) != ladder_records(&src)
            {
                failures.push(format!(
                    "{}: raw records/consumed differ from ladder Rust",
                    path.display()
                ));
            }
            raw_count += 1;
        }
    }
    assert_eq!(raw_count, 32);
    println!("goldens raw records/refusals/consumed: {raw_count}/32 vs ladder Rust");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

extern "C" {
    fn fragment_c_number_O3(src: *const u8, n: usize) -> bool;
}

fn check_numeric_lex(text: &str, overflow: bool) {
    let (out, toks, refs) = run(text.as_bytes(), lex);
    assert_eq!(out.consumed, text.len());
    assert_eq!(out.nref, usize::from(overflow));
    if overflow {
        assert_eq!(
            refs,
            [Refusal {
                id: 3,
                line: 1,
                col: 1
            }]
        );
    } else {
        assert_eq!(out.ntok, 3);
        assert_eq!(
            toks[0],
            Token {
                start: 0,
                end: text.len() as u32,
                line: 1,
                col_kind: 258
            }
        );
    }
}

#[test]
fn exact_decimal_threshold() {
    // [inferred] Independent decimal arithmetic: T = (2^54 - 1) * 2^970.
    let mut digits: Vec<u8> = b"18014398509481983".iter().map(|b| b - b'0').collect();
    for _ in 0..970 {
        let mut carry = 0;
        for d in digits.iter_mut().rev() {
            let doubled = *d * 2 + carry;
            *d = doubled % 10;
            carry = doubled / 10;
        }
        if carry != 0 {
            digits.insert(0, carry);
        }
    }
    let threshold = String::from_utf8(digits.iter().map(|d| d + b'0').collect()).unwrap();
    assert_eq!(threshold.len(), 309);
    let mut checked = 0;
    let mut failures = Vec::new();
    for extra in [0, 1, 17, 309, 800] {
        let mut at = threshold.as_bytes().to_vec();
        at.resize(at.len() + extra, b'0');
        for delta in [-1, 0, 1] {
            let mut digits = at.clone();
            if delta == 1 {
                for d in digits.iter_mut().rev() {
                    if *d < b'9' {
                        *d += 1;
                        break;
                    }
                    *d = b'0';
                }
            } else if delta == -1 {
                for d in digits.iter_mut().rev() {
                    if *d > b'0' {
                        *d -= 1;
                        break;
                    }
                    *d = b'9';
                }
            }
            let digits = String::from_utf8(digits).unwrap();
            for text in [
                format!("{digits}e-{extra}"),
                format!("00000{digits}E-{extra}"),
                format!("{}.{}e308", &digits[..1], &digits[1..]),
                format!("0.00000{digits}e314"),
            ] {
                let expected = number_overflows(text.as_bytes());
                assert_eq!(expected, text.parse::<f64>().unwrap().is_infinite());
                for (name, entry) in [("O3", fragment_c_number_O3)] {
                    if unsafe { entry(text.as_ptr(), text.len()) } != expected {
                        failures.push(format!("{name}: {text}"));
                    }
                }
                check_numeric_lex(&text, expected);
                checked += 1;
            }
        }
    }
    // [observed] Rust's f64 parser stops reading exponent digits at 65,536
    // (CONTRACT.md); these literals separate that from the exact value
    // (review: Sol, 2026-10-24).
    let capped = [
        format!("0.{}1e655360", "0".repeat(65_227)),
        format!("1{}e-655360", "0".repeat(66_000)),
        format!("9{}.5e+65537", "0".repeat(65_536)),
    ];
    for text in &capped {
        let expected = text.parse::<f64>().unwrap().is_infinite();
        assert_eq!(
            number_overflows(text.as_bytes()),
            expected,
            "shared helper: {text:.20}"
        );
        for entry in [fragment_c_number_O3] {
            assert_eq!(
                unsafe { entry(text.as_ptr(), text.len()) },
                expected,
                "{text:.20}"
            );
        }
        check_numeric_lex(&text, expected);
        checked += 1;
    }
    for text in [
        "0e9999999999999999999999999999999",
        "1e-9999999999999999999999999999999",
        "9e9999999999999999999999999999999",
        "1e308",
        "1e309",
        "17976931348623157e292",
        "17976931348623158e292",
    ] {
        let expected = number_overflows(text.as_bytes());
        for entry in [fragment_c_number_O3] {
            assert_eq!(
                unsafe { entry(text.as_ptr(), text.len()) },
                expected,
                "{text}"
            );
        }
        check_numeric_lex(&text, expected);
        checked += 1;
    }
    println!("threshold: {checked} directed literals for fragment-c, zero disagreements");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn ladder_records(src: &str) -> Result<Vec<Token>, Vec<Refusal>> {
    use exact_lexer::TokenKind as K;
    let mut lines = vec![0usize];
    for (pos, byte) in src.bytes().enumerate() {
        if byte == b'\n' {
            lines.push(pos + 1);
        }
    }
    const PUNCT: [&str; 26] = [
        "==", "!=", "<=", ">=", "&&", "||", "=>", "(", ")", "{", "}", "[", "]", ",", ":", "?", ".",
        "=", "+", "-", "*", "/", "%", "<", ">", "!",
    ];
    match exact_lexer::tokenize_all(src) {
        Ok(tokens) => Ok(tokens
            .into_iter()
            .map(|t| {
                let base = lines.get(t.line as usize - 1).copied().unwrap_or(src.len());
                let start = base + t.col as usize - 1;
                let end = start + (t.end_col - t.col) as usize;
                let kind = match t.kind {
                    K::Ident(_) => 1,
                    K::Number(_) => 2,
                    K::Str(_) if src.as_bytes().get(start) == Some(&b'#') => 5,
                    K::Str(_) => 3,
                    K::Template(_) => 4,
                    K::Newline => 6,
                    K::Indent => 7,
                    K::Dedent => 8,
                    K::Eof => 9,
                    K::Punct(p) => 16 + PUNCT.iter().position(|x| *x == p).unwrap() as u32,
                };
                Token {
                    start: start as u32,
                    end: end as u32,
                    line: t.line,
                    col_kind: (t.col << 8) | kind,
                }
            })
            .collect()),
        Err(refs) => Err(refs
            .into_iter()
            .map(|r| {
                let id = [
                    "syntax-tab-indent",
                    "syntax-bad-dedent",
                    "syntax-bad-number",
                    "syntax-bad-escape",
                    "syntax-unterminated-string",
                    "syntax-unterminated-template",
                    "syntax-unexpected-char",
                ]
                .iter()
                .position(|id| *id == r.id)
                .unwrap() as u32
                    + 1;
                Refusal {
                    id,
                    line: r.line,
                    col: r.col,
                }
            })
            .collect()),
    }
}

#[test]
#[ignore = "requires generated dev corpus; never reads held-out"]
fn dev_identity_all_files() {
    let dir = root().join("showcase/lexer/bench/raw/dev");
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|p| p.unwrap().path())
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 310);
    let mut failures = Vec::new();
    let mut accepted = 0;
    let mut refused = 0;
    for path in &paths {
        let src = std::fs::read_to_string(path).unwrap();
        let expected = ladder_records(&src);
        if expected.is_ok() {
            accepted += 1;
        } else {
            refused += 1;
        }
        for (name, lex) in [("fragment-c", lex as LexFn)] {
            let (out, toks, refs) = run(src.as_bytes(), lex);
            let result = if out.nref == 0 { Ok(toks) } else { Err(refs) };
            if result != expected {
                failures.push(format!(
                    "{name} {}: actual {result:?}, expected {expected:?}",
                    path.display()
                ));
            }
            // [inferred] Recovery consumes the entire twentieth refused physical line.
            let expected_consumed = if let Err(refs) = &result {
                if refs.len() == 20 {
                    src.split_inclusive('\n')
                        .take(refs[19].line as usize)
                        .map(str::len)
                        .sum()
                } else {
                    src.len()
                }
            } else {
                src.len()
            };
            if out.consumed != expected_consumed {
                failures.push(format!(
                    "{name} {}: consumed {} expected {expected_consumed}",
                    path.display(),
                    out.consumed
                ));
            }
        }
    }
    println!("dev identity: {} files, accepted={accepted}, refused={refused}, {} mismatches, fragment vs ladder Rust spans/refusals", paths.len(), failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn adversarial_line_boundaries_and_deep_templates() {
    let mut sources = vec![
        "".to_owned(),
        " .".into(),
        "a\r\nb\n".into(),
        "a\rb".into(),
        "a\n\n//x\n".into(),
        "a\tb".into(),
        "9".repeat(400),
        "(\nfont-size=2\n".into(),
        "x=[@\n\ty=1\n".into(),
    ];
    for whitespace in [
        '\u{9}', '\u{a}', '\u{b}', '\u{c}', '\u{d}', ' ', '\u{85}', '\u{a0}', '\u{1680}',
        '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}',
        '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}',
        '\u{205f}', '\u{3000}',
    ] {
        sources.push(format!("a{whitespace}\nb{whitespace}"));
        sources.push(format!("a{whitespace}b\n"));
    }
    for depth in [1, 32, 1024, 16_384] {
        sources.push(format!("{}`x`{}", "`a${".repeat(depth), "}`".repeat(depth)));
        sources.push(format!("{}x", "`a${".repeat(depth)));
    }
    for depth in [1, 16, 512] {
        let mut text = String::new();
        for indent in 1..=depth {
            text.push_str(&" ".repeat(indent));
            text.push_str("x\n");
        }
        text.push_str("end\n");
        sources.push(text);
    }
    let mut failures = Vec::new();
    for (index, src) in sources.iter().enumerate() {
        let expected = ladder_records(src);
        for (name, lex) in [("fragment-c", lex as LexFn)] {
            let (out, toks, refs) = run(src.as_bytes(), lex);
            let actual = if out.nref == 0 { Ok(toks) } else { Err(refs) };
            if actual != expected {
                failures.push(format!(
                    "{name} adversarial {index}: {actual:?} vs {expected:?}"
                ));
            }
        }
    }
    println!(
        "adversarial: {} cases for fragment-c, zero disagreements",
        sources.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — host assertions removed from mixed ports use only shared project
#[test]
fn projection_ports_host_expectations() {
    use lexer_common::project;
    let src = b"\"\\\"\\\\\\n\\t\"";
    let (out, toks, refs) = run(src, lex);
    assert!(project(src, out, &toks, &refs).starts_with(
        "{\"token\":{\"str\":\"\\\"\\\\\\n\\t\"},\"line\":1,\"col\":1,\"end_col\":11}\n"
    ));
    // The original JSON assertion used an artificial token at (2,3,9).
    assert_eq!(
        project(
            b"\"\\\"\\\\\\n\\t\"",
            LexOut {
                ntok: 1,
                nref: 0,
                consumed: 10
            },
            &[Token {
                start: 0,
                end: 10,
                line: 2,
                col_kind: 3 << 8 | 3
            }],
            &[]
        ),
        "{\"token\":{\"str\":\"\\\"\\\\\\n\\t\"},\"line\":2,\"col\":3,\"end_col\":13}\n"
    );
    let src = b"s = \"x\\";
    let (out, toks, refs) = run(src, lex);
    let actual = project(src, out, &toks, &refs);
    let expected =
        "a `\\` ends the line, escaping nothing; a string accepts \\n \\t \\\" \\\\ \\` \\$";
    // Keep the original message exact, escaping it as JSON only for comparison.
    let escaped = expected.replace('\\', "\\\\").replace('"', "\\\"");
    assert_eq!(
        actual,
        format!(
            "{{\"error\":\"syntax-bad-escape\",\"message\":\"{escaped}\",\"line\":1,\"col\":5}}\n"
        )
    );
    let src = b"x\n";
    let (out, toks, refs) = run(src, lex);
    assert_eq!(
        project(src, out, &toks, &refs),
        concat!(
            "{\"token\":{\"ident\":\"x\"},\"line\":1,\"col\":1,\"end_col\":2}\n",
            "{\"token\":\"newline\",\"line\":1,\"col\":2,\"end_col\":2}\n",
            "{\"token\":\"eof\",\"line\":2,\"col\":1,\"end_col\":1}\n"
        )
    );
}

#[test]
fn directed_recovery_codes_kinds_and_consumed() {
    let sources = [
        "\tx\n  child\n x\n1e999\n\"\\q\"\n\"unclosed\n`unclosed\n@\n".to_owned(),
        "component A\n  child\n      x = 1\n    y = [ @\n\tz\n   q\nend\n".into(),
        "(\n@\n\tchild\n".into(),
        "(\ncomponent\n(\nfont\n(\nshape\n(\nstyle\n(\nfn\n(\ntest\n".into(),
        "-apple-x=1\n-exact-x\t=2\n-webkit-x==3\na--x x-_ x-1\n".into(),
        "x 1 \"a\" `t` #fff == != <= >= && || => ( ) { } [ ] , : ? . = + - * / % < > !\n".into(),
        format!("{}z", "@\r\n".repeat(20)),
        format!("{}@", "@\n".repeat(19)),
        format!("{}x\n", "x = [ @\n".repeat(25)),
        // Scratch must remain disjoint after token stores have been suppressed.
        format!("@\n{}`x`{}\n@\n", "`a${".repeat(1024), "}`".repeat(1024)),
        "`\\\n\"\\\n`${\"x\\\n".into(),
    ];
    let mut failures = Vec::new();
    let mut kinds = std::collections::BTreeSet::new();
    for (index, src) in sources.iter().enumerate() {
        let (out, toks, refs) = run(src.as_bytes(), lex);
        kinds.extend(toks.iter().map(|t| t.col_kind & 255));
        let expected_consumed = if refs.len() == 20 {
            src.split_inclusive('\n')
                .take(refs[19].line as usize)
                .map(str::len)
                .sum()
        } else {
            src.len()
        };
        if out.consumed != expected_consumed
            || (if out.nref == 0 { Ok(toks) } else { Err(refs) }) != ladder_records(src)
        {
            failures.push(index);
        }
    }
    let (out, _, refs) = run(sources[0].as_bytes(), lex);
    assert_eq!(out.nref, 7);
    assert_eq!(
        refs.iter().map(|r| r.id).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5, 6, 7]
    );
    // Structural kinds 7/8 are covered by accepted indentation goldens.
    for kind in [1, 2, 3, 4, 5, 6, 9].into_iter().chain(16..=41) {
        assert!(kinds.contains(&kind), "missing kind {kind}");
    }
    println!("recovery/kinds/consumed: {} directed cases", sources.len());
    assert!(failures.is_empty(), "mismatched cases: {failures:?}");
}
