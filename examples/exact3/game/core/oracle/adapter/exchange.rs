        let mut held = self.value.replace(value);
        let mut next = crate::gc::gc_resource_exchange(revision.0, first, held.is_some()).unwrap();
        if next.pending {
            drop(held.take());
            next = crate::gc::gc_resource_exchange(revision.0, first, held.is_some()).unwrap();
            assert!(!next.pending);
        }
        self.stamp.set(next);
        held
    }

    fn memo(&self) -> Option<u64> {
        let stamp = self.stamp.get();
        stamp.known.then_some(stamp.digest)
    }

    fn cache(&self, digest: u64) {
        self.stamp.set(
            crate::gc::gc_resource_stamp(self.stamp.get().revision, true, digest).unwrap(),
        );
