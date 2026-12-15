        // Both owners are pinned through planning. K can compare the
        // identities but cannot use them to access or retain payloads.
        fn token(value: &Value) -> u64 {
            value.as_ref().map_or(0, |a| Rc::as_ptr(a).addr() as u64)
        }
        #[cfg(debug_assertions)]
        let skip = self.fault(ContentFault::SkipRestore);
        #[cfg(not(debug_assertions))]
        let skip = false;
        let mut words = Vec::with_capacity(5 * self.slots.len());
        for (i, (slot, value)) in self.slots.iter().zip(&capture.values).enumerate() {
            let hash = capture.content_hashes[i];
            words.extend([
                token(&slot.value.borrow()),
                token(value),
                u64::from(slot.content),
                u64::from(hash.is_some()),
                hash.unwrap_or_default(),
            ]);
        }
        let count = crate::gc::gc_resource_restore_list(&mut words, revision.0, skip).unwrap();
        assert_ne!(count, u32::MAX, "invalid resource metadata");
        let mut replaced = Vec::with_capacity(count as usize);
        for write in words[..4 * count as usize].chunks_exact(4) {
            let i = write[0] as usize;
            let slot = &self.slots[i];
            replaced.push(slot.value.replace(capture.values[i].clone()));
            slot.mark.set(write[1]);
            slot.hash.set((write[2] != 0).then_some(write[3]));
        }
        replaced
