// The K cursor owns slot grants and FIFO order. The bridge holds the
// non-Copy Event and its Rust-only metadata for each occupied slot.
struct InputQueue {
    cursor: [u32; 2],
    payload: Box<[Option<QueuedInput>]>,
}

impl InputQueue {
    fn new() -> Self {
        Self {
            cursor: [0; 2],
            payload: core::iter::repeat_with(|| None).take(QUEUE_BOUND).collect(),
        }
    }

    fn len(&self) -> usize {
        let n = ce_bindings::ce_queue_len(&self.cursor).unwrap();
        assert_ne!(n, u32::MAX);
        n as usize
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn index(slot: u32) -> Option<usize> {
        assert_ne!(slot, u32::MAX);
        slot.checked_sub(1).map(|n| n as usize)
    }

    fn at(&self, index: u32) -> Option<usize> {
        Self::index(ce_bindings::ce_queue_at(&self.cursor, index).unwrap())
    }

    fn front(&self) -> Option<&QueuedInput> {
        Some(self.payload[self.at(0)?].as_ref().unwrap())
    }

    #[cfg(all(exact_canvas_draw, feature = "canvas-draw", not(exact_core_no_std)))]
    fn front_mut(&mut self) -> Option<&mut QueuedInput> {
        let i = self.at(0)?;
        Some(self.payload[i].as_mut().unwrap())
    }

    fn iter(&self) -> impl Iterator<Item = &QueuedInput> {
        (0..self.len()).map(|i| self.payload[self.at(i as u32).unwrap()].as_ref().unwrap())
    }

    fn pop_front(&mut self) -> Option<QueuedInput> {
        let i = Self::index(ce_bindings::ce_queue_pop(&mut self.cursor).unwrap())?;
        Some(self.payload[i].take().unwrap())
    }

    fn drain(&mut self, _: core::ops::RangeFull) -> impl Iterator<Item = QueuedInput> + '_ {
        core::iter::from_fn(move || self.pop_front())
    }

    fn clear(&mut self) {
        self.drain(..).for_each(drop)
    }

    fn push_back(&mut self, item: QueuedInput) {
        let i = Self::index(ce_bindings::ce_queue_push(&mut self.cursor).unwrap())
            .expect("caller reserved capacity");
        assert!(self.payload[i].replace(item).is_none());
    }

    fn extend(&mut self, items: impl IntoIterator<Item = QueuedInput>) {
        for item in items {
            self.push_back(item);
        }
    }
}

impl Drop for InputQueue {
    fn drop(&mut self) {
        self.clear();
    }
}
