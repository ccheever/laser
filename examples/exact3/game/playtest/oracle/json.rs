#![allow(dead_code)]
mod parse {
    include!(concat!(env!("PLAYTEST"), "/src/json/parse.rs"));
}
use parse::{Json, Parser};
mod encode {
    use super::Json;
    use std::fmt::Write as _;
    include!(concat!(env!("WORK"), "/quote.rs"));
}
fn quote(s: &str) {
    let mut data = (u32::try_from(s.len()).unwrap()).to_le_bytes().to_vec();
    data.extend(s.as_bytes());
    data.extend(encode::quote(s).as_bytes());
    super::emit("quote", &data);
}

fn tape(v: &Json, words: &mut Vec<u64>, text: &mut Vec<u8>) {
    let p = words.len();
    words.extend([0, 0]);
    match v {
        Json::Null => {}
        Json::Bool(b) => {
            words[p] = 1;
            words[p + 1] = *b as u64;
        }
        Json::Int(n) => {
            words[p] = 2;
            words[p + 1] = *n as u64;
        }
        Json::Float(n) => {
            words[p] = 3;
            words[p + 1] = n.to_bits();
        }
        Json::Str(s) => {
            words[p] = 4;
            let start = text.len();
            text.extend(s.as_bytes());
            words[p + 1] = start as u64 | (text.len() as u64) << 32;
        }
        Json::Arr(a) => {
            words[p] = 5;
            for x in a {
                tape(x, words, text);
            }
            words[p + 1] = words.len() as u64;
        }
        Json::Obj(m) => {
            words[p] = 6;
            for (key, value) in m.iter() {
                tape(&Json::Str(key.clone()), words, text);
                tape(value, words, text);
            }
            words[p + 1] = words.len() as u64;
        }
    }
}

fn check(s: &str, exact: bool) {
    let mut data = (u32::try_from(s.len()).unwrap()).to_le_bytes().to_vec();
    data.extend(s.as_bytes());
    match Parser::parse(s) {
        Ok(v) => {
            data.push(0);
            if exact {
                let mut words = vec![0];
                let mut text = vec![];
                tape(&v, &mut words, &mut text);
                words[0] = words.len() as u64;
                for x in words {
                    data.extend(x.to_le_bytes());
                }
                data.extend(text);
            }
        }
        Err(crate::PlaytestError::InvalidJson(msg)) => {
            let mut raw = Vec::new();
            crate::clock::field(&mut raw, s.as_bytes());
            raw.extend(msg.as_bytes());
            crate::emit("diagnostic", &raw);
            let names = [
                "trailing",
                "JSON nesting",
                "unexpected",
                "invalid literal",
                "expected string",
                "expected ':'",
                "expected ',' or '}'",
                "expected ',' or ']'",
                "unescaped",
                "unterminated escape",
                "missing low",
                "invalid low",
                "unpaired",
                "unknown escape",
                "unterminated string",
                "truncated",
                "invalid \\u",
                "invalid hex",
                "bad float",
                "non-finite",
                "bad integer",
            ];
            let n = names.iter().position(|k| msg.starts_with(k)).unwrap();
            data.push(1 + n as u8);
            if n == 2 || n == 3 {
                data.extend(
                    msg.split(' ')
                        .last()
                        .unwrap()
                        .parse::<u32>()
                        .unwrap()
                        .to_le_bytes(),
                );
            }
        }
        _ => panic!(),
    }
    super::emit("parse", &data);
}
pub fn run() {
    fields::run();
    for b in 0u8..=31 {
        check(&format!("\"\\{}\"", char::from(b)), true);
    }
    quote(&String::from_iter((0..32).map(char::from)));
    quote("line1\nline2\t\"quoted\"\\\u{0007}");
    quote("boss-🚀-ok");
    for s in include_str!(concat!(env!("WORK"), "/lines.txt")).lines() {
        check(s, false);
    }
    for s in [
        "",
        "[true, false, null, 123, -1.5, 0.125e2,1.,01,-.2]",
        "-9223372036854775808",
        "9223372036854775808",
        "123e-",
        "5e+1",
        "5E-1",
        r#""\uD800\u"#,
        "1e9999",
        " -",
        "    ?",
        "1x",
        " tr",
        "{1",
        "{\"a\" 2}",
        "{\"k\":0]",
        "[0}",
        "[1,]",
        "{}",
        "[]",
        "\"\n\"",
        "\"\\",
        "\"",
        "\"雪\"",
        r#""\u+041""#,
        r#""\uD800""#,
        r#""\ud801\u1234""#,
        r#""\uDC01""#,
        r#""\uD800\uDBFF""#,
        r#""\uD800\uDC00""#,
        r#""\uDBFF\uDFFF""#,
        r#""\uDBFF\uE000""#,
        r#""\uD800\uE000""#,
        r#""\ud800\nDC00""#,
        r#""\ud800\n""#,
        r#""\ud800\\u0041""#,
        r#"{"op":"checkpoint","name":"\uDBFF\uE000"}"#,
        r#"{"op":"checkpoint","name":"\ud800\nDC00"}"#,
        r#"{"name":"\ud800\uDC00","op":"checkpoint"}"#,
        r#""\x""#,
        r#""\u00"#,
        r#""\u000雪""#,
        r#""\u00gg""#,
        r#"{"a":[1,{"b":"\uD83D\uDE80"}],"b":"\b\f\n\r\t\\\/\"\u0000"}"#,
    ] {
        check(s, true);
    }
    for n in [32, 33, 34] {
        check(&format!("{}0{}", "[".repeat(n), "]".repeat(n)), true);
    }
}
mod fields {
    include!("fields.rs");
}
