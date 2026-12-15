// A borrowed JSON scalar has either text or one binary64 payload.
// Each top-level array item supplies a kind and its optional number.
fn ks_kind_json(value: &serde_json::Value) -> u32 {
    match value {
        serde_json::Value::Null => 0,
        serde_json::Value::Number(_) => 1,
        serde_json::Value::String(_) => 2,
        serde_json::Value::Array(_) => 3,
        _ => 4,
    }
}
fn ks_raw_default(value: &serde_json::Value) -> (u32, &str, Vec<u64>) {
    let mut data = Vec::new();
    if let Some(entries) = value.as_array() {
        for entry in entries {
            data.push(u64::from(ks_kind_json(entry)));
            data.push(entry.as_f64().unwrap_or_default().to_bits());
        }
    } else if let Some(number) = value.as_f64() {
        data.push(number.to_bits());
    }
    (
        ks_kind_json(value),
        value.as_str().unwrap_or_default(),
        data,
    )
}
fn ks_roles(colors: &[[String; 8]]) -> Vec<u8> {
    let mut raw = Vec::new();
    for row in colors {
        raw.extend(u32::try_from(row[0].len()).unwrap().to_le_bytes());
        raw.extend(row[0].as_bytes());
    }
    raw
}
