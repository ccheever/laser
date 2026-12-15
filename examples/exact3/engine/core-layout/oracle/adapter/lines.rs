// Session owns the generated K handle. The Rust layout API reads through &self.
pub(crate) struct SettledLines(RefCell<cl_abi::lines::host::Session>);
impl SettledLines {
    fn new() -> Self {
        let mut owner = cl_abi::lines::host::Session::new(1).unwrap();
        owner.create(0).unwrap();
        Self(RefCell::new(owner))
    }
    fn apply(&self, op: u32, txn: bool, slot: SlotId, line: u32) -> Option<LinesId> {
        let result = cl_abi::cl_lines(
            &mut self.0.borrow_mut(),
            op,
            txn,
            slot.slot,
            slot.generation,
            line,
        )
        .unwrap();
        match result >> 32 {
            0 => None,
            1 => Some(LinesId(result as u32)),
            _ => panic!("settled line storage refused"),
        }
    }
}
