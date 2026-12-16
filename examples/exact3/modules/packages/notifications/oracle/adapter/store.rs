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
    pub fn remove(&mut self, key: &[u8]) -> Option<(Vec<u8>, T)> {
        self.change(key, &[], None)
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn keys(&self) -> Vec<Vec<u8>> {
        self.rows
            .iter()
            .map(|row| self.bytes[row.start as usize..row.split as usize].to_vec())
            .collect()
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
    pub fn drain(&mut self) -> Vec<T> {
        let n = crate::k::nt_fifo(&mut self.header, 3).unwrap();
        self.values.drain(..usize::try_from(n).unwrap()).collect()
    }
    pub fn view(&self) -> &[T] {
        &self.values[..usize::try_from(self.header[1]).unwrap()]
    }
}

// K packs the record and commits the header. Only the open JSON member
// of a silent wake needs a Rust loan. Never round-trip its number bytes.
#[derive(Default)]
pub(crate) struct Stream {
    state: [u64; 3],
    bytes: Vec<u8>,
    loans: Vec<serde_json::Value>,
}
impl Stream {
    pub fn push(
        &mut self,
        wake: bool,
        id: &str,
        label: &str,
        flag: bool,
        url: Option<&str>,
        data: &[u8],
    ) -> i64 {
        loop {
            match crate::k::nt_enqueue(
                &mut self.state,
                wake,
                id.as_bytes(),
                label.as_bytes(),
                flag,
                url.is_some(),
                url.unwrap_or_default().as_bytes(),
                data,
                &mut self.bytes,
            )
            .unwrap()
            {
                -1 => self
                    .bytes
                    .resize(crate::store::grow(self.bytes.len()).max(256), 0),
                n if n >= 0 => return n,
                n => panic!("invalid stream input {n}"),
            }
        }
    }
    pub fn push_wake(&mut self, p: super::RemotePushPayload) {
        let rank = self.push(
            true,
            &p.id,
            p.title.as_deref().unwrap_or_default(),
            p.title.is_some(),
            p.navigate.as_deref(),
            &[],
        );
        if rank != 0 {
            self.loans
                .insert(usize::try_from(rank).unwrap() - 1, p.data);
        }
    }
    fn take(&mut self) -> &[u8] {
        let end = crate::k::nt_take(&mut self.state).unwrap();
        &self.bytes[..usize::try_from(end).unwrap()]
    }
    pub fn drain_actions(&mut self) -> Vec<serde_json::Value> {
        fields(self.take())
            .map(|s| std::str::from_utf8(s).unwrap().into())
            .collect()
    }
    pub fn drain_wakes(&mut self) -> Vec<serde_json::Value> {
        use serde_json::Value as Json;
        let keys = bytes(|d| crate::k::nt_layout(1, d).unwrap());
        let end = crate::k::nt_take(&mut self.state).unwrap();
        if end == 0 {
            return vec![];
        }
        let mut loans = self.loans.drain(..);
        let wakes = fields(&self.bytes[..usize::try_from(end).unwrap()])
            .map(|s| {
                let mut strings = fields(&s[2..]).map(|v| std::str::from_utf8(v).unwrap());
                let data = [
                    Json::from(strings.next().unwrap()),
                    Json::from(true),
                    Json::from((s[0] != 0).then(|| strings.next().unwrap())),
                    Json::from((s[1] != 0).then(|| strings.next().unwrap())),
                    loans.next().unwrap(),
                ];
                Json::Object(
                    fields(&keys)
                        .map(|v| std::str::from_utf8(v).unwrap().to_owned())
                        .zip(data)
                        .collect(),
                )
            })
            .collect();
        assert_eq!(loans.len(), 0);
        wakes
    }
    pub fn close(&mut self) {
        crate::k::nt_batch(&mut self.state, 35).unwrap();
    }
}

// The last legal loan has 2^32-1 elements. Doubling at 2^31 would
// otherwise ask the generated binding to narrow an unrepresentable size.
pub(crate) fn grow(n: usize) -> usize {
    let limit = u32::MAX as usize;
    assert!(n < limit, "K slice capacity exhausted");
    n.saturating_mul(2).min(limit)
}
