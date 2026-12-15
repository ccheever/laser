
// K's JSON reply as a serde_json Value. Numbers are read with Rust's
// correctly rounded `str::parse`; serde_json without `float_roundtrip` can be
// one unit in the last place off (1.797691348623159e308, for one), which
// would change what a caller prints. Strings are decoded by serde_json.
// Shared by oracle/adapter/host.rs and oracle/fuzz.rs; scaffolding.
pub fn kjson(text: &[u8]) -> serde_json::Value {
    let mut i = 0;
    let v = kjson_value(text, &mut i);
    kjson_space(text, &mut i);
    assert_eq!(i, text.len(), "K JSON: trailing bytes");
    v
}

fn kjson_space(t: &[u8], i: &mut usize) {
    while *i < t.len() && matches!(t[*i], b' ' | b'\n' | b'\r' | b'\t') {
        *i += 1;
    }
}

fn kjson_value(t: &[u8], i: &mut usize) -> serde_json::Value {
    use serde_json::Value;
    kjson_space(t, i);
    match t[*i] {
        b'{' => {
            *i += 1;
            let mut map = serde_json::Map::new();
            kjson_space(t, i);
            if t[*i] == b'}' {
                *i += 1;
                return Value::Object(map);
            }
            loop {
                kjson_space(t, i);
                let key = kjson_string(t, i);
                kjson_space(t, i);
                assert_eq!(t[*i], b':', "K JSON: expected `:`");
                *i += 1;
                let v = kjson_value(t, i);
                map.insert(key, v);
                kjson_space(t, i);
                *i += 1;
                match t[*i - 1] {
                    b',' => {}
                    b'}' => return Value::Object(map),
                    c => panic!("K JSON: unexpected {:?} in an object", c as char),
                }
            }
        }
        b'[' => {
            *i += 1;
            let mut items = Vec::new();
            kjson_space(t, i);
            if t[*i] == b']' {
                *i += 1;
                return Value::Array(items);
            }
            loop {
                items.push(kjson_value(t, i));
                kjson_space(t, i);
                *i += 1;
                match t[*i - 1] {
                    b',' => {}
                    b']' => return Value::Array(items),
                    c => panic!("K JSON: unexpected {:?} in an array", c as char),
                }
            }
        }
        b'"' => Value::String(kjson_string(t, i)),
        b't' if t[*i..].starts_with(b"true") => {
            *i += 4;
            Value::Bool(true)
        }
        b'f' if t[*i..].starts_with(b"false") => {
            *i += 5;
            Value::Bool(false)
        }
        b'n' if t[*i..].starts_with(b"null") => {
            *i += 4;
            Value::Null
        }
        _ => {
            let start = *i;
            while *i < t.len() && matches!(t[*i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                *i += 1;
            }
            let s = std::str::from_utf8(&t[start..*i]).unwrap();
            assert!(!s.is_empty(), "K JSON: expected a value at byte {start}");
            if !s.contains(['.', 'e', 'E']) {
                if let Ok(n) = s.parse::<i64>() {
                    return Value::from(n);
                }
                if let Ok(n) = s.parse::<u64>() {
                    return Value::from(n);
                }
            }
            let x: f64 = s.parse().unwrap_or_else(|_| panic!("K JSON: bad number {s}"));
            serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
        }
    }
}

fn kjson_string(t: &[u8], i: &mut usize) -> String {
    let start = *i;
    assert_eq!(t[*i], b'"', "K JSON: expected a string");
    *i += 1;
    while t[*i] != b'"' {
        if t[*i] == b'\\' {
            *i += 1;
        }
        *i += 1;
    }
    *i += 1;
    serde_json::from_slice(&t[start..*i]).expect("K JSON: bad string")
}
