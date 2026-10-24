use crate::{LexOut, Refusal, Token};
use std::fmt::Write as _;

/// [inferred] The sole lexical projection: values, refusal messages, and golden JSONL.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — conversion is outside lex
pub fn project(src: &[u8], out: LexOut, toks: &[Token], refs: &[Refusal]) -> String {
    fn quoted(out: &mut String, text: &str) {
        out.push('"');
        for c in text.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\t' => out.push_str("\\t"),
                '\r' => out.push_str("\\r"),
                '\u{08}' => out.push_str("\\b"),
                '\u{0c}' => out.push_str("\\f"),
                c if c < ' ' => write!(out, "\\u{:04x}", c as u32).unwrap(),
                c => out.push(c),
            }
        }
        out.push('"');
    }
    let src = std::str::from_utf8(src).expect("contract input is UTF-8");
    let mut json = String::new();
    if out.nref != 0 {
        let lines: Vec<_> = src.lines().collect();
        for r in &refs[..out.nref] {
            let text = lines[r.line as usize - 1].trim_end();
            let rest = &text[r.col as usize - 1..];
            let (id, message) = match r.id {
                1 => ("syntax-tab-indent", "indent with spaces, not tabs".into()),
                2 => ("syntax-bad-dedent", "indentation does not match any enclosing level".into()),
                3 => {
                    let end = rest.bytes().take_while(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')).count();
                    // [inferred] Stop at the literal's exponent digits, rather than following punctuation.
                    let bytes = rest.as_bytes();
                    let mut p = 0;
                    while p < end && bytes[p].is_ascii_digit() { p += 1; }
                    if bytes.get(p) == Some(&b'.') && bytes.get(p + 1).is_some_and(u8::is_ascii_digit) {
                        p += 1;
                        while p < end && bytes[p].is_ascii_digit() { p += 1; }
                    }
                    if matches!(bytes.get(p), Some(b'e' | b'E')) {
                        p += 1;
                        if matches!(bytes.get(p), Some(b'+' | b'-')) { p += 1; }
                        while p < end && bytes[p].is_ascii_digit() { p += 1; }
                    }
                    ("syntax-bad-number", format!("`{}` is not a number", &rest[..p]))
                }
                4 => {
                    let escapes = r#"a string accepts \n \t \" \\ \` \$"#;
                    let mut chars = rest[1..].chars();
                    let message = loop {
                        match chars.next() {
                            Some('\\') => match chars.next() {
                                None => break format!("a `\\` ends the line, escaping nothing; {escapes}"),
                                Some('n' | 't' | '"' | '\\' | '`' | '$') => {},
                                Some(c) => break format!("unknown escape `\\{c}`; {escapes}"),
                            },
                            Some(_) => {},
                            None => panic!("bad-escape record must point to a bad escape"),
                        }
                    };
                    ("syntax-bad-escape", message)
                }
                5 => ("syntax-unterminated-string", "string never closes".into()),
                6 => ("syntax-unterminated-template", "template string never closes".into()),
                7 if rest.starts_with('#') => ("syntax-unexpected-char", "unexpected `#`: a hex color is `#` and 3, 4, 6 or 8 hex digits (`#1f9d62`), and a comment starts with `//`".into()),
                7 => ("syntax-unexpected-char", format!("unexpected `{}`", rest.chars().next().unwrap())),
                _ => panic!("unknown refusal id {}", r.id),
            };
            json.push_str("{\"error\":");
            quoted(&mut json, id);
            json.push_str(",\"message\":");
            quoted(&mut json, &message);
            writeln!(json, ",\"line\":{},\"col\":{}}}", r.line, r.col).unwrap();
        }
        return json;
    }
    for t in &toks[..out.ntok] {
        let kind = (t.col_kind & 255) as u8;
        let col = t.col_kind >> 8;
        let text = &src[t.start as usize..t.end as usize];
        json.push_str("{\"token\":");
        match kind {
            2 => write!(json, "{{\"number\":{}}}", text.parse::<f64>().unwrap()).unwrap(),
            1 | 3 | 4 | 5 | 16..=41 => {
                let key = match kind {
                    1 => "ident",
                    3 | 5 => "str",
                    4 => "template",
                    _ => "punct",
                };
                write!(json, "{{\"{key}\":").unwrap();
                if kind == 3 {
                    let mut value = String::new();
                    let mut chars = text[1..text.len() - 1].chars();
                    while let Some(c) = chars.next() {
                        value.push(if c == '\\' {
                            match chars.next().unwrap() {
                                'n' => '\n',
                                't' => '\t',
                                c @ ('"' | '\\' | '`' | '$') => c,
                                _ => panic!("lex accepted an invalid escape"),
                            }
                        } else {
                            c
                        });
                    }
                    quoted(&mut json, &value);
                } else if kind == 4 {
                    quoted(&mut json, &text[1..text.len() - 1]);
                } else {
                    quoted(&mut json, text);
                }
                json.push('}');
            }
            6..=9 => quoted(
                &mut json,
                match kind {
                    6 => "newline",
                    7 => "indent",
                    8 => "dedent",
                    _ => "eof",
                },
            ),
            _ => panic!("unknown token kind {kind}"),
        }
        writeln!(
            json,
            ",\"line\":{},\"col\":{},\"end_col\":{}}}",
            t.line,
            col,
            col + t.end - t.start
        )
        .unwrap();
    }
    json
}
