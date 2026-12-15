// K chooses a run within one page. Host vectors back the directory
// and page loans. A two-word Entity never crosses a page boundary.
#[derive(Default)]
pub(crate) struct PendingBreaks {
    pages: Vec<Vec<u64>>,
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
                self.pages.push(Vec::new());
            }
            let page = &mut self.pages[index];
            let words = crate::gc::gc_pending_break_words(page, span.count).unwrap();
            assert_ne!(words, 0);
            page.resize(words as usize, 0);
            assert_eq!(page[0], u64::from(span.slot));
            let (run, rest) = batch.split_at(span.count as usize);
            for entity in run {
                assert!(crate::gc::gc_pending_break_push(
                    page, entity.index, entity.generation,
                ).unwrap());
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
            let count = crate::gc::gc_pending_break_take(page).unwrap();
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
            let page = &self.pages[usize::try_from(span.page).unwrap()];
            let e = crate::gc::gc_pending_break_entity(page, span.slot).unwrap();
            Entity { index: e.index, generation: e.generation }
        })
    }
}
