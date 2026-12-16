#[derive(Default)]
pub struct InlineCacheSlot {
    session: u64,
    generation: u64,
    loan: core::cell::RefCell<([u64; 1], Option<alloc::boxed::Box<dyn InlineCacheTable>>)>,
}

impl InlineCacheSlot {
    pub(crate) fn owned(session: u64, generation: u64) -> Self {
        Self { session, generation, ..Self::default() }
    }

    fn visit<T: InlineCacheTable, R>(
        &self,
        init: Option<impl FnOnce() -> T>,
        f: impl FnOnce(&mut T) -> R,
    ) -> Option<R> {
        let mut loan = self.loan.borrow_mut();
        let mut header = loan.0;
        let present = loan.1.is_some();
        let table = loan.1.as_mut().and_then(|t| t.as_any_mut().downcast_mut::<T>());
        let mismatch = present && table.is_none();
        let action = jobs_k::ffi::la_jobs_inline_slot(
            self.session, self.generation, 1 + u64::from(mismatch), init.is_some(), false, &mut header,
        ).unwrap();
        match action {
            0 => return None,
            1 => return Some(f(table.unwrap())),
            2 => panic!("mismatched inline cache table type"),
            3 => {
                let table = init.unwrap()();
                *loan = (header, Some(alloc::boxed::Box::new(table)));
            }
            _ => unreachable!(),
        }
        Some(f(loan.1.as_mut().unwrap().as_any_mut().downcast_mut::<T>().expect("mismatched inline cache table type")))
    }

    pub fn with_if_present<T: InlineCacheTable, R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        self.visit(None::<fn() -> T>, f)
    }

    pub fn with_or_init<T: InlineCacheTable, R>(
        &self, init: impl FnOnce() -> T, f: impl FnOnce(&mut T) -> R,
    ) -> R {
        self.visit(Some(init), f).unwrap()
    }

    pub(crate) fn close(&mut self, arena: &FragmentArena) {
        let (header, table) = self.loan.get_mut();
        match jobs_k::ffi::la_jobs_inline_slot(self.session, self.generation, 1, false, true, header).unwrap() {
            0 => (),
            4 => table.take().unwrap().close(arena),
            _ => unreachable!(),
        }
    }
}
