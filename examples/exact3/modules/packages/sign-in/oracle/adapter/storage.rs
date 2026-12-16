// The caller owns initialized loans. K returns a page and range to
// borrow, a size to allocate, or the handle to publish or release.
const KEY_CHUNK: usize = 65536;
struct Revocations {
    pages: Vec<Vec<u32>>,
    wide: Vec<(Vec<u8>, [u32; 8])>,
    page_limit: usize,
}
impl Default for Revocations {
    fn default() -> Self {
        Self {
            pages: vec![],
            wide: vec![],
            page_limit: 1 << 22,
        }
    }
}
impl Revocations {
    fn apply(&mut self, op: u32, key: &[u8]) -> Option<SiCursor> {
        let mut c = SiCursor::default();
        loop {
            let i = c.index as usize;
            let start = c.offset as usize;
            let end = start.saturating_add(KEY_CHUNK);
            let count = self.pages.len() as u64;
            let large = self.wide.len() as u64;
            let (words, bytes, len) = match c.phase {
                1 | 2 if i < self.pages.len() => (&mut self.pages[i][..], &mut [][..], 0),
                3 | 4 if i < self.wide.len() => {
                    let (data, page) = &mut self.wide[i];
                    let len = data.len();
                    (&mut page[..], &mut data[start.min(len)..end.min(len)], len)
                }
                _ => (&mut [][..], &mut [][..], 0),
            };
            let reply = si_store(
                &mut c,
                op,
                self.page_limit as u32,
                key.len() as u64,
                count,
                large,
                len as u64,
                words,
                bytes,
                &key[start..end.min(key.len())],
            )
            .unwrap();
            match reply {
                0 => return None,
                1 => return Some(c),
                2 => {}
                3 => {
                    if i == self.pages.len() {
                        self.pages.push(vec![]);
                    }
                    self.pages[i].resize(c.need as usize, 0);
                }
                4 => self.wide.push((vec![0; key.len()], [0; 8])),
                5 => {
                    self.wide.swap_remove(i);
                    return None;
                }
                6 => {
                    self.pages.clear();
                    self.wide.clear();
                    return None;
                }
                _ => unreachable!(),
            }
        }
    }
    fn find(&mut self, key: &[u8]) -> Option<SiCursor> {
        self.apply(0, key)
    }
    fn loan<'a>(&'a mut self, key: &'a str) -> (&'a [u32], &'a [u8]) {
        match self.find(key.as_bytes()) {
            None => (&[], b""),
            Some(c) if c.phase == 3 => (&self.wide[c.index as usize].1, b""),
            Some(c) => (&self.pages[c.index as usize], key.as_bytes()),
        }
    }
    fn edit(&mut self, op: u32, key: &str) {
        self.apply(op, key.as_bytes());
    }
}
