        let mut text = [0; 27];
        let permit = crate::gc::gc_resource_write_claim(
            self.written,
            Rc::strong_count(value) as u64,
            Rc::weak_count(value) as u64,
            &mut text,
        ).unwrap();
        assert_ne!(permit.action, 4);
        self.written = permit.written;
        if permit.action == 3 {
            let why = std::str::from_utf8(&text[..permit.reason as usize]).unwrap();
            std::panic::panic_any(why.to_owned());
        }
        if permit.action != 0 {
            #[cfg(debug_assertions)]
            self.slot.at.set(Some(self.at));
            let revision = self.store.mark();
            self.slot.stamp.set(crate::gc::gc_cell_set(revision.0, true, false, 0).unwrap());
            if permit.action == 2 {
                *value = value.clone_rc();
            }
        }
