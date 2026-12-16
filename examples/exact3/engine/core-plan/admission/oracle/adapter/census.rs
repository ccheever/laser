use crate::admission_abi::ffi;
use crate::Counts;

#[derive(Default)]
pub(super) struct Census {
    pool: Vec<u8>,
    book: Vec<u64>,
}

impl Census {
    pub(super) fn add(&mut self, key: String, n: usize) {
        let at = u32::try_from(self.pool.len()).unwrap();
        let len = u32::try_from(key.len()).unwrap();
        self.pool.extend_from_slice(key.as_bytes());
        if self.book.is_empty() {
            self.book.resize(2, 0);
        }
        loop {
            let before = self.book[0];
            match ffi::core_admission_count(&self.pool, at, len, n as u64, true, &mut self.book)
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
    pub(super) fn finish(self) -> Counts {
        if self.book.is_empty() {
            return Counts::new();
        }
        self.book[2..]
            .chunks_exact(3)
            .take(self.book[0] as usize)
            .map(|row| {
                let at = row[0] as u32 as usize;
                let len = (row[0] >> 32) as usize;
                (
                    std::str::from_utf8(&self.pool[at..at + len])
                        .unwrap()
                        .to_owned(),
                    row[1] as usize,
                )
            })
            .collect()
    }
}
