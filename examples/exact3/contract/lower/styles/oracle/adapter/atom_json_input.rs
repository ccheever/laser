fn atom_projection(
    selected: &mut Vec<u8>,
    row: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) {
    let get = |key: &str| row.get(key).and_then(|v| v.as_str()).unwrap_or_default();
    let (kind, form) = match row.get("link") {
        Some(value) => (1, value.as_str().unwrap()),
        None => (2, get("prefix")),
    };
    let border = row.get("border").and_then(|v| v.as_f64());
    selected.push(kind);
    selected.push(u8::from(border.is_some()));
    selected.extend(border.unwrap_or(0.0).to_le_bytes());
    for text in [
        get("gap"),
        get("iconSize"),
        form,
        name,
        get("padding"),
        get("role"),
    ] {
        selected.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        selected.extend(text.as_bytes());
    }
}
