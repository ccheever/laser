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

pub fn pack(rows: &mut Vec<u8>, id: exact_kernel_style::StyleId, value: &contract_syntax::Expr) {
    rows.push(id as u8);
    match value {
        contract_syntax::Expr::Str(s, _) => {
            rows.push(1);
            field(rows, s);
        }
        contract_syntax::Expr::Number(n, _) => {
            rows.push(2);
            rows.extend(n.to_le_bytes());
        }
        _ => unreachable!("K checked the literal before publication"),
    }
}

pub fn table(
    rows: &BTreeMap<String, Vec<u8>>,
    scopes: &BTreeMap<u32, Vec<(String, String)>>,
    source: u32,
) -> String {
    let (keys, aliases, size) = inputs(rows.keys(), scopes);
    let mut plan = vec![0; size];
    let used =
        cl_ffi::cl_styles_decor_table(&keys, &aliases, !scopes.is_empty(), source, &mut plan)
            .unwrap();
    crate::tags::record("decor_table");
    let bytes = if scopes.is_empty() { &keys } else { &aliases };
    let values = rows.values().collect::<Vec<_>>();
    let mut selected = Vec::new();
    for pair in plan[..used as usize].chunks_exact(2) {
        let start = pair[0] as usize;
        let size = u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap()) as usize;
        selected.extend(&bytes[start..start + 4 + size]);
        let rows = values[pair[1] as usize];
        selected.extend(u32::try_from(rows.len()).unwrap().to_le_bytes());
        selected.extend(rows);
    }
    render(&selected)
}

pub fn render(selected: &[u8]) -> String {
    let mut capacity = selected.len().saturating_add(32).max(350);
    let mut temp = vec![];
    let mut dst = vec![];
    loop {
        temp.resize(capacity, 0);
        dst.resize(capacity, 0);
        let n = cl_ffi::cl_styles_decor_json(selected, &mut temp, &mut dst).unwrap();
        crate::tags::record("decor_json");
        assert_ne!(n, u64::MAX);
        if n != u64::from(u32::MAX) {
            dst.truncate(n as usize);
            return String::from_utf8(dst).unwrap();
        }
        let next = capacity.saturating_mul(2).min(u32::MAX as usize);
        assert!(next > capacity, "decoration table exceeds the ABI");
        capacity = next;
    }
}
