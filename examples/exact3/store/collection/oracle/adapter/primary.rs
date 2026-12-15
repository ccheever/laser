fn invalid_status(code: u32) -> Invalid {
    match code {
        1 => Invalid::Version,
        2 => Invalid::Length,
        3 => Invalid::Tag,
        4 => Invalid::Trailing,
        5 => Invalid::Number,
        6 => Invalid::Text,
        10 => Invalid::Projection,
        _ => crate::invariant("unexpected primary status"),
    }
}
impl RecordLoan {
    pub(crate) fn write(self, only_row: bool, marked: bool) -> Result<Vec<u8>, Invalid> {
        let mut heap = vec![0; 32 + 3 * self.meta.len() + self.bytes.len() / 8];
        let mut dst = vec![0; 16 + 8 * self.meta.len() + self.bytes.len()];
        loop {
            let status = col_boundary::col_primary_encode(
                &self.meta,
                &self.bytes,
                only_row,
                marked,
                &mut heap,
                &mut dst,
            )
            .unwrap();
            match status {
                0 => {
                    dst.truncate(heap[6] as usize);
                    return Ok(dst);
                }
                13 => {
                    heap.resize(heap.len() * 2, 0);
                    dst.resize(dst.len() * 2, 0)
                }
                _ => return Err(invalid_status(status)),
            }
        }
    }
}
pub(crate) struct RecordView<'a>(pub(crate) &'a [u64]);
impl RecordView<'_> {
    pub(crate) fn bytes(&self, p: usize) -> Vec<u8> {
        let n = self.0[p] as usize;
        (0..n)
            .map(|i| (self.0[p + 1 + i / 8] >> (8 * (i % 8))) as u8)
            .collect()
    }
    fn values(&self, offset: u64) -> Vec<Value> {
        let h = self.0;
        let i = offset as usize;
        (1..=h[i] as usize)
            .map(|j| {
                let p = h[i + j] as usize;
                let x = h[p + 1];
                match h[p] {
                    0 => Value::Null,
                    1 => Value::Unsigned(x),
                    2 => Value::Signed(x as i64),
                    3 => Value::Number(f64::from_bits(x)),
                    4 => Value::Boolean(x != 0),
                    5 => Value::Text(String::from_utf8(self.bytes(x as usize)).unwrap()),
                    6 => Value::Bytes(self.bytes(x as usize)),
                    _ => crate::invariant("unknown value in K heap"),
                }
            })
            .collect()
    }
    fn record(&self) -> PrimaryRecord {
        let h = self.0;
        let root = h[5] as usize;
        let r = h[root] as usize;
        let i = h[root + 1] as usize;
        let p = h[root + 2] as usize;
        let s = h[root + 5] as usize;
        PrimaryRecord {
            body: Row {
                shape: u32::try_from(h[r]).expect("collection ABI range"),
                version: u32::try_from(h[r + 1]).expect("collection ABI range"),
                fields: self.values(h[r + 2]),
            },
            identity: Identity {
                collection: u32::try_from(h[i]).expect("collection ABI range"),
                key: self.values(h[i + 1]),
            },
            position: Position {
                order: self.values(h[p]),
                key: self.values(h[p + 1]),
            },
            generation: h[root + 3],
            stamp: h[root + 4],
            apart: (1..=h[s] as usize)
                .map(|j| {
                    let a = h[s + j] as usize;
                    let mut hash = [0; 16];
                    hash[..8].copy_from_slice(&h[a + 2].to_be_bytes());
                    hash[8..].copy_from_slice(&h[a + 3].to_be_bytes());
                    Summary {
                        slot: u32::try_from(h[a]).expect("collection ABI range"),
                        length: u32::try_from(h[a + 1]).expect("collection ABI range"),
                        hash,
                    }
                })
                .collect(),
        }
    }
}
impl PrimaryRecord {
    pub fn encode(&self, apart: Option<&Apart>) -> Result<Vec<u8>, Invalid> {
        RecordLoan::primary(self).write(false, apart.is_some())
    }
    pub fn decode(bytes: &[u8], apart: Option<&Apart>) -> Result<Self, Invalid> {
        Self::from_store_value(bytes, apart)
    }
    fn from_store_value<B: AsRef<[u8]>>(bytes: B, apart: Option<&Apart>) -> Result<Self, Invalid> {
        let mut h = vec![0; 192 + bytes.as_ref().len() / 8];
        loop {
            match col_boundary::col_primary_decode(bytes.as_ref(), apart.is_some(), &mut h).unwrap()
            {
                0 => {
                    // Release an owned store reply before materializing the decoded record.
                    drop(bytes);
                    return Ok(RecordView(&h).record());
                }
                13 => h.resize(h.len() * 2, 0),
                code => return Err(invalid_status(code)),
            }
        }
    }
}
impl RecordLoan {
    pub(crate) fn frame(self, ticket: bool) -> Result<Vec<u8>, Invalid> {
        let mut h = vec![0; 48 + 4 * self.meta.len() + self.bytes.len() / 8];
        let mut dst = vec![0; 48 + 8 * self.meta.len() + self.bytes.len()];
        loop {
            match col_boundary::col_frame(&self.meta, &self.bytes, ticket, &mut h, &mut dst)
                .map_err(|_| Invalid::Length)?
            {
                0 => {
                    dst.truncate(h[6] as usize);
                    return Ok(dst);
                }
                13 => {
                    h.resize(2 * h.len(), 0);
                    dst.resize(2 * dst.len(), 0)
                }
                code => return Err(invalid_status(code)),
            }
        }
    }
}
