// Transport for the static references required by the original unit tests.
pub struct Views {
    source: &'static str,
    words: std::vec::IntoIter<u32>,
}

impl Views {
    pub fn new(kind: u32, source: &'static str) -> Self {
        let mut dst = vec![0; 256];
        loop {
            let size = vocab_k::ffi::cli_vocab_views(kind, &mut dst).unwrap();
            if size == -1 {
                assert!(dst.len() < u32::MAX as usize);
                dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
                continue;
            }
            dst.truncate(size.try_into().unwrap());
            return Self {
                source,
                words: dst.into_iter(),
            };
        }
    }
    pub fn more(&self) -> bool {
        self.words.len() != 0
    }
    pub fn field(&mut self) -> &'static str {
        let start = self.words.next().unwrap() as usize;
        let end = self.words.next().unwrap() as usize;
        &self.source[start..end]
    }
    pub fn list(&mut self) -> Vec<&'static str> {
        (0..self.words.next().unwrap())
            .map(|_| self.field())
            .collect()
    }
}
