fn encode_snapshot_value(value: &Value, dst: &mut Vec<u8>) {
    fn extent(dst: &mut Vec<u8>, len: usize) {
        dst.extend(u32::try_from(len).unwrap().to_le_bytes());
    }
    fn string(dst: &mut Vec<u8>, text: &str) {
        dst.push(3);
        extent(dst, text.len());
        dst.extend(text.as_bytes());
    }
    match value {
        Value::Null => dst.push(0),
        Value::Bool(false) => dst.push(1),
        Value::Bool(true) => dst.push(2),
        Value::String(text) => string(dst, text),
        Value::Array(values) => {
            dst.push(4);
            extent(dst, values.len());
            for v in values { encode_snapshot_value(v, dst); }
        }
        Value::Object(entries) => {
            dst.push(5);
            extent(dst, entries.len());
            for (key, v) in entries {
                string(dst, key);
                encode_snapshot_value(v, dst);
            }
        }
        Value::Number(n) => {
            let original = n.as_u64().map(|x|(7,x)).or_else(||n.as_i64().map(|x|(8,x as u64)));
            dst.push(original.map_or(6, |p|p.0));
            dst.extend(n.as_f64().unwrap().to_le_bytes());
            if let Some((_,raw))=original {dst.extend(raw.to_le_bytes());}
        }
    }
}
