mod matching;
use exact_core::CoreFault;
use exact_core_http::Tokens;
fn hex(b: &[u8]) -> String {
    b.iter().map(|v| format!("{v:02x}")).collect()
}
#[path = "adapter/width.rs"]
mod size;
fn main() {
    assert_eq!(size::width(u32::MAX as usize), Ok(u32::MAX));
    assert_eq!(
        size::width(u32::MAX as usize + 1),
        Err(CoreFault::IntegerOverflow)
    );
    tokens();
    numbers();
    skip_cases();
    matching::harvest();
    let mut cases = vec![
        b"\" \xc2\x80\"".to_vec(),
        b"\"\xc1\x80\"".to_vec(),
        br#""\u009f""#.to_vec(),
        br#""\uD800xudfff""#.to_vec(),
        br#""la\u0062el""#.to_vec(),
        br#""\uD83D\uDE80\n\"\\""#.to_vec(),
        b" \"hello\"".to_vec(),
        br#""abc\uZ123""#.to_vec(),
        b"\t\r\n \"a\"".to_vec(),
        br#""\uDC00""#.to_vec(),
        b"\"\xff\"".to_vec(),
        br#""\uD83D\u0041""#.to_vec(),
        b"\"unfinished".to_vec(),
        br#""\u0061""#.to_vec(),
        b"\"nested\"".to_vec(),
    ];
    cases.extend([
        vec![34, 244, 143, 191, 191, 34],
        vec![34, 245, 128, 128, 128, 34],
    ]);
    let mut seed = 8991_u32;
    for i in 0..10 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(format!("\"{}🚀\"", "a".repeat(59 + i)).into_bytes());
        cases.push(vec![34, (seed >> 24) as u8, 34]);
    }
    for input in cases {
        for &limit in if input == br#""la\u0062el""# {
            &[0, 1, 12][..]
        } else {
            &[8, 100][..]
        } {
            let mut bytes = input.iter().copied();
            let mut json = Tokens::new(&mut bytes, limit);
            let mut chunks = Vec::new();
            let r = json.string(|s| {
                chunks.push(s.len() as u8);
                chunks.extend(s.as_bytes());
                Ok(())
            });
            let code = match r {
                Ok(()) => 1,
                Err(CoreFault::MalformedRecord) => 2,
                Err(CoreFault::BudgetExceeded) => 3,
                _ => panic!(),
            };
            println!(
                "string {limit} {} {code} {} {}",
                hex(&input),
                input.len() - bytes.len(),
                if chunks.is_empty() {
                    ".".into()
                } else {
                    hex(&chunks)
                }
            );
        }
    }
}
fn numbers() {
    use exact_core::{codec::WireKind, keyed::Scalar};
    let mut cases = [
        "0",
        "-0",
        "-42",
        "9223372036854775800",
        "1e18",
        "1e19",
        "1e20",
        "922337203685477581e1",
        "0128",
        "123.000",
        "-92233720368547758080e-1",
        "-92233720368547758080e-2",
        "1.23e-4",
        "1.",
        "1.0e+2",
        "1e",
        "-",
        "4294967296",
        "9223372036854775807",
        "9223372036854775808",
        "1e999999999999999999999",
        "0e-99999999999999999999",
        "10e-1",
        "-1.5",
        "0.0100e2",
    ]
    .map(String::from)
    .to_vec();
    cases.push("9".repeat(65));
    for s in cases {
        for k in [WireKind::I64, WireKind::U32] {
            let mut j = Tokens::new(s.bytes(), 64);
            let (code, bits) = match j.value(k, 8) {
                Ok(Scalar::I64(x)) => (1, x as u64),
                Ok(Scalar::U32(x)) => (1, x as u64),
                Err(CoreFault::MalformedRecord) => (2, 0),
                Err(CoreFault::BudgetExceeded) => (3, 0),
                _ => panic!(),
            };
            println!("number {} {} {} {}", k as u8, hex(s.as_bytes()), code, bits)
        }
    }
}

fn skip_cases() {
    let cases = [
        "[]x",
        "[true,null,false]#",
        "[null,]",
        "[1,2",
        "[1 2]",
        "{}]",
        "{\"x\":[]}!",
        "{\"x\":null,}",
        "{3:4}",
        "{\"x\" null}",
        "true ",
        "false!",
        "falseX",
        "flse",
        "null\t",
        "nul",
        "1.2e-3,",
        "1e",
        "0",
        "\"abc\",",
        "\"\\udc00\"",
        " ",
        "",
        " [ [3] ] ",
    ];
    for raw in cases {
        for base in [0, 63, 64] {
            let mut tokens = Tokens::new(raw.bytes(), 64);
            let code = match tokens.skip(base) {
                Ok(()) => 1,
                Err(CoreFault::MalformedRecord) => 2,
                Err(CoreFault::BudgetExceeded) => 3,
                Err(CoreFault::DepthBudgetExceeded) => 4,
                _ => panic!(),
            };
            println!(
                "skip {base} {} {code} {}",
                hex(raw.as_bytes()),
                tokens.peek().map_or(256, u32::from)
            );
        }
    }
}
fn tokens() {
    use exact_core::{codec::WireKind, keyed::Scalar};
    for s in [
        "[]!",
        " [0, 255, 2e1]?",
        "[1,]",
        "[256]",
        "[-1]",
        "[1 2]",
        "[",
        "[1,2,3,4]",
        "[0.1]",
    ] {
        for max in [0, 1, 3, 4] {
            let mut j = Tokens::new(s.bytes(), 64);
            let (code, b) = match j.value(WireKind::Bytes, max) {
                Ok(Scalar::Bytes(b)) => (1, b),
                Err(CoreFault::MalformedRecord) => (2, vec![]),
                _ => panic!(),
            };
            println!(
                "array {} {max} {code} {} {}",
                hex(s.as_bytes()),
                j.peek().map_or(256, u32::from),
                hex(&b)
            );
        }
    }
    for (s, word) in [
        ("", ""),
        ("!", ""),
        ("t", "true"),
        ("true!", "true"),
        ("trUe", "true"),
        ("null", "false"),
    ] {
        let mut j = Tokens::new(s.bytes(), 64);
        let code = if j.literal(word.as_bytes()).is_ok() {
            1
        } else {
            2
        };
        println!(
            "word {} {} {code} {}",
            hex(s.as_bytes()),
            hex(word.as_bytes()),
            j.peek().map_or(256, u32::from)
        );
    }
}
