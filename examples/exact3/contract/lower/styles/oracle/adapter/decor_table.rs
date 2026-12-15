use std::collections::BTreeMap;

fn field(data: &mut Vec<u8>, value: &str) {
    data.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
    data.extend(value.as_bytes());
}

pub fn inputs<'a>(
    names: impl Iterator<Item = &'a String>,
    scopes: &BTreeMap<u32, Vec<(String, String)>>,
) -> (Vec<u8>, Vec<u8>, usize) {
    let mut keys = vec![];
    let mut aliases = vec![];
    let mut count = 0;
    for name in names {
        field(&mut keys, name);
        count += 1;
    }
    for (source, pairs) in scopes {
        for (alias, target) in pairs {
            aliases.extend(source.to_le_bytes());
            field(&mut aliases, alias);
            field(&mut aliases, target);
            count += 1;
        }
    }
    (keys, aliases, 2 * count)
}

pub fn table(
    rows: &BTreeMap<String, serde_json::Value>,
    scopes: &BTreeMap<u32, Vec<(String, String)>>,
    source: u32,
) -> serde_json::Map<String, serde_json::Value> {
    let (keys, aliases, size) = inputs(rows.keys(), scopes);
    let mut plan = vec![0; size];
    let used =
        cl_ffi::cl_styles_decor_table(&keys, &aliases, !scopes.is_empty(), source, &mut plan)
            .unwrap();
    crate::tags::record("decor_table");
    let bytes = if scopes.is_empty() { &keys } else { &aliases };
    let values = rows.values().collect::<Vec<_>>();
    plan[..used as usize]
        .chunks_exact(2)
        .map(|p| {
            let at = p[0] as usize;
            let size = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
            let name = std::str::from_utf8(&bytes[at + 4..at + 4 + size]).unwrap();
            (name.to_owned(), values[p[1] as usize].clone())
        })
        .collect()
}
