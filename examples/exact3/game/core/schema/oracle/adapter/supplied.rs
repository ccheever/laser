        // Encode every initializer in declaration order. K selects the
        // next supplied resource, including after any computed entries.
        let mut rows = Vec::with_capacity(self.initialisers.len() * 4);
        for entry in &self.initialisers {
            rows.extend([10 + 2 * u64::from(entry.supplied), entry.id, 0, 0]);
        }
        let mut start = 0;
        std::iter::from_fn(move || {
            let slot = crate::gc::gc_registration_supplied_ids(&rows, start).unwrap();
            if slot == u32::MAX { return None; }
            assert!(slot >= start);
            start = slot + 1;
            Some(rows[4 * slot as usize + 1])
        })
