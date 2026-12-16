// Table images are private. Only publish after K has finished writing.
#[derive(Default, Clone, Debug)]
pub(crate) struct Table(Vec<u8>);
pub(crate) fn bytes(mut f: impl FnMut(&mut [u8]) -> i64) -> Vec<u8> {
    let mut dst = vec![0; 256];
    loop {
        match f(&mut dst) {
            -1 => dst.resize(crate::store::grow(dst.len()), 0),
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
}

// The sorted index and byte spans are defined by K. Values that cannot
// cross the ABI are lent at K-assigned dense slots, independent of order.
#[derive(Clone, Debug)]
pub(crate) struct Indexed<T> {
    rows: Vec<crate::k::DbBinding>,
    bytes: Vec<u8>,
    loans: Vec<T>,
}
impl<T> Default for Indexed<T> {
    fn default() -> Self {
        Self {
            rows: vec![],
            bytes: vec![],
            loans: vec![],
        }
    }
}
impl<T> Indexed<T> {
    fn metadata(&self, row: crate::k::DbBinding) -> &[u8] {
        &self.bytes[row.split as usize..row.end as usize]
    }
    pub fn get(&self, key: &[u8]) -> Option<(&[u8], &T)> {
        let i = crate::k::db_lookup(&self.rows, &self.bytes, key).unwrap();
        let row = self.rows.get(usize::try_from(i - 1).ok()?)?;
        Some((self.metadata(*row), &self.loans[row.slot as usize]))
    }
    fn change(&mut self, key: &[u8], fields: &[u8], value: Option<T>) -> Option<(Vec<u8>, T)> {
        let mut next = vec![crate::k::DbBinding::default(); self.rows.len() + 1];
        let mut dst = vec![0; self.bytes.len() + key.len() + fields.len()];
        let mut receipt = [0; 3];
        let n = crate::k::db_bind(
            &self.rows,
            &self.bytes,
            key,
            fields,
            value.is_none(),
            &mut next,
            &mut dst,
            &mut receipt,
        )
        .unwrap();
        let [count, slot, old] = receipt.map(|v| v as usize);
        let removed = match value {
            Some(v) => {
                if slot == self.loans.len() {
                    self.loans.push(v);
                } else {
                    self.loans[slot] = v;
                }
                None
            }
            None if slot < self.loans.len() => Some((
                self.metadata(self.rows[old]).to_vec(),
                self.loans.swap_remove(slot),
            )),
            None => None,
        };
        next.truncate(count);
        dst.truncate(n as usize);
        self.rows = next;
        self.bytes = dst;
        removed
    }
    pub fn put(&mut self, key: &[u8], fields: &[u8], value: T) {
        self.change(key, fields, Some(value));
    }
}

// The last legal loan has 2^32-1 elements. Doubling at 2^31 would
// otherwise ask the generated binding to narrow an unrepresentable size.
pub(crate) fn grow(n: usize) -> usize {
    let limit = u32::MAX as usize;
    assert!(n < limit, "K slice capacity exhausted");
    n.saturating_mul(2).min(limit)
}
