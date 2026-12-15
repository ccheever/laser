// Use the syntax port's token stream as the actual input to an independent
// instance of the stock parser. Neither instance knows the expected answers.
fn parse(src: &str) -> bool {
    let expected = contract_syntax::parse_source_all(src, 0);
    let actual = syntax_k::parse_source_all(src, 0);
    match (expected, actual) {
        (Ok(a), Ok(b)) => {
            assert_eq!(
                format!("{:?}", (a.launch, a.tests)),
                format!("{:?}", (b.launch, b.tests)),
                "{src:?}"
            );
            true
        }
        (Err(a), Err(b)) => {
            assert_eq!(a.len(), b.len(), "{src:?}");
            for (a, b) in a.iter().zip(b.iter()) {
                assert_eq!(
                    (
                        a.id,
                        &a.message,
                        a.span.line,
                        a.span.col,
                        a.span.end_col,
                        a.span.source_id
                    ),
                    (
                        b.id,
                        &b.message,
                        b.span.line,
                        b.span.col,
                        b.span.end_col,
                        b.span.source_id
                    ),
                    "{src:?}"
                );
            }
            false
        }
        _ => panic!("parser acceptance differs on {src:?}"),
    }
}

fn main() {
    let mut data = Vec::new();
    let mut count = 0;
    let mut refused = 0;
    for src in include!("sources.rs") {
        let mut v = vec![];
        record(src, Span::point(1, 1), &mut v);
        push(&mut data, v.len().try_into().unwrap());
        data.extend(v);
        if !parse(src) {
            refused += 1;
        }
        count += 1;
    }
    std::fs::write("decl.bin", data).unwrap();
    println!("inputs {count} refused {refused}");
    // Compose valid lines and malformed continuations from the same grammar.
    let mut seed = 0x832875cc_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let parts = [
        "tap \"a\"",
        "expect state x == ",
        "type ",
        "key ",
        "(",
        "[",
        "{",
        "]",
        "}",
        ")",
        " \r\n  ",
        "\n",
        "\t",
        "\\",
        "\"",
        "`",
        "0.01e-4ms",
        "42",
        "1e999",
        " \u{feff}",
        "🐦",
        "é",
        "==",
        "f(",
        "//",
        "null",
        "true",
        "tap ",
        " \"k\"",
        " history -1",
        " clock held ",
        "expect request ",
        " \0",
        "key ",
        "  ",
        "0xff",
    ];
    let mut text = String::new();
    let mut errors = 0;
    let mut trials = 0;
    for index in 0..1_000_000 {
        text.clear();
        if index % 4 != 0 {
            text.push_str("test \"t\"\n  ");
        }
        for _ in 0..next() >> 28 {
            text.push_str(parts[(next() >> 12) as usize % parts.len()]);
        }
        if index % 3 == 0 {
            text.push((index as u8) as char);
        }
        let a = Lexer::tokenize_all(&text, Span::point(1, 1));
        let b = syntax_k::Lexer::tokenize_all(&text, syntax_k::Span::point(1, 1));
        assert_eq!(
            format!("{a:?}"),
            format!("{b:?}"),
            "seed 832875cc index {index} {text:?}"
        );
        errors += usize::from(a.is_err());
        trials += 1;
    }
    println!("generated {trials} errors {errors}");
}
