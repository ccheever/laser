        let action = crate::gc::gc_resource_touch(
            self.written,
            Rc::strong_count(value) as u64,
            Rc::weak_count(value) as u64,
        ).unwrap();
        assert!(action <= 2, "made this world's own above");
        if action != 0 {
            self.written = true;
            #[cfg(debug_assertions)]
            self.slot.at.set(Some(self.at));
            let revision = self.store.mark();
            self.slot.stamp.set(crate::gc::gc_resource_stamp(revision.0, false, 0).unwrap());
            if action == 2 {
                *value = value.clone_rc();
            }
        }
