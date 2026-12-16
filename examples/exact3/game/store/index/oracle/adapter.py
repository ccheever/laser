"""Leave keys, values, callbacks and returned references in their Rust slots."""


def install(src, stock, replace, body):
    s = (stock/'sparse.rs').read_text()
    helper = '''
fn sparse_path(index: u32) -> (usize, usize, usize, usize) {
    let bits = crate::k::gs_sparse_path(index).unwrap();
    let at = |n: u32| ((bits >> n) & 65535) as usize;
    (at(48), at(32), at(16), at(0))
}
'''
    s = body(s, 'get', '''
        let (a,b,c,d) = sparse_path(index);
        self.roots.get(a)?.as_ref()?[b].as_ref()?[c].as_ref()?.rows[d].as_ref()''')
    s = replace(s, '        let index = index as usize;', '        if self.roots.len()', '''
        let (a,b,c,d) = sparse_path(index);
''')
    s = replace(s, '        let i = index as usize;', '        if page.live != 0', '''
        let (a,b,c,_) = sparse_path(index);
        let page = self.roots[a].as_mut().unwrap()[b].as_mut().unwrap()[c].as_mut().unwrap();
        page.live = match crate::k::gs_sparse_live(page.live as u32, added, removed).unwrap() {
            65536 => panic!("attempt to add with overflow"),
            65537 => panic!("attempt to subtract with overflow"),
            n => n as u16,
        };
''')
    (src/'sparse.rs').write_text(s + helper)
    s = (stock/'staging.rs').read_text()
    s = s.replace('if values.capacity() > 4 * bound.max(1) {', '''
    let action = crate::k::gs_staging_contract(values.capacity() as u64, bound as u64,
                                               usize::MAX as u64).unwrap();
    assert!(action != 2, "attempt to multiply with overflow");
    if action == 1 {''')
    s = s.replace('if self.free.len() * 4 <= self.rows.len() * 3 {', '''
        let action = crate::k::gs_staging_compact(self.free.len() as u64, self.rows.len() as u64,
                                                  usize::MAX as u64).unwrap();
        assert!(action != 2, "attempt to multiply with overflow");
        if action == 0 {''')
    (src/'staging.rs').write_text(s)
    s = (stock/'indexed.rs').read_text()
    s = body(s, 'insertion_slot', '''
        let mut at = [0];
        match crate::k::gs_index_slot(held as u64, free.len() as u64, added as u64,
                                     usize::MAX as u64, &mut at).unwrap() {
            1 => free[at[0] as usize],
            2 => at[0] as usize,
            _ => panic!("attempt to add with overflow"),
        }''')
    # The batch phase is owned by K. Keep callback-local additions private
    # until the last arrival has succeeded, just as in Indexed.
    s = replace(s, '    epoch: u64,', '    #[cfg(debug_assertions)]', '    edits: [u64; 4],\n')
    s = replace(s, '            epoch: 0,', '            #[cfg(debug_assertions)]', '            edits: [0; 4],\n')
    s = replace(s, '            epoch: self.epoch,', '            values: self.values.clone(),', '            edits: self.edits,\n')
    s = body(s, 'prepare', '''
        let start = crate::k::gs_index_edits(&mut self.edits, 1, 0, 0, usize::MAX as u64).unwrap();
        assert!(start.present == 1, "attempt to add with overflow");''')
    s = s.replace('self.added == 0 && self.removed == 0,',
                  'crate::k::gs_index_edits(&mut self.edits, 4, 0, 0, usize::MAX as u64).unwrap().present == 1,')
    s = replace(s, '        self.added = added;', '    fn insertion_slot(', '''
        let growth = crate::k::gs_index_edits(&mut self.edits, 5, free.len() as u64,
                                             added as u64, usize::MAX as u64).unwrap();
        assert_eq!(growth.present, 1);
        self.values.reserve(growth.value as usize);
    }
''')
    s = body(s, 'reserve_slot', '''
        let slot = Self::insertion_slot(self.values.len(), &self.free, self.edits[1] as usize);
        let growth = crate::k::gs_index_edits(&mut self.edits, 2, self.free.len() as u64,
                                             0, usize::MAX as u64).unwrap();
        assert!(growth.present == 1, "attempt to add with overflow");
        self.values.reserve(growth.value as usize);
        slot''')
    s = s.replace('        self.removed += 1;\n        self.free.reserve(self.removed);', '''
        let growth = crate::k::gs_index_edits(&mut self.edits, 3, 0, 0, usize::MAX as u64).unwrap();
        assert!(growth.present == 1, "attempt to add with overflow");
        self.free.reserve(growth.value as usize);''')
    s = s.replace('if !self.preparing {', 'if crate::k::gs_index_edits(&mut self.edits, 6, 0, 0, usize::MAX as u64).unwrap().present == 1 {')
    s = s.replace('self.preparing = false;', 'assert_eq!(crate::k::gs_index_edits(&mut self.edits, 7, 0, 0, usize::MAX as u64).unwrap().present, 1);')
    s = s.replace('self.epoch', 'self.edits[0]')
    assert all('self.'+field not in s for field in ('added', 'removed', 'preparing', 'epoch'))
    (src/'indexed.rs').write_text(s)
    s = (stock/'indexed/bands.rs').read_text()
    s = s.replace('self.len = self.len - before + rows.len();', '''
            let mut count = [0];
            match crate::k::gs_band_commit(self.len as u64, before as u64, rows.len() as u64,
                                          usize::MAX as u64, &mut count).unwrap() {
                0 => self.len = count[0] as usize,
                1 => panic!("attempt to subtract with overflow"),
                _ => panic!("attempt to add with overflow"),
            }''')
    (src/'indexed/bands.rs').write_text(s)
    s = (stock/'prepared.rs').read_text()
    s, tests = s.split('#[cfg(test)]',1)
    s = replace(s, '    epoch: u64,', '    #[cfg(debug_assertions)]', '    state: [u64; 4],\n')
    s = replace(s, '            epoch: 0,', '            #[cfg(debug_assertions)]', '            state: [0; 4],\n')
    s = s.replace('peak: self.peak,', 'state: [0,0,0,self.state[3]],')
    s = body(s,'prepare','''
        if crate::k::gs_prepared(&mut self.state, 1, epoch).unwrap() != 0 {
            self.settle();
            crate::k::gs_prepared(&mut self.state, 2, epoch).unwrap();
        }''')
    s = replace(s,'        if self.editing {','        let work = if rebuild', '''
        let action = crate::k::gs_prepared(&mut self.state, 3, 0).unwrap();
        if action == 0 { return; }
        let rebuild = action == 2;
''')
    s = s.replace('self.rebuild = false;', 'crate::k::gs_prepared(&mut self.state, 4, 0).unwrap();')
    s = body(s,'commit','''
        if crate::k::gs_prepared(&mut self.state, 5, epoch).unwrap() != 0 {
            std::mem::swap(&mut self.current, &mut self.next);
        }''')
    s = s.replace('self.editing && self.epoch == epoch', 'crate::k::gs_prepared(&mut self.state.clone(), 0, epoch).unwrap() != 0')
    s = s.replace('self.rebuild = true;', 'crate::k::gs_prepared(&mut self.state, 7, 0).unwrap();')
    s = s.replace('self.peak = self.peak.max(self.next.len());',
                  'crate::k::gs_prepared(&mut self.state, 6, self.next.len() as u64).unwrap();')
    s = body(s, 'contract', '''
        let held = self.planned_len(epoch);
        let plan = crate::k::gs_prepared_contract(self.state[3], held as u64,
                                                   usize::MAX as u64, retain).unwrap();
        match plan.present {
            0 => {}
            1 => {
                self.compact(epoch);
                self.state[3] = plan.value;
            }
            _ => panic!("attempt to multiply with overflow"),
        }''')
    s = body(s, 'peak', '        self.state[3] as usize')
    for name, count, locating in [('dense','arrivals','false'),('dense_arrival','count','true')]:
        s = body(s, name, f'        crate::k::gs_prepared_dense(held as u64, {count} as u64, {locating}).unwrap()')
    (src/'prepared.rs').write_text(s+'#[cfg(test)]'+tests)
