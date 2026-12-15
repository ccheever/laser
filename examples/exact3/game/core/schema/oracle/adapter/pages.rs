        let rows = self.world.schema.registration.page_rows.try_into().unwrap();
        let mut source = self.world.store.marked_presence::<C>(since);
        let mut run = [0; 3];
        std::iter::from_fn(move || loop {
            let item = source.next();
            let page = crate::gc::gc_engine_marks_changed_pages(
                rows, item.map_or(0, |v| v.0), item.is_none(), &mut run,
            ).unwrap();
            match page.code {
                0 if item.is_none() => return None,
                0 => continue,
                1 => return Some((page.page as usize, page.first as usize..page.end as usize)),
                _ => panic!("invalid store mark order"),
            }
        })
