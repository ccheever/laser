// Access private Resources methods in a disposable copy. The last two
// setups deliberately violate invariants to exercise internal refusals.
impl crate::World {
    pub fn seal_probe<R: Resource>(&mut self, value: R, mode: u8, op: u8) -> String {
        use std::panic::{catch_unwind, AssertUnwindSafe};
        let slot = self.resources.slot_index::<R>();
        if mode == 2 {
            let row = &self.resources.slots[slot];
            let held = row.value.borrow().clone();
            drop(row.replace(held, Revision(8), false));
        }
        if mode == 3 {
            self.resources.refuse_insert = None;
        }
        let result = catch_unwind(AssertUnwindSafe(|| {
            match op {
                0 => self.insert_resource(value),
                1 => self.resources.set(slot, Rc::new(value), Revision(9)),
                2 => return self.resources.content_digest(slot),
                3 | 4 => return self.resources.hash(slot, &mut Writer::new(), op == 3, &self.store),
                _ => unreachable!(),
            }
            0
        }));
        match result {
            Ok(n) => format!("n{n}"),
            Err(p) => match p.downcast_ref::<String>() {
                Some(text) => format!("s{text}"),
                None => format!("b{}", p.downcast_ref::<&str>().unwrap()),
            },
        }
    }
}
