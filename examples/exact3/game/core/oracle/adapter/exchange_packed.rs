        let present = value.is_some();
        let mut held = self.value.replace(value);
        let mut cell = self.stamp.get();
        let pending = crate::gc::gc_cell_swap(&mut cell, revision.0, present, first).unwrap();
        self.stamp.set(cell);
        if pending {
            drop(held.take());
            assert!(!crate::gc::gc_cell_swap(&mut cell, revision.0, present, false).unwrap());
            self.stamp.set(cell);
        }
        held
    }

    fn memo(&self) -> Option<u64> {
        let stamp = self.stamp.get();
        stamp.known.then_some(stamp.digest)
    }

    fn cache(&self, digest: u64) {
        self.stamp.set(crate::gc::gc_cell_cache(&self.stamp.get(), digest).unwrap());
