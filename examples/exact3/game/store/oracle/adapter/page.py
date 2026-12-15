"""Aligned row storage stays in Rust. GsSlab owns slot metadata and reuse."""


def page(s, replace, body):
    s = s.replace('const POOL: usize = 1024;', '')
    s = replace(s, '#[derive(Default)]\nstruct Slab', '/// What a column stores', '''
#[allow(unused_imports, dead_code)]
mod slab {
    include!(env!("SLAB_BINDINGS"));
}

#[derive(Default)]
struct Slab {
    owner: Option<slab::host::Session>,
    blocks: Vec<*mut u8>,
}

impl Slab {
    fn session(&mut self) -> &mut slab::host::Session {
        self.owner.get_or_insert_with(|| {
            let mut session = slab::host::Session::new(1).unwrap();
            session.create(0).unwrap();
            session
        })
    }
}

''')
    s = replace(s, '        assert!(\n            rows == 64', '        Kind {', '''
        let size = row.layout.size();
        let mut layout = [0; 3];
        assert!(crate::k::gs_page_layout(rows.try_into().unwrap_or(0), size as u64,
            row.layout.align() as u64, isize::MAX as u64, &mut layout).unwrap(),
            "a page holds 64 or 512 rows, not {rows}");
        let [align, offset, allocated] = layout.map(|v| v as usize);
''')
    s = s.replace('Layout::from_size_align(offset + rows * size, align)',
                  'Layout::from_size_align(allocated, align)')
    s = body(s, 'page_bytes', '''
        crate::k::gs_page_bytes(self.rows as u32, self.size as u64).unwrap()''')
    # Raw memory is read only through the original Cell accesses. No loan of
    # the mask or the row payload survives a K call or a user callback.
    publish = 'word.set(word.get() | 1 << (row % 64));'
    assert s.count(publish) == 2
    s = s.replace(publish, 'word.set(crate::k::gs_page_publish(word.get(), row as u32).unwrap());')
    s = body(s, 'present', '''
        let mask = Self::mask(ptr);
        let rows = self.rows as u32;
        let mut start = 0;
        std::iter::from_fn(move || {
            let bits: [u64; 8] = std::array::from_fn(|i| mask[i].get());
            let row = crate::k::gs_page_next(&bits, rows, start).unwrap();
            if row == u32::MAX { return None; }
            start = row + 1;
            Some(row as usize)
        })''')
    s = body(s, 'present_count', '''
        let mask = Self::mask(ptr);
        let bits: [u64; 8] = std::array::from_fn(|i| mask[i].get());
        crate::k::gs_page_count(&bits).unwrap() as usize''')
    s = body(s, 'row', '''
        let at = crate::k::gs_page_address(row.try_into().unwrap(), self.rows as u32,
            self.offset as u64, self.size as u64, self.layout.size() as u64).unwrap();
        assert!(at <= self.layout.size() as u64);
        // SAFETY: the checked page layout covers the row, including zero-sized rows.
        ptr.add(at as usize)''')
    s = body(s, 'has', '''
        let at = crate::k::gs_table_position(index, self.kind.rows as u32).unwrap();
        let ptr = self.slot(at.page as usize).ptr;
        if ptr.is_null() { return false; }
        // SAFETY: this table holds the page across the word read.
        let word = unsafe { Kind::mask(ptr)[at.word as usize].get() };
        crate::k::gs_page_has(word, at.row).unwrap()''')
    s = replace(s, '        // Each run header', '        let mut table = Table::new', '''
        if !crate::k::gs_table_headers(run_count as u32, r.rest().len() as u64).unwrap() {
            return invalid(r.position(), "run count exceeds remaining input bytes");
        }
        let mut plan = [0; 5];
        let headers = &r.rest()[..run_count * 8];
        for _ in 0..run_count {
            let at = r.position();
            let header = r.take(8)?;
            if !crate::k::gs_table_read(&mut plan, header, kind.rows as u32, len).unwrap() {
                return invalid(at, "runs of rows in order, within the entities ever made");
            }
            if let Some((of, what)) = within {
                let rows = of.kind.rows as u32;
                let mut done = 0;
                loop {
                    let span = crate::k::gs_table_segment(header, rows, done).unwrap();
                    if span.count == 0 { break; }
                    let cur = crate::k::gs_table_position(span.first, rows).unwrap();
                    let ptr = of.slot(cur.page as usize).ptr;
                    if ptr.is_null() { return invalid(at, what); }
                    // SAFETY: the backing table holds this page throughout the validation.
                    let mask = unsafe { Kind::mask(ptr) };
                    let words: [u64; 8] = std::array::from_fn(|i| mask[i].get());
                    if !crate::k::gs_table_covered(&words[..of.kind.rows / 64], cur.row, span.count).unwrap() {
                        return invalid(at, what);
                    }
                    done += span.count;
                }
            }
        }
        let (slots, rows) = within.map_or((0, 0), |(t, _)| (t.slots.len(), t.kind.rows));
        let code = crate::k::gs_table_budget(&plan, len, each.unwrap_or(0) as u64,
            r.rest().len() as u64, std::mem::size_of::<Cell<Slot>>() as u64,
            kind.layout.size() as u64, kind.size != 0, slots.try_into().unwrap(), rows as u32).unwrap();
        match code {
            0 => (),
            1 => return invalid(r.position(), "a generation for every entity ever made"),
            2 => return invalid(r.position(), "table row count exceeds remaining input bytes"),
            3 => return invalid(r.position(), "table allocation exceeds remaining input budget"),
            _ => unreachable!(),
        }
        let max_pages = plan[4] as usize;
''')
    s = replace(s, '        for index in runs.into_iter()', '        Ok(table)', '''
        for header in headers.chunks_exact(8) {
            let mut done = 0;
            loop {
                let span = crate::k::gs_table_segment(header, kind.rows as u32, done).unwrap();
                if span.count == 0 { break; }
                let cur = crate::k::gs_table_position(span.first, kind.rows as u32).unwrap();
                let page = cur.page as usize;
                assert!(page < max_pages);
                if table.slot(page).ptr.is_null() {
                    let n = table.slots.len().max(page + 1);
                    table.slots.resize(n, Cell::new(Slot::NONE));
                    table.slots[page].set(kind.alloc(work));
                }
                let ptr = table.slot(page).ptr;
                for row in cur.row..cur.row + span.count {
                    // SAFETY: validated disjoint runs publish each present row exactly once.
                    unsafe { kind.decode_row(ptr, row as usize, r)? };
                }
                done += span.count;
            }
        }
''')
    s = body(s, 'alloc', '''
        let mut slab = self.slab.borrow_mut();
        let grant = slab.session().gs_alloc(0).unwrap();
        assert_ne!(grant, u64::MAX, "store page capacity exhausted");
        let id = grant as u32;
        let ptr = if grant >> 32 != 0 {
            work.add(Count::PagesAllocated, 1);
            // SAFETY: the checked layout is nonempty even for zero-width rows.
            let ptr = unsafe { alloc::alloc(self.layout) };
            if ptr.is_null() { alloc::handle_alloc_error(self.layout); }
            ptr
        } else {
            std::mem::replace(&mut slab.blocks[id as usize], std::ptr::null_mut())
        };
        assert!(!ptr.is_null());
        // SAFETY: only a fresh allocation or a fully retired block is granted.
        unsafe { ptr.write_bytes(0, HEAD) };
        Slot { ptr, id }''')
    s = body(s, 'retain', '''
        if slots.is_empty() { return; }
        // Pack only ids for the loan. No row pointer crosses the ABI.
        let mut small = [u32::MAX; 64];
        let mut large;
        let ids = if slots.len() <= small.len() {
            &mut small[..slots.len()]
        } else {
            large = vec![u32::MAX; slots.len()];
            &mut large[..]
        };
        for (id, cell) in ids.iter_mut().zip(slots) {
            let slot = cell.get();
            if !slot.ptr.is_null() { *id = slot.id; }
        }
        assert!(self.slab.borrow_mut().session().gs_retain_table(0, ids).unwrap());''')
    s = body(s, 'release', '''
        if slot.ptr.is_null() { return; }
        let effect = self.slab.borrow_mut().session().gs_release(0, slot.id).unwrap();
        match effect {
            1 => return,
            2 => (),
            _ => panic!("invalid store page release"),
        }
        // SAFETY: K quarantines the slot across all callbacks. A panic
        // abandons it without publishing a reusable or spare id.
        if self.drops {
            unsafe {
                for row in self.present(slot.ptr) {
                    (self.drop_row)(self.row(slot.ptr, row));
                }
            }
        }
        let mut slab = self.slab.borrow_mut();
        match slab.session().gs_finish(0, slot.id).unwrap() {
            1 => {
                let i = slot.id as usize;
                if slab.blocks.len() <= i { slab.blocks.resize(i + 1, std::ptr::null_mut()); }
                assert!(slab.blocks[i].is_null());
                slab.blocks[i] = slot.ptr;
            }
            2 => {
                // SAFETY: all destructors have returned for this last release.
                unsafe { alloc::dealloc(slot.ptr, self.layout) };
            }
            _ => panic!("invalid store page completion"),
        }''')
    s = body(s, 'shared', '''
        self.slab.borrow_mut().session().gs_shared(0, id).unwrap()''')
    return body(s, 'drop', '''
        let slab = self.slab.get_mut();
        if slab.owner.is_none() { return; }
        loop {
            let id = slab.session().gs_drain(0).unwrap();
            if id == u32::MAX { break; }
            // SAFETY: drain yields each cached block once, with no live rows.
            unsafe { alloc::dealloc(slab.blocks[id as usize], self.layout) };
        }''')
