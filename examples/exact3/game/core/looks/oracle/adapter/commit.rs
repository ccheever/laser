        #[cfg(all(test, debug_assertions))]
        let rewrite = self.rewrite_equal;
        #[cfg(not(all(test, debug_assertions)))]
        let rewrite = false;
        let old = (!resolved.added).then(|| self.rows.at(resolved.slot));
        let mut life = old.map_or_else(GcLooksLife::default, |row| row.life);
        let op = crate::gc::gc_looks_commit(
            &mut life, &scope_in(scope), self.preparing, resolved.born,
            resolved.same == Some(true), rewrite, resolved.added, resolved.changed,
            old.is_some_and(|row| row.before.is_some()), resolved.spare.is_some(),
            cfg!(debug_assertions),
        ).unwrap();
        if op == 0 { return; }
        #[cfg(debug_assertions)]
        { self.publication_writes += 1; }
        match op {
            1..=4 => {
                let row = self.rows.at_mut(resolved.slot);
                row.life.scope = life.scope;
                if op == 4 { resolved.spare = Some(row.value.boxed()); }
                if op != 1 {
                    std::mem::swap(&mut row.value, value);
                    if op == 2 {
                        std::mem::swap(row.before.as_mut().unwrap(), value);
                    } else {
                        if let Some(spare) = &mut resolved.spare { std::mem::swap(spare, value); }
                        row.before = resolved.spare.take();
                    }
                }
                row.life = life;
            }
            5 | 6 => {
                if op == 6 { resolved.spare = Some(value.boxed()); }
                self.rows.publish_insert(resolved.slot, Row {
                    life, value: resolved.spare.take().expect("an insertion is prepared"), before: None,
                });
            }
            _ => unreachable!(),
        }
