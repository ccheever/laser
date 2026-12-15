struct CacheKey([u64; 9], [u8; 64], [u8; 32]);
impl Default for CacheKey {
    fn default() -> Self {
        let mut h = Self([0; 9], [0; 64], [0; 32]);
        h.update(0, &[]);
        h
    }
}
impl CacheKey {
    fn update(&mut self, op: u32, bytes: &[u8]) {
        assert!(ffi::ec_hash(op, bytes, &mut self.0, &mut self.1, &mut self.2).unwrap());
    }
    fn frame(&mut self, bytes: &[u8]) {
        self.update(1, bytes)
    }
    fn finish(mut self) -> String {
        self.update(2, &[]);
        self.2.iter().map(|b| format!("{b:02x}")).collect()
    }
}
