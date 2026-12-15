pub(crate) struct AtomRegistry {
    index: Vec<u64>,
    data: Vec<u8>,
}
impl Default for AtomRegistry {
    fn default() -> Self {
        Self {
            index: vec![0; 2],
            data: Vec::new(),
        }
    }
}
impl AtomRegistry {
    fn insert(&mut self, packed: &[u8]) -> u32 {
        self.index.resize(self.index[0] as usize + 3, 0);
        self.data.resize(self.index[1] as usize + packed.len(), 0);
        let phase = cl_ffi::cl_styles_atom_insert(packed, &mut self.index, &mut self.data).unwrap();
        crate::tags::record("atom_insert");
        assert!(matches!(phase, 3 | 4));
        phase
    }
    fn keys(&self) -> Vec<u8> {
        let mut keys = vec![0; self.data.len()];
        let length = cl_ffi::cl_styles_atom_keys(&self.index, &self.data, &mut keys).unwrap();
        crate::tags::record("atom_keys");
        assert_ne!(length, u32::MAX);
        keys.truncate(length as usize);
        keys
    }
    fn gather(&self, names: &str, plan: &[u32]) -> (Vec<u8>, Vec<u8>) {
        let mut capacity = names.len().saturating_mul(4).max(256);
        loop {
            let mut rows = vec![0; capacity];
            let mut paint = vec![0; capacity];
            let length = cl_ffi::cl_styles_atom_gather(
                names.as_bytes(),
                plan,
                &self.index,
                &self.data,
                &mut rows,
                &mut paint,
            )
            .unwrap();
            crate::tags::record("atom_gather");
            assert_ne!(length, u64::MAX);
            if length != u64::from(u32::MAX) {
                rows.truncate((length >> 32) as usize);
                paint.truncate(length as u32 as usize);
                return (rows, paint);
            }
            let next = capacity.saturating_mul(2).min(u32::MAX as usize);
            assert!(next > capacity);
            capacity = next;
        }
    }
}

fn atom_aliases(
    scopes: &std::collections::BTreeMap<u32, Vec<(String, String)>>,
    source: u32,
) -> (Vec<u8>, u32) {
    fn field(dst: &mut Vec<u8>, text: &str) {
        dst.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
        dst.extend(text.as_bytes());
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
    (aliases, mode)
}
