#![allow(dead_code)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
use exact_diag::Range;
use serde_json::{json, Value};
fn labels() -> [&'static str; 20] {
    [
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
    ]
}
fn reference(s: &[u8]) -> (u32, Option<Value>, Option<Vec<String>>, [usize; 3]) {
    let value = match serde_json::from_slice::<Value>(s) {
        Ok(v) => v,
        Err(e) => {
            let text = String::from_utf8_lossy(s);
            let offset = text
                .split_inclusive('\n')
                .take(e.line().saturating_sub(1))
                .map(str::len)
                .sum::<usize>()
                + e.column().saturating_sub(1);
            let r = Range::in_text("p", &text, offset, offset);
            let msg = e.to_string();
            let label = msg.rsplit_once(" at line ").map(|p| p.0).unwrap_or(&msg);
            let id = labels()
                .iter()
                .position(|x| *x == label)
                .unwrap_or_else(|| panic!("missing label {msg}"));
            return (16 + id as u32, None, None, [r.start, r.line, r.column]);
        }
    };
    let mut out = (0, None, None, [0; 3]);
    match value {
        Value::Array(_) => out.1 = Some(value),
        Value::Object(mut fields) => match fields.remove("findings") {
            Some(v @ Value::Array(_)) => {
                out.1 = Some(v);
                out.2 = fields
                    .get("receipt")
                    .and_then(|v| v.get("argv"))
                    .and_then(|a| serde_json::from_value(a.clone()).ok())
            }
            _ => out.0 = 1,
        },
        _ => out.0 = 2,
    }
    out
}
fn check(s: &[u8], sample: bool) -> u32 {
    let mut tmp = vec![0; 3 * s.len()];
    let mut r = [0; 8];
    let ret = k::xcli_fix_records(s, &mut tmp, &mut r).unwrap();
    assert_eq!(ret, 0, "{s:?}");
    let a = if r[2] == 0 {
        None
    } else {
        Some(serde_json::from_slice(&s[r[1] as usize..r[2] as usize]).unwrap())
    };
    let b = if r[4] == 0 {
        None
    } else {
        Some(serde_json::from_slice(&s[r[3] as usize..r[4] as usize]).unwrap())
    };
    let actual = (r[0], a, b, [r[5] as usize, r[6] as usize, r[7] as usize]);
    let expected = reference(s);
    assert_eq!(actual, expected, "input {s:?}, fields {r:?}");
    if sample {
        println!("{}", json!([s, r]));
    }
    r[0]
}
fn main() {
    let fixed: &[&[u8]] = &[
        b"[]",
        br#" [1,null,{}] "#,
        b"{}",
        b"false",
        b"null",
        b"33",
        br#"{"findings":42}"#,
        br#"{"findings":[],"receipt":{"argv":[]}}"#,
        br#"{"receipt":{"argv":["hi","a\n"]},"findings":[[1,[2]]]}"#,
        br#"{"receipt":{"argv":[{}]},"findings":[]}"#,
        br#"{"receipt":{"argv":["a"],"argv":false},"findings":[]}"#,
        br#"{"findings":[0],"receipt":{"argv":["a"]},"receipt":{"argv":[1]}}"#,
        br#"{"findings":[],"find\u0069ngs":[2],"rec\u0065ipt":{"a\u0072gv":["4"]}}"#,
        br#"{"findings":[1],"findings":null}"#,
        b"[",
        b"{",
        b"\"",
        b"",
        b"{\"a\" 1}",
        b"[1 2]",
        b"{\"a\":3 \"b\":4}",
        b"truX",
        b"?",
        br#""\p""#,
        b"01",
        b"-",
        b"1e400",
        b"\"\xff\"",
        b"\"\n\"",
        b"{a:0}",
        br#""\uDC00""#,
        b"[1,]",
        b"[]a",
        br#""\uD800""#,
        b"[\"\xc3\xa9",
        b"\n",
        b"[\n",
        b"[\n\n  \r?",
        b" [\"\xf0\x80\xa0",
        b"\xff\xfe",
    ];
    for s in fixed {
        check(s, true);
    }
    check(&[b'['; 128], true);
    let mut seed = 0xd942f5c16a08e701u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let parts: &[&[u8]] = &[
        b"[]",
        b"{}",
        b"[1,[2],3]",
        br#"["x","y"]"#,
        br#"[""]"#,
        b"false",
        b"null",
        b" -0 ",
        b"1e400",
        b"\"x\"",
        b"\xff",
        br#"["\uDC00"]"#,
        b"\n 1 ",
        b"  ",
        b"\"\0\"",
        br#"{"argv":["z"]}"#,
    ];
    let mut counts = [0usize; 36];
    for i in 0..1_000_000 {
        let mut s = Vec::new();
        match i % 10 {
            0..=4 => {
                s.extend(br#"{"findings":"#);
                s.extend(parts[next(parts.len())]);
                s.extend(br#","receipt":{"argv":"#);
                s.extend(parts[next(parts.len())]);
                if next(3) == 0 {
                    s.extend(br#","argv":["override"]"#)
                }
                s.push(b'}');
                if next(3) == 0 {
                    s.extend(br#","find\u0069ngs":[false]"#)
                }
                if next(5) == 0 {
                    s.extend(br#","receipt":{}"#)
                }
                s.push(b'}');
            }
            5 => {
                let n = next(135);
                s.resize(n, b'[');
                s.extend(parts[next(parts.len())]);
                s.resize(s.len() + n, b']');
            }
            6 => {
                s.extend(b"[\"");
                for _ in 0..next(24) {
                    s.push(next(256) as u8)
                }
                s.extend(b"\"]");
            }
            _ => s.extend(fixed[next(fixed.len())]),
        }
        if next(3) == 0 {
            let j = next(s.len() + 1);
            match next(3) {
                0 => s.truncate(j),
                1 => s.insert(j, next(256) as u8),
                _ => s.extend([b'\n', next(256) as u8]),
            }
        }
        counts[check(&s, false) as usize] += 1;
    }
    println!(
        "{}",
        json!({"seed":"d942f5c16a08e701","counts":counts.to_vec(),"total":counts.iter().sum::<usize>()})
    );
}
