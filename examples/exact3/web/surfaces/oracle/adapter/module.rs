pub fn emit_module_js(source: &str) -> String {
    let mut bytes = vec![0; source.len() + 1];
    let n = surfaces::web_emit_module_js(source.as_bytes(), &mut bytes).unwrap();
    bytes.truncate(n.try_into().unwrap());
    String::from_utf8(bytes).unwrap()
}

fn span(store: &mut Vec<u8>, rows: &mut Vec<u32>, s: &[u8]) {
    rows.push(store.len().try_into().unwrap());
    rows.push(s.len().try_into().unwrap());
    store.extend_from_slice(s);
}
