// @ref LLP 0001.002#13-data-and-schemas — numbers retain exact lexemes until conversion
mod json {
    use super::{E_prelude_Value as Value, rt};
    fn validate(text: &str) {
        let s = text.as_bytes();
        let mut i = usize::from(s.first() == Some(&b'-'));
        let digit = |i| s.get(i).is_some_and(u8::is_ascii_digit);
        if s.get(i) == Some(&b'0') { i += 1; }
        else if s.get(i).is_some_and(|b| (b'1'..=b'9').contains(b)) {
            while digit(i) { i += 1; }
        } else { rt::trap("E_TYPE_MISMATCH", "expected JSON number"); }
        if s.get(i) == Some(&b'.') {
            i += 1;
            let start = i;
            while digit(i) { i += 1; }
            if i == start { rt::trap("E_TYPE_MISMATCH", "expected JSON number"); }
        }
        if matches!(s.get(i), Some(b'e' | b'E')) {
            i += 1;
            if matches!(s.get(i), Some(b'+' | b'-')) { i += 1; }
            let start = i;
            while digit(i) { i += 1; }
            if i == start { rt::trap("E_TYPE_MISMATCH", "expected JSON number"); }
        }
        if i != s.len() { rt::trap("E_TYPE_MISMATCH", "expected JSON number"); }
    }
    pub fn number_float(text: &str) -> f64 {
        validate(text);
        text.parse().unwrap_or_else(|_| rt::trap("E_TYPE_MISMATCH", "expected JSON number"))
    }
    fn quote(text: &str, out: &mut Vec<u8>) {
        out.push(b'"');
        for c in text.chars() {
            match c {
                '"' => out.extend_from_slice(b"\\\""),
                '\\' => out.extend_from_slice(b"\\\\"),
                '\u{8}' => out.extend_from_slice(b"\\b"),
                '\u{c}' => out.extend_from_slice(b"\\f"),
                '\n' => out.extend_from_slice(b"\\n"),
                '\r' => out.extend_from_slice(b"\\r"),
                '\t' => out.extend_from_slice(b"\\t"),
                c if c < '\u{20}' => out.extend_from_slice(format!("\\u{:04x}", c as u32).as_bytes()),
                c => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
            }
        }
        out.push(b'"');
    }
    fn append(value: &Value, out: &mut Vec<u8>) {
        match value {
            Value::Null => out.extend_from_slice(b"null"),
            Value::Bool(v) => out.extend_from_slice(if *v { b"true" } else { b"false" }),
            Value::Number(n) => { validate(&n.0); out.extend_from_slice(n.0.as_bytes()); },
            Value::String(s) => quote(s, out),
            Value::Array(xs) => {
                out.push(b'[');
                for (i, v) in xs.iter().enumerate() {
                    if i > 0 { out.push(b','); }
                    append(v, out);
                }
                out.push(b']');
            },
            Value::Object(xs) => {
                out.push(b'{');
                for (i, (k, v)) in xs.iter().enumerate() {
                    if i > 0 { out.push(b','); }
                    quote(k, out); out.push(b':'); append(v, out);
                }
                out.push(b'}');
            },
        }
    }
    pub fn print(value: &Value, out: &mut Vec<u8>) {
        let mut text = vec![];
        append(value, &mut text);
        if out.is_empty() { *out = text; } else { out.extend(text); }
    }
}
