// Lend typed object events. No haptics names, JSON text or field selection
// live here. Other values are opaque to this projection.
fn value_fields(value: &serde_json::Value, cells: &mut Vec<u32>, text: &mut Vec<u8>) {
    let end = |s: &[u8]| u32::try_from(s.len()).unwrap();
    match value {
        serde_json::Value::Object(entries) => {
            cells.extend([3, end(text)]);
            for (key, child) in entries {
                text.extend(key.as_bytes());
                cells.extend([5, end(text)]);
                value_fields(child, cells, text);
            }
            cells.extend([4, end(text)]);
        }
        serde_json::Value::String(s) => {
            text.extend(s.as_bytes());
            cells.extend([6, end(text)]);
        }
        _ => cells.extend([7, end(text)]),
    }
}
