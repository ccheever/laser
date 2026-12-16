"""The history session owns every stamp and both recent windows."""


def install(src, replace, body):
    lib = src/'lib.rs'
    s = lib.read_text()
    s = s.replace('kind.rows == rows,', 'k::gs_store_accepts(rows as u64, kind.rows as u32).unwrap(),')
    s = s.replace('!(mutable && self.shared.frozen.get()),',
                  'k::gs_store_writable(mutable, self.shared.frozen.get()).unwrap(),')
    s = s.replace('(self.len - self.free) as usize', 'k::gs_store_len(self.len, self.free).unwrap() as usize')
    lib.write_text(s)

    column = src/'column.rs'
    s = column.read_text()
    s = s.replace('self.holds.is_empty() && self.shared.poisoned().is_none()',
                  'crate::k::gs_column_settle(self.holds.is_empty(), self.shared.poisoned().is_some()).unwrap()')
    s = s.replace('word.set(word.get() & !(1 << (row % 64)));',
                  'word.set(crate::k::gs_column_erase(word.get(), row as u32).unwrap());')
    s = s.replace('word.set(word.get() | bit);',
                  'word.set(crate::k::gs_page_publish(word.get(), index).unwrap());')
    s = s.replace('word.set(word.get() | 1 << (row % 64));',
                  'word.set(crate::k::gs_page_publish(word.get(), row as u32).unwrap());')
    s = s.replace('!ptr.is_null() && unsafe { Kind::mask(ptr)[row / 64].get() } >> (row % 64) & 1 == 1',
                  '!ptr.is_null() && crate::k::gs_page_has(unsafe { Kind::mask(ptr)[row / 64].get() }, row as u32).unwrap()')
    s = s.replace('self.prepared.get() != page || self.work().fault(Fault::PrepareEveryWrite)',
                  '''crate::k::gs_column_prepare(self.prepared.get() as u32, page as u32,
                self.work().fault(Fault::PrepareEveryWrite)).unwrap()''')
    s = s.replace('if !slot.ptr.is_null() && self.table.kind.shared(slot.id) {', '''
        if crate::k::gs_column_detach(self.sides[page].epoch.get(), self.epoch.get(),
            !slot.ptr.is_null(), !slot.ptr.is_null() && self.table.kind.shared(slot.id)).unwrap() {''', 1)
    s = replace(s, '        if side.from[0].get()', '        let rows = self.table.slot(page)', '''
        assert!(side.history().gs_history_turn(0, self.shared.watermark.get(),
                self.shared.revision.get()).unwrap());
''')
    s = replace(s, '        // SAFETY: `prepared` names this page', '        #[cfg(debug_assertions)]', '''
        self.sides[page].stamp(row as u32, &self.shared);
''')
    s = replace(s, '        if words.iter().all(|w| *w == !0)', '        side.newest.set(self.shared.revision.get());', '''
        let mut clock = [self.shared.revision.get(), 0];
        let action = side.history().gs_history_publish(0, words, &mut clock, revision, each, skip).unwrap();
        assert!(action <= 2);
        self.shared.revision.set(clock[0]);
        if action == 1 {
            side.floor.set(revision);
            work.add(Count::FloorsSet, 1);
        } else {
            work.add(Count::MarkPasses, 1);
            work.add(Count::RowsMarked, clock[1]);
            if action == 2 { panic!("attempt to add with overflow"); }
        }
''')
    s = s.replace('''            if !incoming.is_null() {
                self.first_page = self.first_page.min(page);
            }''', '''            self.record_first(page, !incoming.is_null());''')
    for obj in ['self', 'column']:
        s = s.replace(f'{obj}.first_page = {obj}.first_page.min(page);', f'{obj}.record_first(page, true);')
    s += '''
impl Column {
    fn record_first(&mut self, page: usize, present: bool) {
        let first = crate::k::gs_column_first(self.first_page as u32, page as u32, present).unwrap();
        self.first_page = if first == u32::MAX { usize::MAX } else { first as usize };
    }
}
'''
    column.write_text(s)
