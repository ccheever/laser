fn lo_spans<'a>(items: impl IntoIterator<Item = &'a String>) -> (Vec<u64>, Vec<u8>) {
    let mut keys = Vec::new();
    let mut text = Vec::new();
    for item in items {
        keys.push((text.len() as u64) << 32 | item.len() as u64);
        text.extend_from_slice(item.as_bytes());
    }
    (keys, text)
}
