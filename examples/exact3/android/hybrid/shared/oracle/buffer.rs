// The session retains only backing storage. K owns the current extent,
// the next growth request and publication of each completed section.
#[derive(Clone, Debug)]
pub(crate) struct Frame {
    words: [u32; 3],
    bytes: Vec<u8>,
}
impl Default for Frame {
    fn default() -> Self {
        Self {
            words: [0; 3],
            bytes: Vec::new(),
        }
    }
}
impl Frame {
    pub(crate) fn new() -> Self {
        Self {
            words: [0; 3],
            bytes: vec![0; 16384],
        }
    }
    fn clear(&mut self) {
        assert!(k::ah_buffer_begin(&mut self.words).unwrap());
    }
    fn reserve(&mut self, n: usize) -> usize {
        loop {
            let at = k::ah_buffer_reserve(
                &mut self.words,
                self.bytes.len().try_into().unwrap(),
                n.try_into().unwrap(),
            )
            .unwrap();
            assert_ne!(at, u64::MAX);
            if at >> 32 == 0 {
                return at as usize;
            }
            self.bytes.resize((at >> 32) as usize, 0);
        }
    }
    fn extend(&mut self, bytes: &[u8]) {
        self.reserve(bytes.len());
        assert!(k::ah_buffer_write(&mut self.words, &mut self.bytes, bytes).unwrap());
    }
}
impl std::ops::Deref for Frame {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        let n = k::ah_buffer_view(&self.words, self.bytes.len().try_into().unwrap(), 0).unwrap();
        &self.bytes[..n as usize]
    }
}
