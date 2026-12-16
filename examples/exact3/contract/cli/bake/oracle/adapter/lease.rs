// Canonical VM values may include non-finite numbers or nesting beyond
// the limits applied to untrusted plan files. These bytes are emitted
// only by Value::to_bytes and borrowed back from the K value pool.
fn leased_value(data: &mut &[u8]) -> Value {
    fn take<'a>(data: &mut &'a [u8], n: usize) -> &'a [u8] {
        let (head, rest) = data.split_at(n);
        *data = rest;
        head
    }
    let tag = take(data, 1)[0];
    match tag {
        0 => Value::Number(f64::from_le_bytes(take(data, 8).try_into().unwrap())),
        1 => Value::Bool(take(data, 1)[0] != 0),
        2 => {
            let n = word(take(data, 4), 0);
            Value::str(std::str::from_utf8(take(data, n as usize)).unwrap())
        }
        3 => Value::Unit,
        4 => Value::Option(None),
        5 => Value::some(leased_value(data)),
        6 | 7 => {
            let n = word(take(data, 4), 0);
            let fields = (0..n).map(|_| leased_value(data)).collect();
            if tag == 6 {
                Value::list(fields)
            } else {
                Value::record(fields)
            }
        }
        _ => panic!("invalid VM value tag"),
    }
}

impl BakeEval {
    fn lease(&self, op: u32, key: usize, payload: &[u8]) -> Vec<u8> {
        let old = self.memo.borrow();
        let data = if op == 0 { &[][..] } else { old.as_slice() };
        let mut b = words([
            op,
            key.try_into().unwrap(),
            self.derives.len().try_into().unwrap(),
            data.len().try_into().unwrap(),
        ]);
        b.extend_from_slice(data);
        b.extend_from_slice(payload);
        invoke(
            cli_k::cli_bake_leases,
            &b,
            b.len().max(8 + self.derives.len() * 8),
        )
    }
    fn clear_memo(&self) {
        let data = self.lease(0, 0, &[]);
        self.memo.replace(data);
    }
    fn cached(&self, key: usize) -> Value {
        let b = self.lease(1, key, &[]);
        let mut bytes = b.as_slice();
        let v = leased_value(&mut bytes);
        assert!(bytes.is_empty());
        v
    }
}
