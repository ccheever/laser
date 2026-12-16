pub(crate) trait ScopeRows {
    fn get_row(&mut self, id: u32) -> Option<[u32; 4]>;
    fn put_row(&mut self, id: u32, value: [u32; 4]);
    fn drop_row(&mut self, id: u32);
}

// The unmodified standalone material test passes a map directly.
#[cfg(test)]
impl ScopeRows for HashMap<u32, ScopeKey> {
    fn get_row(&mut self, id: u32) -> Option<[u32; 4]> {
        self.get(&id).map(|&(a, b, c, d)| [a, b, c, d])
    }
    fn put_row(&mut self, id: u32, [a, b, c, d]: [u32; 4]) {
        self.insert(id, (a, b, c, d));
    }
    fn drop_row(&mut self, id: u32) {
        self.remove(&id);
    }
}

#[derive(Debug)]
pub(crate) struct ScopeStore(Vec<u32>);
impl ScopeStore {
    pub fn new() -> Self {
        Self(vec![0; 10])
    }
    pub fn clear(&mut self) {
        assert_eq!(k::ah_scope_store(3, 0, &mut self.0, &mut []).unwrap(), 1);
    }
    pub fn is_empty(&mut self) -> bool {
        k::ah_scope_store(4, 0, &mut self.0, &mut []).unwrap() == 0
    }
    pub fn remove(&mut self, id: &u32) {
        self.drop_row(*id);
    }
}
impl ScopeRows for ScopeStore {
    fn get_row(&mut self, id: u32) -> Option<[u32; 4]> {
        let mut row = [0; 4];
        (k::ah_scope_store(0, id, &mut self.0, &mut row).unwrap() == 1).then_some(row)
    }
    fn put_row(&mut self, id: u32, mut value: [u32; 4]) {
        loop {
            match k::ah_scope_store(1, id, &mut self.0, &mut value).unwrap() {
                1 => return,
                u32::MAX => {
                    let n = self
                        .0
                        .len()
                        .saturating_mul(2)
                        .saturating_add(2)
                        .min(u32::MAX as usize);
                    assert!(n > self.0.len());
                    self.0.resize(n, 0);
                }
                _ => unreachable!(),
            }
        }
    }
    fn drop_row(&mut self, id: u32) {
        assert!(k::ah_scope_store(2, id, &mut self.0, &mut [0; 4]).unwrap() <= 1);
    }
}
