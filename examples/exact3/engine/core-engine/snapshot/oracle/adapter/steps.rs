// Convert K dispatch tags to the evaluator's published callback ABI.
fn unpack_steps(words: &[u64]) -> Rc<[Step]> {
    words
        .chunks_exact(2)
        .map(|w| {
            let op = Opcode::from_wire(w[0] as u8).unwrap();
            let run = if op == Opcode::Call {
                exact_core_eval::calls::handler(Stdlib::from_wire((w[0] >> 8) as u8).unwrap())
            } else {
                exact_core_eval::handler(op)
            }
            .unwrap();
            Step {
                run,
                pc: (w[0] >> 32) as usize,
                operand: w[1],
            }
        })
        .collect()
}

pub(super) struct SnapshotKeys {
    names: HashMap<String, u32>,
    rows: Vec<Value>,
    keys: Vec<u32>,
    table: Vec<u32>,
}
impl SnapshotKeys {
    fn lookup(&self, name: &str) -> Option<&Value> {
        let key = self.names.get(name).copied().unwrap_or(0);
        let handle =
            snapshot_abi::code::ce_snapshot_try_pk_lookup(&self.keys, &self.table, key).unwrap();
        self.rows.get(handle.checked_sub(1)? as usize)
    }
    #[cfg(test)]
    fn contains_key(&self, name: &str) -> bool {
        self.lookup(name).is_some()
    }
}
