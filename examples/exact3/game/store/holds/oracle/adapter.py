"""Forward the Rust type witnesses and effects around generated K owners."""
from pathlib import Path


def install(src, stock, replace, body):
    path = src/'holds.rs'
    text = path.read_text()
    text = body(text, 'push', '''
        let next = crate::k::gs_shape_push(self.len.into(), self.excluded.into(),
            self.fell.into(), fallback, column.fallback.is_some(), excluded).unwrap();
        self.columns[self.len as usize] = column;
        self.excluded = next.excluded as u16;
        self.fell = next.fell as u16;
        self.len = next.terms.count as u8;''')
    text = replace(text, '    /// Each column with', '    fn probe(', '')
    text = replace(text, '            let (col, fb, _)', '\n        }\n    }', '''
            // SAFETY: only the fixed store array backs the terms of a live shape.
            let col = unsafe { &*self.columns[(request >> 2) as usize] };
            let required = if request & 3 == 3 {
                unsafe { &*self.store.add(col.fallback.unwrap()) }
            } else { col };
            required.work().add(crate::Count::PresenceProbes, 1);
            let (mask, width) = required.held_words(row);
            answer = u32::from(crate::k::gs_shape_matches(row, width, &mask[..width as usize/64]).unwrap());''')
    text = replace(text, '                    return Err(Conflict', '\n                }', '''
                    let c = crate::k::gs_hold_conflict(slot, h.row, h.mutable, h.shape.len.into()).unwrap();
                    return Err(Conflict { at: stack[c.at as usize].at, mutable: c.mutable != 0,
                        query: c.query != 0, whole: c.whole != 0, via: stack[c.via as usize].via });''')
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
    guard = body(guard, 'mark', '        self.prepare(true, true);')
    guard = body(guard, 'set_if_neq', '''
        if !self.prepare(**self != value, false) { return false; }
        // SAFETY: prepare published an exclusive address for this guard.
        unsafe { *self.written = value; }
        true''')
    guard = guard.replace('if self.written.is_null() {', 'if crate::k::gs_guard_read(&self.loan).unwrap() == 1 {', 1)
    guard = body(guard, 'deref_mut', '''
        self.prepare(true, false);
        // SAFETY: the private address is pinned until this guard drops.
        unsafe { &mut *self.written }''')
    guard = guard.replace('if self.hold != COVERED {',
        'if crate::k::gs_guard_drop(self.hold, COVERED, true).unwrap() == 2 {')
    guard = guard.replace('self.index', 'self.loan.start')
    helpers = Path('holds/oracle/adapter/loans.rs').read_text()
    (src/'guard.rs').write_text(guard + helpers)
