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

pub struct Registry {
    index: Vec<u64>,
    data: Vec<u8>,
}
impl Default for Registry {
    fn default() -> Self {
        Self {
            index: vec![0; 2],
            data: Vec::new(),
        }
    }
}
impl Registry {
    pub fn insert(&mut self, name: &str, rows: &[u8]) -> u32 {
        self.index.resize(self.index[0] as usize + 3, 0);
        self.data
            .resize(self.index[1] as usize + 8 + name.len() + rows.len(), 0);
        let phase =
            cl_ffi::cl_styles_decor_insert(name.as_bytes(), rows, &mut self.index, &mut self.data)
                .unwrap();
        crate::tags::record("decor_insert");
        assert!(matches!(phase, 6 | 7));
        phase
    }
}

pub fn table(
    rows: &Registry,
    scopes: &BTreeMap<u32, Vec<(String, String)>>,
    source: u32,
) -> String {
    let (_, aliases, size) = inputs(std::iter::empty(), scopes);
    let mut keys = vec![0; rows.data.len()];
    let len = cl_ffi::cl_styles_decor_keys(&rows.index, &rows.data, &mut keys).unwrap();
    crate::tags::record("decor_keys");
    assert_ne!(len, u32::MAX);
    keys.truncate(len as usize);
    let mut plan = vec![0; size + 2 * rows.index[0] as usize];
    let mut capacity = rows.data.len().max(256);
    loop {
        let mut selected = vec![0; capacity];
        let length = cl_ffi::cl_styles_decor_select(
            &keys,
            &aliases,
            u32::try_from(scopes.len()).unwrap(),
            source,
            &rows.index,
            &rows.data,
            &mut plan,
            &mut selected,
        )
        .unwrap();
        crate::tags::record("decor_select");
        assert_ne!(length, u64::MAX);
        if length != u64::from(u32::MAX) {
            return render(&selected[..length as usize]);
        }
        let next = capacity.saturating_mul(2).min(u32::MAX as usize);
        assert!(next > capacity);
        capacity = next;
    }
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
