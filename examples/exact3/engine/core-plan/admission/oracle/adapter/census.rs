use crate::admission_abi::ffi;
use crate::{Admission, Counts};

#[derive(Default)]
pub(super) struct Census {
    pool: Vec<u8>,
    book: Vec<u64>,
}

impl Census {
    pub(super) fn add(&mut self, key: String, n: usize) {
        self.count(key, n, true)
    }
    pub(super) fn count(&mut self, key: String, n: usize, supported: bool) {
        let at = u32::try_from(self.pool.len()).unwrap();
        let len = u32::try_from(key.len()).unwrap();
        self.pool.extend_from_slice(key.as_bytes());
        if self.book.is_empty() {
            self.book.resize(2, 0);
        }
        loop {
            let before = self.book[0];
            match ffi::core_admission_count(
                &self.pool,
                at,
                len,
                n as u64,
                supported,
                &mut self.book,
            )
            .unwrap()
            {
                0 => {
                    if before == self.book[0] {
                        self.pool.truncate(at as usize);
                    }
                    return;
                }
                11 => self.book.resize(self.book.len() * 2 + 2, 0),
                code => panic!("unexpected admission status {code}"),
            }
        }
    }
    fn key(&self, span: u64) -> &str {
        let start = span as u32 as usize;
        std::str::from_utf8(&self.pool[start..start + (span >> 32) as usize]).unwrap()
    }

    pub(super) fn review(&mut self, duplicate: bool, supports: impl Fn(&str) -> bool) {
        if self.book.is_empty() {
            self.book.resize(2, 0)
        }
        let mut cursor = 0;
        let mut supported = true;
        loop {
            cursor =
                ffi::cp_admission_review(&self.pool, duplicate, cursor, supported, &mut self.book)
                    .unwrap();
            match cursor {
                0 => break,
                u32::MAX => panic!("invalid census loan"),
                i => supported = supports(self.key(self.book[i as usize * 3 - 1])),
            }
        }
    }

    fn counts(&self, field: usize) -> Counts {
        if self.book.is_empty() {
            return Counts::new();
        }
        self.book[2..]
            .chunks_exact(3)
            .take(self.book[0] as usize)
            .filter(|row| row[field] != 0)
            .map(|row| (self.key(row[0]).to_owned(), row[field] as usize))
            .collect()
    }
    pub(super) fn finish(self) -> Counts {
        self.counts(1)
    }
    pub(super) fn admission(self) -> Admission {
        Admission {
            used: self.counts(1),
            missing: self.counts(2),
        }
    }
}
