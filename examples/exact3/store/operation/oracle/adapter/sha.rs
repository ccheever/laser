pub struct Sha256([u32; 26]);
#[cfg(test)]
impl Sha256 {
    fn new() -> Self {
        let mut h = Self([0; 26]);
        h.call(0, &[]);
        h
    }
    fn call(&mut self, action: u32, data: &[u8]) -> [u8; 32] {
        let mut bytes = [0; 32];
        assert!(crate::ffi::op_sha_feed(&mut self.0, action, data, &mut bytes).unwrap());
        bytes
    }
    fn update(&mut self, data: &[u8]) {
        self.call(1, data);
    }
    fn finalize(mut self) -> [u8; 32] {
        self.call(2, &[])
    }
}
