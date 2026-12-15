"""Read only presence words covered by active holds. Keep typed loans in Rust."""


def queries(src, stock, replace, body):
    q = (stock/'query.rs').read_text()
    q = body(q, 'covers', '''
        let mut primary = [0; 8];
        let mut alt = [0; 8];
        // SAFETY: enter found both resident pages in held tables.
        for w in 0..self.words {
            primary[w] = unsafe { Kind::mask(own)[w].get() };
            alt[w] = unsafe { Kind::mask(fallback)[w].get() };
        }
        self.work.add(Count::WordsInspected, 2 * self.words as u64);
        crate::k::gs_query_covers(&primary[..self.words], &alt[..self.words]).unwrap()''')
    q = body(q, 'matching', '''
        let mut pairs = [0; 2 * (TERMS + FILTERS)];
        let (mut n, mut supplied, mut excluded) = (0, 0u32, 0u32);
        let mut pair = |own: *mut u8, alt: *mut u8, invert: bool| {
            if invert { excluded |= 1 << (n / 2); }
            for page in [own, alt] {
                if !page.is_null() {
                    // SAFETY: enter has checked these held pages for the current word.
                    pairs[n] = unsafe { Kind::mask(page)[word].get() };
                    supplied |= 1 << n;
                }
                n += 1;
            }
        };
        for i in (0..self.plan.len).filter(|i| self.plan.required >> i & 1 == 1) {
            pair(self.pages[i], self.alt_pages[i], false);
        }
        for i in 0..self.plan.filtered {
            pair(self.filters[i], self.alt_filters[i], self.plan.excluded >> i & 1 == 1);
        }
        let mut charges = [0; 2];
        let bits = crate::k::gs_query_matching(&pairs[..n], supplied, excluded,
            self.work.fault(Fault::MatchDropsRow), self.work.fault(Fault::InspectEveryRow),
            &mut charges).unwrap();
        self.work.add(Count::WordsInspected, charges[0]);
        self.work.add(Count::RowsInspected, charges[1]);
        bits''')
    q = replace(q, '        let mix = |x: u64|', '        if self.work.fault(Fault::SortExtraWork)', '''
        let compare = |a: &u32, b: &u32| {
            self.work.add(Count::SortComparisons, 1);
            crate::k::gs_query_compare(seed, self.shift, *a, *b).unwrap().cmp(&1)
        };
''')
    (src/'query.rs').write_text(q)

    d = (stock/'dense.rs').read_text()
    d = replace(d, '    let (end, mut row)', '\n}\n\nimpl Cursor', '''
    let mut row = 0;
    loop {
        let span = crate::k::gs_dense_next(words, row).unwrap();
        if span.count == 0 { break; }
        run(span.first as usize, span.count as usize);
        row = span.first + span.count;
    }''')
    d = replace(d, '            let mut primary_mask =', '            self.call::<Q>(&pages, at', '''
            let mut next = end;
            for (i, page) in pages.iter_mut().enumerate().take(self.plan.len) {
                if !self.alt_pages[i].is_null() {
                    // SAFETY: call_mixed retains both pages throughout this loan.
                    let own = Kind::mask(self.pages[i]).each_ref().map(|cell| cell.get());
                    let piece = crate::k::gs_dense_piece(&own[..self.words], at as u32,
                                                        (next - at) as u32).unwrap();
                    if piece.first == 0 { *page = self.alt_pages[i]; }
                    next = at + piece.count as usize;
                }
            }
''')
    (src/'dense.rs').write_text(d)
