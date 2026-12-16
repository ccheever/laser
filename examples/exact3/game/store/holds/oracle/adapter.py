"""Forward the Rust type witnesses and effects around generated K owners."""
from pathlib import Path


def install(src, stock, replace, body):
    path = src/'holds.rs'
    text = path.read_text()
    part = Path('holds/oracle/adapter')
    text = replace(text, "/// The rows a query matches", "/// The live hold that refused",
                   (part/'shape.rs').read_text()+'\n'+(part/'roots.rs').read_text()+'\n')
    text = text.replace("Vec<Hold>", "Vec<Roots>")
    text = replace(text, "        let mut columns =", "        loop {", '''
        let terms = &shape.ids[..shape.shape.terms.count as usize];
        let mut effect = owner.gs_acquire(0, row, mutable, check, terms,
            shape.shape.excluded, shape.shape.fell).unwrap();
''')
    text = text.replace("Hold { row, mutable, at, shape: *shape,", "Roots { at, store: shape.store,")
    text = replace(text, '                    let h = &stack[', '                    let hit =', '''
                    let row = owner.gs_held(0, slot, 0).unwrap();
                    let mutable = owner.gs_held(0, slot, 1).unwrap() != 0;
                    let count = owner.gs_held(0, slot, 2).unwrap();
                    assert!(count <= (TERMS + FILTERS) as u32);
                    let c = crate::k::gs_hold_conflict(slot, row, mutable, count).unwrap();
                    return Err(Conflict { at: stack[c.at as usize].at, mutable: c.mutable != 0,
                        query: c.query != 0, whole: c.whole != 0, via: stack[c.via as usize].via });
                }
                2 | 3 => {
                    let probe = || if command & 7 == 2 {
                        let prior = owner.gs_held(0, slot, 0).unwrap();
                        Roots::probe(shape.store, owner, stack.len() as u32, prior)
                    } else {
                        Roots::probe(stack[slot as usize].store, owner, slot, row)
                    };
''')
    text = text.replace("held.shape.probe(owner, index)", "Roots::probe(held.store, owner, before, index)")
    text = text.replace("pub(crate) struct Conflict {", "pub(crate) struct Conflict {\n    pub detail: crate::k::GsConflict,")
    text = text.replace("return Err(Conflict { at:", "return Err(Conflict { detail: c, at:")
    text = replace(text, "    /// Whether it holds every row", "    via: *const Column,", "")
    text = text.replace("whole: c.whole != 0, via:", "via:")
    text = body(text, 'is_empty', '''
        let empty = self.owner.borrow_mut().as_mut().is_none_or(|s| s.gs_empty(0).unwrap());
        // Settling the column may reclaim retired storage. Every live root
        // has a K slot and release trims both tails to the same length.
        debug_assert_eq!(empty, self.stack.borrow().is_empty(), "hold roots out of sync");
        empty''')
    path.write_text(text)
    guard = (stock/'guard.rs').read_text()
    guard = guard.replace('    index: u32,\n    hold:', '    loan: crate::k::GsRowLoan,\n    hold:')
    guard = guard.replace('            index,\n', '            loan: column.guard_loan(index),\n')
    guard = guard.replace('unsafe { &*self.column.row_as::<C>(self.index) }', '''
        assert_eq!(crate::k::gs_guard_read(&self.loan).unwrap(), 1);
        unsafe { &*self.column.row_as::<C>(self.loan.start) }''')
    guard = body(guard, 'drop', '''
        let mut steps = crate::k::gs_guard_drop(self.hold,
            self.extra.map_or(COVERED, |(_, id)| id), false).unwrap();
        while steps != 0 {
            match steps & 15 {
                1 => { let (column, id) = self.extra.unwrap(); column.release(id); }
                2 => self.column.release(self.hold),
                _ => unreachable!("invalid guard release"),
            }
            steps >>= 4;
        }''')
    guard = replace(guard, "    /// The row's address once", '    _row:', '')
    guard = guard.replace('            written: std::ptr::null_mut(),\n', '')
    guard = guard.replace('&*self.written', '&*self.private_row()')
    guard = body(guard, 'mark', '        self.prepare(true, true);')
    guard = body(guard, 'set_if_neq', '''
        if !self.prepare(**self != value, false) { return false; }
        // SAFETY: prepare published an exclusive address for this guard.
        unsafe { *self.private_row() = value; }
        true''')
    guard = guard.replace('if self.written.is_null() {', '''let read = crate::k::gs_guard_read(&self.loan).unwrap();
            assert!(read <= 1);
            if read == 1 {''', 1)
    guard = body(guard, 'deref_mut', '''
        self.prepare(true, false);
        // SAFETY: the private address is pinned until this guard drops.
        unsafe { &mut *self.private_row() }''')
    guard = guard.replace('if self.hold != COVERED {',
        '''let drop_action = crate::k::gs_guard_drop(self.hold, COVERED, true).unwrap();
        assert!(matches!(drop_action, 0 | 2));
        if drop_action == 2 {''')
    guard = guard.replace('self.column.watch_write(self.index, true);', 'self.guard_watch(true);')
    guard = guard.replace('self.index', 'self.loan.start')
    helpers = Path('holds/oracle/adapter/loans.rs').read_text()
    (src/'guard.rs').write_text(guard + helpers)


def locate(text, replace):
    text=replace(text, '    let here =', '    let mut text =', '''
    let here = location(at);
    let (prior, flags) = conflict.map_or_else(|| (Vec::new(), 0), |c| (
        location(c.at), crate::k::gs_conflict_flags(&c.detail).unwrap()
    ));
    assert!(flags <= 7);
''')
    return text.replace('here.as_bytes(), prior.as_bytes()', '&here, &prior') + Path('holds/oracle/adapter/location.rs').read_text()
