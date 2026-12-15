// Fields for externally constructed serde_json::Value payloads, which
// never arise from Body::parse. Preserve the typed variant and shape.
fn external(value: &Value, out: &mut Vec<u8>) {
    match value {
        Value::Null => out.push(0),
        Value::Bool(false) => out.push(1),
        Value::Bool(true) => out.push(2),
        Value::String(s) => {
            out.push(3);
            text(out, s);
        }
        Value::Number(n) => {
            let (tag, bits) = if let Some(v) = n.as_u64() {
                (7, v)
            } else if let Some(v) = n.as_i64() {
                (8, v as u64)
            } else {
                (
                    9,
                    super::k::ses_float_key(n.as_f64().unwrap().to_bits()).unwrap(),
                )
            };
            out.push(tag);
            out.extend(bits.to_le_bytes());
        }
        Value::Array(values) => {
            out.push(10);
            word(out, values.len());
            for item in values {
                external(item, out);
            }
        }
        Value::Object(entries) => {
            out.push(11);
            word(out, entries.len());
            for (key, item) in entries {
                text(out, key);
                external(item, out);
            }
        }
    }
}
