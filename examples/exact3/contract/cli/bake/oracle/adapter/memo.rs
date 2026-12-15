// Only the evaluator can lend a typed Value. The K table owns all
// associations between derives and these opaque payload handles.
struct DeriveLoan {
    table: Vec<u8>,
    payloads: Vec<Value>,
}

impl DeriveLoan {
    fn new(count: usize) -> Self {
        let mut loan = Self {
            table: vec![0; 8 + count * 4],
            payloads: vec![],
        };
        loan.reset();
        loan
    }
    fn invoke(&mut self, op: u8, index: usize) -> u32 {
        let mut request = [0; 9];
        request[..4].copy_from_slice(
            &u32::try_from((self.table.len() - 8) / 4)
                .unwrap()
                .to_le_bytes(),
        );
        request[4] = op;
        request[5..].copy_from_slice(&u32::try_from(index).unwrap().to_le_bytes());
        let n = cli_k::cli_bake_memo(&request, &mut self.table).unwrap();
        assert_eq!(n, self.table.len() as i64);
        u32::from_le_bytes(self.table[..4].try_into().unwrap())
    }
    fn reset(&mut self) {
        self.invoke(0, 0);
        self.payloads.clear();
    }
    fn get(&mut self, key: usize, local: bool) -> Option<Value> {
        let id = self.invoke(if local { 3 } else { 1 }, key);
        self.payloads.get(id as usize).cloned()
    }
    fn publish(&mut self, key: usize, local: bool, value: &Value) {
        let id = self.invoke(if local { 3 } else { 2 }, key);
        if id == u32::MAX {
            return;
        }
        let size = u32::from_le_bytes(self.table[4..8].try_into().unwrap());
        self.payloads.resize(size as usize, Value::Unit);
        self.payloads[id as usize] = value.clone();
    }
}
