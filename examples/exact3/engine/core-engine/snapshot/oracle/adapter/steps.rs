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
    names: Vec<u8>,
    fields: Vec<u32>,
    symbols: Vec<u32>,
    rows: Vec<Value>,
    keys: Vec<u32>,
    table: Vec<u32>,
}
impl SnapshotKeys {
    fn lookup(&self, name: &str) -> Option<&Value> {
        let key = snapshot_abi::code::ce_snapshot_symbol(
            &self.fields,
            &self.names,
            &self.symbols,
            name.as_bytes(),
        )
        .unwrap();
        let handle =
            snapshot_abi::code::ce_snapshot_try_pk_lookup(&self.keys, &self.table, key).unwrap();
        self.rows.get(handle.checked_sub(1)? as usize)
    }
    #[cfg(test)]
    fn contains_key(&self, name: &str) -> bool {
        self.lookup(name).is_some()
    }
}

// K allocates the table slots. This side keeps only typed payloads (including
// the negative entry for a non-indexable list) and grants backing memory.
pub(super) struct Directory<T> {
    slots: Vec<u32>,
    pool: Vec<T>,
}

impl<T> Directory<T> {
    fn new() -> Self {
        Self {
            slots: vec![],
            pool: vec![],
        }
    }

    pub(super) fn get(&self, &(a, b): &(u32, u32)) -> Option<&T> {
        let id = snapshot_abi::code::ce_snapshot_search(&self.slots, a, b).unwrap();
        self.pool.get(id.checked_sub(1)? as usize)
    }

    fn insert(&mut self, (a, b): (u32, u32), payload: T) {
        if self.pool.len() * 6 >= self.slots.len() {
            let mut next = vec![0; super::grow_loan(self.slots.len(), 9)];
            assert_eq!(
                snapshot_abi::code::ce_snapshot_grow(&self.slots, &mut next).unwrap(),
                0
            );
            self.slots = next;
        }
        self.pool.push(payload);
        assert_eq!(
            snapshot_abi::code::ce_snapshot_publish(&mut self.slots, a, b, self.pool.len() as u32)
                .unwrap(),
            0
        );
    }

    #[cfg(test)]
    fn values(&self) -> impl Iterator<Item = &T> {
        self.pool.iter()
    }
}

pub(super) fn lower(raw: &[u8]) -> Result<Rc<[Step]>, String> {
    let mut words = vec![0; super::loan_capacity(raw.len(), 0)];
    let mut message = [0; 128];
    let n = snapshot_abi::code::ce_snapshot_uncached(raw, &mut words, &mut message).unwrap();
    if n < 0 {
        return Err(String::from_utf8(message[..(-n) as usize].to_vec()).unwrap());
    }
    Ok(unpack_steps(&words[..2 * n as usize]))
}
