// The directory holds one live K owner per page. Rust retains only
// session handles and the position the span planner returned.
#[derive(Default)]
pub(crate) struct PendingBreaks {
    pages: Vec<crate::break_owner::host::Session>,
    len: u64,
}

impl PendingBreaks {
    pub(crate) fn push(&mut self, entity: Entity) {
        self.extend(std::slice::from_ref(&entity));
    }

    pub(crate) fn extend(&mut self, mut batch: &[Entity]) {
        while !batch.is_empty() {
            let span = crate::gc::gc_pending_break_span(self.len, batch.len() as u64).unwrap();
            assert_ne!(span.count, 0, "pose break capacity exhausted");
            let index = usize::try_from(span.page).unwrap();
            if index == self.pages.len() {
                let mut owner = crate::break_owner::host::Session::new(1).unwrap();
                owner.create(0).unwrap();
                self.pages.push(owner);
            }
            let page = &mut self.pages[index];
            let (run, rest) = batch.split_at(span.count as usize);
            for entity in run {
                assert!(page.append(0, entity.index, entity.generation).unwrap());
            }
            self.len = span.end;
            batch = rest;
        }
    }

    fn take(&mut self) -> u64 {
        let mut offset = 0;
        while offset < self.len {
            let span = crate::gc::gc_pending_break_span(offset, self.len - offset).unwrap();
            let page = &mut self.pages[usize::try_from(span.page).unwrap()];
            let count = page.take(0).unwrap();
            assert_ne!(span.count, 0);
            assert_eq!(count, span.count);
            offset = span.end;
        }
        std::mem::take(&mut self.len)
    }

    pub(crate) fn clear(&mut self) { self.take(); }

    pub(crate) fn drain(&mut self, _: std::ops::RangeFull) -> impl Iterator<Item = Entity> + '_ {
        (0..self.take()).map(move |i| {
            let span = crate::gc::gc_pending_break_span(i, 1).unwrap();
            let page = &mut self.pages[usize::try_from(span.page).unwrap()];
            let mut row = [0; 2];
            assert!(page.read(0, span.slot, &mut row).unwrap());
            Entity { index: row[0], generation: row[1] }
        })
    }
}
