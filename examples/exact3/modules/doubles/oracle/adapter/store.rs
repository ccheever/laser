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
        let n = u32::from_le_bytes(s[..4].try_into().unwrap()) as usize;
        let (word, rest) = s[4..].split_at(n);
        s = rest;
        Some(word)
    })
}
impl Table {
    pub(crate) fn call(&self, op: u32, key: &[u8], value: &[u8]) -> Option<Vec<u8>> {
        let mut missing = false;
        let data = bytes(
            |dst| match crate::k::db_table(op, &self.0, key, value, dst).unwrap() {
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
    pub(crate) fn get(&self, key: &[u8]) -> Option<Vec<u8>> {
        self.call(2, key, &[])
    }
    pub(crate) fn keys(&self) -> Vec<Vec<u8>> {
        fields(&self.call(3, &[], &[]).unwrap())
            .map(|x| x.to_vec())
            .collect()
    }
    pub(crate) fn drain<T: serde::de::DeserializeOwned>(&mut self) -> Vec<T> {
        let values = self.call(9, &[], &[]).unwrap();
        if values == [255] {
            return vec![];
        }
        self.edit(5, &[], &[]);
        fields(&values)
            .map(|v| serde_json::from_slice(v).unwrap())
            .collect()
    }
}
