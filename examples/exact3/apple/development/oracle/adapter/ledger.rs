// Only engine-owned capabilities and their typed payloads stay in Rust.
// The K owner assigns stable one-based handles and orders the inspection.
struct Ledger {
    index: std::cell::RefCell<crate::call_index::host::Session>,
    rows: Vec<Held>,
}
impl Default for Ledger {
    fn default() -> Self {
        let mut index = crate::call_index::host::Session::new(1).unwrap();
        index.create(0).unwrap();
        Self { index: index.into(), rows: vec![] }
    }
}
impl Ledger {
    fn insert(&mut self, key: u64, held: Held) {
        let handle = self.index.get_mut().slot(0, key, true).unwrap();
        let i = handle.checked_sub(1).unwrap() as usize;
        if i == self.rows.len() { self.rows.push(held) } else { self.rows[i] = held }
    }
    fn get_mut(&mut self, key: &u64) -> Option<&mut Held> {
        let handle = self.index.get_mut().slot(0, *key, false).unwrap();
        self.rows.get_mut(handle.checked_sub(1)? as usize)
    }
    fn iter(&self) -> impl Iterator<Item=(u64,&Held)> {
        let mut order = vec![0; self.rows.len()];
        assert!(self.index.borrow_mut().ordered(0, &mut order).unwrap());
        order.into_iter().map(move |handle| {
            let row = &self.rows[handle.checked_sub(1).unwrap() as usize];
            (CallEngine::info(&row.capability).ticket, row)
        })
    }
}
