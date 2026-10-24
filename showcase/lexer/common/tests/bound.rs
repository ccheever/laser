use exact_lexer::tokenize_all;
use lexer_common::{token_bound, Padded, Refusal, Token};
use std::path::Path;

#[derive(Default)]
struct BoundRun {
    accepted: usize,
    refused: usize,
    max_tokens: usize,
    max_bytes: usize,
    witnesses: Vec<String>,
}
impl BoundRun {
    fn check(&mut self, label: &str, src: &str) {
        let padded = Padded::new(src.as_bytes());
        let cap = token_bound(src.len());
        let guard = Token {
            start: u32::MAX,
            ..Token::default()
        };
        let mut records = vec![guard; cap + 1];
        let mut refs = [Refusal::default(); 20];
        let out = unsafe {
            lexer_arm_a::lex(
                padded.as_ptr(),
                src.len(),
                records.as_mut_ptr(),
                cap,
                refs.as_mut_ptr(),
            )
        };
        assert!(
            out.ntok <= cap && out.nref <= 20 && out.consumed <= src.len(),
            "{label}: {out:?}"
        );
        assert_eq!(records[cap], guard, "{label}: buffer overrun");
        match tokenize_all(src) {
            Ok(tokens) => {
                assert_eq!(out.nref, 0, "{label}: {src:?}");
                assert_eq!(out.ntok, tokens.len(), "{label}: {src:?}");
                for (record, expected) in records.iter().zip(&tokens) {
                    let col = record.col_kind >> 8;
                    assert_eq!(
                        (record.line, col, col + record.end - record.start),
                        (expected.line, expected.col, expected.end_col),
                        "{label}: {src:?}"
                    );
                }
                assert!(
                    tokens.len() <= token_bound(src.len()),
                    "{label}: {} tokens / {} bytes",
                    tokens.len(),
                    src.len()
                );
                self.accepted += 1;
                if !src.is_empty() {
                    let lhs = tokens.len() * self.max_bytes;
                    let rhs = self.max_tokens * src.len();
                    if self.max_bytes == 0 || lhs > rhs {
                        self.max_tokens = tokens.len();
                        self.max_bytes = src.len();
                        self.witnesses.clear();
                    }
                    if tokens.len() * self.max_bytes == self.max_tokens * src.len()
                        && self.witnesses.len() < 40
                    {
                        self.witnesses.push(format!("{label}: {src:?}"));
                    }
                }
            }
            Err(errors) => {
                assert_eq!(out.nref, errors.len(), "{label}: {src:?}");
                for (record, expected) in refs.iter().zip(&errors) {
                    assert_eq!(
                        (record.line, record.col),
                        (expected.line, expected.col),
                        "{label}: {src:?}"
                    );
                }
                assert!(!errors.is_empty() && errors.len() <= 20, "{label}");
                self.refused += 1;
            }
        }
    }
}

#[test]
fn bound_adversarial_and_goldens() {
    assert_eq!(token_bound(0), 1);
    assert_eq!(token_bound(16_777_214), 33_554_429);
    assert_eq!(token_bound(usize::MAX), usize::MAX);
    let mut run = BoundRun::default();
    let alphabet = b" .\n()a\t@";
    for len in 0..=6u32 {
        for mut bits in 0..alphabet.len().pow(len) {
            let mut text = vec![0; len as usize];
            for b in &mut text {
                *b = alphabet[bits % alphabet.len()];
                bits /= alphabet.len();
            }
            run.check("exhaustive", std::str::from_utf8(&text).unwrap());
        }
    }
    for width in [1, 2, 3, 8, 64, 257, 1024, 8192] {
        for punct in [".", ",", ":", ")", "+-*/%<>!", "(){}[]", "==!=<=>=&&||=>"] {
            run.check("dense punctuation", &punct.repeat(width));
        }
        for line in [
            "a\n",
            ".\n",
            " .\n.\n",
            "(\nfn\n",
            "(\ncomponent\n",
            "(\n\t)\n",
            "a\r\n",
            "a\n\n//x\n",
            "  x=1\n y=2\n",
        ] {
            run.check("repeated lines/reset", &line.repeat(width));
        }
    }
    for depth in [1, 2, 3, 8, 32, 128] {
        let mut text = String::new();
        for _ in 0..8 {
            for level in 0..depth {
                text.push_str(&" ".repeat(level));
                text.push_str(".\n");
            }
            for level in (0..depth).rev() {
                text.push_str(&" ".repeat(level));
                text.push_str(".\n");
            }
        }
        run.check("alternating deep indentation", &text);
        run.check(
            "attribute reindent",
            &format!("{}x=1\n y=2\nz\n", " ".repeat(depth + 1)),
        );
    }
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../ladder/02-lexer/fixtures");
    for split in ["public", "withheld"] {
        let mut paths = std::fs::read_dir(fixtures.join(split))
            .unwrap()
            .map(|p| p.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "exact"))
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            run.check(
                path.file_name().unwrap().to_str().unwrap(),
                &std::fs::read_to_string(&path).unwrap(),
            );
        }
    }
    println!(
        "bound: accepted={}, refused={}, max tokens/byte={}/{} = {}",
        run.accepted,
        run.refused,
        run.max_tokens,
        run.max_bytes,
        run.max_tokens as f64 / run.max_bytes as f64
    );
    println!("maximum witnesses: {:?}", run.witnesses);
    assert_eq!(tokenize_all(" .").unwrap().len(), token_bound(2));
}
