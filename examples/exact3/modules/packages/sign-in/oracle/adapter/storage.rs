// No operation needs the entire store in one ABI loan. A short insertion
// leaves the trie unchanged, so a full page can be followed by another.
// Long keys use exact chunk comparisons and a separate K root terminal.
// They do not reserve sixteen bytes per byte of a multi-gigabyte key.
const KEY_CHUNK: usize = 65536;

pub(crate) fn equal_key(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.as_bytes()
            .chunks(KEY_CHUNK)
            .zip(b.as_bytes().chunks(KEY_CHUNK))
            .all(|(x, y)| base_compare(x, y).unwrap() == 0)
}

struct Revocations {
    pages: Vec<Vec<u32>>,
    wide: Vec<(Box<str>, [u32; 8])>,
    page_limit: usize,
}
impl Default for Revocations {
    fn default() -> Self {
        Self {
            pages: Vec::new(),
            wide: Vec::new(),
            page_limit: 1 << 22,
        }
    }
}
impl Revocations {
    fn large(&self, s: &str) -> bool {
        s.len() > KEY_CHUNK || s.len() > (self.page_limit - 8) / 4
    }
    fn find(&mut self, key: &[u8]) -> Option<usize> {
        self.pages
            .iter_mut()
            .position(|p| si_revocations(0, p, key).unwrap() == 1)
    }
    fn loan<'a>(&'a mut self, key: &'a str) -> (&'a [u32], &'a [u8]) {
        if self.large(key) {
            let words = self
                .wide
                .iter()
                .find(|(s, _)| equal_key(s, key))
                .map_or(&[][..], |(_, p)| &p[..]);
            return (words, b"");
        }
        let bytes = key.as_bytes();
        if self.pages.len() == 1 {
            return (&self.pages[0], bytes);
        }
        let index = self.find(bytes);
        (index.map_or(&[][..], |i| &self.pages[i][..]), bytes)
    }
    fn edit(&mut self, op: u32, key: &str) {
        if op == 3 {
            for page in &mut self.pages {
                assert_eq!(si_revocations(3, page, b"").unwrap(), 0);
            }
            self.pages.clear();
            self.wide.clear();
            return;
        }
        if self.large(key) {
            let index = self.wide.iter().position(|(s, _)| equal_key(s, key));
            let i = match index {
                Some(i) => i,
                None if op == 2 => return,
                None => {
                    self.wide.push((key.into(), [0; 8]));
                    self.wide.len() - 1
                }
            };
            assert_eq!(si_revocations(op, &mut self.wide[i].1, b"").unwrap(), 0);
            if op == 2 {
                self.wide.swap_remove(i);
            }
            return;
        }
        let bytes = key.as_bytes();
        if self.pages.len() > 1 || op == 2 {
            if let Some(i) = self.find(bytes) {
                assert_eq!(si_revocations(op, &mut self.pages[i], bytes).unwrap(), 0);
                return;
            }
            if op == 2 {
                return;
            }
        }
        for page in &mut self.pages {
            loop {
                match si_revocations(op, page, bytes).unwrap() {
                    0 => return,
                    u32::MAX if page.len() == self.page_limit => break,
                    u32::MAX => page.resize((page.len() * 2).min(self.page_limit), 0),
                    _ => unreachable!("valid UTF-8"),
                }
            }
        }
        let mut page = vec![0; 8 + 4 * bytes.len()];
        assert_eq!(si_revocations(op, &mut page, bytes).unwrap(), 0);
        self.pages.push(page);
    }
}
