"""Loan initialized mask words and invoke user code under the Rust holds."""


def install(src, stock, replace, body):
    p = 'pages.rs'
    t = (stock/p).read_text()
    t = replace(t, '        let s_words =', '\n    }\n\n    ///', '''
        let s_words = std::array::from_fn::<_, 8, _>(|w| fb_mask[w].get());
        let mut row = range.start;
        while row < range.end {
            let run_info = crate::k::gs_backed_run(&d_words, &s_words, row as u32, range.end as u32).unwrap();
            if run_info == 0 { break; }
            let start = (run_info & 65535) as usize;
            row = ((run_info >> 16) & 65535) as usize;
            let src_rows = if run_info >> 32 == 1 { self.rows } else { fb_rows };
            #[cfg(debug_assertions)]
            let start = start + usize::from(self.skip);
            if start < row {
                // SAFETY: K selected one backing with every bit present.
                run(start, unsafe {
                    std::slice::from_raw_parts(src_rows[start..row].as_ptr().cast(), row-start)
                });
            }
        }''')
    t = replace(t, '        if self.mask[row / 64]', '\n    }\n}', '''
        let alt = self.fallback.map_or(0, |(m,_)| m[row/64].get());
        // SAFETY: the selected presence bit names an initialized held row.
        match crate::k::gs_page_origin(self.mask[row/64].get(), alt, (row%64) as u32).unwrap() {
            1 => Some(unsafe { self.rows[row].assume_init_ref() }),
            2 => Some(unsafe { self.fallback.unwrap().1[row].assume_init_ref() }),
            _ => None,
        }''')
    (src/p).write_text(t)
    p = 'column/derive.rs'
    t = (stock/p).read_text()
    t = replace(t, '        let full = unsafe', '        // SAFETY: every row', '''
        let mask = unsafe { Kind::mask(source) }.each_ref().map(|c| c.get());
        #[cfg(debug_assertions)]
        let watched = self.watching.bits.get() != 0;
        #[cfg(not(debug_assertions))]
        let watched = false;
        if !crate::k::gs_derive_whole(&mask[..rows/64], words, watched).unwrap() {
            return false;
        }
''')
    t = t.replace('word & unsafe { Kind::mask(source)[i].get() }',
                  'crate::k::gs_derive_rows(unsafe { Kind::mask(source)[i].get() }, *word).unwrap()')
    t = t.replace('rows & !mask.get() != 0 || to.work().fault(Fault::RewriteDerivedPresence)',
                  'crate::k::gs_derive_insert(rows, mask.get(), to.work().fault(Fault::RewriteDerivedPresence)).unwrap()')
    (src/p).write_text(t)
    p = 'watch.rs'
    t = (stock/p).read_text()
    t = replace(t, '        rows.retain(', '        rows.into_iter()', '''
        let mut used = 0;
        let mut previous = u64::MAX;
        for at in (0..rows.len()).step_by(64) {
            let end = rows.len().min(at + 64);
            let n = crate::k::gs_watch_batch(&mut rows[at..end], (end-at) as u32, run.start, run.end, previous).unwrap() as usize;
            if n > 0 {
                rows.copy_within(at..at+n, used);
                used += n;
                previous = rows[used-1] as u64;
            }
        }
        rows.truncate(used);
''')
    t = replace(t, '        if closing\n', '        let value = self.bytes(index);', '''
        if crate::k::gs_watch_close(closing, self.shared.poisoned().is_some(),
            self.shared.work.fault(Fault::WatchReadsPoison), true).unwrap() == 0 { return; }
        self.shared.whole();
        let Some(i) = self.watched(index) else { return };
        let pending = self.watching.rows.borrow()[i].1.is_some();
        let action = crate::k::gs_watch_close(closing, false, false, pending).unwrap();
        if action == 0 { return; }
''')
    t = t.replace('if closing {\n            let after', 'if action == 2 {\n            let after')
    (src/p).write_text(t)
