use super::*;
pub(super) struct Labels<C> {
    words: Vec<u64>,
    bytes: Vec<u8>,
    handles: Vec<C>,
}
impl<C> Labels<C> {
    pub(super) fn new() -> Self {
        Self {
            words: vec![0; 8],
            bytes: vec![0; 16],
            handles: vec![],
        }
    }
    pub(super) fn get(&self, name: &str) -> Option<&C> {
        let slot = k::slice_label(&self.words, &self.bytes, name.as_bytes()).unwrap();
        if slot == -3 {
            return None;
        }
        Some(&self.handles[slot as usize])
    }
    pub(super) fn bind(&mut self, name: &str, ticket: u64, handle: C) {
        loop {
            let slot =
                k::slice_bind(&mut self.words, &mut self.bytes, name.as_bytes(), ticket).unwrap();
            if slot == -1 {
                assert!(self.words.len().min(self.bytes.len()) < u32::MAX as usize);
                self.words.resize((self.words.len() * 2).min(u32::MAX as usize), 0);
                self.bytes.resize((self.bytes.len() * 2 + name.len()).min(u32::MAX as usize), 0);
                continue;
            }
            assert!(slot >= 0);
            if slot as usize == self.handles.len() {
                self.handles.push(handle)
            } else {
                self.handles[slot as usize] = handle
            }
            return;
        }
    }
    pub(super) fn cancelled(&self, ticket: u64) -> String {
        let mut dst = vec![0; (self.bytes.len() + 20).min(u32::MAX as usize)];
        let n = k::slice_cancel(&self.words, &self.bytes, ticket, &mut dst).unwrap();
        assert!(n >= 0);
        dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()
    }
}
