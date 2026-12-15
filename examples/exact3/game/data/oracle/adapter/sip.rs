#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sip<const C: usize, const D: usize>(gd_ffi::GDSip);
impl<const C: usize, const D: usize> Eq for Sip<C, D> {}
pub type Hasher = Sip<1, 3>;
impl Default for Hasher {
    fn default() -> Self {
        Self::new()
    }
}
impl Hasher {
    pub fn new() -> Self {
        Self::keyed(
            u64::from_le_bytes(*b"exact.ga"),
            u64::from_le_bytes(*b"me.hash1"),
        )
    }
}
impl<const C: usize, const D: usize> Sip<C, D> {
    pub fn keyed(lo: u64, hi: u64) -> Self {
        Self(gd_ffi::gd_keyed(lo, hi).unwrap())
    }
    pub fn raw(&mut self, data: &[u8]) {
        self.0 = gd_ffi::gd_hash_raw(&self.0, data, C as u64).unwrap()
    }
    pub fn u64(&mut self, v: u64) {
        self.0 = gd_ffi::gd_word(&self.0, v, C as u64).unwrap()
    }
    pub fn bytes(&mut self, data: &[u8]) {
        self.0 = gd_ffi::gd_hash_bytes(&self.0, data, C as u64).unwrap()
    }
    pub fn str(&mut self, text: &str) {
        self.0 = gd_ffi::gd_hash_str(&self.0, text.as_bytes(), C as u64).unwrap()
    }
    pub fn finish(&self) -> u64 {
        gd_ffi::gd_finish(&self.0, C as u64, D as u64).unwrap()
    }
}
