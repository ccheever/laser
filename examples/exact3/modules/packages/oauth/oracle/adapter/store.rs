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
            |dst| match crate::k::oa_table(op, &self.0, key, value, dst).unwrap() {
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
    pub(crate) fn consume(
        &mut self,
        key: Option<&str>,
        required: bool,
        expected: &str,
        actual: Option<&str>,
        code: &str,
    ) -> (u32, Vec<u8>) {
        let mut next = vec![0; self.0.len()];
        let mut pending = vec![0; self.0.len()];
        let mut sizes = [0; 2];
        let result = crate::k::oa_consume(
            &self.0,
            key.unwrap_or_default().as_bytes(),
            key.is_some(),
            required,
            actual.is_some(),
            expected.as_bytes(),
            actual.unwrap_or_default().as_bytes(),
            code.as_bytes(),
            &mut next,
            &mut pending,
            &mut sizes,
        )
        .unwrap();
        assert!(result < 4);
        if (sizes[0] as usize) < self.0.len() {
            next.truncate(sizes[0] as usize);
            self.0 = next;
        }
        pending.truncate(sizes[1] as usize);
        (result, pending)
    }
}

// The last legal loan has 2^32-1 elements. Doubling at 2^31 would
// otherwise ask the generated binding to narrow an unrepresentable size.
pub(crate) fn grow(n: usize) -> usize {
    let limit = u32::MAX as usize;
    assert!(n < limit, "K slice capacity exhausted");
    n.saturating_mul(2).min(limit)
}
