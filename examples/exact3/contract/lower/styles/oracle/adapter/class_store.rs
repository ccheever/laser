use contract_syntax::Attr;

// Rust lends storage for projected syntax rows and owns their destructors.
// K assigns the stable handle and decides visibility in each view.
pub(crate) struct Classes {
    index: Vec<u32>,
    arena: Vec<u8>,
    rows: Vec<(Vec<Attr>, Vec<Attr>)>,
}

impl Default for Classes {
    fn default() -> Self {
        Self {
            index: vec![0; 3],
            arena: Vec::new(),
            rows: Vec::new(),
        }
    }
}

impl Classes {
    pub(crate) fn keys(&self) -> &[u8] {
        &self.arena[..self.index[1] as usize]
    }

    pub(crate) fn store(&mut self, name: &str, action: u32, kept: Vec<Attr>, omitted: Vec<Attr>) {
        self.index.resize(6 + 3 * self.index[0] as usize, 0);
        self.arena.resize(self.index[1] as usize + 4 + name.len(), 0);
        let id = cl_ffi::cl_styles_class_store(name.as_bytes(), action, &mut self.index, &mut self.arena).unwrap();
        crate::tags::record("class_store");
        assert_ne!(id, u32::MAX);
        self.rows.resize_with(self.index[0] as usize, Default::default);
        self.rows[id as usize - 1] = (kept, omitted);
    }

    pub(crate) fn read(&self, name: &str, omitted: bool) -> Option<usize> {
        let id = cl_ffi::cl_styles_class_read(name.as_bytes(), omitted, &self.index, &self.arena).unwrap();
        crate::tags::record("class_read");
        match id {
            0 => None,
            u32::MAX => panic!("invalid class registry"),
            id => Some(id as usize - 1),
        }
    }

    pub(crate) fn get(&self, name: &str) -> Option<&Vec<Attr>> {
        self.read(name, false).map(|id| &self.rows[id].0)
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &Vec<Attr>> {
        self.rows.iter().map(|(kept, _)| kept)
    }

    pub(crate) fn has_omissions(&self) -> bool {
        self.index[2] != 0
    }

    pub(crate) fn omitted(&self, name: &str) -> Option<&Vec<Attr>> {
        self.read(name, true).map(|id| &self.rows[id].1)
    }
}
