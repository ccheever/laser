fn atom_inputs(
    atoms: &std::collections::BTreeMap<String, Declared>,
    scopes: &std::collections::BTreeMap<u32, Vec<(String, String)>>,
    source: u32,
) -> (Vec<u8>, Vec<u8>, u32) {
    fn field(dst: &mut Vec<u8>, text: &str) {
        dst.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        dst.extend(text.as_bytes());
    }
    let mut data = vec![];
    for (key, declaration) in atoms {
        field(&mut data, key);
        for (kind, form) in [(1, "link"), (2, "prefix")] {
            if let Some(Value::String(value)) = declaration.row.get(form) {
                data.push(kind);
                field(&mut data, value);
            }
        }
    }
    let mut aliases = vec![];
    let mode = match scopes.get(&source) {
        Some(entries) => {
            for (key, target) in entries {
                field(&mut aliases, key);
                field(&mut aliases, target);
            }
            1
        }
        None if scopes.is_empty() => 0,
        None => 2,
    };
    (data, aliases, mode)
}
