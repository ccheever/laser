        let present = value.is_some();
        let mut held = self.value.replace(value);
        if self.stamp.swap(revision.0, present, first) {
            drop(held.take());
            assert!(!self.stamp.swap(revision.0, present, false));
        }
        held
    }

    fn memo(&self) -> Option<u64> {
        let stamp = self.stamp.get();
        stamp.known.then_some(stamp.digest)
    }

    fn cache(&self, digest: u64) {
        self.stamp.cache(digest);
