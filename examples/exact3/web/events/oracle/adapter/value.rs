// Generic borrowed Value transport. No schema, deserialization or field lookup.
// Five words per row: tag, subtree end in words, start, key end, value end.
pub(crate) fn value_table(value: &serde_json::Value) -> (Vec<u8>, Vec<u32>) {
    use serde_json::Value;
    fn append(key: &str, value: &Value, data: &mut Vec<u8>, rows: &mut Vec<u32>, depth: u32) {
        let at = rows.len();
        let offset = |s: &[u8]| u32::try_from(s.len()).unwrap();
        let begin = offset(data);
        data.extend_from_slice(key.as_bytes());
        let mid = offset(data);
        let tag = match value {
            Value::Null => 0,
            Value::Bool(b) => {
                data.extend_from_slice(if *b { b"true" } else { b"false" });
                1
            }
            Value::Number(x) => {
                // Retain the manifest scalar exactly, including the sign of zero.
                let (kind, bits) = if let Some(n) = x.as_u64() {
                    (2, n)
                } else if let Some(n) = x.as_i64() {
                    (6, n as u64)
                } else {
                    (7, x.as_f64().unwrap().to_bits())
                };
                data.extend_from_slice(&bits.to_le_bytes());
                kind
            }
            Value::String(s) => {
                data.extend_from_slice(s.as_bytes());
                3
            }
            Value::Array(_) => 4,
            Value::Object(_) => 5,
        };
        rows.extend([tag, 0, begin, mid, offset(data)]);
        // Both schemas inspect at most the root, a field and an item.
        // Nested values at item depth are represented by their tag.
        if depth < 2 {
            match value {
                Value::Array(a) => {
                    for x in a {
                        append("", x, data, rows, depth + 1)
                    }
                }
                Value::Object(o) => {
                    for (k, x) in o {
                        append(k, x, data, rows, depth + 1)
                    }
                }
                _ => {}
            }
        }
        rows[at + 1] = rows.len().try_into().unwrap();
    }
    let (mut data, mut rows) = (Vec::new(), Vec::new());
    append("", value, &mut data, &mut rows, 0);
    (data, rows)
}
