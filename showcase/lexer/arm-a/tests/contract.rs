use lexer_arm_a::lex;
use lexer_common::{check_goldens, project, token_bound, LexOut, Padded, Refusal, Token};
use std::path::Path;

fn run(src: &str) -> (LexOut, Vec<Token>, [Refusal; 20]) {
    let padded = Padded::new(src.as_bytes());
    let mut toks = vec![Token::default(); token_bound(src.len())];
    let mut refs = [Refusal::default(); 20];
    let out = unsafe {
        lex(
            padded.as_ptr(),
            src.len(),
            toks.as_mut_ptr(),
            toks.len(),
            refs.as_mut_ptr(),
        )
    };
    (out, toks, refs)
}

#[test]
fn all_goldens() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../ladder/02-lexer/fixtures");
    let count = check_goldens(lex, fixtures).unwrap();
    assert_eq!(count, 32);
    println!("goldens: {count}/32 byte-identical");
}

#[test]
fn records_padding_and_refusal_limit() {
    assert_eq!(std::mem::size_of::<Token>(), 16);
    assert_eq!(std::mem::align_of::<Token>(), 4);
    assert_eq!(std::mem::size_of::<Refusal>(), 12);
    let padded = Padded::new(b"a");
    assert_eq!(
        unsafe { std::slice::from_raw_parts(padded.as_ptr().add(1), 64) },
        &[b'\n'; 64]
    );
    let src = "@\r\n".repeat(25);
    let (out, _, refs) = run(&src);
    assert_eq!(
        out,
        LexOut {
            ntok: 0,
            nref: 20,
            consumed: 60
        }
    );
    assert_eq!(
        refs[19],
        Refusal {
            id: 7,
            line: 20,
            col: 1
        }
    );
    for src in [
        "",
        "a",
        "a\n",
        "a\r\n",
        "a\r",
        "a\t",
        "a\u{a0}",
        "a\tb",
        "a\rb",
        "a\u{b}b",
        "a\u{a0}b",
        "\u{a0}a",
        "a // x\n(\nfn\n",
        "\"\\u2011\"",
        "\"\\é\"",
        "\"abc\\ \t",
        "1e999+2",
    ] {
        let (out, toks, refs) = run(src);
        match exact_lexer::tokenize_all(src) {
            Ok(expected) => {
                assert_eq!(out.nref, 0, "{src:?}");
                assert_eq!(out.ntok, expected.len(), "{src:?}");
                for (t, e) in toks.iter().zip(expected) {
                    let col = t.col_kind >> 8;
                    assert_eq!(
                        (t.line, col, col + t.end - t.start),
                        (e.line, e.col, e.end_col),
                        "{src:?}"
                    );
                }
            }
            Err(expected) => {
                assert_eq!(out.nref, expected.len(), "{src:?}");
                for (r, e) in refs.iter().zip(expected) {
                    assert_eq!((r.line, r.col), (e.line, e.col), "{src:?}");
                }
            }
        }
        assert!(!project(src.as_bytes(), out, &toks, &refs).is_empty());
    }
}

#[test]
fn deep_stacks_and_canaries() {
    let mut sources = Vec::new();
    let mut indent = String::new();
    for depth in 0..1024 {
        indent.push_str(&" ".repeat(depth));
        indent.push_str("x\n");
    }
    sources.push(indent);
    sources.push(format!(
        "{}x{}",
        "`${".repeat(100_000),
        "}`".repeat(100_000)
    ));
    sources.push("`${".repeat(100_000));
    sources.push(format!("{}@\n{}", " .\n".repeat(500), "   @\n".repeat(21)));
    for src in sources {
        let padded = Padded::new(src.as_bytes());
        let cap = token_bound(src.len());
        let guard = Token {
            start: 0xdeadbeef,
            ..Token::default()
        };
        let mut toks = vec![guard; cap + 2];
        let ref_guard = Refusal {
            id: 0xdeadbeef,
            ..Refusal::default()
        };
        let mut refs = [ref_guard; 22];
        let out = unsafe {
            lex(
                padded.as_ptr(),
                src.len(),
                toks.as_mut_ptr().add(1),
                cap,
                refs.as_mut_ptr().add(1),
            )
        };
        assert!(out.ntok <= cap && out.nref <= 20 && out.consumed <= src.len());
        assert_eq!(toks[0], guard);
        assert_eq!(toks[cap + 1], guard);
        assert_eq!(refs[0], ref_guard);
        assert_eq!(refs[21], ref_guard);
        match exact_lexer::tokenize_all(&src) {
            Ok(expected) => {
                assert_eq!(out.nref, 0);
                assert_eq!(out.ntok, expected.len());
            }
            Err(expected) => assert_eq!(out.nref, expected.len()),
        }
    }
}

#[test]
fn golden_checker_reports_every_mismatch() {
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let root = std::env::temp_dir();
    let dir = (0..)
        .find_map(|index| {
            let path = root.join(format!("lexer-goldens-{}-{index}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => Some(Temp(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
                Err(e) => panic!("{e}"),
            }
        })
        .unwrap();
    for split in ["public", "withheld"] {
        let split_dir = dir.0.join(split);
        std::fs::create_dir(&split_dir).unwrap();
        std::fs::write(split_dir.join("first.exact"), "a").unwrap();
        std::fs::write(split_dir.join("first.jsonl"), "wrong\n").unwrap();
        std::fs::write(split_dir.join("second.exact"), "b").unwrap();
        std::fs::write(split_dir.join("second.jsonl"), "wrong again\n").unwrap();
    }
    let error = check_goldens(lex, &dir.0).unwrap_err();
    assert!(
        error.starts_with("4 failures across 4 fixtures:"),
        "{error}"
    );
    for split in ["public", "withheld"] {
        for name in ["first", "second"] {
            assert!(error.contains(&format!("{split}/{name}.exact")), "{error}");
        }
    }
}
