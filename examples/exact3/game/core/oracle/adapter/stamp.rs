struct Stamp {
    table: Rc<RefCell<crate::cell_owner::host::Session>>,
    slot: u32,
}

impl Stamp {
    fn get(&self) -> crate::gc::GcResourceCell {
        let mut words = [0; 4];
        assert!(self.table.borrow_mut().read(0, self.slot, &mut words).unwrap());
        crate::gc::GcResourceCell {
            revision: words[0],
            known: words[1] != 0,
            digest: words[2],
            tag: words[3] as u8,
        }
    }

    fn set(&self, revision: u64, present: bool, known: bool, digest: u64) {
        assert!(self.table.borrow_mut().set(0, self.slot, revision, present, known, digest).unwrap());
    }

    fn swap(&self, revision: u64, present: bool, first: bool) -> bool {
        let code = self.table.borrow_mut().swap(0, self.slot, revision, present, first).unwrap();
        assert!(code <= 1);
        code == 1
    }

    fn cache(&self, digest: u64) {
        assert!(self.table.borrow_mut().cache(0, self.slot, digest).unwrap());
    }
}
