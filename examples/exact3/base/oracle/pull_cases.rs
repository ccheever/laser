// serde_json::Error does not expose its private ErrorCode. Pin its exact
// Display labels and recover the slice cursor from byte-counted columns.
fn json_error(s: &[u8], e: &serde_json::Error) -> (u32, usize) {
    let labels = [
        "EOF while parsing a list",
        "EOF while parsing an object",
        "EOF while parsing a string",
        "EOF while parsing a value",
        "expected `:`",
        "expected `,` or `]`",
        "expected `,` or `}`",
        "expected ident",
        "expected value",
        "invalid escape",
        "invalid number",
        "number out of range",
        "invalid unicode code point",
        "control character (\\u0000-\\u001F) found while parsing a string",
        "key must be a string",
        "lone leading surrogate in hex escape",
        "trailing comma",
        "trailing characters",
        "unexpected end of hex escape",
        "recursion limit exceeded",
    ];
    let msg = e.to_string();
    let code = labels
        .iter()
        .position(|x| msg.split(" at line ").next() == Some(*x))
        .unwrap_or_else(|| panic!("{msg}")) as u32
        + 16;
    assert_eq!(code <= 19, e.is_eof());
    let off = s
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == 10)
        .take(e.line() - 1)
        .last()
        .map_or(0, |(i, _)| i + 1);
    (code, off + e.column())
}

fn number_answer(n: &serde_json::Number) -> (u32, u64) {
    if let Some(x) = n.as_u64() {
        (9, x)
    } else if let Some(x) = n.as_i64() {
        (10, x as u64)
    } else {
        (11, n.as_f64().unwrap().to_bits())
    }
}

fn power_bytes() -> Vec<u8> {
    (0..=308)
        .flat_map(|e| format!("1e{e}").parse::<f64>().unwrap().to_le_bytes())
        .collect()
}

fn numeric_cases() -> Vec<Vec<u8>> {
    let mut cases: Vec<Vec<u8>> = [
        "0",
        "-0",
        "-1",
        "1",
        "-9223372036854775808",
        "-9223372036854775809",
        "18446744073709551615",
        "18446744073709551616",
        "18446744073709551616.9e-1",
        "0.000000000000000000000001",
        "-0.0e+0",
        "1e-308",
        "1e-309",
        "1e-632",
        "5e-324",
        "1.7976931348623157e308",
        "1e309",
        "9e308",
        "-1e-2147483648",
        "1e21474836470",
        "0e2147483648",
        "1e2147483647",
        "1.0e3",
        "1.2E+20",
        "01",
        "-",
        "-x",
        "1.",
        "1.x",
        "1e",
        "1e+",
        "1e-]",
        "-.5",
        "1.234567890123456789012345e-123",
    ]
    .iter()
    .map(|s| s.as_bytes().to_vec())
    .collect();
    cases.push(format!("1{}e-999", "0".repeat(999)).into_bytes());
    cases
}

// Slice positions are independently derived from the original bytes only
// after serde_json accepts the entire document. Preserve order and duplicates.
fn ranges(s: &[u8]) -> Vec<(u32, usize, usize, u64)> {
    let mut v = vec![];
    let mut i = 0;
    while i < s.len() {
        let a = i;
        let c = s[i];
        i += 1;
        let mut bits = 0;
        let tag = match c {
            b' ' | b'\t' | b'\r' | b'\n' | b':' | b',' => continue,
            b'[' => 1,
            b']' => 2,
            b'{' => 3,
            b'}' => 4,
            b'"' => {
                while s[i] != b'"' {
                    if s[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                i += 1;
                if s[i..].iter().find(|b| !b.is_ascii_whitespace()) == Some(&b':') {
                    5
                } else {
                    6
                }
            }
            b'n' => {
                i += 3;
                7
            }
            b't' => {
                i += 3;
                8
            }
            b'f' => {
                i += 4;
                12
            }
            _ => {
                while i < s.len() && matches!(s[i], b'0'..=b'9' | b'e' | b'E' | b'+' | b'-' | b'.')
                {
                    i += 1;
                }
                let n = serde_json::from_slice::<serde_json::Number>(&s[a..i]).unwrap();
                let (tag, b) = number_answer(&n);
                bits = b;
                tag
            }
        };
        v.push((tag, a, i, bits));
    }
    v.push((0, i, i, 0));
    v
}

fn syntax_cases() -> Vec<Vec<u8>> {
    let mut v: Vec<Vec<u8>> = [
        b"" as &[u8],
        b" \r\n ",
        b"[",
        b"{",
        br#""\u+000""#,
        br#""\udfff""#,
        br#""\ue000""#,
        b"[1,",
        b"{\"a\":1,",
        b"{\"a\"",
        b"{\"a\":",
        b"{\"a\"0}",
        b"[0 1]",
        b"{\"x\":0 x}",
        b"na",
        b"nul",
        b"nule",
        b"tru",
        b"fals",
        b"x",
        b"null false",
        b"{true}",
        b"{\"k\":0,3}",
        b"[0,]",
        b"{\"k\":0,}",
        b"[\n }",
        b"\"ab",
        b"\"\\",
        b"\"\\u",
        b"\"\\u1f\"",
        b"\"\\uG002\"",
        b"\"\\v\"",
        b"\"\n\"",
        b"\"\\udc00\"",
        b"\"\\ud800",
        b"\"\\ud800x\"",
        b"\"\\ud800\\",
        b"\"\\ud800\\t\"",
        b"\"\\ud800\\u12",
        b"\"\\ud800\\uxxxx\"",
        b"\"\\ud800\\u0000\"",
        b"\"\xff\"",
        b"\"\xed\xa0\x80\\u00ff\"",
        b"\"a\xc0\\u20ac\"",
        b"\"\xf0\\ud800\\udc00\"",
        b"\"\\n\x80\\u0031\"",
        b"\"\xff\\u00rr\"",
        b"\"\xff",
        b"\"\xff\0\"",
        b"\t[{},true,\nfalse, null, -1, 0, -0.0]  ",
        br#" {"x":[3,{"x":"\ud800\udc00"}],"x":"a","\u0061":"\b\f\/\n\r\t\"\\"}"#,
        "{\"✨\":\"ß🌳\"}".as_bytes(),
    ]
    .iter()
    .map(|s| s.to_vec())
    .collect();
    v.push(vec![91; 128]);
    v
}

fn upstream() -> std::collections::BTreeSet<Vec<u8>> {
    use std::{collections::BTreeSet, path::Path};
    fn tokens(stream: proc_macro2::TokenStream, cases: &mut BTreeSet<Vec<u8>>) {
        for tok in stream {
            match tok {
                proc_macro2::TokenTree::Group(g) => tokens(g.stream(), cases),
                proc_macro2::TokenTree::Literal(l) => match syn::Lit::new(l) {
                    syn::Lit::Str(s) => {
                        cases.insert(s.value().into_bytes());
                    }
                    syn::Lit::ByteStr(s) => {
                        cases.insert(s.value());
                    }
                    syn::Lit::Int(n) => {
                        cases.insert(n.base10_digits().as_bytes().to_vec());
                    }
                    syn::Lit::Float(n) => {
                        cases.insert(n.base10_digits().as_bytes().to_vec());
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
    fn visit(dir: &Path, cases: &mut BTreeSet<Vec<u8>>) {
        for item in std::fs::read_dir(dir).unwrap() {
            let p = item.unwrap().path();
            if p.is_dir() {
                visit(&p, cases);
            } else if p.extension().is_some_and(|x| x == "rs") {
                tokens(std::fs::read_to_string(p).unwrap().parse().unwrap(), cases);
            }
        }
    }
    let mut cases = BTreeSet::new();
    visit(
        Path::new(&std::env::var("BASE_JSON_TESTS").unwrap()),
        &mut cases,
    );
    assert!(cases.len() > 500);
    cases
}

fn documents(mut check: impl FnMut(&[u8])) {
    let upstream = upstream();
    for bytes in &upstream {
        check(bytes);
    }
    println!(
        "{} unique literals from the pinned serde_json tests tree",
        upstream.len()
    );
    for s in syntax_cases().into_iter().chain(numeric_cases()) {
        check(&s);
        for i in 0..s.len().min(90) {
            check(&s[..i]);
            for b in [
                0, 10, 32, 34, 44, 45, 48, 58, 91, 92, 93, 123, 125, 128, 255,
            ] {
                let mut m = s.clone();
                m[i] = b;
                check(&m);
            }
        }
    }
    for n in [126, 127, 128, 129] {
        check(format!("{}0{}", "[".repeat(n), "]".repeat(n)).as_bytes());
        check(format!("{}0{}", "{\"x\":".repeat(n), "}".repeat(n)).as_bytes());
    }
    let mut g = Seed(7631);
    for i in 0..1_000_000 {
        let x = g.next();
        let f = f64::from_bits(g.next());
        let s = match i % 5 {
            0 => g.bytes(i % 48),
            1 => format!("{x}.{}e{}", g.next(), (g.next() % 760) as i32 - 410).into_bytes(),
            2 => serde_json::to_vec(&f).unwrap(),
            _ => {
                let ch = char::from_u32((x % 0x110000) as u32).unwrap_or('☃');
                let mut s = format!(
                    r#"{{"z":[null,"{}\t",false],"a":{},"z":{{"n":{},"l":[]}}}}"#,
                    ch.escape_debug(),
                    x,
                    serde_json::to_string(&f).unwrap()
                )
                .into_bytes();
                if i % 5 == 4 {
                    let j = g.next() as usize % s.len();
                    s[j] = g.next() as u8;
                }
                s
            }
        };
        check(&s);
    }
}
