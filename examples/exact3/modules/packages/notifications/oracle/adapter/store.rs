// Table images are private. Only publish after K has finished writing.
#[derive(Default, Clone, Debug)]
pub(crate) struct Table(Vec<u8>);
pub(crate) fn bytes(mut f: impl FnMut(&mut [u8]) -> i64) -> Vec<u8> {
    let mut dst = vec![0; 256];
    loop {
        match f(&mut dst) {
            -1 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            n => {
                dst.truncate(n.try_into().unwrap());
                return dst;
            }
        }
    }
}
pub(crate) fn fields(mut s: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        if s.is_empty() {
            return None;
        }
        let n = usize::try_from(u32::from_le_bytes(s[..4].try_into().unwrap())).unwrap();
        let (word, rest) = s[4..].split_at(n);
        s = rest;
        Some(word)
    })
}
impl Table {
    pub(crate) fn call(&self, op: u32, key: &[u8], value: &[u8]) -> Option<Vec<u8>> {
        let mut missing = false;
        let data = bytes(
            |dst| match crate::k::nt_table(op, &self.0, key, value, dst).unwrap() {
                -3 => {
                    missing = true;
                    0
                }
                n => n,
            },
        );
        (!missing).then_some(data)
    }
    pub(crate) fn edit(&mut self, op: u32, key: &[u8], value: &[u8]) -> bool {
        if let Some(next) = self.call(op, key, value) {
            self.0 = next;
            true
        } else {
            false
        }
    }
    pub(crate) fn keys(&self) -> Vec<Vec<u8>> {
        fields(&self.call(3, &[], &[]).unwrap())
            .map(|x| x.to_vec())
            .collect()
    }
}

// K supplies the ordered position for each Rust payload loan. Only the
// keys cross the ABI, so deep JSON and arbitrary door errors stay lossless.
pub(crate) struct Indexed<T> {
    keys: Table,
    values: Vec<T>,
}
impl<T> Default for Indexed<T> {
    fn default() -> Self {
        Self {
            keys: Table::default(),
            values: vec![],
        }
    }
}
impl<T> Indexed<T> {
    fn rank(&self, key: &[u8]) -> i64 {
        crate::k::nt_rank(&self.keys.0, key).unwrap()
    }
    pub fn get(&self, key: &[u8]) -> Option<&T> {
        let i = self.rank(key);
        (i > 0).then(|| &self.values[usize::try_from(i).unwrap() - 1])
    }
    pub fn put(&mut self, key: &[u8], value: T) -> &T {
        let rank = self.rank(key);
        let i = usize::try_from(rank.unsigned_abs()).unwrap() - 1;
        if rank > 0 {
            self.values[i] = value;
        } else {
            self.keys.edit(0, key, &[]);
            self.values.insert(i, value);
        }
        &self.values[i]
    }
    pub fn remove(&mut self, key: &[u8]) -> Option<T> {
        let i = self.rank(key);
        (i > 0).then(|| {
            self.keys.edit(1, key, &[]);
            self.values.remove(usize::try_from(i).unwrap() - 1)
        })
    }
    pub fn clear(&mut self) {
        self.keys.edit(8, &[], &[]);
        self.values.clear()
    }
    pub fn keys(&self) -> Vec<Vec<u8>> {
        self.keys.keys()
    }
}
#[derive(Default)]
pub(crate) struct Stream {
    header: [u64; 2],
    values: Vec<serde_json::Value>,
}
impl Stream {
    pub fn push(&mut self, v: serde_json::Value) {
        let rank = crate::k::nt_batch(&mut self.header, 31).unwrap();
        if rank != 0 {
            self.values.insert(usize::try_from(rank).unwrap() - 1, v);
        }
    }
    pub fn drain(&mut self) -> Vec<serde_json::Value> {
        let n = crate::k::nt_batch(&mut self.header, 34).unwrap();
        self.values.drain(..usize::try_from(n).unwrap()).collect()
    }
    pub fn close(&mut self) {
        crate::k::nt_batch(&mut self.header, 35).unwrap();
    }
}

pub(crate) struct Fifo<T> {
    header: [u64; 2],
    values: Vec<T>,
}
impl<T> Default for Fifo<T> {
    fn default() -> Self {
        Self {
            header: [0; 2],
            values: vec![],
        }
    }
}
impl<T> Fifo<T> {
    pub fn push(&mut self, value: T) {
        let i = crate::k::nt_fifo(&mut self.header, 1).unwrap();
        self.values.insert(usize::try_from(i).unwrap() - 1, value);
    }
    pub fn pop(&mut self) -> Option<T>
    where
        T: Copy,
    {
        let i = crate::k::nt_fifo(&mut self.header, 2).unwrap();
        (i != 0).then(|| self.values[usize::try_from(i).unwrap() - 1])
    }
    pub fn drain(&mut self) -> Vec<T> {
        let n = crate::k::nt_fifo(&mut self.header, 3).unwrap();
        self.values.drain(..usize::try_from(n).unwrap()).collect()
    }
    pub fn view(&self) -> &[T] {
        &self.values[..usize::try_from(self.header[1]).unwrap()]
    }
}
