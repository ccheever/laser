// Generic borrowed Value transport. No schema, deserialization or field lookup.
// Five words per row: tag, subtree end in words, start, key end, value end.
pub(crate) fn value_table(value: &serde_json::Value) -> (String, Vec<u32>) {
    use serde_json::Value;
    fn append(key: &str, value: &Value, data: &mut String, rows: &mut Vec<u32>, depth: u32) {
        let at = rows.len();
        let offset = |s: &String| u32::try_from(s.len()).unwrap();
        let begin = offset(data);
        data.push_str(key);
        let mid = offset(data);
        let tag = match value {
            Value::Null => 0,
            Value::Bool(b) => {
                data.push_str(if *b { "true" } else { "false" });
                1
            }
            Value::Number(x) => {
                data.push_str(&x.to_string());
                if x.is_u64() {
                    2
                } else if x.is_i64() {
                    6
                } else {
                    7
                }
            }
            Value::String(s) => {
                data.push_str(s);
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
    let (mut data, mut rows) = (String::new(), Vec::new());
    append("", value, &mut data, &mut rows, 0);
    (data, rows)
}
