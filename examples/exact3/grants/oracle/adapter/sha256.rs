use crate::ffi::*;
#[derive(Clone)]
pub struct Sha256([u32; 26]);
impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}
impl Sha256 {
    pub fn new() -> Self {
        let mut h = Self([0; 26]);
        assert!(gr_sha_init(&mut h.0).unwrap());
        h
    }
    pub fn update(&mut self, s: &[u8]) {
        assert!(gr_sha_update(&mut self.0, s).unwrap());
    }
    pub(crate) fn update_len_bytes(&mut self, s: &[u8]) {
        assert!(gr_sha_str(&mut self.0, s).unwrap());
    }
    pub(crate) fn update_str(&mut self, s: &str) {
        self.update_len_bytes(s.as_bytes());
    }
    pub(crate) fn update_u64(&mut self, v: u64) {
        assert!(gr_sha_u64(&mut self.0, v).unwrap());
    }
    pub fn finalize(mut self) -> [u8; 32] {
        let mut d = [0; 32];
        assert!(gr_sha_final(&mut self.0, &mut d).unwrap());
        d
    }
}
pub fn sha256(s: &[u8]) -> [u8; 32] {
    let mut d = [0; 32];
    assert!(gr_sha256(s, &mut d).unwrap());
    d
}
pub fn hex_digest(d: &[u8; 32]) -> String {
    let mut h = vec![0; 64];
    assert!(gr_hex_digest(d, &mut h).unwrap());
    String::from_utf8(h).unwrap()
}
