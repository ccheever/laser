use super::{lex_o0, lex_o3};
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
    let mut toks = vec![Token::default(); token_bound(src.len())];
    let mut refs = vec![Refusal::default(); 20];
    let out = unsafe {
        lex(
            input.as_ptr(),
            src.len(),
            toks.as_mut_ptr(),
            toks.len(),
            refs.as_mut_ptr(),
        )
    };
    assert!(out.ntok <= toks.len() && out.nref <= 20 && out.consumed <= src.len());
    toks.truncate(if out.nref == 0 { out.ntok } else { 0 });
    refs.truncate(out.nref);
    (out, toks, refs)
}

// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — all mismatches from both builds in one run
#[test]
fn both_builds_match_all_goldens() {
    let mut failures = Vec::new();
    for (name, lex) in [("O0", lex_o0 as LexFn), ("O3", lex_o3 as LexFn)] {
        match check_goldens(lex, root().join("ladder/02-lexer/fixtures")) {
            Ok(count) if count == 32 => println!("{name}: goldens {count}/32"),
            result => failures.push(format!("{name}: {result:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

extern "C" {
    fn arm_c_number_O0(src: *const u8, n: usize) -> bool;
    fn arm_c_number_O3(src: *const u8, n: usize) -> bool;
}

#[test]
fn exact_decimal_threshold_both_builds() {
    let source = std::fs::read_to_string(root().join("showcase/lexer/common/src/lib.rs")).unwrap();
    let threshold = source
        .split("const THRESHOLD:")
        .nth(1)
        .unwrap()
        .split("b\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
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
                for (name, entry) in [
                    (
                        "O0",
                        arm_c_number_O0 as unsafe extern "C" fn(*const u8, usize) -> bool,
                    ),
                    ("O3", arm_c_number_O3),
                ] {
                    if unsafe { entry(text.as_ptr(), text.len()) } != expected {
                        failures.push(format!("{name}: {text}"));
                    }
                }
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
        assert_eq!(number_overflows(text.as_bytes()), expected, "shared helper: {text:.20}");
        for entry in [
            arm_c_number_O0 as unsafe extern "C" fn(*const u8, usize) -> bool,
            arm_c_number_O3,
        ] {
            assert_eq!(unsafe { entry(text.as_ptr(), text.len()) }, expected, "{text:.20}");
        }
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
        for entry in [
            arm_c_number_O0 as unsafe extern "C" fn(*const u8, usize) -> bool,
            arm_c_number_O3,
        ] {
            assert_eq!(
                unsafe { entry(text.as_ptr(), text.len()) },
                expected,
                "{text}"
            );
        }
        checked += 1;
    }
    println!("threshold: {checked} directed literals per build, zero disagreements");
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
    assert!(!paths.is_empty());
    let mut failures = Vec::new();
    let mut accepted = 0;
    let mut refused = 0;
    let arm_a = std::env::var_os("ARM_A_BIN");
    for path in &paths {
        let src = std::fs::read_to_string(path).unwrap();
        let expected = ladder_records(&src);
        if expected.is_ok() {
            accepted += 1;
        } else {
            refused += 1;
        }
        for (name, lex) in [("O0", lex_o0 as LexFn), ("O3", lex_o3 as LexFn)] {
            let (out, toks, refs) = run(src.as_bytes(), lex);
            let result = if out.nref == 0 { Ok(toks) } else { Err(refs) };
            if result != expected {
                failures.push(format!(
                    "{name} {}: actual {result:?}, expected {expected:?}",
                    path.display()
                ));
            }
            if let Some(binary) = &arm_a {
                let reference = std::process::Command::new(binary)
                    .arg("--spans")
                    .arg(path)
                    .output()
                    .unwrap();
                let mut actual = format!(
                    "ntok {} nref {} consumed {}\n",
                    if out.nref == 0 { out.ntok } else { 0 },
                    out.nref,
                    out.consumed
                );
                use std::fmt::Write;
                if let Ok(tokens) = &result {
                    for t in tokens {
                        writeln!(
                            actual,
                            "{} {} {} {} {}",
                            t.col_kind & 255,
                            t.start,
                            t.end,
                            t.line,
                            t.col_kind >> 8
                        )
                        .unwrap();
                    }
                } else if let Err(refs) = &result {
                    for r in refs {
                        writeln!(actual, "ref {} {} {}", r.id, r.line, r.col).unwrap();
                    }
                }
                if !reference.status.success() || reference.stdout != actual.as_bytes() {
                    failures.push(format!(
                        "{name} {}: arm (a) --spans differs",
                        path.display()
                    ));
                }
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
    println!("dev identity: {} files, accepted={accepted}, refused={refused}, {} mismatches, both builds vs ladder Rust spans/refusals (arm-a binary: {:?})", paths.len(), failures.len(), arm_a);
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
        for (name, lex) in [("O0", lex_o0 as LexFn), ("O3", lex_o3 as LexFn)] {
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
        "adversarial: {} cases per build, zero disagreements",
        sources.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
