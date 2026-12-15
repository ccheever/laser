pub(crate) struct Supplied(Vec<u64>);
impl Supplied {
    pub(crate) fn new(n: usize) -> Self {
        let mut h = vec![0; 16 + 6 * n];
        assert!(col_boundary::col_seen_begin(n.try_into().unwrap(), &mut h).unwrap());
        Self(h)
    }
    fn request(&mut self, key: &[u8], insert: bool) -> u32 {
        loop {
            let code = col_boundary::col_seen(&mut self.0, key, insert).unwrap();
            if code != 3 {
                return code;
            }
            self.0.resize(2 * self.0.len() + 2 + key.len() / 8, 0);
        }
    }
    pub(crate) fn add(&mut self, key: &[u8]) -> bool {
        self.request(key, true) == 2
    }
    pub(crate) fn contains(&mut self, key: &[u8]) -> bool {
        self.request(key, false) == 1
    }
}
