use super::{number_overflows, token_bound, THRESHOLD};
use exact_lexer::{tokenize_all, TokenKind};
use std::collections::BTreeMap;
use std::path::Path;

fn check_number(text: &str, count: &mut usize) {
    let expected = text.parse::<f64>().unwrap().is_infinite();
    let actual = number_overflows(text.as_bytes());
    assert_eq!(actual, expected, "threshold disagreement: {text}");
    *count += 1;
}

fn adjacent(digits: &str, above: bool) -> String {
    let mut bytes = digits.as_bytes().to_vec();
    for digit in bytes.iter_mut().rev() {
        if above {
            if *digit < b'9' {
                *digit += 1;
                break;
            }
            *digit = b'0';
        } else {
            if *digit > b'0' {
                *digit -= 1;
                break;
            }
            *digit = b'9';
        }
    }
    String::from_utf8(bytes).unwrap()
}

#[test]
fn threshold_constant() {
    let mut digits: Vec<u8> = b"18014398509481983"
        .iter()
        .rev()
        .map(|b| b - b'0')
        .collect();
    for _ in 0..970 {
        let mut carry = 0;
        for digit in &mut digits {
            let doubled = *digit * 2 + carry;
            *digit = doubled % 10;
            carry = doubled / 10;
        }
        if carry != 0 {
            digits.push(carry);
        }
    }
    let decimal: Vec<u8> = digits.into_iter().rev().map(|b| b + b'0').collect();
    assert_eq!(decimal, THRESHOLD);
    println!("threshold constant: 309 digits = (2^54 - 1) * 2^970");
}

#[test]
fn threshold_directed() {
    let threshold = std::str::from_utf8(THRESHOLD).unwrap();
    let mut count = 0;
    for extra in 0..=800 {
        let scaled = format!("{threshold}{}", "0".repeat(extra));
        for digits in [
            adjacent(&scaled, false),
            scaled.clone(),
            adjacent(&scaled, true),
        ] {
            // [inferred] Adjacent exact decimals with step 10^-extra, in five equivalent forms.
            check_number(&format!("{digits}e-{extra}"), &mut count);
            check_number(&format!("00000{digits}E-{extra}"), &mut count);
            check_number(
                &format!("{}.{}e+308", &digits[..1], &digits[1..],),
                &mut count,
            );
            check_number(&format!("0.00000{digits}e+314"), &mut count);
            // [inferred] A decimal point at the value's units position; all 800 tail digits matter.
            let decimal = if extra == 0 {
                format!("{digits}.0")
            } else {
                format!("{}.{}", &digits[..309], &digits[309..])
            };
            check_number(&decimal, &mut count);
        }
    }
    for zeros in [0, 1, 16, 308, 800, 10_000, 100_000] {
        for digit in ["0", "1", "9"] {
            check_number(
                &format!("0.{}{digit}e+{}", "0".repeat(zeros), zeros + 309),
                &mut count,
            );
            check_number(
                &format!("{digit}{}e-{zeros}", "0".repeat(zeros)),
                &mut count,
            );
        }
        for sign in ["", "+", "-"] {
            for mantissa in ["0", "1", "17976931348623157", "999.9"] {
                check_number(
                    &format!("{mantissa}e{sign}{}", "9".repeat(zeros + 1)),
                    &mut count,
                );
                check_number(
                    &format!("{mantissa}e{sign}{}308", "0".repeat(zeros)),
                    &mut count,
                );
            }
        }
    }
    for text in [
        "0",
        "0000.000",
        "1e308",
        "1e309",
        "17976931348623157e292",
        "17976931348623158e292",
        "17976931348623159e292",
        "1e-99999",
        "9e+99999",
    ] {
        check_number(text, &mut count);
    }
    println!("threshold directed: {count} literals, zero disagreements");
}

#[test]
fn threshold_exponent_accumulator_cap() {
    // [observed] Grok's counterexamples (2026-10-24) and neighbours: mantissas
    // long enough that Rust's capped exponent (>= 0x10000 stops accumulating)
    // and the exact exponent fall on different sides of the threshold.
    let mut count = 0;
    for zeros in [65_227, 65_535, 65_536, 66_000] {
        for exp in ["65535", "65536", "65537", "655360", "6553600", "99999999999999999999"] {
            for sign in ["", "+", "-"] {
                check_number(&format!("0.{}1e{sign}{exp}", "0".repeat(zeros)), &mut count);
                check_number(&format!("1{}e{sign}{exp}", "0".repeat(zeros)), &mut count);
                check_number(&format!("9{}.5e{sign}{exp}", "0".repeat(zeros)), &mut count);
            }
        }
    }
    assert!(!number_overflows(format!("0.{}1e655360", "0".repeat(65_227)).as_bytes()));
    assert!(number_overflows(format!("1{}e-655360", "0".repeat(66_000)).as_bytes()));
    println!("threshold exponent cap: {count} literals, zero disagreements");
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
}

#[test]
#[ignore = "three million literal differential run; use --release --ignored --nocapture"]
fn threshold_random_millions() {
    let mut rng = Rng(0x6c65_7865_725f_5330);
    let mut count = 0;
    let mut families = [0usize; 3];
    for index in 0..3_000_000 {
        let family = index % 3;
        families[family] += 1;
        let mut digits = if family == 0 {
            let len = 17 + rng.below(1093);
            let mut digits = THRESHOLD[..len.min(309)].to_vec();
            digits.resize(len, b'0');
            let at = rng.below(len);
            digits[at] = b'0' + rng.below(10) as u8;
            digits
        } else {
            let len = 1 + rng.below(if family == 1 { 80 } else { 1600 });
            (0..len)
                .map(|_| b'0' + rng.below(10) as u8)
                .collect::<Vec<_>>()
        };
        let dot = 1 + rng.below(digits.len());
        let mut exponent = if family < 2 {
            309 - dot as i32 + rng.below(3) as i32 - 1
        } else {
            rng.below(5001) as i32 - 2500
        };
        if dot < digits.len() {
            digits.insert(dot, b'.');
        }
        let mut text = "0".repeat(rng.below(8));
        text.push_str(std::str::from_utf8(&digits).unwrap());
        if family == 2 && rng.below(32) == 0 {
            text.push_str(if rng.below(2) == 0 { "e+" } else { "e-" });
            text.push_str(&"9".repeat(20 + rng.below(300)));
        } else {
            if family == 0 && rng.below(4) != 0 {
                exponent = 309 - dot as i32;
            }
            text.push(if rng.below(2) == 0 { 'e' } else { 'E' });
            if exponent >= 0 && rng.below(2) == 0 {
                text.push('+');
            }
            text.push_str(&exponent.to_string());
        }
        check_number(&text, &mut count);
    }
    println!("threshold random: {count} literals, families={families:?}, seed=0x6c657865725f5330, zero disagreements");
}

#[test]
fn frozen_line_and_span_behavior() {
    for text in ["a", "a\n", "a\r\n", "a\r", "a\t", "a\u{a0}"] {
        let tokens = tokenize_all(text).unwrap();
        assert_eq!(
            (tokens[1].line, tokens[1].col, tokens[1].end_col),
            (1, 2, 2)
        );
        assert_eq!(tokens.last().unwrap().line, 2);
    }
    assert!(tokenize_all("a\tb").is_ok());
    for text in ["a\rb", "a\u{b}b", "a\u{a0}b", "\u{a0}a"] {
        assert_eq!(
            tokenize_all(text).unwrap_err()[0].id,
            "syntax-unexpected-char"
        );
    }
    let tokens = tokenize_all("a // x\n(\nfn\n").unwrap();
    let newlines: Vec<_> = tokens
        .iter()
        .filter(|t| t.kind == TokenKind::Newline)
        .map(|t| (t.line, t.col, t.end_col))
        .collect();
    assert_eq!(newlines, [(1, 7, 7), (2, 2, 2), (3, 3, 3)]);
    let huge = "9".repeat(400);
    assert!(
        matches!(tokenize_all(&huge).unwrap()[0].kind, TokenKind::Number(n) if n.is_infinite())
    );
    assert_eq!(
        tokenize_all("\"\\u2011\"").unwrap_err()[0].id,
        "syntax-bad-escape"
    );
}

#[test]
#[ignore = "aggregate-only corpus report; generate corpus first"]
fn corpus_aggregate() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bench/raw");
    for split in ["dev", "heldout"] {
        let mut accepted = 0;
        let mut refused = 0;
        let mut ids = BTreeMap::new();
        for entry in std::fs::read_dir(corpus.join(split)).unwrap() {
            let src = std::fs::read_to_string(entry.unwrap().path()).unwrap();
            match tokenize_all(&src) {
                Ok(tokens) => {
                    assert!(tokens.len() <= token_bound(src.len()));
                    accepted += 1;
                }
                Err(errors) => {
                    refused += 1;
                    if split == "dev" {
                        for error in errors {
                            *ids.entry(error.id).or_insert(0usize) += 1;
                        }
                    }
                }
            }
        }
        println!(
            "corpus {split}: files={}, accepted={accepted}, refused={refused}",
            accepted + refused
        );
        if split == "dev" {
            println!("dev refusal ids (record counts): {ids:?}");
        }
    }
}
