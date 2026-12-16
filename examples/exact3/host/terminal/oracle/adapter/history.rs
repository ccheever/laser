#[derive(Default)]
struct History {
    rows: Vec<u64>,
    bytes: Vec<u8>,
}
impl History {
    fn clear(&mut self) {
        self.rows.clear();
        self.bytes.clear();
    }
    fn step(&mut self, op: u32, key: &PrintedKey) -> bool {
        let (authored, node, id) = match key {
            PrintedKey::Authored(id) => (true, 0, id.as_bytes()),
            PrintedKey::Node(node) => (false, *node, &b""[..]),
        };
        let n = self.rows.len();
        let used = self.bytes.len();
        if op == 1 {
            self.rows.push(0);
            self.bytes.resize(used + id.len(), 0);
        }
        let result = crate::k::term_inline_history(
            op,
            n.try_into().unwrap(),
            used.try_into().unwrap(),
            MAX_PRINTED_HISTORY as u32,
            authored,
            node,
            id,
            &mut self.rows,
            &mut self.bytes,
        )
        .unwrap();
        assert_ne!(result, u64::MAX);
        if op == 0 {
            return result != 0;
        }
        self.rows.truncate((result >> 32) as usize);
        self.bytes.truncate(result as u32 as usize);
        true
    }
}
