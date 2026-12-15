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
        let lengths = cl_ffi::cl_styles_atom_sizes(names.as_bytes(), plan, &self.index, &self.data)
            .unwrap();
        crate::tags::record("atom_sizes");
        assert_ne!(lengths, u64::MAX);
        let mut rows = vec![0; (lengths >> 32) as usize];
        let mut paint = vec![0; lengths as u32 as usize];
        let used = cl_ffi::cl_styles_atom_gather(
            names.as_bytes(),
            plan,
            &self.index,
            &self.data,
            &mut rows,
            &mut paint,
        )
        .unwrap();
        crate::tags::record("atom_gather");
        assert_eq!(used, lengths);
        (rows, paint)
    }
}
