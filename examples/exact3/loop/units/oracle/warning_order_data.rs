fn lo_warning_data(items: &[(String, String)]) -> (Vec<u64>, String) {
    let mut keys = Vec::new();
    let mut text = String::new();
    for (name, _) in items {
        keys.push((text.len() as u64) << 32 | name.len() as u64);
        text.push_str(name);
    }
    (keys, text)
}
