"""Rust retains ownership of the loan and constructs the requested typed item."""


def install(src, stock, replace, body):
    p = 'lending.rs'
    t = (stock/p).read_text()
    t = replace(t, '        if !self.store.alive(entity)', '        // SAFETY:', '''
        let live = self.store.alive(entity);
        let present = live && self.column.has(entity.index);
        match crate::k::gs_lend_read(entity.index, entity.generation, self.current.index,
            self.current.generation, live, present, false,
            self.store.work().fault(crate::Fault::ReadCurrentRow)).unwrap() {
            0 => return None,
            1 => (),
            _ => current_row(),
        }
''')
    t = t.replace('if entity == self.current {', '''if crate::k::gs_lend_read(entity.index, entity.generation, self.current.index,
                self.current.generation, true, true, true, false).unwrap() == 0 {''')
    (src/p).write_text(t)
    q = src/'query.rs'
    t = q.read_text()
    t = replace(t, '        self.mutable |= (T::MUTABLE', '\n    }', '''
        let next = crate::k::gs_plan_add(self.len as u32, self.required as u32, self.mutable as u32,
            false, T::REQUIRED, T::MUTABLE).unwrap();
        assert_ne!(next, 0);
        self.mutable = (next >> 16) as u8;
        self.required = (next >> 8) as u8;
        self.len = next as u8 as usize;''')
    t = t.replace('        assert!(\n            self.filtered < FILTERS,',
                  '''        let next = crate::k::gs_plan_add(self.filtered as u32, self.excluded as u32, 0, true, excluded, false).unwrap();
        assert!(
            next != 0,''')
    t = replace(t, '        self.excluded |=', '\n    }', '''
        self.excluded = (next >> 8) as u8;
        self.filtered = next as u8 as usize;''')
    t = body(t, 'own', '''
        let terms = self.terms.map(|p| p.addr() as u64);
        let alt = self.fallbacks.map(|p| p.addr() as u64);
        let filters = self.filter_fallbacks.map(|p| p.addr() as u64);
        let hit = crate::k::gs_plan_clash(&terms[..self.len], &alt[..self.len],
            &filters[..self.filtered], self.mutable as u32, self.excluded as u32).unwrap();
        if hit == 0 { return None; }
        let at = (hit & 255) as usize - 1;
        let read = if at < self.len { self.column(at) } else { self.filter_column(at - self.len) };
        let door = if hit >> 16 != 0 { Door::Empty } else { Door::Own };
        Some((read, self.column(((hit >> 8) & 255) as usize), door))''')
    q.write_text(t)
